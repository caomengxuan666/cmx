use axum::{
    extract::State,
    routing::{get, post},
    Router,
};
use cmx_core::{Model, SafetyChecker};
use std::net::SocketAddr;
use std::sync::Arc;
use tower_http::cors::CorsLayer;
use tracing::info;

use crate::handlers::{generate_command, health_check};

#[derive(Clone)]
pub struct AppState {
    pub model: Arc<Model>,
    pub safety_checker: Arc<SafetyChecker>,
}

pub struct HttpServer {
    model: Arc<Model>,
    safety_checker: SafetyChecker,
    host: String,
    port: u16,
}

impl HttpServer {
    pub fn new(model: Model, host: String, port: u16) -> Self {
        Self {
            model: Arc::new(model),
            safety_checker: SafetyChecker::new(),
            host,
            port,
        }
    }

    pub async fn run(self) -> anyhow::Result<()> {
        let state = AppState {
            model: self.model.clone(),
            safety_checker: Arc::new(self.safety_checker),
        };

        let app = Router::new()
            .route("/health", get(health_check))
            .route("/api/generate", post(generate_command))
            .layer(CorsLayer::permissive())
            .with_state(state);

        let addr = format!("{}:{}", self.host, self.port).parse::<SocketAddr>()?;

        info!("🌐 CMX HTTP Server starting on http://{}", addr);

        let listener = tokio::net::TcpListener::bind(addr).await?;
        axum::serve(listener, app).await?;

        Ok(())
    }
}
