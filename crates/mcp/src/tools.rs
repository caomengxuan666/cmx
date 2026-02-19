use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Define CMX MCP tools
pub struct CommandGeneratorTool;

impl CommandGeneratorTool {
    /// Get tool definition
    pub fn definition() -> Value {
        json!({
            "name": "generate_command",
            "description": "Generate a terminal command from natural language description",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "query": {
                        "type": "string",
                        "description": "Natural language description of the desired command"
                    },
                    "shell": {
                        "type": "string",
                        "description": "Shell type (bash, zsh, fish)",
                        "enum": ["bash", "zsh", "fish"],
                        "default": "bash"
                    },
                    "explain": {
                        "type": "boolean",
                        "description": "Whether to explain the command",
                        "default": false
                    }
                },
                "required": ["query"]
            }
        })
    }
}

#[derive(Debug, Deserialize)]
pub struct GenerateCommandArgs {
    pub query: String,
    #[serde(default = "default_shell")]
    pub shell: String,
    #[serde(default = "default_explain")]
    pub explain: bool,
}

fn default_shell() -> String {
    "bash".to_string()
}

fn default_explain() -> bool {
    false
}
