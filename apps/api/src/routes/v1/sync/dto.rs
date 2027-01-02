use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct SyncStatusResponse {
    pub state: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threads_synced: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threads_total: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_synced_at: Option<String>,
}
