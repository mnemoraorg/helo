pub mod adapters;
#[path = "../config/mod.rs"]
pub mod config;
pub mod db;
pub mod domain;
pub mod envelope;
pub mod error;
pub mod extractors;
pub mod middleware;
pub mod routes;
pub mod state;

use axum::{Router, http::HeaderName, middleware::from_fn};

use crate::state::AppState;
use tower_http::request_id::{MakeRequestUuid, PropagateRequestIdLayer, SetRequestIdLayer};

pub const REQUEST_ID_HEADER: &str = "x-request-id";

pub fn build_router(state: AppState) -> Router {
    let cors = state.config.cors.layer();
    let request_id_header = HeaderName::from_static(REQUEST_ID_HEADER);

    routes::router()
        .layer(from_fn(middleware::logger::request_logger))
        .layer(PropagateRequestIdLayer::new(request_id_header.clone()))
        .layer(SetRequestIdLayer::new(request_id_header, MakeRequestUuid))
        .layer(cors)
        .with_state(state)
}
