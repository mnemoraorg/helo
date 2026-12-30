use std::env;

const DEFAULT_INTERVAL_SECONDS: u64 = 300;

#[derive(Debug, Clone)]
pub struct SyncConfig {
    pub interval_seconds: u64,
}

impl Default for SyncConfig {
    fn default() -> Self {
        Self {
            interval_seconds: DEFAULT_INTERVAL_SECONDS,
        }
    }
}

impl SyncConfig {
    pub fn from_env() -> Self {
        let interval_seconds = env::var("SYNC_INTERVAL_SECONDS")
            .ok()
            .and_then(|value| value.trim().parse::<u64>().ok())
            .filter(|value| *value > 0)
            .unwrap_or(DEFAULT_INTERVAL_SECONDS);

        Self { interval_seconds }
    }
}
