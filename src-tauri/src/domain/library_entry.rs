use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum OwnershipStatus {
    Unknown,
    Owned,
    NotOwned,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum LibraryStatus {
    Backlog,
    Playing,
    OnHold,
    Completed,
    Dropped,
}

#[derive(Debug, Clone)]
pub struct LibraryEntry {
    pub id: i64,
    pub game_id: i64,
    pub is_wishlisted: bool,
    pub ownership_status: OwnershipStatus,
    pub status: LibraryStatus,
    pub rating: Option<i32>,
    pub notes: Option<String>,
    pub added_at: String,
    pub updated_at: String,
}
