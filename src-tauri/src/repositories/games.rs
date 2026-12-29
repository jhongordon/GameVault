use sqlx::{SqliteConnection, query, query_scalar};

use crate::domain::game::GameMetadata;

pub async fn insert(
    connection: &mut SqliteConnection,
    game: &GameMetadata,
    timestamp: &str,
) -> Result<i64, sqlx::Error> {
    query_scalar(
        "INSERT INTO games \
         (title, platform, edition, developer, publisher, release_date, description, created_at, updated_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(&game.title)
    .bind(&game.platform)
    .bind(&game.edition)
    .bind(&game.developer)
    .bind(&game.publisher)
    .bind(&game.release_date)
    .bind(&game.description)
    .bind(timestamp)
    .bind(timestamp)
    .fetch_one(connection)
    .await
}

pub async fn update(
    connection: &mut SqliteConnection,
    id: i64,
    game: &GameMetadata,
    timestamp: &str,
) -> Result<bool, sqlx::Error> {
    let result = query(
        "UPDATE games \
         SET title = ?, platform = ?, edition = ?, developer = ?, publisher = ?, \
             release_date = ?, description = ?, updated_at = ? \
         WHERE id = ?",
    )
    .bind(&game.title)
    .bind(&game.platform)
    .bind(&game.edition)
    .bind(&game.developer)
    .bind(&game.publisher)
    .bind(&game.release_date)
    .bind(&game.description)
    .bind(timestamp)
    .bind(id)
    .execute(connection)
    .await?;

    Ok(result.rows_affected() == 1)
}
