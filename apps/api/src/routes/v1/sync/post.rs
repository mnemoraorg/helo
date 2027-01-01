use axum::{Json, extract::State, http::StatusCode};

use crate::{
    db, domain::user::repository::find_or_create_by_auth_user_id::find_or_create_by_auth_user_id,
    domain::user::repository::get_all_users::SyncableUser, error::AppError,
    extractors::auth_user::AuthUser, state::AppState,
};

/// Kicks discovery+sync for the calling user immediately rather than at
/// the next timer tick. Always 202: the work happens in the background,
/// repeated kicks collapse into the in-flight pass, and progress is
/// observable through GET /api/v1/sync.
pub async fn sync_now(
    user: AuthUser,
    State(state): State<AppState>,
) -> Result<(StatusCode, Json<serde_json::Value>), AppError> {
    let pool = state.db.as_ref().ok_or_else(|| {
        tracing::error!("DATABASE_URL is not configured");
        AppError::ServiceUnavailable("database unavailable".to_string())
    })?;
    let sync = state.sync.as_ref().ok_or_else(|| {
        tracing::error!("mail sync is not configured");
        AppError::ServiceUnavailable("mail sync unavailable".to_string())
    })?;

    let auth_user_id = user.auth_user_id.clone();
    let domain_user = db::with_connection(pool, move |connection| {
        find_or_create_by_auth_user_id(connection, &auth_user_id)
    })
    .await?;

    sync.kick_for_user(SyncableUser {
        id: domain_user.id,
        auth_user_id: domain_user.auth_user_id,
    });

    Ok((
        StatusCode::ACCEPTED,
        Json(serde_json::json!({"data": null, "errors": []})),
    ))
}
