use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;

use crate::Model;

#[derive(Debug, Serialize, Deserialize)]
pub struct ServerRequest {
    pub query: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ServerResponse {
    pub success: bool,
    pub result: Option<String>,
    pub error: Option<String>,
}

pub struct ModelServer {
    model: Arc<Model>,
    port: u16,
}

impl ModelServer {
    pub fn new(model: Model, port: u16) -> Self {
        Self {
            model: Arc::new(model),
            port,
        }
    }

    pub fn run(&self) -> std::io::Result<()> {
        let listener = TcpListener::bind(format!("127.0.0.1:{}", self.port))?;
        println!("🚀 CMX Server started on 127.0.0.1:{}", self.port);
        println!("📝 Model is loaded and ready (no reload needed)");
        println!("💡 Press Ctrl+C to stop the server\n");

        for stream in listener.incoming() {
            match stream {
                Ok(stream) => {
                    let model = Arc::clone(&self.model);
                    self.handle_client(stream, model)?;
                }
                Err(e) => {
                    eprintln!("Connection error: {}", e);
                }
            }
        }

        Ok(())
    }

    fn handle_client(&self, mut stream: TcpStream, model: Arc<Model>) -> std::io::Result<()> {
        let peer_addr = stream.peer_addr().ok();

        if let Some(addr) = peer_addr {
            println!("📨 Client connected: {}", addr);
        }

        // Separate read and write
        stream.set_nodelay(true)?;
        let mut reader = BufReader::new(&stream);

        // Support long connection: continuously process requests until client disconnects
        loop {
            let mut request_line = String::new();

            // Read request line (if client disconnects, read_line will return error)
            match reader.read_line(&mut request_line) {
                Ok(0) => {
                    // Client closed connection
                    println!("📨 Client disconnected");
                    break;
                }
                Ok(_) => {
                    // Parse JSON request
                    let response = if let Ok(req) = serde_json::from_str::<ServerRequest>(&request_line.trim()) {
                        println!("📨 Received query: {}", req.query);

                        // Generate response
                        let result = model.generate(&req.query);
                        if let Some(json) = result {
                            ServerResponse {
                                success: true,
                                result: Some(json),
                                error: None,
                            }
                        } else {
                            ServerResponse {
                                success: false,
                                result: None,
                                error: Some("Failed to generate command".to_string()),
                            }
                        }
                    } else {
                        // JSON parsing failed
                        ServerResponse {
                            success: false,
                            result: None,
                            error: Some("Invalid JSON request".to_string()),
                        }
                    };

                    // Send response (need to drop reader first to get mutable reference to stream)
                    drop(reader);
                    let response_json = serde_json::to_string(&response).unwrap();
                    stream.write_all(response_json.as_bytes())?;
                    stream.write_all(b"\n")?;
                    stream.flush()?;

                    println!("✅ Response sent");

                    // Recreate reader
                    reader = BufReader::new(&stream);
                }
                Err(e) => {
                    println!("📨 Client error: {}", e);
                    break;
                }
            }
        }

        Ok(())
    }
}

/// Client: connect to remote server
pub struct ModelClient {
    host: String,
    port: u16,
    stream: Option<TcpStream>,
}

impl ModelClient {
    pub fn new(addr: &str) -> anyhow::Result<Self> {
        let (host, port) = if addr.contains(':') {
            let parts: Vec<&str> = addr.split(':').collect();
            if parts.len() == 2 {
                (parts[0].to_string(), parts[1].parse::<u16>()?)
            } else {
                return Err(anyhow::anyhow!("Invalid address format"));
            }
        } else {
            (addr.to_string(), 9888)
        };

        Ok(Self {
            host,
            port,
            stream: None,
        })
    }

    /// Connect to server
    pub fn connect(&mut self) -> anyhow::Result<()> {
        let addr = format!("{}:{}", self.host, self.port);
        let stream = TcpStream::connect(&addr)?;
        self.stream = Some(stream);
        println!("✅ Connected to server at {}", addr);
        Ok(())
    }

    /// Send request and get response
    pub fn send_request(&mut self, query: &str) -> anyhow::Result<ServerResponse> {
        let stream = self.stream.as_mut()
            .ok_or_else(|| anyhow::anyhow!("Not connected to server"))?;

        // Send request
        let request = ServerRequest {
            query: query.to_string(),
        };
        let request_json = serde_json::to_string(&request)?;
        stream.write_all(request_json.as_bytes())?;
        stream.write_all(b"\n")?;
        stream.flush()?;

        // Read response
        let mut reader = BufReader::new(stream);
        let mut response_line = String::new();
        reader.read_line(&mut response_line)?;

        // Parse response
        let response: ServerResponse = serde_json::from_str(&response_line.trim())
            .map_err(|e| anyhow::anyhow!("Failed to parse response: {}", e))?;

        Ok(response)
    }

    /// Disconnect
    pub fn disconnect(&mut self) {
        if let Some(stream) = self.stream.take() {
            let _ = stream.shutdown(std::net::Shutdown::Both);
            println!("📨 Disconnected from server");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_request_deserialize() {
        let json = r#"{"query": "list files"}"#;
        let req: ServerRequest = serde_json::from_str(json).unwrap();
        assert_eq!(req.query, "list files");
    }

    #[test]
    fn test_response_serialize() {
        let resp = ServerResponse {
            success: true,
            result: Some("test".to_string()),
            error: None,
        };
        let json = serde_json::to_string(&resp).unwrap();
        assert!(json.contains("\"success\":true"));
    }
}
