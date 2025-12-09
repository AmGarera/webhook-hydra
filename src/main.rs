mod handlers;
mod state;

use axum::{
    routing::{get, post},
    Router,
};
use std::net::SocketAddr;
use tower_http::services::ServeDir;

use handlers::{
    add_target, delete_target, get_targets, health_handler, update_target, webhook_handler,
};
use state::AppState;

#[tokio::main]
async fn main() {
    // Get port from environment or use default
    let port = std::env::var("PORT")
        .unwrap_or_else(|_| "8080".to_string())
        .parse::<u16>()
        .expect("PORT must be a valid number");

    // Initialize application state
    let state = AppState::new();

    // Load targets from environment if configured
    state.load_from_env().await;

    // Build router with all endpoints
    let app = Router::new()
        // Webhook endpoint
        .route("/webhook", post(webhook_handler))
        // Health check
        .route("/health", get(health_handler))
        // API endpoints for target management
        .route("/api/targets", get(get_targets))
        .route("/api/targets/add", post(add_target))
        .route("/api/targets/update", post(update_target))
        .route("/api/targets/delete", post(delete_target))
        // Serve static files
        .nest_service("/", ServeDir::new("static"))
        // Share state across all handlers
        .with_state(state);

    // Bind to all interfaces
    let addr = SocketAddr::from(([0, 0, 0, 0], port));

    println!("╔════════════════════════════════════════════════════════════╗");
    println!("║         Webhook Multiplexer Starting                      ║");
    println!("╚════════════════════════════════════════════════════════════╝");
    println!();
    println!("🚀 Server listening on: http://0.0.0.0:{}", port);
    println!("📡 Webhook endpoint:    http://localhost:{}/webhook", port);
    println!("🌐 Web GUI:             http://localhost:{}/", port);
    println!("❤️  Health check:        http://localhost:{}/health", port);
    println!();
    println!("Press Ctrl+C to stop");
    println!();

    // Start the server
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind to address");

    axum::serve(listener, app)
        .await
        .expect("Server failed to start");
}
