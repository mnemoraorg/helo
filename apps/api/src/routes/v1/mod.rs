pub mod conversations;
pub mod health;
pub mod me;

use axum::{Router, routing::get};

use crate::state::AppState;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/health", get(health::health_check))
        .route("/me", get(me::get::me))
        .route(
            "/conversations",
            get(conversations::get_all::get_all_conversations),
        )
        .route(
            "/conversations/{conversation_id}",
            get(conversations::get::get_conversation),
        )
}
