pub mod app;
pub mod auth;
pub mod cors;
pub mod db;
pub mod storage;
pub mod sync;

use self::{
    app::AppConfig, auth::AuthConfig, cors::CorsConfig, db::DbConfig, storage::ObjectStoreConfig,
    sync::SyncConfig,
};

#[derive(Debug, Clone, Default)]
pub struct Config {
    pub app: AppConfig,
    pub auth: AuthConfig,
    pub cors: CorsConfig,
    pub db: DbConfig,
    pub storage: Option<ObjectStoreConfig>,
    pub sync: SyncConfig,
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            app: AppConfig::from_env(),
            auth: AuthConfig::from_env(),
            cors: CorsConfig::from_env(),
            db: DbConfig::from_env(),
            storage: ObjectStoreConfig::from_env(),
            sync: SyncConfig::from_env(),
        }
    }

    pub fn bind_addr(&self) -> String {
        self.app.bind_addr()
    }
}
