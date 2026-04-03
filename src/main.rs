mod db;
mod handlers;
mod models;

use axum::{
    routing::{delete, get},
    Router,
};
use std::sync::Arc;
use tower_http::{cors::CorsLayer, services::ServeDir};

use db::Database;
use handlers::{create_message, delete_all_messages, delete_message, get_messages};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let database_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite:///tmp/lan-share.db".to_string());
    
    println!("Using database: {}", database_url);
    
    let db = Arc::new(Database::new(&database_url).await?);

    let app = Router::new()
        .route("/api/messages", get(get_messages).post(create_message))
        .route("/api/messages/:id", delete(delete_message))
        .route("/api/messages", delete(delete_all_messages))
        .nest_service("/", ServeDir::new("static"))
        .layer(CorsLayer::permissive())
        .with_state(db);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;
    println!("🚀 Server running on http://0.0.0.0:3000");
    println!("📱 Access from other devices on your network using your local IP");
    
    axum::serve(listener, app).await?;
    
    Ok(())
}