use crate::{
    adapters::auth::client::AuthClient, config::Config, db::DbPool,
    domain::mail::sync::MailSyncService,
};

#[derive(Debug, Clone)]
pub struct AppState {
    pub config: Config,
    pub db: Option<DbPool>,
    pub auth: Option<AuthClient>,
    pub sync: Option<MailSyncService>,
}

impl AppState {
    pub fn new(config: Config, db: Option<DbPool>, sync: Option<MailSyncService>) -> Self {
        let auth = config.auth.service_url.clone().map(AuthClient::new);
        Self {
            config,
            db,
            auth,
            sync,
        }
    }
}
