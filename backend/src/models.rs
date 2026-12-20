use serde::{Deserialize, Serialize};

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

#[derive(PartialEq, Debug, Clone, sqlx::FromRow)]
pub struct VoterRow {
    pub id: i64,
    pub nis: String,
    pub name: String,
    pub class_name: String,
    pub birthday: String,
    pub has_voted: bool,
    pub voted_at: Option<String>,
    pub failed_attempts: i64,
    pub locked_until: Option<String>,
    pub created_at: String,
}

#[derive(Deserialize)]
pub struct VoterLoginRequest {
    pub nis: String,
    pub birthday: String,
}


#[derive(Serialize, sqlx::FromRow)]
pub struct VoterPublic {
    pub name: String,
    pub class_name: String,
    pub has_voted: bool,
    pub voted_at: Option<String>,
}

#[derive(Serialize)]
pub struct VoterLoginResponse {
    pub token: String,
    pub voter: VoterPublic,
}

#[derive(Deserialize)]
pub struct VoterRequest {
    pub candidate_id: i64,
}

#[derive(Serialize)]
pub struct VoterResponse {
    pub status: String,
    pub voted_at: String,
}