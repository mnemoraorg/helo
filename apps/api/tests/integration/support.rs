use diesel::{Connection, PgConnection};
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};
use postgresql_embedded::PostgreSQL;

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("migrations");

pub async fn boot_postgres() -> (PostgreSQL, String) {
    let mut postgres = PostgreSQL::default();
    postgres.setup().await.expect("postgres setup");
    postgres.start().await.expect("postgres start");
    let database_url = postgres.settings().url("postgres");
    (postgres, database_url)
}

pub fn migrate(database_url: &str) {
    let mut connection = PgConnection::establish(database_url).expect("database connection");
    connection
        .run_pending_migrations(MIGRATIONS)
        .expect("migrations apply");
}
