mod db;
mod handlers;
mod models;

use axum::{
    routing::{delete, get},
    Router,
};
use std::net::SocketAddr;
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

    let local_ips = get_local_ips();
    let bind_addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    let listener = tokio::net::TcpListener::bind(bind_addr).await?;
    
    println!("\n🚀 Server running!");
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("Local:    http://localhost:3000");
    
    for ip in &local_ips {
        println!("Network:  http://{}:3000", ip);
    }
    
    if local_ips.is_empty() {
        println!("Network:  (Unable to detect LAN IP)");
    }
    
    println!("━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━");
    println!("\n📱 同一局域网内的设备可以使用 Network 地址访问");
    println!("\nPress Ctrl+C to stop the server\n");
    
    axum::serve(listener, app).await?;
    
    Ok(())
}

fn get_local_ips() -> Vec<String> {
    use std::net::IpAddr;
    
    let mut ips = Vec::new();
    
    if let Ok(ip) = local_ip_address::local_ip() {
        if let IpAddr::V4(ipv4) = ip {
            if !ipv4.is_loopback() {
                ips.push(ipv4.to_string());
            }
        }
    }
    
    if ips.is_empty() {
        if let Ok(interfaces) = local_ip_address::list_afinet_netifas() {
            for (_, ip) in interfaces {
                if let IpAddr::V4(ipv4) = ip {
                    let is_valid = !ipv4.is_loopback() 
                        && !ipv4.is_link_local() 
                        && !ipv4.is_multicast() 
                        && !ipv4.is_broadcast();
                    if is_valid {
                        let ip_str = ipv4.to_string();
                        if !ips.contains(&ip_str) {
                            ips.push(ip_str);
                        }
                    }
                }
            }
        }
    }
    
    ips
}