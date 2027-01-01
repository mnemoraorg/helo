pub mod threads;
pub mod health;
pub mod me;

use axum::{Router, routing::get};

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/health", get(health::health_check))
        .route("/me", get(me::get::me))
        .route(
            "/threads",
            get(threads::get_all::get_all_threads),
        )
        .route(
            "/threads/{thread_id}",
            get(threads::get::get_thread),
        )
}
