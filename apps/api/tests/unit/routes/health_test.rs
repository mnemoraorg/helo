use axum::{
    body::Body,
    http::{Request, StatusCode, header},
};
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;

use api::{build_router, config::Config, state::AppState};

#[tokio::test]
async fn health_returns_ok() {
    let app = build_router(AppState::new(Config::default(), None, None));

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["status"], "ok");
    assert_eq!(json["service"], "helo-api");
}

#[tokio::test]
async fn health_generates_a_request_id_when_none_is_sent() {
    let app = build_router(AppState::new(Config::default(), None, None));

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    let request_id = response
        .headers()
        .get("x-request-id")
        .expect("x-request-id header present");
    assert!(!request_id.is_empty());
}

#[tokio::test]
async fn health_propagates_a_caller_supplied_request_id() {
    let app = build_router(AppState::new(Config::default(), None, None));

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/health")
                .header("x-request-id", "req_test_123")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(
        response.headers().get("x-request-id").unwrap(),
        "req_test_123"
    );
}

#[tokio::test]
async fn health_allows_a_configured_origin() {
    let mut config = Config::default();
    config.cors.allowed_origins = vec!["http://localhost:50001".to_string()];
    let app = build_router(AppState::new(config, None, None));

    let response = app
        .oneshot(
            Request::builder()
                .method("OPTIONS")
                .uri("/api/v1/health")
                .header(header::ORIGIN, "http://localhost:50001")
                .header(header::ACCESS_CONTROL_REQUEST_METHOD, "GET")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(
        response
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .unwrap(),
        "http://localhost:50001"
    );
}
