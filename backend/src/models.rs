use serde::Serialize;


#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
struct ElectionSetting {
    id: i64,
    status: String,
    start_at: Option<String>,
    end_at: Option<String>,
    updated_at: String,
    publish_result: bool,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
struct Candidate {
    id: i64,
    number: i64,
    leader: String,
    co_leader: String,
    photo_url: Option<String>,
    tagline: Option<String>,
    vision: Option<String>,
    mission: Option<String>,
    created_at: String,
}