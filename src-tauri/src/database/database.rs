use std::path::Path;

use diesel::prelude::*;
use diesel::connection::SimpleConnection;
use diesel::r2d2::{ConnectionManager, Pool};
use diesel_migrations::{embed_migrations, EmbeddedMigrations, MigrationHarness};

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("./migrations");

pub type SqlitePool = Pool<ConnectionManager<SqliteConnection>>;

pub fn open_sqlite_pool(db_path: &str) -> anyhow::Result<SqlitePool> {
    if let Some(parent) = Path::new(db_path).parent() { std::fs::create_dir_all(parent)?; }
    let manager = ConnectionManager::<SqliteConnection>::new(db_path);
    let pool = Pool::builder().max_size(8).build(manager)?;
    {
        let mut conn = pool.get()?;
        configure_connection(&mut conn)?;
        run_migrations(&mut conn)?;
    }
    Ok(pool)
}

fn configure_connection(conn: &mut SqliteConnection) -> anyhow::Result<()> {
    conn.batch_execute(
        "PRAGMA foreign_keys = ON;
         PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;
         PRAGMA busy_timeout = 5000;",
    )?;
    Ok(())
}

fn run_migrations(conn: &mut SqliteConnection) -> anyhow::Result<()> {
    conn
        .run_pending_migrations(MIGRATIONS)
        .map(|_| ())
        .map_err(|e| anyhow::anyhow!(e.to_string()))
}