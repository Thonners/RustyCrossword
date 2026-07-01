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

/// Build the application router.  Accepts a [`DatabaseConnection`] so this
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

    // TODO: read DATABASE_URL from the environment and establish a real
    //       connection pool.  Placeholder until the DB bootstrap PR lands.
    //
    // let db_url = std::env::var("DATABASE_URL")
    //     .expect("DATABASE_URL must be set");
    // let db: DatabaseConnection = sea_orm::Database::connect(&db_url).await
    //     .expect("Failed to connect to database");

    // For now we use a disconnected mock connection so the binary compiles and
    // the health-check route is reachable without a live Postgres instance.
    let db: DatabaseConnection = sea_orm::DatabaseConnection::Disconnected;

    let app = build_router(db);

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    tracing::info!("listening on {}", addr);
    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
