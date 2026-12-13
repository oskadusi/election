mod db;
mod models;
mod routes;
mod seed;

use axum::{Router, routing::get};
use sqlx::SqlitePool;

use crate::routes::{candidates_check, election_settings_check, health_check};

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

    println!("database ready");

    if std::env::args().any(|arg| arg == "--seed") {
        seed::run(&pool).await?;
        return Ok(());
    }

    let state = AppState { pool };

    let app = Router::new()
        .route("/health", get(health_check))
        .route("/api/candidates", get(candidates_check))
        .route("/api/settings", get(election_settings_check))
        .with_state(state);

    let port = std::env::var("PORT")?;
    let adr = format!("0.0.0.0:{}", port);
    let listener = tokio::net::TcpListener::bind(&adr).await?;

    axum::serve(listener, app).await?;
    Ok(())
}
