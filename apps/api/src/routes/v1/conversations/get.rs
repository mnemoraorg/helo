use axum::{Json, extract::Path, extract::State};
use uuid::Uuid;

use crate::{
    db,
    domain::mail::repository::{
        get_thread_for_owner::get_thread_for_owner,
        get_all_attachments_for_messages::get_all_attachments_for_messages,
        get_all_messages_for_thread::get_all_messages_for_thread,
    },
    domain::user::repository::find_or_create_by_auth_user_id::find_or_create_by_auth_user_id,
    error::AppError,
    extractors::auth_user::AuthUser,
    routes::v1::conversations::dto::{ConversationDetailResponse, detail},
    state::AppState,
};

pub async fn get_conversation(
    user: AuthUser,
    State(state): State<AppState>,
    Path(conversation_id): Path<Uuid>,
) -> Result<Json<ConversationDetailResponse>, AppError> {
    let pool = state.db.as_ref().ok_or_else(|| {
        tracing::error!("DATABASE_URL is not configured");
        AppError::ServiceUnavailable("database unavailable".to_string())
    })?;

    let auth_user_id = user.auth_user_id.clone();
    let response = db::with_connection(pool, move |connection| {
        let domain_user = find_or_create_by_auth_user_id(connection, &auth_user_id)?;
        let thread = get_thread_for_owner(connection, domain_user.id, conversation_id)?
            .ok_or(AppError::NotFound)?;

        let messages = get_all_messages_for_thread(connection, thread.id)?;
        let message_ids: Vec<_> = messages.iter().map(|message| message.id).collect();
        let mut attachments = get_all_attachments_for_messages(connection, &message_ids)?;

        let messages_with_attachments = messages
            .into_iter()
            .map(|message| {
                let message_attachments = attachments.remove(&message.id).unwrap_or_default();
                (message, message_attachments)
            })
            .collect::<Vec<_>>();

        Ok(detail(thread, messages_with_attachments))
    })
    .await?;

    Ok(Json(response))
}
