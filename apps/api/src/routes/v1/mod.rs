pub mod health;
pub mod me;
pub mod sync;
pub mod threads;

use axum::{
    Router,
    routing::{get, post},
};

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/health", get(health::health_check))
        .route("/me", get(me::get::me))
        .route("/threads", get(threads::get_all::get_all_threads))
        .route("/threads/{thread_id}", get(threads::get::get_thread))
        .route("/sync", get(sync::get::get_sync_status))
        .route("/sync", post(sync::post::sync_now))
}
