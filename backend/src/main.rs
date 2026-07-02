use axum::{routing::post, Router};
use sea_orm::DatabaseConnection;
use std::net::SocketAddr;

mod entities;
mod handlers;

/// Shared application state threaded through every Axum handler via
/// [`axum::extract::State`].
#[derive(Clone)]
pub struct AppState {
    pub db: DatabaseConnection,
}

/// Build the application router. Accepts a [`DatabaseConnection`] so this
/// function can also be called from integration tests with an in-memory DB.
pub fn build_router(db: DatabaseConnection) -> Router {
    Router::new()
        .route(
            "/api/progress/sync",
            post(handlers::progress_handler::sync_progress),
        )
        .route("/", axum::routing::get(|| async { "Hello, Crossword!" }))
        .with_state(db)
}

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    // Load environment variables
    if let Err(e) = dotenvy::dotenv() {
        tracing::warn!("Could not load .env file: {}. Falling back to system env.", e);
    }

    // 1. Fetch the Database URL
    let db_url = std::env::var("DATABASE_URL")
        .expect("❌ Environment validation failed: DATABASE_URL must be set");

    // 2. Establish and test the DB connection
    let db: DatabaseConnection = match sea_orm::Database::connect(&db_url).await {
        Ok(connection) => {
            println!("🚀 Database connection successful!");
            connection
        }
        Err(err) => {
            panic!("❌ Failed to connect to the database! Error details: {:?}", err);
        }
    };

    let app = build_router(db);

    let port_str = std::env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let port: u16 = port_str
        .parse()
        .expect("❌ PORT environment variable must be a valid number (e.g., 3000)");

    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    tracing::info!("📡 Axum server listening on {}", addr);

    // 5. Start the HTTP server
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    
    // Pass the updated tracing-powered shutdown signal handler to axum
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .unwrap();

    // Final clean log entry as the process exits the main thread loop safely
    tracing::info!("👋 Crossword toolkit backend cleanly terminated. All connection pools drained.");
}

/// Helper function that listens for termination signals from the OS using tracing
async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {
            // Logged when a user hits Ctrl+C in their terminal locally
            tracing::warn!("🛑 Ctrl+C signal intercepted! Initiating graceful application shutdown pool cleanup...");
        },
        _ = terminate => {
            // Logged when your cloud hosting service sends an automated SIGTERM container exit signal
            tracing::warn!("⚙️ SIGTERM signal received from OS! Gracefully stopping active workers...");
        },
    }
}