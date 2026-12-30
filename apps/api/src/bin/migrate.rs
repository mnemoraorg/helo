use diesel::{Connection, PgConnection};
use diesel_migrations::{EmbeddedMigrations, MigrationHarness, embed_migrations};

use api::config::Config;

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("migrations");

fn main() {
    dotenvy::dotenv().ok();
    let config = Config::from_env();
    let database_url = config.db.database_url.unwrap_or_else(|| {
        eprintln!("DATABASE_URL is not configured");
        std::process::exit(1);
    });

    let mut connection = match PgConnection::establish(&database_url) {
        Ok(connection) => connection,
        Err(error) => {
            eprintln!("failed to connect to the database: {error}");
            std::process::exit(1);
        }
    };

    match connection.run_pending_migrations(MIGRATIONS) {
        Ok(versions) => {
            if versions.is_empty() {
                println!("database is up to date");
            } else {
                for version in versions {
                    println!("applied migration {version}");
                }
            }
        }
        Err(error) => {
            eprintln!("migration failed: {error}");
            std::process::exit(1);
        }
    }
}
