use std::time::Duration;

use axum::{Router, http::StatusCode, routing::get};
use tokio::net::TcpListener;

use api::{adapters::auth::client::AuthClient, error::AppError};

async fn spawn_mock(status: StatusCode, body: &'static str) -> String {
    let app = Router::new().route(
        "/api/v1/auth/get-session",
        get(move || async move { (status, body) }),
    );
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    format!("http://{addr}")
}

async fn spawn_hanging() -> String {
    let app = Router::new().route(
        "/api/v1/auth/get-session",
        get(|| async {
            tokio::time::sleep(Duration::from_secs(30)).await;
            "never"
        }),
    );
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    format!("http://{addr}")
}

#[tokio::test]
async fn validate_session_returns_the_auth_user_id_for_a_valid_session() {
    let url = spawn_mock(StatusCode::OK, r#"{"user":{"id":"user_123"}}"#).await;
    let client = AuthClient::new(url);

    let session = client
        .validate_session("helo.session_token=token", None)
        .await
        .unwrap()
        .expect("session should be present");

    assert_eq!(session.auth_user_id, "user_123");
}

#[tokio::test]
async fn validate_session_returns_none_when_the_auth_service_has_no_session() {
    let url = spawn_mock(StatusCode::OK, "null").await;
    let client = AuthClient::new(url);

    let session = client
        .validate_session("helo.session_token=expired", None)
        .await
        .unwrap();

    assert!(session.is_none());
}

#[tokio::test]
async fn validate_session_fails_closed_when_the_auth_service_errors() {
    let url = spawn_mock(StatusCode::INTERNAL_SERVER_ERROR, "oops").await;
    let client = AuthClient::new(url);

    let result = client
        .validate_session("helo.session_token=token", None)
        .await;

    assert!(matches!(result, Err(AppError::ServiceUnavailable(_))));
}

#[tokio::test]
async fn validate_session_fails_closed_when_the_auth_service_hangs() {
    let url = spawn_hanging().await;
    let client = AuthClient::with_timeout(url, Duration::from_millis(100));

    let result = client
        .validate_session("helo.session_token=token", None)
        .await;

    assert!(matches!(result, Err(AppError::ServiceUnavailable(_))));
}

#[tokio::test]
async fn validate_session_fails_closed_when_the_auth_service_is_unreachable() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);
    let client = AuthClient::new(format!("http://{addr}"));

    let result = client
        .validate_session("helo.session_token=token", None)
        .await;

    assert!(matches!(result, Err(AppError::ServiceUnavailable(_))));
}

#[tokio::test]
async fn validate_session_forwards_the_request_id_to_the_auth_service() {
    use axum::{extract::Request, routing::get};

    let app = Router::new().route(
        "/api/v1/auth/get-session",
        get(|request: Request| async move {
            match request
                .headers()
                .get("x-request-id")
                .and_then(|value| value.to_str().ok())
            {
                Some("req_forwarded_1") => r#"{"user":{"id":"user_123"}}"#,
                _ => "null",
            }
        }),
    );
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });

    let client = AuthClient::new(format!("http://{addr}"));

    let session = client
        .validate_session("helo.session_token=token", Some("req_forwarded_1"))
        .await
        .unwrap();
    assert!(session.is_some());

    let session = client
        .validate_session("helo.session_token=token", None)
        .await
        .unwrap();
    assert!(session.is_none());
}

#[tokio::test]
async fn validate_session_fails_closed_when_the_auth_service_returns_malformed_json() {
    let url = spawn_mock(StatusCode::OK, "{not json").await;
    let client = AuthClient::new(url);

    let result = client
        .validate_session("helo.session_token=token", None)
        .await;

    assert!(matches!(result, Err(AppError::ServiceUnavailable(_))));
}

#[tokio::test]
async fn validate_session_fails_closed_when_the_session_shape_is_wrong() {
    let url = spawn_mock(StatusCode::OK, r#"{"user":{}}"#).await;
    let client = AuthClient::new(url);

    let result = client
        .validate_session("helo.session_token=token", None)
        .await;

    assert!(matches!(result, Err(AppError::ServiceUnavailable(_))));
}

#[tokio::test]
async fn validate_session_fails_closed_when_the_body_is_an_unexpected_type() {
    let url = spawn_mock(StatusCode::OK, r#"["user_123"]"#).await;
    let client = AuthClient::new(url);

    let result = client
        .validate_session("helo.session_token=token", None)
        .await;

    assert!(matches!(result, Err(AppError::ServiceUnavailable(_))));
}
