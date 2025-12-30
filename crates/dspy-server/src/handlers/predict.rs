use crate::AppState;
use axum::{
    extract::State,
    response::{
        sse::{Event, KeepAlive},
        IntoResponse, Sse,
    },
    Json,
};
use futures::StreamExt;
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
pub struct PredictRequest {
    pub input: String, // Or 'prompt'
    #[serde(default)]
    pub stream: bool,
}

pub async fn handle_predict(
    State(state): State<AppState>,
    Json(payload): Json<PredictRequest>,
) -> impl IntoResponse {
    if payload.stream {
        // Clone the inner engine to transfer ownership to the stream
        let engine = (*state.engine).clone();
        let stream = engine.process_stream(payload.input);

        let sse_stream = stream.map(|result| -> Result<Event, axum::Error> {
            match result {
                Ok(chunk) => Event::default()
                    .json_data(chunk)
                    .map_err(|e| axum::Error::new(e)),
                Err(e) => Ok(Event::default().event("error").data(e.to_string())),
            }
        });

        Sse::new(sse_stream)
            .keep_alive(KeepAlive::default())
            .into_response()
    } else {
        // Non-streaming fallback (todo)
        // For now, we reuse the stream or just error
        let res = state.engine.process(&payload.input).await;
        match res {
            Ok(text) => Json(json!({"result": text})).into_response(),
            Err(e) => Json(json!({"error": e.to_string()})).into_response(),
        }
    }
}
