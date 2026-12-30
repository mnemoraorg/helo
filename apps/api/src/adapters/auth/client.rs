use std::time::Duration;

use reqwest::header;
use serde::Deserialize;

use crate::{REQUEST_ID_HEADER, error::AppError};

const SESSION_PATH: &str = "/api/v1/auth/get-session";
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(3);

#[derive(Debug, Clone)]
pub struct AuthClient {
    base_url: String,
    http: reqwest::Client,
}

#[derive(Debug)]
pub struct ValidatedSession {
    pub auth_user_id: String,
}

#[derive(Debug, Deserialize)]
struct SessionUser {
    id: String,
}

#[derive(Debug, Deserialize)]
struct GetSessionResponse {
    user: SessionUser,
}

impl AuthClient {
    pub fn new(base_url: String) -> Self {
        Self::with_timeout(base_url, DEFAULT_TIMEOUT)
    }

    pub fn with_timeout(base_url: String, timeout: Duration) -> Self {
        let http = reqwest::Client::builder()
            .timeout(timeout)
            .build()
            .expect("reqwest client must build with rustls");

        Self { base_url, http }
    }

    pub async fn validate_session(
        &self,
        cookie_header: &str,
        request_id: Option<&str>,
    ) -> Result<Option<ValidatedSession>, AppError> {
        let url = format!("{}{}", self.base_url, SESSION_PATH);
        let mut request = self.http.get(&url).header(header::COOKIE, cookie_header);
        if let Some(request_id) = request_id {
            request = request.header(REQUEST_ID_HEADER, request_id);
        }

        let response = request.send().await.map_err(|error| {
            tracing::warn!(%error, "auth service request failed");
            AppError::ServiceUnavailable("auth service unavailable".to_string())
        })?;

        if !response.status().is_success() {
            tracing::warn!(status = %response.status(), "auth service returned an error");
            return Err(AppError::ServiceUnavailable(
                "auth service unavailable".to_string(),
            ));
        }

        let parsed: Option<GetSessionResponse> = response.json().await.map_err(|error| {
            tracing::warn!(%error, "auth service returned an unreadable session response");
            AppError::ServiceUnavailable("auth service unavailable".to_string())
        })?;

        Ok(parsed.map(|session| ValidatedSession {
            auth_user_id: session.user.id,
        }))
    }
}
