pub mod models;
pub mod schema;

use diesel::{
    PgConnection,
    r2d2::{ConnectionManager, Pool},
};

use crate::error::AppError;

pub type DbPool = Pool<ConnectionManager<PgConnection>>;

pub async fn with_connection<T, F>(pool: &DbPool, operation: F) -> Result<T, AppError>
where
    T: Send + 'static,
    F: FnOnce(&mut PgConnection) -> Result<T, AppError> + Send + 'static,
{
    let pool = pool.clone();

    tokio::task::spawn_blocking(move || {
        let mut connection = pool.get().map_err(|error| {
            tracing::error!(%error, "database pool error");
            AppError::ServiceUnavailable("database unavailable".to_string())
        })?;

        operation(&mut connection)
    })
    .await
    .map_err(|error| {
        tracing::error!(%error, "database worker failed");
        AppError::Internal
    })?
}
