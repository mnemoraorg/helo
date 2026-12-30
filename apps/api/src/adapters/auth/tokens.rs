use std::time::Duration;

use chrono::{DateTime, Utc};
use reqwest::header;
use serde::{Deserialize, Serialize};

use crate::error::AppError;

const TOKENS_PATH: &str = "/api/v1/internal/tokens/google";
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Clone)]
pub struct TokenDoorClient {
    base_url: String,
    service_secret: String,
    http: reqwest::Client,
}

#[derive(Debug)]
pub struct GoogleAccessToken {
    pub access_token: String,
    pub expires_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Serialize)]
struct TokenRequest<'a> {
    #[serde(rename = "authUserId")]
    auth_user_id: &'a str,
}

#[derive(Debug, Deserialize)]
struct TokenResponse {
    #[serde(rename = "accessToken")]
    access_token: String,
    #[serde(rename = "expiresAt")]
    expires_at: Option<DateTime<Utc>>,
}

impl TokenDoorClient {
    pub fn new(base_url: String, service_secret: String) -> Self {
        let http = reqwest::Client::builder()
            .timeout(DEFAULT_TIMEOUT)
            .build()
            .expect("reqwest client must build with rustls");

        Self {
            base_url,
            service_secret,
            http,
        }
    }

    pub async fn google_access_token(
        &self,
        auth_user_id: &str,
    ) -> Result<GoogleAccessToken, AppError> {
        let url = format!("{}{}", self.base_url, TOKENS_PATH);
        let response = self
            .http
            .post(&url)
            .header(header::AUTHORIZATION, format!("Bearer {}", self.service_secret))
            .json(&TokenRequest { auth_user_id })
            .send()
            .await
            .map_err(|error| {
                tracing::warn!(%error, "token door request failed");
                AppError::ServiceUnavailable("auth service unavailable".to_string())
            })?;

        if response.status() == reqwest::StatusCode::NOT_FOUND {
            return Err(AppError::NotFound);
        }
        if !response.status().is_success() {
            tracing::warn!(status = %response.status(), "token door returned an error");
            return Err(AppError::ServiceUnavailable(
                "auth service unavailable".to_string(),
            ));
        }

        let parsed: TokenResponse = response.json().await.map_err(|error| {
            tracing::warn!(%error, "token door returned an unreadable response");
            AppError::ServiceUnavailable("auth service unavailable".to_string())
        })?;

        Ok(GoogleAccessToken {
            access_token: parsed.access_token,
            expires_at: parsed.expires_at,
        })
    }
}

/// Gmail `TokenProvider` implementation backed by the auth service's token
/// door. The door refreshes Google-side when the stored token is expired, so
/// re-knocking is always sufficient to obtain a usable token.
#[derive(Debug, Clone)]
pub struct GoogleTokenProvider {
    door: TokenDoorClient,
    auth_user_id: String,
}

impl GoogleTokenProvider {
    pub fn new(door: TokenDoorClient, auth_user_id: String) -> Self {
        Self { door, auth_user_id }
    }
}

impl crate::adapters::gmail::client::TokenProvider for GoogleTokenProvider {
    fn fresh_access_token(
        &self,
    ) -> impl std::future::Future<
        Output = Result<String, crate::adapters::gmail::client::GmailError>,
    > + Send {
        async move {
            self.door
                .google_access_token(&self.auth_user_id)
                .await
                .map(|token| token.access_token)
                .map_err(|error| {
                    tracing::warn!(%error, "token door refresh failed");
                    crate::adapters::gmail::client::GmailError::Unavailable
                })
        }
    }
}
