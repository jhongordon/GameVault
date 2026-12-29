use sqlx::SqlitePool;
use time::OffsetDateTime;

use crate::domain::game::GameMetadata;
use crate::domain::library_entry::{LibraryEntryFields, LibraryItem, LibraryPage, LibraryQuery};
use crate::errors::IpcError;
use crate::repositories::{games, library_entries};

const MAX_PAGE_SIZE: u32 = 100;
const MAX_SEARCH_LENGTH: usize = 200;
const MAX_SHORT_METADATA_LENGTH: usize = 300;
const MAX_DESCRIPTION_LENGTH: usize = 10_000;
const MAX_NOTES_LENGTH: usize = 10_000;

fn canonical_timestamp() -> Result<String, IpcError> {
    OffsetDateTime::now_utc()
        .format(&time::macros::format_description!(
            "[year]-[month]-[day]T[hour]:[minute]:[second]Z"
        ))
        .map_err(|_| IpcError::internal())
}

fn normalize_required_text(
    value: String,
    field: &'static str,
    max: usize,
) -> Result<String, IpcError> {
    let value = value.trim();
    if value.is_empty() {
        return Err(IpcError::validation(field));
    }
    if value.chars().count() > max {
        return Err(IpcError::validation(field));
    }
    Ok(value.to_owned())
}

fn normalize_optional_text(
    value: Option<String>,
    field: &'static str,
    max: usize,
) -> Result<Option<String>, IpcError> {
    value
        .map(|value| {
            let value = value.trim();
            if value.is_empty() {
                return Ok(None);
            }
            if value.chars().count() > max {
                return Err(IpcError::validation(field));
            }
            Ok(Some(value.to_owned()))
        })
        .transpose()
        .map(Option::flatten)
}

fn normalize_release_date(value: Option<String>) -> Result<Option<String>, IpcError> {
    value
        .map(|value| {
            let value = value.trim();
            if value.is_empty() {
                return Ok(None);
            }
            let format = time::macros::format_description!("[year]-[month]-[day]");
            let parsed = time::Date::parse(value, &format)
                .map_err(|_| IpcError::validation("Release date must use YYYY-MM-DD."))?;
            let canonical = parsed.format(&format).map_err(|_| IpcError::internal())?;
            if canonical != value {
                return Err(IpcError::validation("Release date must use YYYY-MM-DD."));
            }
            Ok(Some(canonical))
        })
        .transpose()
        .map(Option::flatten)
}

fn normalize_game(mut game: GameMetadata) -> Result<GameMetadata, IpcError> {
    game.title = normalize_required_text(
        game.title,
        "Title is required and must be 1–300 characters.",
        300,
    )?;
    game.platform = normalize_optional_text(
        game.platform,
        "Platform must be at most 300 characters.",
        MAX_SHORT_METADATA_LENGTH,
    )?;
    game.edition = normalize_optional_text(
        game.edition,
        "Edition must be at most 300 characters.",
        MAX_SHORT_METADATA_LENGTH,
    )?;
    game.developer = normalize_optional_text(
        game.developer,
        "Developer must be at most 300 characters.",
        MAX_SHORT_METADATA_LENGTH,
    )?;
    game.publisher = normalize_optional_text(
        game.publisher,
        "Publisher must be at most 300 characters.",
        MAX_SHORT_METADATA_LENGTH,
    )?;
    game.release_date = normalize_release_date(game.release_date)?;
    game.description = normalize_optional_text(
        game.description,
        "Description must be at most 10,000 characters.",
        MAX_DESCRIPTION_LENGTH,
    )?;
    Ok(game)
}

fn normalize_notes(notes: Option<String>) -> Result<Option<String>, IpcError> {
    normalize_optional_text(
        notes,
        "Notes must be at most 10,000 characters.",
        MAX_NOTES_LENGTH,
    )
}

fn validate_rating(rating: Option<i32>) -> Result<Option<i32>, IpcError> {
    if rating.is_some_and(|value| !(1..=10).contains(&value)) {
        return Err(IpcError::validation("Rating must be between 1 and 10."));
    }
    Ok(rating)
}

fn normalize_entry_fields(mut fields: LibraryEntryFields) -> Result<LibraryEntryFields, IpcError> {
    fields.rating = validate_rating(fields.rating)?;
    fields.notes = normalize_notes(fields.notes)?;
    Ok(fields)
}

