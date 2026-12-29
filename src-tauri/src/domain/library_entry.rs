use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum OwnershipStatus {
    Unknown,
    Owned,
    NotOwned,
}

impl Default for OwnershipStatus {
    fn default() -> Self {
        Self::Unknown
    }
}

impl OwnershipStatus {
    pub const fn as_db_str(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Owned => "owned",
            Self::NotOwned => "not_owned",
        }
    }

    pub fn from_db_str(value: &str) -> Option<Self> {
        match value {
            "unknown" => Some(Self::Unknown),
            "owned" => Some(Self::Owned),
            "not_owned" => Some(Self::NotOwned),
            _ => None,
        }
    }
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

impl Default for LibraryStatus {
    fn default() -> Self {
        Self::Backlog
    }
}

impl LibraryStatus {
    pub const fn as_db_str(self) -> &'static str {
        match self {
            Self::Backlog => "backlog",
            Self::Playing => "playing",
            Self::OnHold => "on_hold",
            Self::Completed => "completed",
            Self::Dropped => "dropped",
        }
    }

    pub fn from_db_str(value: &str) -> Option<Self> {
        match value {
            "backlog" => Some(Self::Backlog),
            "playing" => Some(Self::Playing),
            "on_hold" => Some(Self::OnHold),
            "completed" => Some(Self::Completed),
            "dropped" => Some(Self::Dropped),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "snake_case")]
pub enum LibrarySort {
    Title,
    DateAdded,
}

impl LibrarySort {
    pub fn from_db_str(value: &str) -> Option<Self> {
        match value {
            "title" => Some(Self::Title),
            "date_added" => Some(Self::DateAdded),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct LibraryEntryFields {
    pub ownership_status: OwnershipStatus,
    pub status: LibraryStatus,
    pub is_wishlisted: bool,
    pub rating: Option<i32>,
    pub notes: Option<String>,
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

#[derive(Debug, Clone)]
pub struct LibraryItem {
    pub id: i64,
    pub game_id: i64,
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

#[derive(Debug, Clone)]
pub struct LibraryPage {
    pub items: Vec<LibraryItem>,
    pub total_count: u32,
    pub limit: u32,
    pub offset: u32,
}

#[derive(Debug, Clone)]
pub struct LibraryQuery {
    pub search: Option<String>,
    pub status: Option<LibraryStatus>,
    pub ownership_status: Option<OwnershipStatus>,
    pub is_wishlisted: Option<bool>,
    pub sort: LibrarySort,
    pub limit: u32,
    pub offset: u32,
}
