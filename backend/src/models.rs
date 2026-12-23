use serde::{Deserialize, Serialize};
use sqlx::prelude::FromRow;

// =============== election settings ==============
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, sqlx::Type)]
#[sqlx(rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum ElectionSetatus {
    Draft,
    Open,
    Paused,
    Closed,
}
#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
pub struct ElectionSetting {
    pub id: i64,
    pub status: ElectionSetatus,
    pub start_at: Option<String>,
    pub end_at: Option<String>,
    pub updated_at: String,
    pub publish_results: bool,
}
#[derive(Deserialize)]
pub struct UpdateElectionSettingsRequest {
    pub status: String,
    pub start_at: Option<String>,
    pub end_at: Option<String>,
    pub publish_results: bool,
}

// candidate struct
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

// =========== row struct ==========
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
#[derive(PartialEq, Debug, Clone, sqlx::FromRow)]
pub struct AdminRow {
    pub id: i64,
    pub username: String,
    pub password_hash: String,
    pub failed_attempts: i64,
    pub locked_until: Option<String>,
    pub created_at: String,
}

// ===================== login struct ==================
#[derive(Deserialize)]
pub struct VoterLoginRequest {
    pub nis: String,
    pub birthday: String,
}
#[derive(Deserialize)]
pub struct AdminLoginRequest {
    pub username: String,
    pub password: String,
}

// =================== public struct =====================
#[derive(Serialize, sqlx::FromRow)]
pub struct VoterPublic {
    pub name: String,
    pub class_name: String,
    pub has_voted: bool,
    pub voted_at: Option<String>,
}
#[derive(Serialize, sqlx::FromRow)]
pub struct AdminPublic {
    pub username: String,
}

// ================= login response ================
#[derive(Serialize)]
pub struct VoterLoginResponse {
    pub token: String,
    pub voter: VoterPublic,
}
#[derive(Serialize)]
pub struct AdminLoginResponse {
    pub token: String,
    pub admin: AdminPublic,
}

// =================== vote post ================
#[derive(Deserialize)]
pub struct VoterRequest {
    pub candidate_id: i64,
}
#[derive(Serialize)]
pub struct VoterResponse {
    pub status: String,
    pub voted_at: String,
}

// =================== results ===================
#[derive(Serialize, FromRow)]
pub struct CandidateResult {
    pub candidate_id: i64,
    pub number: i64,
    pub leader: String,
    pub co_leader: String,
    pub votes_count: i64,
}

#[derive(Serialize)]
pub struct ResultResponse {
    pub total_votes: i64,
    pub results: Vec<CandidateResult>
}

// =========== log admin audit ===============
// pub struct AuditLog {
//     id: i64,
//     admin_id: i64,
//     action: String,
//     detail: Option<String>,
//     created_at: String,
// }