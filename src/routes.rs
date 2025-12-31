use axum::{
    extract::State,
    routing::{get, post},
    Json, Router,
};

use crate::{
    config::Config,
    error::ApiError,
    models::{HealthResponse, SummarizeRequest, SummarizeResponse},
    openai::OpenAiClient,
};

#[derive(Clone)]
pub struct AppState {
    pub cfg: Config,
    pub openai: OpenAiClient,
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/summarize", post(summarize))
        .with_state(state)
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse { status: "ok" })
}

async fn summarize(
    State(state): State<AppState>,
    Json(req): Json<SummarizeRequest>,
) -> Result<Json<SummarizeResponse>, ApiError> {
    let doc = req.document.trim();
    if doc.is_empty() {
        return Err(ApiError::BadRequest("document must not be empty".to_string()));
    }
    if doc.chars().count() > state.cfg.max_input_chars {
        return Err(ApiError::BadRequest(format!(
            "document too large (max {} chars)",
            state.cfg.max_input_chars
        )));
    }

    let max_words = req.max_words.unwrap_or(state.cfg.default_max_words);
    if max_words < 30 || max_words > 1000 {
        return Err(ApiError::BadRequest(
            "max_words must be between 30 and 1000".to_string(),
        ));
    }

    let summary = state
        .openai
        .summarize(doc, req.style, max_words)
        .await?;

    Ok(Json(SummarizeResponse {
        summary,
        style: req.style,
        model: state.openai.model().to_string(),
    }))
}