fn parse_id(value: &str) -> Result<i64, IpcError> {
    if value.is_empty()
        || value.starts_with('0')
        || !value.bytes().all(|byte| byte.is_ascii_digit())
    {
        return Err(IpcError::validation("Library entry ID is invalid."));
    }

    let id = value
        .parse::<i64>()
        .map_err(|_| IpcError::validation("Library entry ID is invalid."))?;
    if id <= 0 {
        return Err(IpcError::validation("Library entry ID is invalid."));
    }
    Ok(id)
}

fn database_error(_: sqlx::Error) -> IpcError {
    IpcError::persistence()
}

pub async fn list(pool: &SqlitePool, mut query: LibraryQuery) -> Result<LibraryPage, IpcError> {
    if !(1..=MAX_PAGE_SIZE).contains(&query.limit) {
        return Err(IpcError::validation(
            "Page size must be between 1 and 100 games.",
        ));
    }
    query.search = query.search.and_then(|value| {
        let trimmed = value.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_owned())
    });
    if query
        .search
        .as_ref()
        .is_some_and(|value| value.chars().count() > MAX_SEARCH_LENGTH)
    {
        return Err(IpcError::validation(
            "Search text cannot exceed 200 characters.",
        ));
    }

    let page = library_entries::list(pool, &query)
        .await
        .map_err(database_error)?;
    Ok(page)
}

pub async fn add_manual(
    pool: &SqlitePool,
    game: GameMetadata,
    fields: LibraryEntryFields,
) -> Result<LibraryItem, IpcError> {
    let game = normalize_game(game)?;
    let fields = normalize_entry_fields(fields)?;
    let timestamp = canonical_timestamp()?;

    let mut transaction = pool.begin().await.map_err(database_error)?;
    let game_id = games::insert(&mut *transaction, &game, &timestamp)
        .await
        .map_err(database_error)?;
    let entry_id = library_entries::insert(&mut *transaction, game_id, &fields, &timestamp)
        .await
        .map_err(database_error)?;
    let item = library_entries::get_by_id(&mut *transaction, entry_id)
        .await
        .map_err(database_error)?
        .ok_or_else(IpcError::internal)?;
    transaction.commit().await.map_err(database_error)?;

    Ok(item)
}

pub async fn update(
    pool: &SqlitePool,
    id: &str,
    game: GameMetadata,
    fields: LibraryEntryFields,
) -> Result<LibraryItem, IpcError> {
    let entry_id = parse_id(id)?;
    let game = normalize_game(game)?;
    let fields = normalize_entry_fields(fields)?;
    let timestamp = canonical_timestamp()?;

    let mut transaction = pool.begin().await.map_err(database_error)?;
    let game_id = library_entries::game_id_for_entry(&mut *transaction, entry_id)
        .await
        .map_err(database_error)?
        .ok_or_else(|| IpcError::not_found("Library entry was not found."))?;
    if !games::update(&mut *transaction, game_id, &game, &timestamp)
        .await
        .map_err(database_error)?
    {
        return Err(IpcError::not_found("Game metadata was not found."));
    }
    if !library_entries::update(&mut *transaction, entry_id, &fields, &timestamp)
        .await
        .map_err(database_error)?
    {
        return Err(IpcError::not_found("Library entry was not found."));
    }
    let item = library_entries::get_by_id(&mut *transaction, entry_id)
        .await
        .map_err(database_error)?
        .ok_or_else(IpcError::internal)?;
    transaction.commit().await.map_err(database_error)?;

    Ok(item)
}

