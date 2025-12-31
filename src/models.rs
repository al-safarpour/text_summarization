use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SummaryStyle {
    Bullet,
    Paragraph,
}

#[derive(Debug, Deserialize)]
pub struct SummarizeRequest {
    pub document: String,
    pub style: SummaryStyle,
    #[serde(default)]
    pub max_words: Option<usize>,
}

#[derive(Debug, Serialize)]
pub struct SummarizeResponse {
    pub summary: String,
    pub style: SummaryStyle,
    pub model: String,
}

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
}