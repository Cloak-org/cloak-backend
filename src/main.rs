use axum::{
    routing::{get, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use tower_http::cors::CorsLayer;

#[tokio::main]
async fn main() {
    // Initialize tracing
    tracing_subscriber::fmt::init();

    // Define routes
    let app = Router::new()
        .route("/health", get(health_check))
        .route("/relay", post(relay_transaction))
        .layer(CorsLayer::permissive());

    // Run server
    let addr = SocketAddr::from(([127, 0, 0, 1], 8080));
    tracing::info!("Cloak Backend listening on {}", addr);
    
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn health_check() -> &'static str {
    "Cloak Backend is operational"
}

#[derive(Deserialize)]
struct RelayRequest {
    proof: String,
    nullifier_hash: String,
    recipient: String,
}

#[derive(Serialize)]
struct RelayResponse {
    tx_hash: String,
    status: String,
}

async fn relay_transaction(
    Json(payload): Json<RelayRequest>,
) -> Json<RelayResponse> {
    // 1. Validate proof locally
    // 2. Submit transaction to Stellar Horizon/RPC
    // 3. Return transaction hash
    
    Json(RelayResponse {
        tx_hash: "mock_stellar_tx_hash".to_string(),
        status: "submitted".to_string(),
    })
}
