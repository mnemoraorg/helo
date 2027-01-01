use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use http_body_util::BodyExt;
use serde_json::Value;
use tower::ServiceExt;

use api::{build_router, config::Config, state::AppState};

#[tokio::test]
async fn unknown_routes_return_the_error_envelope() {
    let app = build_router(AppState::new(Config::default(), None, None));

    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/nonexistent")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["errors"][0]["code"], "not_found");
    assert!(json["errors"][0]["message"].is_string());
}

#[tokio::test]
async fn wrong_methods_return_the_error_envelope() {
    let app = build_router(AppState::new(Config::default(), None, None));

    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
    let body = response.into_body().collect().await.unwrap().to_bytes();
    let json: Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["errors"][0]["code"], "method_not_allowed");
}
