use crate::{config::Config, error::ApiError, models::SummaryStyle};
use reqwest::Client;
use serde_json::{json, Value};
use tokio::time::timeout;

#[derive(Clone)]
pub struct OpenAiClient {
    http: Client,
    cfg: Config,
}

impl OpenAiClient {
    pub fn new(cfg: Config) -> Result<Self, ApiError> {
        let http = Client::builder()
            .timeout(cfg.openai_timeout)
            .build()
            .map_err(|e| ApiError::Misconfig(format!("failed to build HTTP client: {e}")))?;

        Ok(Self { http, cfg })
    }

    pub fn model(&self) -> &str {
        &self.cfg.openai_model
    }

    pub async fn summarize(
        &self,
        document: &str,
        style: SummaryStyle,
        max_words: usize,
    ) -> Result<String, ApiError> {
        let max_tokens = (max_words.saturating_mul(2) + 80).min(800);

        let style_instruction = match style {
            SummaryStyle::Bullet => "Produce a bullet-style summary with concise bullets.",
            SummaryStyle::Paragraph => "Produce a single concise paragraph summary.",
        };

        let system_prompt = format!(
            "You are a professional document summarization assistant.
Use ONLY the information present in the input text.
Do NOT add external facts or assumptions.
Follow the requested style exactly.
Keep the output under approximately {max_words} words."
        );

        let user_prompt = format!(
            "Style requirement: {style_instruction}
Target length: ~{max_words} words
Document:
{document}"
        );

        let body = json!({
            "model": self.cfg.openai_model,
            "messages": [
                { "role": "system", "content": system_prompt },
                { "role": "user", "content": user_prompt }
            ],
            "temperature": 0.2,
            "max_tokens": max_tokens
        });

        let url = format!(
            "{}/v1/chat/completions",
            self.cfg.openai_base_url.trim_end_matches('/')
        );

        let fut = async {
            let resp = self
                .http
                .post(url)
                .bearer_auth(&self.cfg.openai_api_key)
                .json(&body)
                .send()
                .await
                .map_err(|e| ApiError::Upstream(format!("request failed: {e}")))?;

            let status = resp.status();
            let text = resp
                .text()
                .await
                .map_err(|e| ApiError::Upstream(format!("failed reading response body: {e}")))?;

            if !status.is_success() {
                return Err(ApiError::Upstream(format!(
                    "OpenAI returned HTTP {status}: {text}"
                )));
            }

            let v: Value =
                serde_json::from_str(&text).map_err(|e| ApiError::Upstream(format!("{e}")))?;

            let summary = v["choices"][0]["message"]["content"]
                .as_str()
                .ok_or_else(|| ApiError::Upstream("missing summary text".to_string()))?
                .trim()
                .to_string();

            Ok(summary)
        };

        match timeout(self.cfg.openai_timeout, fut).await {
            Ok(r) => r,
            Err(_) => Err(ApiError::UpstreamTimeout),
        }
    }
}
