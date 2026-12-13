use serde::Serialize;


#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct ElectionSetting {
    pub id: i64,
    pub status: String,
    pub start_at: Option<String>,
    pub end_at: Option<String>,
    pub updated_at: String,
    pub publish_results: bool,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct Candidate {
    pub id: i64,
    pub number: i64,
    pub leader: String,
    pub co_leader: String,
    pub photo_url: Option<String>,
    pub tagline: Option<String>,
    pub vision: Option<String>,
    pub mission: Option<String>,
    pub created_at: String,
}