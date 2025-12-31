mod config;
mod error;
mod models;
mod openai;
mod routes;

use axum::Router;
use config::Config;
use routes::{AppState};
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "permus_summarizer=debug,tower_http=info".into()),
        )
        .init();

    let cfg = match Config::from_env() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Configuration error: {e}");
            std::process::exit(1);
        }
    };

    let openai = match openai::OpenAiClient::new(cfg.clone()) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Startup error: {e}");
            std::process::exit(1);
        }
    };

    let state = AppState { cfg: cfg.clone(), openai };

    let app: Router = routes::router(state)
        .layer(TraceLayer::new_for_http());

    let addr = format!("{}:{}", cfg.host, cfg.port);

    let listener = tokio::net::TcpListener::bind(&addr).await.unwrap();
    tracing::info!("listening on http://{addr}");

    axum::serve(listener, app).await.unwrap();
}
