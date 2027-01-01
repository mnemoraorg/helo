use axum::{Json, extract::State};

use crate::{
    db, domain::mail::repository::get_mailbox_for_owner::get_mailbox_for_owner,
    domain::user::repository::find_or_create_by_auth_user_id::find_or_create_by_auth_user_id,
    envelope::Envelope, error::AppError, extractors::auth_user::AuthUser,
    routes::v1::sync::dto::SyncStatusResponse, state::AppState,
};

pub async fn get_sync_status(
    user: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<Envelope<SyncStatusResponse>>, AppError> {
    let pool = state.db.as_ref().ok_or_else(|| {
        tracing::error!("DATABASE_URL is not configured");
        AppError::ServiceUnavailable("database unavailable".to_string())
    })?;

    let auth_user_id = user.auth_user_id.clone();
    let mailbox = db::with_connection(pool, move |connection| {
        let domain_user = find_or_create_by_auth_user_id(connection, &auth_user_id)?;
        get_mailbox_for_owner(connection, domain_user.id)
    })
    .await?;

    let Some(mailbox) = mailbox else {
        return Ok(Json(Envelope::success(SyncStatusResponse {
            state: "never_synced".to_string(),
            threads_synced: None,
            threads_total: None,
            last_synced_at: None,
        })));
    };

    if let Some(sync) = state.sync.as_ref() {
        if let Some(progress) = sync.progress_for(mailbox.id).await {
            return Ok(Json(Envelope::success(SyncStatusResponse {
                state: "syncing".to_string(),
                threads_synced: Some(progress.threads_synced),
                threads_total: Some(progress.threads_total),
                last_synced_at: None,
            })));
        }
    }

    if mailbox.history_id.is_none() {
        return Ok(Json(Envelope::success(SyncStatusResponse {
            state: "never_synced".to_string(),
            threads_synced: None,
            threads_total: None,
            last_synced_at: None,
        })));
    }

    Ok(Json(Envelope::success(SyncStatusResponse {
        state: "idle".to_string(),
        threads_synced: None,
        threads_total: None,
        last_synced_at: None,
    })))
}
