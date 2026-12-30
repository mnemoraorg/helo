use std::time::Duration;

use reqwest::header;
use tokio::sync::RwLock;

use crate::adapters::gmail::types::{
    GmailProfile, GmailThread, HistoryPage, ThreadListPage,
};

#[derive(Debug, thiserror::Error)]
pub enum GmailError {
    #[error("gmail unavailable")]
    Unavailable,

    #[error("gmail history id expired")]
    HistoryExpired,
}

/// Port the client uses to refresh an expired access token mid-sync.
/// Implemented by the auth adapter's token-door integration.
pub trait TokenProvider: Send + Sync {
    fn fresh_access_token(
        &self,
    ) -> impl std::future::Future<Output = Result<String, GmailError>> + Send;
}

const BASE_URL: &str = "https://gmail.googleapis.com/gmail/v1/users/me";
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Debug)]
pub struct GmailClient<P: TokenProvider> {
    token: RwLock<String>,
    provider: P,
    http: reqwest::Client,
}

impl<P: TokenProvider> GmailClient<P> {
    pub fn new(access_token: String, provider: P) -> Self {
        let http = reqwest::Client::builder()
            .timeout(DEFAULT_TIMEOUT)
            .build()
            .expect("reqwest client must build with rustls");
        Self {
            token: RwLock::new(access_token),
            provider,
            http,
        }
    }

    fn authed(&self, path: &str, token: &str) -> reqwest::RequestBuilder {
        self.http
            .get(format!("{}{}", BASE_URL, path))
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
    }

    /// Executes a request; on 401 refreshes the token once through the
    /// provider and retries once. Access tokens expire after ~1 hour while
    /// a full sync of a large mailbox can take longer, so expiry mid-sync
    /// is expected rather than exceptional.
    async fn execute(
        &self,
        build: impl Fn(&str) -> reqwest::RequestBuilder,
    ) -> Result<reqwest::Response, GmailError> {
        let token = self.token.read().await.clone();
        let response = build(&token).send().await.map_err(|error| {
            tracing::warn!(%error, "gmail request failed");
            GmailError::Unavailable
        })?;

        if response.status() != reqwest::StatusCode::UNAUTHORIZED {
            return Ok(response);
        }

        let fresh = self.provider.fresh_access_token().await.inspect_err(|error| {
            tracing::warn!(%error, "gmail token refresh failed");
        })?;
        tracing::info!("gmail access token refreshed after 401");
        *self.token.write().await = fresh.clone();

        build(&fresh).send().await.map_err(|error| {
            tracing::warn!(%error, "gmail request failed after token refresh");
            GmailError::Unavailable
        })
    }

    pub async fn get_profile(&self) -> Result<GmailProfile, GmailError> {
        let response = self.execute(|token| self.authed("/profile", token)).await?;
        self.parse_json_response(response).await
    }

    pub async fn list_threads(&self, page_token: Option<&str>) -> Result<ThreadListPage, GmailError> {
        let response = self
            .execute(|token| {
                let mut request = self.authed("/threads", token).query(&[("maxResults", "100")]);
                if let Some(page) = page_token {
                    request = request.query(&[("pageToken", page)]);
                }
                request
            })
            .await?;
        self.parse_json_response(response).await
    }

    pub async fn get_thread(&self, thread_id: &str) -> Result<GmailThread, GmailError> {
        let response = self
            .execute(|token| {
                self.authed(&format!("/threads/{thread_id}"), token)
                    .query(&[("format", "full")])
            })
            .await?;
        self.parse_json_response(response).await
    }

    pub async fn list_history(
        &self,
        start_history_id: &str,
        page_token: Option<&str>,
    ) -> Result<HistoryPage, GmailError> {
        let response = self
            .execute(|token| {
                let mut request = self.authed("/history", token).query(&[
                    ("startHistoryId", start_history_id),
                    ("maxResults", "500"),
                    ("historyTypes", "messageAdded"),
                ]);
                if let Some(page) = page_token {
                    request = request.query(&[("pageToken", page)]);
                }
                request
            })
            .await?;

        if response.status() == reqwest::StatusCode::GONE {
            return Err(GmailError::HistoryExpired);
        }
        self.parse_json_response(response).await
    }

    pub async fn get_attachment(
        &self,
        message_id: &str,
        attachment_id: &str,
    ) -> Result<Vec<u8>, GmailError> {
        let response = self
            .execute(|token| {
                self.authed(
                    &format!("/messages/{message_id}/attachments/{attachment_id}"),
                    token,
                )
            })
            .await?;

        if !response.status().is_success() {
            tracing::warn!(status = %response.status(), "gmail attachment request errored");
            return Err(GmailError::Unavailable);
        }

        #[derive(serde::Deserialize)]
        struct AttachmentData {
            data: String,
        }
        let parsed: AttachmentData = response.json().await.map_err(|error| {
            tracing::warn!(%error, "gmail attachment response unreadable");
            GmailError::Unavailable
        })?;

        crate::adapters::gmail::extract::decode_gmail_data(&parsed.data)
            .ok_or(GmailError::Unavailable)
    }

    async fn parse_json_response<T: serde::de::DeserializeOwned>(
        &self,
        response: reqwest::Response,
    ) -> Result<T, GmailError> {
        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            tracing::warn!(%status, body = %body.chars().take(300).collect::<String>(), "gmail request errored");
            return Err(GmailError::Unavailable);
        }
        response.json().await.map_err(|error| {
            tracing::warn!(%error, "gmail response unreadable");
            GmailError::Unavailable
        })
    }
}
