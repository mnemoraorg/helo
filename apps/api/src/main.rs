use diesel::{
    PgConnection,
    r2d2::{ConnectionManager, Pool},
};
use tokio::net::TcpListener;
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

use api::{
    adapters::{auth::tokens::TokenDoorClient, cloudflare::r2::client::ObjectStore},
    build_router,
    config::Config,
    domain::mail::sync::MailSyncService,
    state::AppState,
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| "api=debug".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Config::from_env();
    let mut sync_service = None;
    let db = match config.db.database_url.clone() {
        Some(database_url) => {
            let pool = tokio::task::spawn_blocking(move || {
                Pool::builder()
                    .max_size(10)
                    .build(ConnectionManager::<PgConnection>::new(database_url))
            })
            .await??;
            tracing::info!("connected to PostgreSQL");
            Some(pool)
        }
        None => {
            tracing::warn!("DATABASE_URL not set; starting without PostgreSQL pool");
            None
        }
    };

    if let (Some(pool), Some(service_url), Some(secret)) = (
        db.clone(),
        config.auth.service_url.clone(),
        config.auth.internal_service_secret.clone(),
    ) {
        let object_store = config
            .storage
            .as_ref()
            .and_then(|storage| match ObjectStore::new(storage) {
                Ok(store) => Some(store),
                Err(error) => {
                    tracing::warn!(%error, "object store unavailable; attachments will not be stored");
                    None
                }
            });
        let sync = MailSyncService::new(
            pool,
            TokenDoorClient::new(service_url, secret),
            object_store,
        );
        sync_service = Some(sync.clone());
        let interval = std::time::Duration::from_secs(config.sync.interval_seconds);
        tokio::spawn(async move {
            loop {
                sync.sync_all_mailboxes().await;
                tokio::time::sleep(interval).await;
            }
        });
        tracing::info!(
            interval_seconds = interval.as_secs(),
            "mail sync task started"
        );
    } else {
        tracing::warn!(
            "mail sync disabled; needs DATABASE_URL, AUTH_SERVICE_URL and INTERNAL_SERVICE_SECRET"
        );
    }

    let bind_addr = config.bind_addr();
    let app = build_router(AppState::new(config, db, sync_service));

    let listener = TcpListener::bind(&bind_addr).await?;
    tracing::info!(%bind_addr, "helo-api listening");
    axum::serve(listener, app).await?;

    Ok(())
}
