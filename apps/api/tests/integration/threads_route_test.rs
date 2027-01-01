use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use chrono::{Duration, Utc};
use diesel::{
    Connection, PgConnection,
    r2d2::{ConnectionManager, Pool},
};
use http_body_util::BodyExt;
use serde_json::Value;
use tokio::net::TcpListener;
use tower::ServiceExt;
use uuid::Uuid;

use api::db::models::attachment::NewAttachmentModel;
use api::db::models::mailbox::NewMailboxModel;
use api::db::models::message::NewMessageModel;
use api::db::models::thread::NewThreadModel;
use api::db::schema::{email_attachments, email_mailboxes, email_messages, email_threads};
use api::domain::user::repository::find_or_create_by_auth_user_id::find_or_create_by_auth_user_id;
use api::{build_router, config::Config, db::DbPool, state::AppState};
use diesel::prelude::*;

use crate::integration::support::{boot_postgres, migrate};

fn build_pool(database_url: &str) -> DbPool {
    Pool::builder()
        .build(ConnectionManager::new(database_url))
        .expect("pool builds")
}

/// Mock auth service that resolves identity from the session token value, so
/// one server can play both users in the isolation scenarios.
async fn spawn_mock_auth() -> String {
    let app = axum::Router::new().route(
        "/api/v1/auth/get-session",
        axum::routing::get(|headers: axum::http::HeaderMap| async move {
            let cookie = headers
                .get(header::COOKIE)
                .and_then(|value| value.to_str().ok())
                .unwrap_or_default();
            if cookie.contains("helo.session_token=token_a") {
                r#"{"user":{"id":"auth_user_a"}}"#
            } else if cookie.contains("helo.session_token=token_b") {
                r#"{"user":{"id":"auth_user_b"}}"#
            } else {
                "null"
            }
        }),
    );
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    format!("http://{addr}")
}

struct Seed {
    user_a_mailbox_thread_one: Uuid,
    user_a_mailbox_thread_two: Uuid,
    user_b_thread: Uuid,
}

