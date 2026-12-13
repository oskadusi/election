use crate::models::{Candidate, ElectionSetting};

pub struct AppCache {
    pub settings: ElectionSetting,
    pub candidates: Vec<Candidate>,
}

impl AppCache {
    pub async fn load(pool: &sqlx::SqlitePool) -> Result<Self, sqlx::Error> {
        let settings = sqlx::query_as::<_, ElectionSetting>(
            "SELECT id, status, start_at, end_at, updated_at, publish_results FROM election_settings WHERE id = 1",
        )
        .fetch_one(pool)
        .await?;

        
        let candidates: Vec<Candidate> = sqlx::query_as::<_, Candidate>(
        "SELECT id, number, leader, co_leader, photo_url, tagline, vision, mission, created_at FROM candidates ORDER BY number ASC",
        )
        .fetch_all(pool)
        .await?;

        Ok(Self { settings, candidates})
    }
}