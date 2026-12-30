use std::time::Instant;

use axum::{body::Body, http::Request, middleware::Next, response::Response};

use crate::REQUEST_ID_HEADER;

pub async fn request_logger(req: Request<Body>, next: Next) -> Response {
    let method = req.method().clone();
    let path = req.uri().path().to_string();
    let request_id = req
        .headers()
        .get(REQUEST_ID_HEADER)
        .and_then(|value| value.to_str().ok())
        .unwrap_or("-")
        .to_string();
    let start = Instant::now();

    let response = next.run(req).await;
    let status = response.status();
    let latency_ms = start.elapsed().as_millis();

    if status.is_server_error() {
        tracing::error!(%request_id, %method, %path, status = status.as_u16(), latency_ms, "helo.api.access");
    } else if status.is_client_error() {
        tracing::warn!(%request_id, %method, %path, status = status.as_u16(), latency_ms, "helo.api.access");
    } else {
        tracing::info!(%request_id, %method, %path, status = status.as_u16(), latency_ms, "helo.api.access");
    }

    response
}
