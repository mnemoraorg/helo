use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct SyncStatusResponse {
    /// `never_synced` — no backfill has completed (or started) yet;
    /// `syncing` — a backfill is in flight right now, counts included;
    /// `idle` — the mailbox is synced and only increments happen from here.
    pub state: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threads_synced: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub threads_total: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_synced_at: Option<String>,
}
