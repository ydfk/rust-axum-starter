use std::{path::Path, str::FromStr};

use sqlx::{SqlitePool, sqlite::SqliteConnectOptions};

pub async fn connect(database_path: &str) -> anyhow::Result<SqlitePool> {
    if database_path != ":memory:"
        && let Some(parent) = Path::new(database_path).parent()
    {
        tokio::fs::create_dir_all(parent).await?;
    }

    let options = if database_path == ":memory:" {
        SqliteConnectOptions::from_str("sqlite::memory:")?
    } else {
        SqliteConnectOptions::new()
            .filename(database_path)
            .create_if_missing(true)
    };
    let pool = SqlitePool::connect_with(options).await?;
    sqlx::migrate!().run(&pool).await?;
    Ok(pool)
}
