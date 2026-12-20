mod db;
mod models;
mod routes;
mod seed;
mod cache;
mod error;
mod auth;

use std::sync::Arc;

use tokio::sync::RwLock;
use axum::{Router, routing::{get, post}};
use axum::http::{HeaderValue, Method, header};
use sqlx::SqlitePool;
use tower_http::cors::CorsLayer;


use crate::routes::{
    candidates_check, 
    election_settings_check, 
    health_check, 
    voter_login, 
    voter_me,
    submit_vote,
};
use crate::cache::AppCache;

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub cache: Arc<RwLock<AppCache>>,
    pub jwt_voter_secret: String,
    pub jwt_admin_secret: String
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

    let cache_data = AppCache::load(&pool).await?;
    let cache = Arc::new(RwLock::new(cache_data));
    let jwt_voter_secret = std::env::var("JWT_VOTER_SECRET")?;
    let jwt_admin_secret = std::env::var("JWT_ADMIN_SECRET")?;
    let state = AppState{pool, cache, jwt_admin_secret, jwt_voter_secret};

    

    let frontend_origin = std::env::var("FRONTEND_ORIGIN")?;
    let cors = CorsLayer::new()
        .allow_origin(frontend_origin.parse::<HeaderValue>()?)
        .allow_methods([Method::GET, Method::POST, Method::PUT, Method::DELETE])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE]);

    let app = Router::new()
        .route("/health", get(health_check))
        .route("/api/candidates", get(candidates_check))
        .route("/api/settings", get(election_settings_check))
        .route("/api/auth/login", post(voter_login))
        .route("/api/voter/me", get(voter_me))
        .route("/api/vote", post(submit_vote))
        .with_state(state)
        .layer(cors);


    let port = std::env::var("PORT")?;
    let adr = format!("0.0.0.0:{}", port);
    let listener = tokio::net::TcpListener::bind(&adr).await?;
    println!("server is listening...");

    axum::serve(listener, app).await?;
    Ok(())
}
