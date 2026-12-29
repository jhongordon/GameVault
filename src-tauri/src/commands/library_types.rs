use serde::{Deserialize, Serialize};
use specta::Type;

use crate::domain::library_entry::{LibrarySort, LibraryStatus, OwnershipStatus};

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CreateGameRequest {
    pub title: String,
    pub platform: Option<String>,
    pub edition: Option<String>,
    pub developer: Option<String>,
    pub publisher: Option<String>,
    pub release_date: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct CreateLibraryEntryRequest {
    pub game: CreateGameRequest,
    #[specta(type = Option<OwnershipStatus>)]
    pub ownership_status: Option<String>,
    #[specta(type = Option<LibraryStatus>)]
    pub status: Option<String>,
    pub is_wishlisted: Option<bool>,
    pub rating: Option<i32>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct UpdateLibraryEntryRequest {
    pub id: String,
    pub game: CreateGameRequest,
    #[specta(type = OwnershipStatus)]
    pub ownership_status: String,
    #[specta(type = LibraryStatus)]
    pub status: String,
    pub is_wishlisted: bool,
    pub rating: Option<i32>,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LibraryListRequest {
    pub search: Option<String>,
    #[specta(type = Option<LibraryStatus>)]
    pub status: Option<String>,
    #[specta(type = Option<OwnershipStatus>)]
    pub ownership_status: Option<String>,
    pub is_wishlisted: Option<bool>,
    #[specta(type = LibrarySort)]
    pub sort: String,
    pub limit: u32,
    pub offset: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct RemoveLibraryEntryRequest {
    pub id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LibraryItemDto {
    pub id: String,
    pub game_id: String,
    pub title: String,
    pub platform: Option<String>,
    pub edition: Option<String>,
    pub developer: Option<String>,
    pub publisher: Option<String>,
    pub release_date: Option<String>,
    pub description: Option<String>,
    pub ownership_status: OwnershipStatus,
    pub status: LibraryStatus,
    pub is_wishlisted: bool,
    pub rating: Option<i32>,
    pub notes: Option<String>,
    pub added_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct LibraryListResponse {
    pub items: Vec<LibraryItemDto>,
    pub total_count: u32,
    pub limit: u32,
    pub offset: u32,
}
