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
    use sqlx::{SqlitePool, query, query_scalar};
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

    const TIMESTAMP: &str = "2026-01-01T10:00:00Z";

    async fn assert_foreign_keys_enabled(pool: &SqlitePool) {
        let enabled: i64 = query_scalar("PRAGMA foreign_keys")
            .fetch_one(pool)
            .await
            .expect("foreign_keys pragma should be readable");

        assert_eq!(enabled, 1);
    }

    async fn insert_game(pool: &SqlitePool, title: &str) -> i64 {
        query_scalar(
            "INSERT INTO games (title, created_at, updated_at) \
             VALUES (?, ?, ?) RETURNING id",
        )
        .bind(title)
        .bind(TIMESTAMP)
        .bind(TIMESTAMP)
        .fetch_one(pool)
        .await
        .expect("game should be inserted")
    }

    async fn insert_library_entry(pool: &SqlitePool, game_id: i64) -> i64 {
        query_scalar(
            "INSERT INTO library_entries (game_id, added_at, updated_at) \
             VALUES (?, ?, ?) RETURNING id",
        )
        .bind(game_id)
        .bind(TIMESTAMP)
        .bind(TIMESTAMP)
        .fetch_one(pool)
        .await
        .expect("library entry should be inserted")
    }

    async fn count_rows(pool: &SqlitePool, sql: &'static str, id: i64) -> i64 {
        query_scalar(sql)
            .bind(id)
            .fetch_one(pool)
            .await
            .expect("row count should be available")
    }

    #[test]
    fn applies_schema_migration_and_reinitializes_persisted_database() {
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

            let mut tables: Vec<String> = query_scalar(
                "SELECT name FROM sqlite_master \
                 WHERE type = 'table' \
                   AND name IN ( \
                     'games', 'library_entries', 'play_sessions', \
                     'collections', 'collection_games', 'external_ids' \
                   ) ORDER BY name",
            )
            .fetch_all(&pool)
            .await
            .expect("schema tables should be readable");
            tables.sort();
            assert_eq!(
                tables,
                vec![
                    "collection_games",
                    "collections",
                    "external_ids",
                    "games",
                    "library_entries",
                    "play_sessions"
                ]
            );

            let indexes: Vec<String> = query_scalar(
                "SELECT name FROM sqlite_master \
                 WHERE type = 'index' AND name LIKE 'idx_%' ORDER BY name",
            )
            .fetch_all(&pool)
            .await
            .expect("schema indexes should be readable");
            assert_eq!(
                indexes,
                vec![
                    "idx_collection_games_game",
                    "idx_external_ids_game",
                    "idx_games_title",
                    "idx_library_entries_status_added",
                    "idx_library_entries_wishlist",
                    "idx_play_sessions_entry_started",
                    "idx_play_sessions_one_open"
                ]
            );

            let result: i64 = query_scalar("SELECT 1")
                .fetch_one(&pool)
                .await
                .expect("pool should execute a query");
            assert_eq!(result, 1);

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

    #[test]
    fn enforces_game_and_library_constraints() {
        let database_path = unique_test_database_path();
        let database_dir = database_path.parent().unwrap().to_path_buf();
        fs::create_dir_all(&database_dir).expect("temporary database directory should be created");

        tauri::async_runtime::block_on(async {
            let pool = initialize(&database_path)
                .await
                .expect("database should initialize");
            let game_id = insert_game(&pool, "Optional metadata game").await;

            let optional_metadata_count: i64 = query_scalar(
                "SELECT COUNT(*) FROM games \
                 WHERE id = ? AND platform IS NULL AND edition IS NULL \
                   AND developer IS NULL AND publisher IS NULL \
                   AND release_date IS NULL AND description IS NULL \
                   AND cover_image_url IS NULL",
            )
            .bind(game_id)
            .fetch_one(&pool)
            .await
            .expect("optional metadata should be queryable");
            assert_eq!(optional_metadata_count, 1);

            let entry_id = insert_library_entry(&pool, game_id).await;
            let defaults: (i64, String, String, Option<i64>) = sqlx::query_as(
                "SELECT is_wishlisted, ownership_status, status, rating \
                 FROM library_entries WHERE id = ?",
            )
            .bind(entry_id)
            .fetch_one(&pool)
            .await
            .expect("library defaults should be queryable");
            assert_eq!(
                defaults,
                (0, "unknown".to_owned(), "backlog".to_owned(), None)
            );

            for valid_rating in [1_i64, 10_i64] {
                let result = query("UPDATE library_entries SET rating = ? WHERE id = ?")
                    .bind(valid_rating)
                    .bind(entry_id)
                    .execute(&pool)
                    .await
                    .expect("valid integer rating should be accepted");
                assert_eq!(result.rows_affected(), 1);
            }

            assert!(
                query(
                    "INSERT INTO library_entries (game_id, added_at, updated_at) \
                 VALUES (?, ?, ?)",
                )
                .bind(game_id)
                .bind(TIMESTAMP)
                .bind(TIMESTAMP)
                .execute(&pool)
                .await
                .is_err()
            );

            for invalid_rating in [0.0, 11.0, 1.5, 10.5] {
                assert!(
                    query("UPDATE library_entries SET rating = ? WHERE id = ?")
                        .bind(invalid_rating)
                        .bind(entry_id)
                        .execute(&pool)
                        .await
                        .is_err()
                );
            }

            assert!(
                query("UPDATE library_entries SET status = 'invalid' WHERE id = ?")
                    .bind(entry_id)
                    .execute(&pool)
                    .await
                    .is_err()
            );
            assert!(
                query("UPDATE library_entries SET is_wishlisted = 2 WHERE id = ?")
                    .bind(entry_id)
                    .execute(&pool)
                    .await
                    .is_err()
            );

            pool.close().await;
        });

        fs::remove_dir_all(database_dir).expect("temporary database directory should be removed");
    }

    #[test]
    fn enforces_session_states_global_active_limit_and_totals() {
        let database_path = unique_test_database_path();
        let database_dir = database_path.parent().unwrap().to_path_buf();
        fs::create_dir_all(&database_dir).expect("temporary database directory should be created");

        tauri::async_runtime::block_on(async {
            let pool = initialize(&database_path)
                .await
                .expect("database should initialize");
            let first_game = insert_game(&pool, "First game").await;
            let second_game = insert_game(&pool, "Second game").await;
            let first_entry = insert_library_entry(&pool, first_game).await;
            let second_entry = insert_library_entry(&pool, second_game).await;

            let first_session: i64 = query_scalar(
                "INSERT INTO play_sessions (library_entry_id, started_at, created_at, updated_at) \
                 VALUES (?, ?, ?, ?) RETURNING id",
            )
            .bind(first_entry)
            .bind(TIMESTAMP)
            .bind(TIMESTAMP)
            .bind(TIMESTAMP)
            .fetch_one(&pool)
            .await
            .expect("valid unfinished session should be inserted");

            assert!(query(
                "INSERT INTO play_sessions (library_entry_id, started_at, created_at, updated_at) \
                 VALUES (?, ?, ?, ?)",
            )
            .bind(second_entry)
            .bind(TIMESTAMP)
            .bind(TIMESTAMP)
            .bind(TIMESTAMP)
            .execute(&pool)
            .await
            .is_err());

            assert!(
                query(
                    "INSERT INTO play_sessions \
                 (library_entry_id, started_at, duration_seconds, created_at, updated_at) \
                 VALUES (?, ?, 10, ?, ?)",
                )
                .bind(second_entry)
                .bind(TIMESTAMP)
                .bind(TIMESTAMP)
                .bind(TIMESTAMP)
                .execute(&pool)
                .await
                .is_err()
            );

            assert!(
                query(
                    "INSERT INTO play_sessions \
                 (library_entry_id, started_at, duration_source, created_at, updated_at) \
                 VALUES (?, ?, 'manual', ?, ?)",
                )
                .bind(second_entry)
                .bind(TIMESTAMP)
                .bind(TIMESTAMP)
                .bind(TIMESTAMP)
                .execute(&pool)
                .await
                .is_err()
            );

            assert!(
                query(
                    "INSERT INTO play_sessions \
                 (library_entry_id, started_at, ended_at, created_at, updated_at) \
                 VALUES (?, ?, ?, ?, ?)",
                )
                .bind(second_entry)
                .bind(TIMESTAMP)
                .bind("2026-01-01T10:01:00Z")
                .bind(TIMESTAMP)
                .bind(TIMESTAMP)
                .execute(&pool)
                .await
                .is_err()
            );

            assert!(query(
                "INSERT INTO play_sessions \
                 (library_entry_id, started_at, ended_at, duration_seconds, created_at, updated_at) \
                 VALUES (?, ?, ?, -1, ?, ?)",
            )
            .bind(second_entry)
            .bind(TIMESTAMP)
            .bind("2026-01-01T10:01:00Z")
            .bind(TIMESTAMP)
            .bind(TIMESTAMP)
            .execute(&pool)
            .await
            .is_err());

            assert!(query(
                "INSERT INTO play_sessions \
                 (library_entry_id, started_at, ended_at, duration_seconds, created_at, updated_at) \
                 VALUES (?, ?, ?, 30.5, ?, ?)",
            )
            .bind(second_entry)
            .bind(TIMESTAMP)
            .bind("2026-01-01T10:01:00Z")
            .bind(TIMESTAMP)
            .bind(TIMESTAMP)
            .execute(&pool)
            .await
            .is_err());

            assert!(query(
                "INSERT INTO play_sessions \
                 (library_entry_id, started_at, ended_at, duration_seconds, created_at, updated_at) \
                 VALUES (?, ?, ?, 60, ?, ?)",
            )
            .bind(second_entry)
            .bind(TIMESTAMP)
            .bind("2025-12-31T23:59:59Z")
            .bind(TIMESTAMP)
            .bind(TIMESTAMP)
            .execute(&pool)
            .await
            .is_err());

            assert!(query(
                "INSERT INTO play_sessions (library_entry_id, started_at, created_at, updated_at) \
                 VALUES (?, '2026-01-01 10:00:00', ?, ?)",
            )
            .bind(second_entry)
            .bind(TIMESTAMP)
            .bind(TIMESTAMP)
            .execute(&pool)
            .await
            .is_err());

            query(
                "UPDATE play_sessions \
                 SET ended_at = ?, duration_seconds = 60, updated_at = ? \
                 WHERE id = ?",
            )
            .bind("2026-01-01T10:01:00Z")
            .bind("2026-01-01T10:01:00Z")
            .bind(first_session)
            .execute(&pool)
            .await
            .expect("valid tracked session should finish");

            query(
                "INSERT INTO play_sessions \
                 (library_entry_id, started_at, created_at, updated_at) \
                 VALUES (?, ?, ?, ?)",
            )
            .bind(second_entry)
            .bind("2026-01-01T11:00:00Z")
            .bind(TIMESTAMP)
            .bind(TIMESTAMP)
            .execute(&pool)
            .await
            .expect("new unfinished session should be allowed after finish");

            query(
                "INSERT INTO play_sessions \
                 (library_entry_id, started_at, ended_at, duration_seconds, duration_source, created_at, updated_at) \
                 VALUES (?, ?, ?, 30, 'manual', ?, ?)",
            )
            .bind(first_entry)
            .bind("2026-01-01T12:00:00Z")
            .bind("2026-01-01T12:00:30Z")
            .bind(TIMESTAMP)
            .bind(TIMESTAMP)
            .execute(&pool)
            .await
            .expect("valid manually entered finished session should be inserted");

            let total_seconds: i64 = query_scalar(
                "SELECT COALESCE(SUM(duration_seconds), 0) \
                 FROM play_sessions WHERE library_entry_id = ?",
            )
            .bind(first_entry)
            .fetch_one(&pool)
            .await
            .expect("session total should be calculable");
            assert_eq!(total_seconds, 90);

            pool.close().await;
        });

        fs::remove_dir_all(database_dir).expect("temporary database directory should be removed");
    }

    #[test]
    fn enforces_collection_external_id_and_deletion_relationships() {
        let database_path = unique_test_database_path();
        let database_dir = database_path.parent().unwrap().to_path_buf();
        fs::create_dir_all(&database_dir).expect("temporary database directory should be created");

        tauri::async_runtime::block_on(async {
            let pool = initialize(&database_path)
                .await
                .expect("database should initialize");
            let catalog_game = insert_game(&pool, "Catalog-only game").await;
            let library_game = insert_game(&pool, "Library game").await;

            let first_collection: i64 = query_scalar(
                "INSERT INTO collections (name, created_at, updated_at) \
                 VALUES ('Favorites', ?, ?) RETURNING id",
            )
            .bind(TIMESTAMP)
            .bind(TIMESTAMP)
            .fetch_one(&pool)
            .await
            .expect("collection should be inserted");
            let second_collection: i64 = query_scalar(
                "INSERT INTO collections (name, created_at, updated_at) \
                 VALUES ('Backlog Picks', ?, ?) RETURNING id",
            )
            .bind(TIMESTAMP)
            .bind(TIMESTAMP)
            .fetch_one(&pool)
            .await
            .expect("second collection should be inserted");
            assert!(
                query(
                    "INSERT INTO collections (name, created_at, updated_at) \
                 VALUES ('favorites', ?, ?)",
                )
                .bind(TIMESTAMP)
                .bind(TIMESTAMP)
                .execute(&pool)
                .await
                .is_err()
            );

            query(
                "INSERT INTO collection_games (collection_id, game_id, added_at) \
                 VALUES (?, ?, ?)",
            )
            .bind(first_collection)
            .bind(catalog_game)
            .bind(TIMESTAMP)
            .execute(&pool)
            .await
            .expect("catalog game should be collectable without library entry");
            assert!(
                query(
                    "INSERT INTO collection_games (collection_id, game_id, added_at) \
                 VALUES (?, ?, ?)",
                )
                .bind(first_collection)
                .bind(catalog_game)
                .bind(TIMESTAMP)
                .execute(&pool)
                .await
                .is_err()
            );
            query(
                "INSERT INTO collection_games (collection_id, game_id, added_at) \
                 VALUES (?, ?, ?)",
            )
            .bind(second_collection)
            .bind(catalog_game)
            .bind(TIMESTAMP)
            .execute(&pool)
            .await
            .expect("a game should belong to multiple collections");

            query(
                "INSERT INTO external_ids (provider, external_id, game_id, created_at) \
                 VALUES ('steam', '12345', ?, ?)",
            )
            .bind(catalog_game)
            .bind(TIMESTAMP)
            .execute(&pool)
            .await
            .expect("provider ID should be associated with a game");
            query(
                "INSERT INTO external_ids (provider, external_id, game_id, created_at) \
                 VALUES ('metadata', 'abc-123', ?, ?)",
            )
            .bind(catalog_game)
            .bind(TIMESTAMP)
            .execute(&pool)
            .await
            .expect("multiple providers should reference one game");
            assert!(
                query(
                    "INSERT INTO external_ids (provider, external_id, game_id, created_at) \
                 VALUES ('steam', '12345', ?, ?)",
                )
                .bind(library_game)
                .bind(TIMESTAMP)
                .execute(&pool)
                .await
                .is_err()
            );

            query("DELETE FROM collections WHERE id = ?")
                .bind(first_collection)
                .execute(&pool)
                .await
                .expect("collection should be deleted");
            let first_collection_memberships = count_rows(
                &pool,
                "SELECT COUNT(*) FROM collection_games WHERE collection_id = ?",
                first_collection,
            )
            .await;
            assert_eq!(first_collection_memberships, 0);

            let library_entry = insert_library_entry(&pool, library_game).await;
            let session_id: i64 = query_scalar(
                "INSERT INTO play_sessions (library_entry_id, started_at, created_at, updated_at) \
                 VALUES (?, ?, ?, ?) RETURNING id",
            )
            .bind(library_entry)
            .bind(TIMESTAMP)
            .bind(TIMESTAMP)
            .bind(TIMESTAMP)
            .fetch_one(&pool)
            .await
            .expect("unfinished session should be inserted");

            assert!(
                query("DELETE FROM games WHERE id = ?")
                    .bind(library_game)
                    .execute(&pool)
                    .await
                    .is_err()
            );

            query("DELETE FROM library_entries WHERE id = ?")
                .bind(library_entry)
                .execute(&pool)
                .await
                .expect("library entry should be deletable");
            assert_eq!(
                count_rows(
                    &pool,
                    "SELECT COUNT(*) FROM play_sessions WHERE id = ?",
                    session_id
                )
                .await,
                0
            );
            assert_eq!(
                count_rows(
                    &pool,
                    "SELECT COUNT(*) FROM games WHERE id = ?",
                    library_game
                )
                .await,
                1
            );

            query("DELETE FROM games WHERE id = ?")
                .bind(catalog_game)
                .execute(&pool)
                .await
                .expect("unreferenced game should be deletable");
            assert_eq!(
                count_rows(
                    &pool,
                    "SELECT COUNT(*) FROM collection_games WHERE game_id = ?",
                    catalog_game
                )
                .await,
                0
            );
            assert_eq!(
                count_rows(
                    &pool,
                    "SELECT COUNT(*) FROM external_ids WHERE game_id = ?",
                    catalog_game
                )
                .await,
                0
            );

            pool.close().await;
        });

        fs::remove_dir_all(database_dir).expect("temporary database directory should be removed");
    }
}
