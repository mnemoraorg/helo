use crate::{adapters::auth::client::AuthClient, config::Config, db::DbPool};

#[derive(Debug, Clone)]
pub struct AppState {
    pub config: Config,
    pub db: Option<DbPool>,
    pub auth: Option<AuthClient>,
}

impl AppState {
    pub fn new(config: Config, db: Option<DbPool>) -> Self {
        let auth = config.auth.service_url.clone().map(AuthClient::new);
        Self { config, db, auth }
    }
}
