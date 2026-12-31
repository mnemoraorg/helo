use std::env;

#[derive(Debug, Clone)]
pub struct ObjectStoreConfig {
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    pub access_key_id: String,
    pub secret_access_key: String,
}

impl ObjectStoreConfig {
    pub fn from_env() -> Option<Self> {
        let endpoint = env_value("OBJECT_STORE_ENDPOINT");
        let bucket = env_value("OBJECT_STORE_BUCKET");
        let access_key_id = env_value("OBJECT_STORE_ACCESS_KEY_ID");
        let secret_access_key = env_value("OBJECT_STORE_SECRET_ACCESS_KEY");

        match (endpoint, bucket, access_key_id, secret_access_key) {
            (Some(endpoint), Some(bucket), Some(access_key_id), Some(secret_access_key)) => {
                Some(Self {
                    endpoint,
                    region: env_value("OBJECT_STORE_REGION").unwrap_or_else(|| "auto".to_string()),
                    bucket,
                    access_key_id,
                    secret_access_key,
                })
            }
            (None, None, None, None) => None,
            _ => {
                tracing::warn!(
                    "object store configuration incomplete; attachment storage disabled"
                );
                None
            }
        }
    }
}

fn env_value(key: &str) -> Option<String> {
    env::var(key)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}
