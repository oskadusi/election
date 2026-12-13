use crate::AppState;
use axum::{Json, extract::State, http::StatusCode};

use crate::models::{Candidate, ElectionSetting};

pub async fn health_check(
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, StatusCode> {
    sqlx::query("SELECT 1")
        .execute(&state.pool)
        .await
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(
        serde_json::json!({ "status": "ok", "database": "connected"}),
    ))
}
pub async fn election_settings_check(
    State(state): State<AppState>,
) -> Result<Json<ElectionSetting>, StatusCode> {

    let cache = state.cache.read().await;

    // let settings = sqlx::query_as::<_, ElectionSetting>(
    //     "SELECT id, status, start_at, end_at, updated_at, publish_results FROM election_settings WHERE id = 1",
    // )
    // .fetch_one(&state.pool)
    // .await
    // .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(cache.settings.clone()))
}
pub async fn candidates_check(
    State(state): State<AppState>,
) -> Result<Json<Vec<Candidate>>, StatusCode> {



    let cache = state.cache.read().await;
    // let candidates: Vec<Candidate> = sqlx::query_as::<_, Candidate>(
    //     "SELECT id, number, leader, co_leader, photo_url, tagline, vision, mission, created_at FROM candidates ORDER BY number ASC",
    // )
    // .fetch_all(&state.pool)
    // .await
    // .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(cache.candidates.clone()))
}
