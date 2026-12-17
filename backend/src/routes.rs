use crate::{AppState, auth::VoterAuth, error::AppError, models::{VoterLoginRequest, VoterLoginResponse, VoterPublic, VoterRow}};
use axum::{Json, extract::State};

use crate::models::{Candidate, ElectionSetting};
use crate::auth::{create_voter_token};

pub async fn health_check(
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, AppError> {
    sqlx::query("SELECT 1")
        .execute(&state.pool)
        .await?;

    Ok(Json(
        serde_json::json!({ "status": "ok", "database": "connected"}),
    ))
}
pub async fn election_settings_check(
    State(state): State<AppState>,
) -> Result<Json<ElectionSetting>, AppError> {

    let cache = state.cache.read().await;

    Ok(Json(cache.settings.clone()))
}
pub async fn candidates_check(
    State(state): State<AppState>,
) -> Result<Json<Vec<Candidate>>, AppError> {

    let cache = state.cache.read().await;

    Ok(Json(cache.candidates.clone()))
}

pub async fn voter_login(
    State(state): State<AppState>,
    Json(payload): Json<VoterLoginRequest>
) -> Result<Json<VoterLoginResponse>, AppError> {
    let nis = payload.nis.trim();
    let birthday = payload.birthday.trim();

    if nis.is_empty() || birthday.is_empty() {
        return Err(AppError::BadRequest("Bad Request".to_string()))
    }
    let voter = sqlx::query_as::<_, VoterRow>("SELECT * FROM voters WHERE nis = ?")
        .bind(nis)
        .fetch_optional(&state.pool)
        .await?
        .ok_or_else(|| AppError::Unauthorized("invalid NIS or birthday".to_string()))?;


    if let Some(lock_str) = &voter.locked_until
        && let Ok(locked_until) = chrono::DateTime::parse_from_rfc3339(lock_str)
        && chrono::Utc::now() < locked_until.to_utc() {
            return Err(AppError::TooManyRequests("Too Many Request. Please try again later".to_string()))
        }

    if voter.birthday != birthday {

        let attempts = voter.failed_attempts + 1;

        sqlx::query("UPDATE voters SET failed_attempts = ? WHERE id = ?")
                .bind(attempts)
                .bind(voter.id)
                .execute(&state.pool)
                .await?;

        if attempts >= 5 {
            let locked_until = Some((chrono::Utc::now() + chrono::Duration::minutes(15)).to_rfc3339());
            sqlx::query("UPDATE voters SET locked_until = ? WHERE id = ?")
                .bind(&locked_until)
                .bind(voter.id)
                .execute(&state.pool)
                .await?;
            return Err(AppError::TooManyRequests("Too Many Request. Please try again later".to_string()))
        }

        return Err(AppError::Unauthorized("invalid NIS or birthday".to_string()))
    }

    if voter.failed_attempts > 0 || voter.locked_until.is_some() {
        sqlx::query("UPDATE voters SET failed_attempts = 0, locked_until = NULL WHERE id = ?")
            .bind(voter.id)
            .execute(&state.pool)
            .await?;
    }

    let voter_public = VoterPublic {
        name: voter.name,
        class_name: voter.class_name,
        has_voted: voter.has_voted,
        voted_at: voter.voted_at
    };
    

    
    let token = create_voter_token(voter.id, &state.jwt_voter_secret)?;
    

    Ok(Json(VoterLoginResponse { token, voter: voter_public }))
}

pub async fn voter_me(
    State(state): State<AppState>,
    voter: VoterAuth
) -> Result<Json<VoterPublic>, AppError> {
    let voter_public = sqlx::query_as::<_, VoterPublic>("SELECT name, class_name, has_voted, voted_at FROM voters WHERE id = ?")
            .bind(voter.voter_id)
            .fetch_optional(&state.pool)
            .await?
            .ok_or_else(|| AppError::Unauthorized("hmpm".to_string()))?;


    Ok(Json(voter_public))
}