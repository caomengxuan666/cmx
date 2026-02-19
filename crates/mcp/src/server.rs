use anyhow::Result;
use cmx_core::Model;
use serde_json::{json, Value};
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tracing::{error, info};

use crate::tools::{CommandGeneratorTool, GenerateCommandArgs};

#[derive(Clone)]
pub struct McpServerConfig {
    pub model: Arc<Model>,
}

pub struct McpServer;

impl McpServer {
    pub fn new_stdio() -> Self {
        Self
    }

    pub async fn run_stdio(config: McpServerConfig) -> Result<()> {
        info!("🔌 Starting MCP stdio server");

        let model = config.model;
        let tool = CommandGeneratorTool::definition();

        let mut stdin = BufReader::new(tokio::io::stdin());
        let mut stdout = tokio::io::stdout();
        let mut line = String::new();

        loop {
            line.clear();
            match stdin.read_line(&mut line).await {
                Ok(0) => break, // EOF
                Ok(_) => {
                    let trimmed = line.trim();
                    if trimmed.is_empty() {
                        continue;
                    }

                    if let Ok(req) = serde_json::from_str::<Value>(trimmed) {
                        let response = Self::handle_request(&model, &tool, req)?;
                        let response_str = serde_json::to_string(&response)?;
                        let _ = stdout.write_all(response_str.as_bytes()).await;
                        let _ = stdout.write_all(b"\n").await;
                        let _ = stdout.flush().await;
                    }
                }
                Err(e) => {
                    error!("Failed to read from stdin: {}", e);
                    break;
                }
            }
        }

        Ok(())
    }

    fn handle_request(model: &Model, tool: &Value, req: Value) -> Result<Value> {
        if let Some(method) = req.get("method").and_then(|m| m.as_str()) {
            match method {
                "tools/list" => Ok(json!({
                    "jsonrpc": "2.0",
                    "id": req.get("id"),
                    "result": {
                        "tools": [tool.clone()]
                    }
                })),
                "tools/call" => {
                    let params = req.get("params");
                    let name = params.and_then(|p| p.get("name")).and_then(|n| n.as_str());

                    match name {
                        Some("generate_command") => {
                            let args = params.and_then(|p| p.get("arguments"));
                            match args {
                                Some(args_val) => {
                                    match serde_json::from_value::<GenerateCommandArgs>(
                                        args_val.clone(),
                                    ) {
                                        Ok(parsed_args) => {
                                            match model.generate(&parsed_args.query) {
                                                Some(result) => Ok(json!({
                                                    "jsonrpc": "2.0",
                                                    "id": req.get("id"),
                                                    "result": {
                                                        "content": [{
                                                            "type": "text",
                                                            "text": result
                                                        }]
                                                    }
                                                })),
                                                None => Ok(json!({
                                                    "jsonrpc": "2.0",
                                                    "id": req.get("id"),
                                                    "error": {
                                                        "code": -32603,
                                                        "message": "Failed to generate command"
                                                    }
                                                })),
                                            }
                                        }
                                        Err(_) => Ok(json!({
                                            "jsonrpc": "2.0",
                                            "id": req.get("id"),
                                            "error": {
                                                "code": -32602,
                                                "message": "Invalid arguments"
                                            }
                                        })),
                                    }
                                }
                                None => Ok(json!({
                                    "jsonrpc": "2.0",
                                    "id": req.get("id"),
                                    "result": {
                                        "content": [{
                                            "type": "text",
                                            "text": "No arguments provided"
                                        }]
                                    }
                                })),
                            }
                        }
                        Some(_) => Ok(json!({
                            "jsonrpc": "2.0",
                            "id": req.get("id"),
                            "error": {
                                "code": -32601,
                                "message": "Tool not found"
                            }
                        })),
                        None => Ok(json!({
                            "jsonrpc": "2.0",
                            "id": req.get("id"),
                            "error": {
                                "code": -32602,
                                "message": "Invalid params"
                            }
                        })),
                    }
                }
                "initialize" => Ok(json!({
                    "jsonrpc": "2.0",
                    "id": req.get("id"),
                    "result": {
                        "protocolVersion": "2024-11-05",
                        "capabilities": {
                            "tools": {}
                        },
                        "serverInfo": {
                            "name": "cmx-mcp",
                            "version": "0.1.0"
                        }
                    }
                })),
                _ => Ok(json!({
                    "jsonrpc": "2.0",
                    "id": req.get("id"),
                    "error": {
                        "code": -32601,
                        "message": "Method not found"
                    }
                })),
            }
        } else {
            Ok(json!({
                "jsonrpc": "2.0",
                "id": req.get("id"),
                "error": {
                    "code": -32600,
                    "message": "Invalid request"
                }
            }))
        }
    }

    pub async fn run_http(config: McpServerConfig, _host: String, _port: u16) -> Result<()> {
        info!("🌐 MCP HTTP mode is not yet implemented. Use stdio mode for now.");
        info!("Run: cmx mcp stdio");
        Ok(())
    }
}
