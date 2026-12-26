use axum::{Router, routing::get, serve::Listener};
use tower_http::services::ServeDir;

async fn health() -> &'static str {
    "ok"
}

#[tokio::main]
async fn main() {
    let app = Router::new()
    .route("/api/health", get(health))
    .fallback_service(ServeDir::new("../frontend"));

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("listening on http://localhost:3000");
    axum::serve(listener, app).await.unwrap();
}
