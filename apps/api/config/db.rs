use std::env;

#[derive(Debug, Clone, Default)]
pub struct DbConfig {
    pub database_url: Option<String>,
}

impl DbConfig {
    pub fn from_env() -> Self {
        let database_url = env::var("DATABASE_URL")
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty());

        Self { database_url }
    }
}
