use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use tokio::net::TcpListener;
use tower::ServiceExt;

use api::{build_router, config::Config, state::AppState};

fn app_with_auth_url(url: Option<String>) -> axum::Router {
    let mut config = Config::default();
    config.auth.service_url = url;
    build_router(AppState::new(config, None, None))
}

async fn spawn_mock(body: &'static str) -> String {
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

fn me_request(cookie: Option<&str>) -> Request<Body> {
    let builder = Request::builder().uri("/api/v1/me");
    let builder = match cookie {
        Some(cookie) => builder.header(header::COOKIE, cookie),
        None => builder,
    };
    builder.body(Body::empty()).unwrap()
}

#[tokio::test]
async fn me_rejects_requests_without_a_cookie() {
    let app = app_with_auth_url(Some("http://localhost:1".to_string()));

    let response = app.oneshot(me_request(None)).await.unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn me_rejects_requests_when_the_auth_service_has_no_session() {
    let url = spawn_mock("null").await;
    let app = app_with_auth_url(Some(url));

    let response = app
        .oneshot(me_request(Some("helo.session_token=expired")))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn me_returns_service_unavailable_when_the_auth_service_is_down() {
    let app = app_with_auth_url(Some("http://localhost:1".to_string()));

    let response = app
        .oneshot(me_request(Some("helo.session_token=token")))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
}

#[tokio::test]
async fn me_returns_service_unavailable_when_auth_is_not_configured() {
    let app = app_with_auth_url(None);

    let response = app
        .oneshot(me_request(Some("helo.session_token=token")))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
}

#[tokio::test]
async fn me_returns_service_unavailable_when_the_database_is_not_configured() {
    let url = spawn_mock(r#"{"user":{"id":"user_123"}}"#).await;
    let app = app_with_auth_url(Some(url));

    let response = app
        .oneshot(me_request(Some("helo.session_token=token")))
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::SERVICE_UNAVAILABLE);
}
