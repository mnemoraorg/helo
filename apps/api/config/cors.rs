use std::env;

use axum::http::{HeaderName, HeaderValue, Method};
use tower_http::cors::{AllowOrigin, CorsLayer};

#[derive(Debug, Clone)]
pub struct CorsConfig {
    pub allowed_origins: Vec<String>,
    pub allowed_methods: Vec<String>,
    pub allowed_headers: Vec<String>,
    pub allow_credentials: bool,
}

impl Default for CorsConfig {
    fn default() -> Self {
        Self {
            allowed_origins: vec![],
            allowed_methods: vec![
                "GET".to_string(),
                "POST".to_string(),
                "PUT".to_string(),
                "PATCH".to_string(),
                "DELETE".to_string(),
                "OPTIONS".to_string(),
            ],
            allowed_headers: vec!["Content-Type".to_string(), "Authorization".to_string()],
            allow_credentials: true,
        }
    }
}

impl CorsConfig {
    pub fn from_env() -> Self {
        let defaults = Self::default();
        Self {
            allowed_origins: parse_csv_env("CORS_ALLOWED_ORIGINS")
                .filter(|items| !items.is_empty())
                .unwrap_or(defaults.allowed_origins),
            allowed_methods: parse_csv_env("CORS_ALLOWED_METHODS")
                .filter(|items| !items.is_empty())
                .unwrap_or(defaults.allowed_methods),
            allowed_headers: parse_csv_env("CORS_ALLOWED_HEADERS")
                .filter(|items| !items.is_empty())
                .unwrap_or(defaults.allowed_headers),
            allow_credentials: env::var("CORS_ALLOW_CREDENTIALS")
                .ok()
                .map(|value| value.trim().eq_ignore_ascii_case("true"))
                .unwrap_or(defaults.allow_credentials),
        }
    }

    pub fn layer(&self) -> CorsLayer {
        let origins = self
            .allowed_origins
            .iter()
            .filter_map(|origin| origin.parse::<HeaderValue>().ok())
            .collect::<Vec<_>>();
        let methods = self
            .allowed_methods
            .iter()
            .filter_map(|method| method.parse::<Method>().ok())
            .collect::<Vec<_>>();
        let headers = self
            .allowed_headers
            .iter()
            .filter_map(|header| header.parse::<HeaderName>().ok())
            .collect::<Vec<_>>();

        CorsLayer::new()
            .allow_origin(AllowOrigin::list(origins))
            .allow_methods(methods)
            .allow_headers(headers)
            // x-request-id is the support-correlation contract: the
            // middleware stamps it on every response, and clients must
            // be able to read it cross-origin to quote it back.
            .expose_headers([axum::http::HeaderName::from_static("x-request-id")])
            .allow_credentials(self.allow_credentials)
    }
}

fn parse_csv_env(key: &str) -> Option<Vec<String>> {
    env::var(key).ok().map(|raw| {
        raw.split(',')
            .map(str::trim)
            .filter(|item| !item.is_empty())
            .map(ToString::to_string)
            .collect()
    })
}
