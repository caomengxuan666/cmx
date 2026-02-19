use axum::{extract::State, http::StatusCode, response::Json};
use serde::{Deserialize, Serialize};
use tracing::{error, info};

use crate::AppState;

#[derive(Debug, Deserialize)]
pub struct GenerateRequest {
    pub query: String,
    #[serde(default = "default_shell")]
    pub shell: String,
    #[serde(default = "default_num_suggestions")]
    pub num_suggestions: usize,
}

fn default_shell() -> String {
    "bash".to_string()
}

fn default_num_suggestions() -> usize {
    1
}

#[derive(Debug, Serialize)]
pub struct CommandResult {
    pub response: String,
    pub command: String,
    pub shell: String,
    pub risk_level: String,
}

#[derive(Debug, Serialize)]
pub struct GenerateResponse {
    pub success: bool,
    pub result: Option<Vec<CommandResult>>,
    pub error: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: String,
    pub version: String,
}

pub async fn health_check() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "healthy".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}

pub async fn generate_command(
    State(state): State<AppState>,
    Json(req): Json<GenerateRequest>,
) -> Result<Json<GenerateResponse>, StatusCode> {
    info!("Received request: {}", req.query);

    let mut results = Vec::new();

    // Generate multiple suggestions (currently just simple repeated calls)
    for i in 0..req.num_suggestions {
        match state.model.generate(&req.query) {
            Some(ref json_str) => {
                if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(json_str) {
                    let response = parsed
                        .get("response")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();

                    let command = parsed
                        .get("command")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();

                    let shell = parsed
                        .get("shell")
                        .and_then(|v| v.as_str())
                        .unwrap_or(&req.shell)
                        .to_string();

                    let risk_level = parsed
                        .get("risk_level")
                        .and_then(|v| v.as_str())
                        .unwrap_or("unknown")
                        .to_string();

                    results.push(CommandResult {
                        response: if results.is_empty() {
                            response
                        } else {
                            format!("Suggestion #{}: {}", i + 1, response)
                        },
                        command,
                        shell,
                        risk_level,
                    });
                } else {
                    error!("Failed to parse model output as JSON");
                    return Err(StatusCode::INTERNAL_SERVER_ERROR);
                }
            }
            None => {
                error!("Model generation failed");
                return Err(StatusCode::INTERNAL_SERVER_ERROR);
            }
        }
    }

    Ok(Json(GenerateResponse {
        success: true,
        result: Some(results),
        error: None,
    }))
}
