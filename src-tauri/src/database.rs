use std::{path::Path, time::Duration};

use sqlx::{
    SqlitePool,
    migrate::Migrator,
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
};

static MIGRATOR: Migrator = sqlx::migrate!("./migrations");

pub async fn initialize(database_path: &Path) -> Result<SqlitePool, sqlx::Error> {
    let options = SqliteConnectOptions::new()
        .filename(database_path)
        .create_if_missing(true)
        .foreign_keys(true)
        .busy_timeout(Duration::from_secs(5));

    let pool = SqlitePoolOptions::new()
        .min_connections(1)
        .max_connections(4)
        .acquire_timeout(Duration::from_secs(5))
        .connect_with(options)
        .await?;

    MIGRATOR.run(&pool).await?;

    Ok(pool)
}

#[cfg(test)]
mod tests {
    use super::initialize;
    use sqlx::{SqlitePool, query_scalar};
    use std::{
        fs,
        path::PathBuf,
        time::{SystemTime, UNIX_EPOCH},
    };

    fn unique_test_database_path() -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after the Unix epoch")
            .as_nanos();

        std::env::temp_dir()
            .join(format!(
                "gamevault-sqlite-test-{}-{nonce}",
                std::process::id()
            ))
            .join("gamevault.sqlite3")
    }

    async fn assert_foreign_keys_enabled(pool: &SqlitePool) {
        let enabled: i64 = query_scalar("PRAGMA foreign_keys")
            .fetch_one(pool)
            .await
            .expect("foreign_keys pragma should be readable");

        assert_eq!(enabled, 1);
    }

    #[test]
    fn initializes_pool_and_runs_empty_migrations_repeatedly() {
        let database_path = unique_test_database_path();
        let database_dir = database_path
            .parent()
            .expect("database test path should have a parent")
            .to_path_buf();
        fs::create_dir_all(&database_dir).expect("temporary database directory should be created");

        tauri::async_runtime::block_on(async {
            let pool = initialize(&database_path)
                .await
                .expect("database should initialize");

            assert!(database_path.is_file());
            assert_foreign_keys_enabled(&pool).await;

            let result: i64 = query_scalar("SELECT 1")
                .fetch_one(&pool)
                .await
                .expect("pool should execute a query");
            assert_eq!(result, 1);

            let application_table_count: i64 = query_scalar(
                "SELECT COUNT(*) FROM sqlite_master \
                 WHERE type = 'table' \
                   AND name NOT LIKE 'sqlite_%' \
                   AND name != '_sqlx_migrations'",
            )
            .fetch_one(&pool)
            .await
            .expect("application tables should be countable");
            assert_eq!(application_table_count, 0);

            sqlx::query("PRAGMA user_version = 42")
                .execute(&pool)
                .await
                .expect("user_version should be writable");

            pool.close().await;

            let reopened_pool = initialize(&database_path)
                .await
                .expect("database should reopen and migrations should be repeatable");
            assert_foreign_keys_enabled(&reopened_pool).await;

            let persisted_user_version: i64 = query_scalar("PRAGMA user_version")
                .fetch_one(&reopened_pool)
                .await
                .expect("user_version should be readable after reopening");
            assert_eq!(persisted_user_version, 42);

            reopened_pool.close().await;
        });

        fs::remove_dir_all(database_dir).expect("temporary database directory should be removed");
    }
}
