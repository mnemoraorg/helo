use std::time::Duration;

use reqwest::header;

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

const BASE_URL: &str = "https://gmail.googleapis.com/gmail/v1/users/me";
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Debug, Clone)]
pub struct GmailClient {
    access_token: String,
    http: reqwest::Client,
}

impl GmailClient {
    pub fn new(access_token: String) -> Self {
        let http = reqwest::Client::builder()
            .timeout(DEFAULT_TIMEOUT)
            .build()
            .expect("reqwest client must build with rustls");
        Self { access_token, http }
    }

    fn get(&self, path: &str) -> reqwest::RequestBuilder {
        self.http
            .get(format!("{}{}", BASE_URL, path))
            .header(header::AUTHORIZATION, format!("Bearer {}", self.access_token))
    }

    pub async fn get_profile(&self) -> Result<GmailProfile, GmailError> {
        self.send_json(self.get("/profile")).await
    }

    pub async fn list_threads(&self, page_token: Option<&str>) -> Result<ThreadListPage, GmailError> {
        let mut request = self.get("/threads").query(&[("maxResults", "100")]);
        if let Some(token) = page_token {
            request = request.query(&[("pageToken", token)]);
        }
        self.send_json(request).await
    }

    pub async fn get_thread(&self, thread_id: &str) -> Result<GmailThread, GmailError> {
        let request = self
            .get(&format!("/threads/{thread_id}"))
            .query(&[("format", "full")]);
        self.send_json(request).await
    }

    pub async fn list_history(
        &self,
        start_history_id: &str,
        page_token: Option<&str>,
    ) -> Result<HistoryPage, GmailError> {
        let mut request = self.get("/history").query(&[
            ("startHistoryId", start_history_id),
            ("maxResults", "500"),
            ("historyTypes", "messageAdded"),
        ]);
        if let Some(token) = page_token {
            request = request.query(&[("pageToken", token)]);
        }
        let response = request.send().await.map_err(|error| {
            tracing::warn!(%error, "gmail history request failed");
            GmailError::Unavailable
        })?;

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
            .get(&format!("/messages/{message_id}/attachments/{attachment_id}"))
            .send()
            .await
            .map_err(|error| {
                tracing::warn!(%error, "gmail attachment request failed");
                GmailError::Unavailable
            })?;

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

    async fn send_json<T: serde::de::DeserializeOwned>(
        &self,
        request: reqwest::RequestBuilder,
    ) -> Result<T, GmailError> {
        let response = request.send().await.map_err(|error| {
            tracing::warn!(%error, "gmail request failed");
            GmailError::Unavailable
        })?;
        self.parse_json_response(response).await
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