fn seed(connection: &mut PgConnection) -> Seed {
    let user_a = find_or_create_by_auth_user_id(connection, "auth_user_a").unwrap();
    let user_b = find_or_create_by_auth_user_id(connection, "auth_user_b").unwrap();

    let mailbox_a: Uuid = diesel::insert_into(email_mailboxes::table)
        .values(NewMailboxModel {
            owner_user_id: user_a.id,
            email_address: "founder@example.com",
        })
        .returning(email_mailboxes::id)
        .get_result(connection)
        .unwrap();
    let mailbox_b: Uuid = diesel::insert_into(email_mailboxes::table)
        .values(NewMailboxModel {
            owner_user_id: user_b.id,
            email_address: "other@example.com",
        })
        .returning(email_mailboxes::id)
        .get_result(connection)
        .unwrap();

    let now = Utc::now();

    // User A, older thread — two messages, one attachment.
    let thread_one: Uuid = diesel::insert_into(email_threads::table)
        .values(NewThreadModel {
            mailbox_id: mailbox_a,
            gmail_thread_id: "gmail_thread_one",
            subject: Some("How do I export my data?"),
            snippet: Some("I looked in settings but…"),
            last_message_at: Some(now - Duration::hours(5)),
        })
        .returning(email_threads::id)
        .get_result(connection)
        .unwrap();
    let message_one: Uuid = diesel::insert_into(email_messages::table)
        .values(NewMessageModel {
            thread_id: thread_one,
            gmail_message_id: "gmail_message_one",
            rfc_message_id: Some("rfc-one"),
            from_address: "customer@example.com",
            from_name: Some("Curious Customer"),
            sent_at: now - Duration::hours(6),
            snippet: Some("I looked in settings but…"),
            body_text: Some("I looked in settings but cannot find the export option."),
        })
        .returning(email_messages::id)
        .get_result(connection)
        .unwrap();
    diesel::insert_into(email_messages::table)
        .values(NewMessageModel {
            thread_id: thread_one,
            gmail_message_id: "gmail_message_two",
            rfc_message_id: Some("rfc-two"),
            from_address: "founder@example.com",
            from_name: Some("Founder"),
            sent_at: now - Duration::hours(5),
            snippet: Some("You can export from…"),
            body_text: Some("You can export from Settings → Data."),
        })
        .execute(connection)
        .unwrap();
    diesel::insert_into(email_attachments::table)
        .values(NewAttachmentModel {
            message_id: message_one,
            gmail_attachment_id: "gmail_attachment_one",
            filename: "screenshot.png",
            mime_type: "image/png",
            size_bytes: 42_000,
            object_key: Some("attachments/screenshot.png"),
        })
        .execute(connection)
        .unwrap();

    // User A, newer thread — should sort first.
    let thread_two: Uuid = diesel::insert_into(email_threads::table)
        .values(NewThreadModel {
            mailbox_id: mailbox_a,
            gmail_thread_id: "gmail_thread_two",
            subject: Some("Refund request"),
            snippet: Some("I want my money back"),
            last_message_at: Some(now - Duration::hours(1)),
        })
        .returning(email_threads::id)
        .get_result(connection)
        .unwrap();
    diesel::insert_into(email_messages::table)
        .values(NewMessageModel {
            thread_id: thread_two,
            gmail_message_id: "gmail_message_three",
            rfc_message_id: Some("rfc-three"),
            from_address: "angry@example.com",
            from_name: Some("Angry Customer"),
            sent_at: now - Duration::hours(1),
            snippet: Some("I want my money back"),
            body_text: Some("I want my money back."),
        })
        .execute(connection)
        .unwrap();

    // User B's thread — must never leak into A's responses.
    let thread_b: Uuid = diesel::insert_into(email_threads::table)
        .values(NewThreadModel {
            mailbox_id: mailbox_b,
            gmail_thread_id: "gmail_thread_b",
            subject: Some("Someone else's mail"),
            snippet: None,
            last_message_at: Some(now),
        })
        .returning(email_threads::id)
        .get_result(connection)
        .unwrap();
    diesel::insert_into(email_messages::table)
        .values(NewMessageModel {
            thread_id: thread_b,
            gmail_message_id: "gmail_message_b",
            rfc_message_id: None,
            from_address: "stranger@example.com",
            from_name: None,
            sent_at: now,
            snippet: None,
            body_text: Some("Not your business."),
        })
        .execute(connection)
        .unwrap();

    Seed {
        user_a_mailbox_thread_one: thread_one,
        user_a_mailbox_thread_two: thread_two,
        user_b_thread: thread_b,
    }
}

async fn thread_app(database_url: &str) -> axum::Router {
    let auth_url = spawn_mock_auth().await;
    let mut config = Config::default();
    config.auth.service_url = Some(auth_url);
    build_router(AppState::new(config, Some(build_pool(database_url)), None))
}

fn authed_get(uri: &str, token: &str) -> Request<Body> {
    Request::builder()
        .uri(uri)
        .header(header::COOKIE, format!("helo.session_token={token}"))
        .body(Body::empty())
        .unwrap()
}

async fn json_body(response: axum::response::Response) -> Value {
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    serde_json::from_slice(&bytes).unwrap()
}

