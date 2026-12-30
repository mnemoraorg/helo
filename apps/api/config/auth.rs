use std::env;

#[derive(Debug, Clone, Default)]
pub struct AuthConfig {
    pub service_url: Option<String>,
    pub internal_service_secret: Option<String>,
}

impl AuthConfig {
    pub fn from_env() -> Self {
        let service_url = env::var("AUTH_SERVICE_URL")
            .ok()
            .map(|value| value.trim().trim_end_matches('/').to_string())
            .filter(|value| !value.is_empty());

        let internal_service_secret = env::var("INTERNAL_SERVICE_SECRET")
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());

        Self {
            service_url,
            internal_service_secret,
        }
    }
}
