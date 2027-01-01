use axum::{Json, extract::State};

use crate::{
    db, domain::user::repository::find_or_create_by_auth_user_id::find_or_create_by_auth_user_id,
    envelope::Envelope, error::AppError, extractors::auth_user::AuthUser,
    routes::v1::me::dto::MeResponse, state::AppState,
};

pub async fn me(
    user: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<Envelope<MeResponse>>, AppError> {
    let pool = state.db.as_ref().ok_or_else(|| {
        tracing::error!("DATABASE_URL is not configured");
        AppError::ServiceUnavailable("database unavailable".to_string())
    })?;

    let auth_user_id = user.auth_user_id.clone();
    let domain_user = db::with_connection(pool, move |connection| {
        find_or_create_by_auth_user_id(connection, &auth_user_id)
    })
    .await?;

    Ok(Json(Envelope::success(MeResponse::from(domain_user))))
}
