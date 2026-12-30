use diesel::{
    PgConnection,
    r2d2::{ConnectionManager, Pool},
};
use tokio::net::TcpListener;
use tracing_subscriber::{EnvFilter, layer::SubscriberExt, util::SubscriberInitExt};

use api::{build_router, config::Config, state::AppState};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| "api=debug".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Config::from_env();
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

    let bind_addr = config.bind_addr();
    let app = build_router(AppState::new(config, db));

    let listener = TcpListener::bind(&bind_addr).await?;
    tracing::info!(%bind_addr, "helo-api listening");
    axum::serve(listener, app).await?;

    Ok(())
}
