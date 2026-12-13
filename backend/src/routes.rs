use crate::AppState;
use axum::{Json, extract::State, http::StatusCode};

pub async fn health_check(
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, StatusCode> {

    sqlx::query("SELECT 1").execute(&state.pool).await
    .map_err(|_|StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(
        serde_json::json!({ "status": "ok", "database": "connected"})
    ))
}