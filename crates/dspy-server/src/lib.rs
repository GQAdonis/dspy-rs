use axum::Router;
use dspy::pmpo::engine::PmpoEngine;
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::net::TcpListener;

pub mod handlers;

#[derive(Clone)]
pub struct AppState {
    pub engine: Arc<PmpoEngine>,
}

pub async fn run_server(port: u16) -> Result<(), Box<dyn std::error::Error>> {
    let engine = Arc::new(PmpoEngine::new());
    let state = AppState { engine };

    let app = Router::new().merge(handlers::routes()).with_state(state);

    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    println!("Listening on {}", addr);

    let listener = TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
