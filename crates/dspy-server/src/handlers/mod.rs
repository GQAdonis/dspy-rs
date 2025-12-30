use crate::AppState;
use axum::{
    routing::{get, post},
    Router,
};

mod mcp;
mod predict;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/health", get(|| async { "OK" }))
        .route("/v1/predict", post(predict::handle_predict))
        .route("/mcp", get(mcp::handle_list_tools))
}
