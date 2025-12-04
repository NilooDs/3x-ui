use axum::{
    routing::get,
    Router,
    extract::State,
};
use std::net::SocketAddr;
use tower_http::services::ServeDir;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use sea_orm::DatabaseConnection;

mod database;
mod config;
mod web;

#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
}

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::new(
            std::env::var("RUST_LOG").unwrap_or_else(|_| "debug".into()),
        ))
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Initialize database
    let db = match database::init_db().await {
        Ok(db) => db,
        Err(e) => {
            tracing::error!("Failed to connect to database: {}", e);
            return;
        }
    };

    let state = AppState { db };

    // Get configuration
    let port = config::get_port();

    // Define the router
    let app = Router::new()
        .route("/", get(root))
        .route("/settings", get(web::controller::setting::get_all_settings))
        .nest_service("/assets", ServeDir::new("../web/assets"))
        .with_state(state);

    // Define the address to listen on
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("listening on {}", addr);

    // Start the server
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn root(State(_state): State<AppState>) -> &'static str {
    "Hello from x-ui rewritten in Rust!"
}
