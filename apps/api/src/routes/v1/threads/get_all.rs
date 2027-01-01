use axum::{Json, extract::Query, extract::State};
use serde::Deserialize;

use crate::{
    db,
    domain::mail::repository::{
        get_all_thread_participants::get_all_thread_participants,
        get_all_threads_for_owner::get_all_threads_for_owner,
    },
    domain::user::repository::find_or_create_by_auth_user_id::find_or_create_by_auth_user_id,
    envelope::{Envelope, PaginationMeta},
    error::AppError,
    extractors::auth_user::AuthUser,
    routes::v1::threads::{
        cursor::{decode_cursor, encode_cursor},
        dto::{ThreadSummaryResponse, summarize},
    },
    state::AppState,
};

const DEFAULT_LIMIT: i64 = 25;
const MAX_LIMIT: i64 = 100;

#[derive(Debug, Deserialize)]
pub struct ListParams {
    pub limit: Option<i64>,
    pub cursor: Option<String>,
}

pub async fn get_all_threads(
    user: AuthUser,
    State(state): State<AppState>,
    Query(params): Query<ListParams>,
) -> Result<Json<Envelope<Vec<ThreadSummaryResponse>>>, AppError> {
    let pool = state.db.as_ref().ok_or_else(|| {
        tracing::error!("DATABASE_URL is not configured");
        AppError::ServiceUnavailable("database unavailable".to_string())
    })?;

    let limit = params.limit.unwrap_or(DEFAULT_LIMIT).clamp(1, MAX_LIMIT);
    let cursor = params.cursor.as_deref().map(decode_cursor).transpose()?;

    let auth_user_id = user.auth_user_id.clone();
    let (threads, pagination) = db::with_connection(pool, move |connection| {
        let domain_user = find_or_create_by_auth_user_id(connection, &auth_user_id)?;
        // One extra row is the has_next oracle: cheaper than a COUNT(*)
        // and the only honest answer under concurrent writes.
        let rows = get_all_threads_for_owner(connection, domain_user.id, limit + 1, cursor)?;
        let has_next = rows.len() as i64 > limit;
        let rows: Vec<_> = rows.into_iter().take(limit as usize).collect();
        let next_cursor = if has_next {
            rows.last().and_then(|thread| {
                thread
                    .last_message_at
                    .map(|at| encode_cursor(at, thread.id))
            })
        } else {
            None
        };

        let thread_ids: Vec<_> = rows.iter().map(|thread| thread.id).collect();
        let mut participants = get_all_thread_participants(connection, &thread_ids)?;

        let threads = rows
            .into_iter()
            .map(|thread| {
                let thread_participants = participants.remove(&thread.id).unwrap_or_default();
                summarize(thread, thread_participants)
            })
            .collect::<Vec<_>>();

        let pagination = PaginationMeta {
            items: threads.len(),
            limit,
            has_next,
            next_cursor,
        };
        Ok((threads, pagination))
    })
    .await?;

    Ok(Json(Envelope::paginated(threads, pagination)))
}
