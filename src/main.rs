use std::net::SocketAddr;
use std::sync::Arc;

use axum::{routing::*, Router};
use tokio;
use tower_http::cors::{Any, CorsLayer};

use crate::{handlers::*, types::AppState, webui::serve_webui};

mod handlers;
mod types;
mod webui;

#[tokio::main]
async fn main() {
    let state = Arc::new(AppState::new());

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let app = Router::new()
        .route("/", get(serve_webui))
        .route("/:topic", post(publish_handler))
        .route("/:topic/sse", get(sse_handler))
        .route("/:topic/json", get(json_handler))
        .route("/:topic/raw", get(raw_handler))
        .layer(cors)
        .with_state(state);

    let addr: SocketAddr = ([0, 0, 0, 0], 8080).into();
    println!("rsnt server listening on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}