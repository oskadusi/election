mod db;



#[tokio::main] async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    println!("Server starting...");

    let database_url = std::env::var("DATABASE_URL")?;
    db::init_db(&database_url).await.expect("failed initiating database");
    println!("database ready");

    Ok(())
}
