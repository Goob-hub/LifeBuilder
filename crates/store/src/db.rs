use std::path::Path;

use sqlx::{Error, SqlitePool, sqlite::{SqliteConnectOptions, SqliteJournalMode::Wal, SqlitePoolOptions, SqliteSynchronous}};

pub async fn connect(path: &Path ) -> Result<SqlitePool, Error> {
    let opt = SqliteConnectOptions::new()
        .filename(path)
        .create_if_missing(true)
        .journal_mode(Wal)
        .synchronous(SqliteSynchronous::Normal);

    SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(opt)
        .await
}

/// Runs a migration on the local database using a passed reference to the connection pool. 
pub async fn migrate(pool: &SqlitePool) ->  Result<(), sqlx::migrate::MigrateError>{
    sqlx::migrate!().run(pool).await
}