#[tokio::test]
async fn get_all_requires_authentication() {
    let (_postgres, database_url) = boot_postgres().await;
    migrate(&database_url);
    let app = thread_app(&database_url).await;

    let request = Request::builder()
        .uri("/api/v1/threads")
        .body(Body::empty())
        .unwrap();
    let response = app.oneshot(request).await.unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn get_all_returns_only_the_callers_threads_recency_ordered_with_participants() {
    let (_postgres, database_url) = boot_postgres().await;
    migrate(&database_url);
    let mut connection = PgConnection::establish(&database_url).unwrap();
    seed(&mut connection);
    let app = thread_app(&database_url).await;

    let response = app
        .oneshot(authed_get("/api/v1/threads", "token_a"))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;

    let threads = body["data"].as_array().unwrap();
    assert_eq!(threads.len(), 2, "user A has exactly two threads");

    // Recency: the refund thread (1h ago) sorts before the export thread (5h ago).
    assert_eq!(threads[0]["subject"], "Refund request");
    assert_eq!(threads[1]["subject"], "How do I export my data?");
    assert!(threads[0]["last_message_at"].is_string());

    // The envelope contract: errors always present, pagination carries
    // the keyset metadata rather than page arithmetic.
    assert_eq!(body["errors"].as_array().unwrap().len(), 0);
    assert_eq!(body["pagination"]["items"], 2);
    assert_eq!(body["pagination"]["has_next"], false);

    // Participants are distinct senders, not raw per-message rows.
    let export_participants = threads[1]["participants"].as_array().unwrap();
    assert_eq!(export_participants.len(), 2);
    let addresses: Vec<&str> = export_participants
        .iter()
        .map(|participant| participant["address"].as_str().unwrap())
        .collect();
    assert!(addresses.contains(&"customer@example.com"));
    assert!(addresses.contains(&"founder@example.com"));
}

#[tokio::test]
async fn get_all_never_leaks_another_users_threads() {
    let (_postgres, database_url) = boot_postgres().await;
    migrate(&database_url);
    let mut connection = PgConnection::establish(&database_url).unwrap();
    seed(&mut connection);
    let app = thread_app(&database_url).await;

    let response = app
        .oneshot(authed_get("/api/v1/threads", "token_b"))
        .await
        .unwrap();
    let body = json_body(response).await;

    let threads = body["data"].as_array().unwrap();
    assert_eq!(threads.len(), 1);
    assert_eq!(threads[0]["subject"], "Someone else's mail");
}

#[tokio::test]
async fn detail_returns_messages_in_order_with_bodies_and_attachment_metadata() {
    let (_postgres, database_url) = boot_postgres().await;
    migrate(&database_url);
    let mut connection = PgConnection::establish(&database_url).unwrap();
    let seeded = seed(&mut connection);
    let app = thread_app(&database_url).await;

    let uri = format!("/api/v1/threads/{}", seeded.user_a_mailbox_thread_one);
    let response = app.oneshot(authed_get(&uri, "token_a")).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let body = json_body(response).await;

    assert_eq!(body["data"]["subject"], "How do I export my data?");
    let messages = body["data"]["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 2);

    // Chronological order: customer question first, founder reply second.
    assert_eq!(messages[0]["from_address"], "customer@example.com");
    assert_eq!(
        messages[0]["body_text"],
        "I looked in settings but cannot find the export option."
    );
    assert_eq!(messages[1]["from_address"], "founder@example.com");

    // Attachment metadata present; no binary content anywhere.
    let attachments = messages[0]["attachments"].as_array().unwrap();
    assert_eq!(attachments.len(), 1);
    assert_eq!(attachments[0]["filename"], "screenshot.png");
    assert_eq!(attachments[0]["size_bytes"], 42_000);
}

#[tokio::test]
async fn detail_returns_not_found_for_another_users_thread() {
    let (_postgres, database_url) = boot_postgres().await;
    migrate(&database_url);
    let mut connection = PgConnection::establish(&database_url).unwrap();
    let seeded = seed(&mut connection);
    let app = thread_app(&database_url).await;

    // User B asking for A's thread must get 404 — not 403, so existence never leaks.
    let uri = format!("/api/v1/threads/{}", seeded.user_a_mailbox_thread_two);
    let response = app
        .clone()
        .oneshot(authed_get(&uri, "token_b"))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    // A nonexistent id behaves identically.
    let uri = format!("/api/v1/threads/{}", Uuid::new_v4());
    let response = app
        .clone()
        .oneshot(authed_get(&uri, "token_a"))
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    // Sanity: B's own thread IS reachable for B.
    let uri = format!("/api/v1/threads/{}", seeded.user_b_thread);
    let response = app.oneshot(authed_get(&uri, "token_b")).await.unwrap();
    assert_eq!(response.status(), StatusCode::OK);
}
