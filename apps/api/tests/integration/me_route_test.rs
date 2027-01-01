use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use diesel::r2d2::{ConnectionManager, Pool};
use http_body_util::BodyExt;
use serde_json::Value;
use tokio::net::TcpListener;
use tower::ServiceExt;

use api::{build_router, config::Config, db::DbPool, state::AppState};

use crate::integration::support::{boot_postgres, migrate};

async fn spawn_mock_auth(body: &'static str) -> String {
    let app = axum::Router::new().route(
        "/api/v1/auth/get-session",
        axum::routing::get(move || async move { body }),
    );
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    format!("http://{addr}")
}

fn build_pool(database_url: &str) -> DbPool {
    Pool::builder()
        .build(ConnectionManager::new(database_url))
        .expect("pool builds")
}

#[tokio::test]
async fn me_provisions_and_reuses_the_domain_user_end_to_end() {
    let (_postgres, database_url) = boot_postgres().await;
    migrate(&database_url);
    let auth_url = spawn_mock_auth(r#"{"user":{"id":"auth_user_e2e"}}"#).await;

    let mut config = Config::default();
    config.auth.service_url = Some(auth_url);
    let state = AppState::new(config, Some(build_pool(&database_url)), None);
    let app = build_router(state);

    let request = || {
        Request::builder()
            .uri("/api/v1/me")
            .header(header::COOKIE, "helo.session_token=token")
            .body(Body::empty())
            .unwrap()
    };

    let first = app.clone().oneshot(request()).await.unwrap();
    assert_eq!(first.status(), StatusCode::OK);
    let first_body = first.into_body().collect().await.unwrap().to_bytes();
    let first_json: Value = serde_json::from_slice(&first_body).unwrap();
    assert_eq!(first_json["data"]["auth_user_id"], "auth_user_e2e");
    assert!(first_json["data"]["id"].is_string());
    assert!(first_json["data"]["created_at"].is_string());

    let second = app.oneshot(request()).await.unwrap();
    assert_eq!(second.status(), StatusCode::OK);
    let second_body = second.into_body().collect().await.unwrap().to_bytes();
    let second_json: Value = serde_json::from_slice(&second_body).unwrap();

    assert_eq!(first_json["data"]["id"], second_json["data"]["id"]);
}
