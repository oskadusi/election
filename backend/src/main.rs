mod db;

use axum::{Json, Router, extract::State, http::StatusCode, routing::get};
use sqlx::SqlitePool;

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    println!("Server starting...");

    let database_url = std::env::var("DATABASE_URL")?;
    let pool = db::init_db(&database_url)
        .await
        .expect("failed initiating database");
    let state = AppState { pool };
    let app = Router::new()
        .route("/health", get(health_check))
        .with_state(state);
    println!("database ready");

    let port = std::env::var("PORT")?;
    let adr = format!("0.0.0.0:{}", port);
    let listener = tokio::net::TcpListener::bind(&adr).await?;

    axum::serve(listener, app).await?;
    Ok(())
}

async fn health_check(
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, StatusCode> {

    sqlx::query("SELECT 1").execute(&state.pool).await
    .map_err(|_|StatusCode::INTERNAL_SERVER_ERROR)?;

    Ok(Json(
        serde_json::json!({ "status": "ok", "database": "connected"})
    ))
}