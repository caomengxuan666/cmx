use serde_json::Value;

/// Command result
#[derive(Debug, Clone)]
pub struct CommandResult {
    pub response: String,
    pub command: String,
    pub shell: String,
    pub risk_level: String,
}

impl CommandResult {
    /// Parse from JSON string
    pub fn from_json(json_str: &str) -> Option<Self> {
        // Clean output: remove possible markdown markers
        let cleaned = json_str
            .trim()
            .trim_start_matches("```json")
            .trim_start_matches("```")
            .trim_end_matches("```");

        // Try to parse JSON
        let json: Value = serde_json::from_str(cleaned).ok()?;

        // Extract fields with default values
        let response = json.get("response")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        let command = json.get("command")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        let shell = json.get("shell")
            .and_then(|v| v.as_str())
            .unwrap_or("bash")
            .to_string();

        let risk_level = json.get("risk_level")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
            .to_string();

        // Return None if no command
        if command.is_empty() {
            return None;
        }

        Some(CommandResult {
            response,
            command,
            shell,
            risk_level,
        })
    }

    /// Parse from JSON string (with debug info)
    pub fn from_json_debug(json_str: &str) -> (Option<Self>, String) {
        // Clean output: remove possible markdown markers
        let cleaned = json_str
            .trim()
            .trim_start_matches("```json")
            .trim_start_matches("```")
            .trim_end_matches("```");

        eprintln!("🔍 Original output: {}", cleaned);

        // Try to parse JSON
        let json: Value = match serde_json::from_str(cleaned) {
            Ok(v) => v,
            Err(e) => {
                return (None, format!("JSON parsing failed: {}\nOriginal output: {}", e, cleaned));
            }
        };

        eprintln!("🔍 Parsed JSON: {:?}", json);

        // Extract fields with default values
        let response = json.get("response")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        let command = json.get("command")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        let shell = json.get("shell")
            .and_then(|v| v.as_str())
            .unwrap_or("bash")
            .to_string();

        let risk_level = json.get("risk_level")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown")
            .to_string();

        eprintln!("🔍 Extracted fields - response: '{}', command: '{}'", response, command);

        // Return None if no command
        if command.is_empty() {
            return (None, format!("Command is empty\nOriginal output: {}", cleaned));
        }

        // Check if response is empty
        let response_empty = response.is_empty();

        let result = CommandResult {
            response,
            command,
            shell,
            risk_level,
        };

        if response_empty {
            return (Some(result), format!("Response is empty\nOriginal output: {}", cleaned));
        }

        (Some(result), String::new())
    }

    /// Format output as readable format
    pub fn format(&self) -> String {
        let mut output = String::new();

        // Risk level icons
        let risk_icon = match self.risk_level.as_str() {
            "safe" => "✅",
            "low" => "🟢",
            "medium" => "🟡",
            "high" => "🟠",
            "critical" => "🔴",
            _ => "❓",
        };

        // Title
        output.push_str(&format!("\n{}\n", "=".repeat(60)));
        output.push_str(&format!("📝 {}\n", self.response));
        
        // Command
        output.push_str(&format!("\n💻 {} Command:\n", self.shell.to_uppercase()));
        output.push_str(&format!("{}\n", self.command));
        
        // Risk level
        output.push_str(&format!("\n⚠️  Risk Level: {} {}\n", risk_icon, self.risk_level.to_uppercase()));
        
        // Separator
        output.push_str(&format!("{}\n", "=".repeat(60)));

        output
    }

    /// Format as single-line concise version
    pub fn format_simple(&self) -> String {
        format!("{} (Risk: {})", self.command, self.risk_level)
    }

    /// Format as code block
    pub fn format_code(&self) -> String {
        format!("\n```{}\n{}\n```\n", self.shell, self.command)
    }
}

/// Multiple command result formatting
pub struct MultiCommandFormatter {
    results: Vec<CommandResult>,
}

impl MultiCommandFormatter {
    pub fn new(results: Vec<CommandResult>) -> Self {
        Self { results }
    }

    /// Interactive selection format
    pub fn format_interactive(&self) -> String {
        let mut output = String::new();
        
        output.push_str(&format!("\n📋 Found {} suggestions:\n\n", self.results.len()));
        
        for (i, result) in self.results.iter().enumerate() {
            output.push_str(&format!(
                "  {}. {} - {}\n",
                i + 1,
                result.command,
                result.response
            ));
        }
        
        output.push_str(&format!("\n  {}. {}\n", 0, "Cancel Execution"));
        output.push_str(&format!("\n{} Use ↑↓ keys to select, Enter to confirm\n", "Hint:"));
        
        output
    }

    /// List format
    pub fn format_list(&self) -> String {
        let mut output = String::new();
        
        output.push_str(&format!("\n📋 {} suggestions:\n\n", self.results.len()));
        
        for (i, result) in self.results.iter().enumerate() {
            output.push_str(&format!(
                "  [{}] {}\n",
                i + 1,
                result.format_simple()
            ));
            output.push_str(&format!("      {}\n\n", result.response));
        }
        
        output
    }
}