use sqlx::SqlitePool;
use tauri::State;

use crate::commands::library_types::{
    CreateGameRequest, CreateLibraryEntryRequest, LibraryItemDto, LibraryListRequest,
    LibraryListResponse, RemoveLibraryEntryRequest, UpdateLibraryEntryRequest,
};
use crate::domain::game::GameMetadata;
use crate::domain::library_entry::{
    LibraryEntryFields, LibraryItem, LibraryPage, LibraryQuery, LibrarySort, LibraryStatus,
    OwnershipStatus,
};
use crate::errors::IpcError;
use crate::services::library;

fn parse_status(value: &str) -> Result<LibraryStatus, IpcError> {
    LibraryStatus::from_db_str(value)
        .ok_or_else(|| IpcError::validation("Progress status is invalid."))
}

fn parse_ownership_status(value: &str) -> Result<OwnershipStatus, IpcError> {
    OwnershipStatus::from_db_str(value)
        .ok_or_else(|| IpcError::validation("Ownership status is invalid."))
}

fn to_game_metadata(game: CreateGameRequest) -> GameMetadata {
    GameMetadata {
        title: game.title,
        platform: game.platform,
        edition: game.edition,
        developer: game.developer,
        publisher: game.publisher,
        release_date: game.release_date,
        description: game.description,
    }
}

fn to_entry_fields(
    ownership_status: Option<String>,
    status: Option<String>,
    is_wishlisted: Option<bool>,
    rating: Option<i32>,
    notes: Option<String>,
) -> Result<LibraryEntryFields, IpcError> {
    Ok(LibraryEntryFields {
        ownership_status: ownership_status
            .as_deref()
            .map(parse_ownership_status)
            .transpose()?
            .unwrap_or_default(),
        status: status
            .as_deref()
            .map(parse_status)
            .transpose()?
            .unwrap_or_default(),
        is_wishlisted: is_wishlisted.unwrap_or(false),
        rating,
        notes,
    })
}

fn to_item_dto(item: LibraryItem) -> LibraryItemDto {
    LibraryItemDto {
        id: item.id.to_string(),
        game_id: item.game_id.to_string(),
        title: item.title,
        platform: item.platform,
        edition: item.edition,
        developer: item.developer,
        publisher: item.publisher,
        release_date: item.release_date,
        description: item.description,
        ownership_status: item.ownership_status,
        status: item.status,
        is_wishlisted: item.is_wishlisted,
        rating: item.rating,
        notes: item.notes,
        added_at: item.added_at,
        updated_at: item.updated_at,
    }
}

fn to_list_dto(page: LibraryPage) -> LibraryListResponse {
    LibraryListResponse {
        items: page.items.into_iter().map(to_item_dto).collect(),
        total_count: page.total_count,
        limit: page.limit,
        offset: page.offset,
    }
}

fn to_library_query(request: LibraryListRequest) -> Result<LibraryQuery, IpcError> {
    Ok(LibraryQuery {
        search: request.search,
        status: request.status.as_deref().map(parse_status).transpose()?,
        ownership_status: request
            .ownership_status
            .as_deref()
            .map(parse_ownership_status)
            .transpose()?,
        is_wishlisted: request.is_wishlisted,
        sort: LibrarySort::from_db_str(&request.sort)
            .ok_or_else(|| IpcError::validation("Sort order is invalid."))?,
        limit: request.limit,
        offset: request.offset,
    })
}

#[tauri::command]
pub async fn library_list(
    pool: State<'_, SqlitePool>,
    request: LibraryListRequest,
) -> Result<LibraryListResponse, IpcError> {
    let query = to_library_query(request)?;
    library::list(&pool, query).await.map(to_list_dto)
}

#[tauri::command]
pub async fn library_add_manual(
    pool: State<'_, SqlitePool>,
    request: CreateLibraryEntryRequest,
) -> Result<LibraryItemDto, IpcError> {
    let game = to_game_metadata(request.game);
    let fields = to_entry_fields(
        request.ownership_status,
        request.status,
        request.is_wishlisted,
        request.rating,
        request.notes,
    )?;
    library::add_manual(&pool, game, fields)
        .await
        .map(to_item_dto)
}

#[tauri::command]
pub async fn library_update(
    pool: State<'_, SqlitePool>,
    request: UpdateLibraryEntryRequest,
) -> Result<LibraryItemDto, IpcError> {
    let game = to_game_metadata(request.game);
    let fields = to_entry_fields(
        Some(request.ownership_status),
        Some(request.status),
        Some(request.is_wishlisted),
        request.rating,
        request.notes,
    )?;
    library::update(&pool, &request.id, game, fields)
        .await
        .map(to_item_dto)
}

#[tauri::command]
pub async fn library_remove(
    pool: State<'_, SqlitePool>,
    request: RemoveLibraryEntryRequest,
) -> Result<(), IpcError> {
    library::remove(&pool, &request.id).await
}

#[cfg(test)]
mod tests {
    use super::to_library_query;
    use crate::commands::library_types::LibraryListRequest;

    fn request(sort: &str) -> LibraryListRequest {
        LibraryListRequest {
            search: None,
            status: None,
            ownership_status: None,
            is_wishlisted: None,
            sort: sort.to_owned(),
            limit: 50,
            offset: 0,
        }
    }

    #[test]
    fn rejects_unknown_sort_and_enum_values_at_the_ipc_boundary() {
        let sort_error =
            to_library_query(request("random_sql")).expect_err("unknown sort must be rejected");
        assert_eq!(
            serde_json::to_value(sort_error).expect("error should serialize")["code"],
            "validation"
        );

        let mut invalid_status = request("title");
        invalid_status.status = Some("finished".to_owned());
        assert!(to_library_query(invalid_status).is_err());

        let mut invalid_ownership = request("title");
        invalid_ownership.ownership_status = Some("maybe".to_owned());
        assert!(to_library_query(invalid_ownership).is_err());
    }

    #[test]
    fn ipc_rating_dto_rejects_fractional_json_values() {
        let fractional = serde_json::from_str::<
            crate::commands::library_types::CreateLibraryEntryRequest,
        >(r#"{"game":{"title":"Fractional Rating"},"rating":4.5}"#);
        assert!(fractional.is_err());
    }
}
