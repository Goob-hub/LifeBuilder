use std::path::Path;

use sqlx::{Error, Pool, Sqlite, SqlitePool, sqlite::{SqliteConnectOptions, SqliteJournalMode::Wal, SqlitePoolOptions, SqliteSynchronous}};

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

pub async fn migrate(pool: &Pool<Sqlite>) {
    sqlx::migrate!().run(pool).await;
}