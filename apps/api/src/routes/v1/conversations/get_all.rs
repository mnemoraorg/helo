use axum::{Json, extract::Query, extract::State};
use serde::Deserialize;

use crate::{
    db,
    domain::mail::repository::{
        get_all_thread_participants::get_all_thread_participants,
        get_all_threads_for_owner::get_all_threads_for_owner,
    },
    domain::user::repository::find_or_create_by_auth_user_id::find_or_create_by_auth_user_id,
    error::AppError,
    extractors::auth_user::AuthUser,
    routes::v1::conversations::dto::{ConversationListResponse, summarize},
    state::AppState,
};

const DEFAULT_LIMIT: i64 = 50;
const MAX_LIMIT: i64 = 100;

#[derive(Debug, Deserialize)]
pub struct ListParams {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

pub async fn get_all_conversations(
    user: AuthUser,
    State(state): State<AppState>,
    Query(params): Query<ListParams>,
) -> Result<Json<ConversationListResponse>, AppError> {
    let pool = state.db.as_ref().ok_or_else(|| {
        tracing::error!("DATABASE_URL is not configured");
        AppError::ServiceUnavailable("database unavailable".to_string())
    })?;

    let limit = params.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let offset = params.offset.unwrap_or(0).max(0);

    let auth_user_id = user.auth_user_id.clone();
    let conversations = db::with_connection(pool, move |connection| {
        let domain_user = find_or_create_by_auth_user_id(connection, &auth_user_id)?;
        let threads = get_all_threads_for_owner(connection, domain_user.id, limit, offset)?;
        let thread_ids: Vec<_> = threads.iter().map(|thread| thread.id).collect();
        let mut participants = get_all_thread_participants(connection, &thread_ids)?;

        Ok(threads
            .into_iter()
            .map(|thread| {
                let thread_participants = participants.remove(&thread.id).unwrap_or_default();
                summarize(thread, thread_participants)
            })
            .collect::<Vec<_>>())
    })
    .await?;

    Ok(Json(ConversationListResponse { conversations }))
}
