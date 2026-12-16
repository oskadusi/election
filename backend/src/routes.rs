use crate::{AppState, error::AppError};
use axum::{Json, extract::State};

use crate::models::{Candidate, ElectionSetting};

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
