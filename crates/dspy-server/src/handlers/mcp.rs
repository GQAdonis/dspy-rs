use crate::AppState;
use axum::{extract::State, response::Json};
use serde_json::{json, Value};

pub async fn handle_list_tools(State(state): State<AppState>) -> Json<Value> {
    // Todo: Connect to dspy::mcp::McpClient
    // For now, return empty list
    Json(json!({
        "tools": [],
        "resources": []
    }))
}