pub async fn remove(pool: &SqlitePool, id: &str) -> Result<(), IpcError> {
    let entry_id = parse_id(id)?;
    if !library_entries::remove(pool, entry_id)
        .await
        .map_err(database_error)?
    {
        return Err(IpcError::not_found("Library entry was not found."));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{add_manual, list, parse_id, remove, update};
    use crate::database::initialize;
    use crate::domain::game::GameMetadata;
    use crate::domain::library_entry::{
        LibraryEntryFields, LibraryQuery, LibrarySort, LibraryStatus, OwnershipStatus,
    };
    use sqlx::{SqlitePool, query, query_scalar};
    use std::path::PathBuf;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn database_path() -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("system clock should be after the Unix epoch")
            .as_nanos();
        std::env::temp_dir()
            .join(format!(
                "gamevault-library-test-{}-{nonce}",
                std::process::id()
            ))
            .join("gamevault.sqlite3")
    }

    async fn test_pool() -> (SqlitePool, PathBuf) {
        let path = database_path();
        std::fs::create_dir_all(path.parent().expect("database path has a parent"))
            .expect("temporary database directory should be created");
        let pool = initialize(&path).await.expect("database should initialize");
        (pool, path)
    }

    fn game_request(title: &str) -> GameMetadata {
        GameMetadata {
            title: title.to_owned(),
            platform: Some("PC".to_owned()),
            edition: None,
            developer: Some("Studio".to_owned()),
            publisher: None,
            release_date: Some("2024-02-29".to_owned()),
            description: None,
        }
    }

    fn default_fields() -> LibraryEntryFields {
        LibraryEntryFields {
            ownership_status: OwnershipStatus::Unknown,
            status: LibraryStatus::Backlog,
            is_wishlisted: false,
            rating: None,
            notes: None,
        }
    }

    fn list_request() -> LibraryQuery {
        LibraryQuery {
            search: None,
            status: None,
            ownership_status: None,
            is_wishlisted: None,
            sort: LibrarySort::Title,
            limit: 50,
            offset: 0,
        }
    }

    async fn add_default(
        pool: &SqlitePool,
        title: &str,
    ) -> Result<crate::domain::library_entry::LibraryItem, crate::errors::IpcError> {
        add_manual(pool, game_request(title), default_fields()).await
    }

    #[test]
    fn creates_with_defaults_and_persists_after_reopen() {
        tauri::async_runtime::block_on(async {
            let (pool, path) = test_pool().await;
            let created = add_default(&pool, "  Hollow Knight  ")
                .await
                .expect("manual game should be added");

            assert_eq!(created.title, "Hollow Knight");
            assert_eq!(created.ownership_status, OwnershipStatus::Unknown);
            assert_eq!(created.status, LibraryStatus::Backlog);
            assert!(!created.is_wishlisted);
            assert_eq!(created.rating, None);
            assert!(created.added_at.ends_with('Z'));
            assert_eq!(created.added_at.len(), 20);

            pool.close().await;
            let reopened = initialize(&path).await.expect("database should reopen");
            let persisted = list(&reopened, list_request())
                .await
                .expect("persisted library should be readable");
            assert_eq!(persisted.total_count, 1);
            assert_eq!(persisted.items[0].id, created.id);
            assert_eq!(persisted.items[0].title, "Hollow Knight");

            reopened.close().await;
            std::fs::remove_dir_all(path.parent().expect("database path has a parent"))
                .expect("temporary database directory should be removed");
        });
    }

    #[test]
    fn create_rolls_back_game_when_library_insert_fails() {
        tauri::async_runtime::block_on(async {
            let (pool, path) = test_pool().await;
            query(
                "CREATE TRIGGER reject_library_insert BEFORE INSERT ON library_entries \
             BEGIN SELECT RAISE(ABORT, 'test-only rejection'); END",
            )
            .execute(&pool)
            .await
            .expect("test trigger should be installed");

            let error = add_default(&pool, "Atomic Rollback")
                .await
                .expect_err("library insert should fail");
            let serialized_error = serde_json::to_value(error).expect("error should serialize");
            assert_eq!(serialized_error["code"], "persistence");
            assert_eq!(
                serialized_error["message"],
                "GameVault could not save the library change."
            );
            assert!(!serialized_error.to_string().contains("test-only rejection"));
            let games: i64 = query_scalar("SELECT COUNT(*) FROM games")
                .fetch_one(&pool)
                .await
                .expect("game count should be readable");
            assert_eq!(games, 0);

            pool.close().await;
            std::fs::remove_dir_all(path.parent().expect("database path has a parent"))
                .expect("temporary database directory should be removed");
        });
    }

    #[test]
    fn list_joins_filters_sorts_and_pages() {
        tauri::async_runtime::block_on(async {
            let (pool, path) = test_pool().await;
            let first = add_default(&pool, "Alpha Game")
                .await
                .expect("first game should be added");
            let second = add_manual(
                &pool,
                game_request("Beta Game"),
                LibraryEntryFields {
                    ownership_status: OwnershipStatus::Owned,
                    status: LibraryStatus::Playing,
                    is_wishlisted: true,
                    rating: Some(10),
                    notes: None,
                },
            )
            .await
            .expect("second game should be added");
            let third = add_default(&pool, "Gamma Game")
                .await
                .expect("third game should be added");
            query("UPDATE library_entries SET added_at = ? WHERE id = ?")
                .bind("2026-01-01T10:00:00Z")
                .bind(first.id)
                .execute(&pool)
                .await
                .expect("first date should update");
            query("UPDATE library_entries SET added_at = ? WHERE id = ?")
                .bind("2026-01-02T10:00:00Z")
                .bind(second.id)
                .execute(&pool)
                .await
                .expect("second date should update");
            query("UPDATE library_entries SET added_at = ? WHERE id = ?")
                .bind("2026-01-03T10:00:00Z")
                .bind(third.id)
                .execute(&pool)
                .await
                .expect("third date should update");

            let page = list(&pool, list_request())
                .await
                .expect("joined library should list");
            assert_eq!(page.total_count, 3);
            assert_eq!(page.items[0].platform.as_deref(), Some("PC"));
            assert_eq!(page.items[0].developer.as_deref(), Some("Studio"));

            let mut search = list_request();
            search.search = Some("beta".to_owned());
            let searched = list(&pool, search).await.expect("search should work");
            assert_eq!(searched.total_count, 1);
            assert_eq!(searched.items[0].title, "Beta Game");

            let mut filtered = list_request();
            filtered.status = Some(LibraryStatus::Playing);
            filtered.ownership_status = Some(OwnershipStatus::Owned);
            filtered.is_wishlisted = Some(true);
            let filtered = list(&pool, filtered).await.expect("filters should work");
            assert_eq!(filtered.total_count, 1);
            assert_eq!(filtered.items[0].rating, Some(10));

            let mut recent = list_request();
            recent.sort = LibrarySort::DateAdded;
            recent.limit = 2;
            let recent = list(&pool, recent)
                .await
                .expect("sort and page should work");
            assert_eq!(recent.items[0].title, "Gamma Game");
            assert_eq!(recent.items[1].title, "Beta Game");
            assert_eq!(recent.total_count, 3);

            let mut next_page = list_request();
            next_page.limit = 1;
            next_page.offset = 1;
            let next_page = list(&pool, next_page)
                .await
                .expect("offset pagination should work");
            assert_eq!(next_page.items[0].title, "Beta Game");

            pool.close().await;
            std::fs::remove_dir_all(path.parent().expect("database path has a parent"))
                .expect("temporary database directory should be removed");
        });
    }

    #[test]
    fn validates_inputs_and_updates_both_records() {
        tauri::async_runtime::block_on(async {
            let (pool, path) = test_pool().await;

            assert!(
                add_manual(&pool, game_request("   "), default_fields())
                    .await
                    .is_err()
            );
            let mut bad_date = game_request("Valid");
            bad_date.release_date = Some("2023-02-29".to_owned());
            assert!(add_manual(&pool, bad_date, default_fields()).await.is_err());
            assert!(
                add_manual(
                    &pool,
                    game_request("Bad Rating"),
                    LibraryEntryFields {
                        rating: Some(11),
                        ..default_fields()
                    },
                )
                .await
                .is_err()
            );
            assert!(parse_id("0").is_err());
            assert!(parse_id("-1").is_err());
            assert!(parse_id("01").is_err());
            assert!(parse_id("9223372036854775808").is_err());
            assert!(parse_id("abc").is_err());

            let created = add_default(&pool, "Old Title")
                .await
                .expect("valid game should be added");
            let updated = update(
                &pool,
                &created.id.to_string(),
                game_request("New Title"),
                LibraryEntryFields {
                    ownership_status: OwnershipStatus::Owned,
                    status: LibraryStatus::Completed,
                    is_wishlisted: true,
                    rating: Some(8),
                    notes: Some("Finished twice".to_owned()),
                },
            )
            .await
            .expect("valid update should succeed");
            assert_eq!(updated.title, "New Title");
            assert_eq!(updated.ownership_status, OwnershipStatus::Owned);
            assert_eq!(updated.status, LibraryStatus::Completed);
            assert!(updated.is_wishlisted);
            assert_eq!(updated.rating, Some(8));
            assert_eq!(updated.notes.as_deref(), Some("Finished twice"));

            let mut invalid_limit = list_request();
            invalid_limit.limit = 101;
            assert!(list(&pool, invalid_limit).await.is_err());
            let mut zero_limit = list_request();
            zero_limit.limit = 0;
            assert!(list(&pool, zero_limit).await.is_err());
            let mut long_search = list_request();
            long_search.search = Some("x".repeat(201));
            assert!(list(&pool, long_search).await.is_err());

            assert!(parse_id("+1").is_err());
            assert!(parse_id(" 1").is_err());
            assert_eq!(parse_id("1").expect("positive id should parse"), 1);

            pool.close().await;
            std::fs::remove_dir_all(path.parent().expect("database path has a parent"))
                .expect("temporary database directory should be removed");
        });
    }

    #[test]
    fn validates_rating_metadata_and_page_size_boundaries() {
        tauri::async_runtime::block_on(async {
            let (pool, path) = test_pool().await;

            let mut metadata = game_request(" Boundary Game ");
            metadata.platform = Some(" \t ".to_owned());
            metadata.edition = Some("E".repeat(300));
            metadata.developer = Some("D".repeat(300));
            metadata.publisher = Some(" ".to_owned());
            metadata.release_date = Some("  ".to_owned());
            metadata.description = Some("x".repeat(10_000));
            let first = add_manual(
                &pool,
                metadata,
                LibraryEntryFields {
                    rating: Some(1),
                    notes: Some(" \n ".to_owned()),
                    ..default_fields()
                },
            )
            .await
            .expect("minimum rating and maximum metadata lengths should be accepted");
            assert_eq!(first.title, "Boundary Game");
            assert_eq!(first.rating, Some(1));
            assert_eq!(first.platform, None);
            assert_eq!(first.publisher, None);
            assert_eq!(first.release_date, None);
            assert_eq!(first.notes, None);
            assert_eq!(first.edition.as_deref().map(str::len), Some(300));

            let second = add_manual(
                &pool,
                game_request(&"T".repeat(300)),
                LibraryEntryFields {
                    rating: Some(10),
                    notes: Some("N".repeat(10_000)),
                    ..default_fields()
                },
            )
            .await
            .expect("maximum title, rating, and notes lengths should be accepted");
            assert_eq!(second.rating, Some(10));
            assert_eq!(second.title.chars().count(), 300);
            assert_eq!(second.notes.as_deref().map(str::len), Some(10_000));

            for rating in [Some(0), Some(11)] {
                assert!(
                    add_manual(
                        &pool,
                        game_request("Invalid Rating"),
                        LibraryEntryFields {
                            rating,
                            ..default_fields()
                        },
                    )
                    .await
                    .is_err()
                );
            }

            let mut too_long_short_field = game_request("Long Platform");
            too_long_short_field.platform = Some("P".repeat(301));
            assert!(
                add_manual(&pool, too_long_short_field, default_fields())
                    .await
                    .is_err()
            );
            assert!(
                add_manual(&pool, game_request(&"T".repeat(301)), default_fields(),)
                    .await
                    .is_err()
            );
            let mut too_long_description = game_request("Long Description");
            too_long_description.description = Some("D".repeat(10_001));
            assert!(
                add_manual(&pool, too_long_description, default_fields())
                    .await
                    .is_err()
            );
            assert!(
                add_manual(
                    &pool,
                    game_request("Long Notes"),
                    LibraryEntryFields {
                        notes: Some("N".repeat(10_001)),
                        ..default_fields()
                    },
                )
                .await
                .is_err()
            );

            let mut maximum_page = list_request();
            maximum_page.limit = 100;
            let page = list(&pool, maximum_page)
                .await
                .expect("maximum supported page size should be accepted");
            assert_eq!(page.limit, 100);
            assert_eq!(page.items.len(), 2);

            pool.close().await;
            std::fs::remove_dir_all(path.parent().expect("database path has a parent"))
                .expect("temporary database directory should be removed");
        });
    }

    #[test]
    fn updating_nonexistent_entry_returns_not_found_without_creating_a_game() {
        tauri::async_runtime::block_on(async {
            let (pool, path) = test_pool().await;
            let error = update(
                &pool,
                "999999",
                game_request("Must Not Be Inserted"),
                default_fields(),
            )
            .await
            .expect_err("nonexistent entry should not update");
            assert_eq!(
                serde_json::to_value(error).expect("error should serialize")["code"],
                "not_found"
            );
            let games: i64 = query_scalar("SELECT COUNT(*) FROM games")
                .fetch_one(&pool)
                .await
                .expect("game count should be readable");
            assert_eq!(games, 0);

            pool.close().await;
            std::fs::remove_dir_all(path.parent().expect("database path has a parent"))
                .expect("temporary database directory should be removed");
        });
    }

    #[test]
    fn update_rolls_back_metadata_when_library_update_fails() {
        tauri::async_runtime::block_on(async {
            let (pool, path) = test_pool().await;
            let created = add_default(&pool, "Original Title")
                .await
                .expect("game should be added");
            query(
                "CREATE TRIGGER reject_library_update BEFORE UPDATE ON library_entries \
             BEGIN SELECT RAISE(ABORT, 'test-only rejection'); END",
            )
            .execute(&pool)
            .await
            .expect("test trigger should be installed");

            let error = update(
                &pool,
                &created.id.to_string(),
                game_request("Should Roll Back"),
                LibraryEntryFields {
                    ownership_status: OwnershipStatus::Owned,
                    status: LibraryStatus::Playing,
                    is_wishlisted: false,
                    rating: None,
                    notes: None,
                },
            )
            .await
            .expect_err("library update should fail");
            let serialized_error = serde_json::to_value(error).expect("error should serialize");
            assert_eq!(serialized_error["code"], "persistence");
            assert_eq!(
                serialized_error["message"],
                "GameVault could not save the library change."
            );
            assert!(!serialized_error.to_string().contains("test-only rejection"));
            let title: String = query_scalar("SELECT title FROM games WHERE id = ?")
                .bind(created.game_id)
                .fetch_one(&pool)
                .await
                .expect("game should remain readable");
            assert_eq!(title, "Original Title");
            let status: String = query_scalar("SELECT status FROM library_entries WHERE id = ?")
                .bind(created.id)
                .fetch_one(&pool)
                .await
                .expect("library entry should remain readable");
            assert_eq!(status, "backlog");

            pool.close().await;
            std::fs::remove_dir_all(path.parent().expect("database path has a parent"))
                .expect("temporary database directory should be removed");
        });
    }

    #[test]
    fn removal_cascades_sessions_and_preserves_game_and_collection() {
        tauri::async_runtime::block_on(async {
            let (pool, path) = test_pool().await;
            let created = add_default(&pool, "Collected Game")
                .await
                .expect("game should be added");
            let game_id = created.game_id;
            let entry_id = created.id;
            let collection_id: i64 = query_scalar(
                "INSERT INTO collections (name, created_at, updated_at) \
             VALUES ('Keep This', ?, ?) RETURNING id",
            )
            .bind(&created.added_at)
            .bind(&created.updated_at)
            .fetch_one(&pool)
            .await
            .expect("collection should be created");
            query(
                "INSERT INTO collection_games (collection_id, game_id, added_at) VALUES (?, ?, ?)",
            )
            .bind(collection_id)
            .bind(game_id)
            .bind(&created.added_at)
            .execute(&pool)
            .await
            .expect("game should be added to collection");
            query(
                "INSERT INTO play_sessions (library_entry_id, started_at, created_at, updated_at) \
             VALUES (?, ?, ?, ?)",
            )
            .bind(entry_id)
            .bind(&created.added_at)
            .bind(&created.added_at)
            .bind(&created.updated_at)
            .execute(&pool)
            .await
            .expect("session should be inserted");

            remove(&pool, &created.id.to_string())
                .await
                .expect("library entry should be removed");
            let entries: i64 = query_scalar("SELECT COUNT(*) FROM library_entries WHERE id = ?")
                .bind(entry_id)
                .fetch_one(&pool)
                .await
                .expect("entry count should be readable");
            let sessions: i64 =
                query_scalar("SELECT COUNT(*) FROM play_sessions WHERE library_entry_id = ?")
                    .bind(entry_id)
                    .fetch_one(&pool)
                    .await
                    .expect("session count should be readable");
            let games: i64 = query_scalar("SELECT COUNT(*) FROM games WHERE id = ?")
                .bind(game_id)
                .fetch_one(&pool)
                .await
                .expect("game count should be readable");
            let memberships: i64 = query_scalar(
                "SELECT COUNT(*) FROM collection_games WHERE collection_id = ? AND game_id = ?",
            )
            .bind(collection_id)
            .bind(game_id)
            .fetch_one(&pool)
            .await
            .expect("membership count should be readable");
            assert_eq!((entries, sessions, games, memberships), (0, 0, 1, 1));
            let missing = remove(&pool, &created.id.to_string())
                .await
                .expect_err("removed entry should not be found");
            assert_eq!(
                serde_json::to_value(missing).expect("error should serialize")["code"],
                "not_found"
            );

            pool.close().await;
            std::fs::remove_dir_all(path.parent().expect("database path has a parent"))
                .expect("temporary database directory should be removed");
        });
    }
}
