use std::{env, time::Duration};

#[derive(Clone, Debug)]
pub struct Config {
    pub host: String,    
    pub port: u16,
    pub openai_api_key: String,
    pub openai_base_url: String,
    pub openai_model: String,
    pub openai_timeout: Duration,
    pub max_input_chars: usize,
    pub default_max_words: usize,
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let host = env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string());

        let port = env::var("PORT")
            .ok()
            .and_then(|s| s.parse::<u16>().ok())
            .unwrap_or(3000);

        let openai_api_key = env::var("OPENAI_API_KEY")
            .map_err(|_| "OPENAI_API_KEY is required".to_string())?;

        let openai_base_url = env::var("OPENAI_BASE_URL")
            .unwrap_or_else(|_| "https://api.openai.com".to_string());

        let openai_model = env::var("OPENAI_MODEL").unwrap_or_else(|_| "gpt-4o-mini".to_string());

        let timeout_secs = env::var("OPENAI_TIMEOUT_SECS")
            .ok()
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(15);

        let max_input_chars = env::var("MAX_INPUT_CHARS")
            .ok()
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(50_000);

        let default_max_words = env::var("DEFAULT_MAX_WORDS")
            .ok()
            .and_then(|s| s.parse::<usize>().ok())
            .unwrap_or(140);

        Ok(Self {
            host,
            port,
            openai_api_key,
            openai_base_url,
            openai_model,
            openai_timeout: Duration::from_secs(timeout_secs),
            max_input_chars,
            default_max_words,
        })
    }
}
