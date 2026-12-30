pub mod auth_user;
pub mod v1;

use axum::Router;

use crate::state::AppState;

use crate::error::AppError;

pub fn router() -> Router<AppState> {
    Router::new()
        .nest("/api/v1", v1::router())
        .fallback(not_found)
        .method_not_allowed_fallback(method_not_allowed)
}

async fn not_found() -> AppError {
    AppError::NotFound
}

async fn method_not_allowed() -> AppError {
    AppError::MethodNotAllowed
}
