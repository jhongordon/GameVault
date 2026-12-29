use sqlx::{FromRow, QueryBuilder, Sqlite, SqliteConnection, SqlitePool, query, query_scalar};

use crate::domain::library_entry::{
    LibraryEntryFields, LibraryItem, LibraryPage, LibraryQuery, LibrarySort, LibraryStatus,
    OwnershipStatus,
};

#[derive(Debug, FromRow)]
struct LibraryItemRow {
    id: i64,
    game_id: i64,
    title: String,
    platform: Option<String>,
    edition: Option<String>,
    developer: Option<String>,
    publisher: Option<String>,
    release_date: Option<String>,
    description: Option<String>,
    ownership_status: String,
    status: String,
    is_wishlisted: bool,
    rating: Option<i32>,
    notes: Option<String>,
    added_at: String,
    updated_at: String,
}

impl TryFrom<LibraryItemRow> for LibraryItem {
    type Error = sqlx::Error;

    fn try_from(row: LibraryItemRow) -> Result<Self, Self::Error> {
        let ownership_status =
            OwnershipStatus::from_db_str(&row.ownership_status).ok_or_else(|| {
                sqlx::Error::ColumnDecode {
                    index: "ownership_status".to_owned(),
                    source: std::io::Error::other("Unknown ownership status in database.").into(),
                }
            })?;
        let status =
            LibraryStatus::from_db_str(&row.status).ok_or_else(|| sqlx::Error::ColumnDecode {
                index: "status".to_owned(),
                source: std::io::Error::other("Unknown library status in database.").into(),
            })?;

        Ok(Self {
            id: row.id,
            game_id: row.game_id,
            title: row.title,
            platform: row.platform,
            edition: row.edition,
            developer: row.developer,
            publisher: row.publisher,
            release_date: row.release_date,
            description: row.description,
            ownership_status,
            status,
            is_wishlisted: row.is_wishlisted,
            rating: row.rating,
            notes: row.notes,
            added_at: row.added_at,
            updated_at: row.updated_at,
        })
    }
}

fn push_filters(query: &mut QueryBuilder<Sqlite>, request: &LibraryQuery) {
    if let Some(search) = request.search.as_deref() {
        let escaped = search
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_");
        query
            .push(" AND g.title COLLATE NOCASE LIKE ")
            .push_bind(format!("%{escaped}%"))
            .push(" ESCAPE '\\'");
    }

    if let Some(status) = request.status {
        query
            .push(" AND le.status = ")
            .push_bind(status.as_db_str());
    }

    if let Some(ownership_status) = request.ownership_status {
        query
            .push(" AND le.ownership_status = ")
            .push_bind(ownership_status.as_db_str());
    }

    if let Some(is_wishlisted) = request.is_wishlisted {
        query
            .push(" AND le.is_wishlisted = ")
            .push_bind(is_wishlisted);
    }
}

const FROM_AND_JOIN: &str =
    " FROM library_entries le JOIN games g ON g.id = le.game_id WHERE 1 = 1";

const SELECT_COLUMNS: &str = "SELECT le.id, le.game_id, g.title, g.platform, g.edition, g.developer, g.publisher, \
     g.release_date, g.description, le.ownership_status, le.status, le.is_wishlisted, \
     le.rating, le.notes, le.added_at, le.updated_at";

pub async fn insert(
    connection: &mut SqliteConnection,
    game_id: i64,
    fields: &LibraryEntryFields,
    timestamp: &str,
) -> Result<i64, sqlx::Error> {
    query_scalar(
        "INSERT INTO library_entries \
         (game_id, ownership_status, status, is_wishlisted, rating, notes, added_at, updated_at) \
         VALUES (?, ?, ?, ?, ?, ?, ?, ?) RETURNING id",
    )
    .bind(game_id)
    .bind(fields.ownership_status.as_db_str())
    .bind(fields.status.as_db_str())
    .bind(fields.is_wishlisted)
    .bind(fields.rating)
    .bind(&fields.notes)
    .bind(timestamp)
    .bind(timestamp)
    .fetch_one(connection)
    .await
}

pub async fn update(
    connection: &mut SqliteConnection,
    id: i64,
    fields: &LibraryEntryFields,
    timestamp: &str,
) -> Result<bool, sqlx::Error> {
    let result = query(
        "UPDATE library_entries \
         SET ownership_status = ?, status = ?, is_wishlisted = ?, rating = ?, notes = ?, updated_at = ? \
         WHERE id = ?",
    )
    .bind(fields.ownership_status.as_db_str())
    .bind(fields.status.as_db_str())
    .bind(fields.is_wishlisted)
    .bind(fields.rating)
    .bind(&fields.notes)
    .bind(timestamp)
    .bind(id)
    .execute(connection)
    .await?;

    Ok(result.rows_affected() == 1)
}

pub async fn game_id_for_entry(
    connection: &mut SqliteConnection,
    entry_id: i64,
) -> Result<Option<i64>, sqlx::Error> {
    query_scalar("SELECT game_id FROM library_entries WHERE id = ?")
        .bind(entry_id)
        .fetch_optional(connection)
        .await
}

pub async fn get_by_id(
    connection: &mut SqliteConnection,
    id: i64,
) -> Result<Option<LibraryItem>, sqlx::Error> {
    let mut query = QueryBuilder::<Sqlite>::new(SELECT_COLUMNS);
    query
        .push(FROM_AND_JOIN)
        .push(" AND le.id = ")
        .push_bind(id);
    let row = query
        .build_query_as::<LibraryItemRow>()
        .fetch_optional(connection)
        .await?;

    row.map(TryInto::try_into).transpose()
}

pub async fn list(pool: &SqlitePool, request: &LibraryQuery) -> Result<LibraryPage, sqlx::Error> {
    let mut transaction = pool.begin().await?;

    let mut count_query = QueryBuilder::<Sqlite>::new("SELECT COUNT(*)");
    count_query.push(FROM_AND_JOIN);
    push_filters(&mut count_query, request);
    let total_count: i64 = count_query
        .build_query_scalar()
        .fetch_one(&mut *transaction)
        .await?;
    let total_count = u32::try_from(total_count).map_err(|error| sqlx::Error::ColumnDecode {
        index: "COUNT(*)".to_owned(),
        source: error.into(),
    })?;

    let mut items_query = QueryBuilder::<Sqlite>::new(SELECT_COLUMNS);
    items_query.push(FROM_AND_JOIN);
    push_filters(&mut items_query, request);
    match request.sort {
        LibrarySort::Title => items_query.push(" ORDER BY g.title COLLATE NOCASE ASC, le.id ASC"),
        LibrarySort::DateAdded => items_query.push(" ORDER BY le.added_at DESC, le.id DESC"),
    };
    items_query
        .push(" LIMIT ")
        .push_bind(i64::from(request.limit))
        .push(" OFFSET ")
        .push_bind(i64::from(request.offset));
    let rows = items_query
        .build_query_as::<LibraryItemRow>()
        .fetch_all(&mut *transaction)
        .await?;
    transaction.commit().await?;

    let items = rows
        .into_iter()
        .map(TryInto::try_into)
        .collect::<Result<Vec<_>, _>>()?;

    Ok(LibraryPage {
        items,
        total_count,
        limit: request.limit,
        offset: request.offset,
    })
}

pub async fn remove(pool: &SqlitePool, id: i64) -> Result<bool, sqlx::Error> {
    let result = query("DELETE FROM library_entries WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;

    Ok(result.rows_affected() == 1)
}
