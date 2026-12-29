#[derive(Debug, Clone)]
pub struct Game {
    pub id: i64,
    pub title: String,
    pub platform: Option<String>,
    pub edition: Option<String>,
    pub developer: Option<String>,
    pub publisher: Option<String>,
    pub release_date: Option<String>,
    pub description: Option<String>,
    pub cover_image_url: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone)]
pub struct GameMetadata {
    pub title: String,
    pub platform: Option<String>,
    pub edition: Option<String>,
    pub developer: Option<String>,
    pub publisher: Option<String>,
    pub release_date: Option<String>,
    pub description: Option<String>,
}
