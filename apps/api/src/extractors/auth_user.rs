use axum::{
    extract::FromRequestParts,
    http::{header, request::Parts},
};

use crate::{REQUEST_ID_HEADER, error::AppError, state::AppState};

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub auth_user_id: String,
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let client = state.auth.as_ref().ok_or_else(|| {
            tracing::error!("AUTH_SERVICE_URL is not configured");
            AppError::ServiceUnavailable("auth service unavailable".to_string())
        })?;

        let cookie = parts
            .headers
            .get(header::COOKIE)
            .and_then(|value| value.to_str().ok())
            .ok_or(AppError::Unauthorized)?;

        let request_id = parts
            .headers
            .get(REQUEST_ID_HEADER)
            .and_then(|value| value.to_str().ok());

        let session = client.validate_session(cookie, request_id).await?;

        session
            .map(|session| Self {
                auth_user_id: session.auth_user_id,
            })
            .ok_or(AppError::Unauthorized)
    }
}
