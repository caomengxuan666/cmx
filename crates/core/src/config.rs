use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Config {
    pub model_name: Option<String>,
    pub default_shell: Option<String>,
    pub http: Option<HttpConfig>,
    pub generation: Option<GenerationConfig>,
    pub model: Option<ModelConfig>,
    pub logging: Option<LoggingConfig>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct HttpConfig {
    pub host: Option<String>,
    pub port: Option<u16>,
    pub auth_token: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GenerationConfig {
    pub temperature: Option<f32>,
    pub top_k: Option<u32>,
    pub top_p: Option<f32>,
    pub n_ctx: Option<u32>,
    pub n_batch: Option<u32>,
    pub n_ubatch: Option<u32>,
    pub max_tokens: Option<u32>,
    pub num_suggestions: Option<usize>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ModelConfig {
    pub n_gpu_layers: Option<i32>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct LoggingConfig {
    pub level: Option<String>,  // "error", "warn", "info", "off"
    pub disable_cuda_graph: Option<bool>,
    pub show_init_info: Option<bool>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            model_name: Some("qwen2.5-coder-3b-instruct-q4_k_m.gguf".to_string()),
            default_shell: Some("bash".to_string()),
            http: Some(HttpConfig {
                host: Some("127.0.0.1".to_string()),
                port: Some(9888),
                auth_token: None,
            }),
            generation: Some(GenerationConfig {
                temperature: Some(0.7),
                top_k: Some(40),
                top_p: Some(0.95),
                n_ctx: Some(2048),
                n_batch: Some(1024),
                n_ubatch: Some(1024),
                max_tokens: Some(256),
                num_suggestions: Some(1),
            }),
            model: Some(ModelConfig {
                n_gpu_layers: Some(99),
            }),
            logging: Some(LoggingConfig {
                level: Some("error".to_string()),
                disable_cuda_graph: Some(true),
                show_init_info: Some(true),
            }),
        }
    }
}

impl Config {
    pub fn load() -> Result<Self> {
        let config_path = Self::config_file_path()?;

        if !config_path.exists() {
            // If configuration file doesn't exist, create default configuration
            let default_config = Config::default();
            default_config.save()?;
            return Ok(default_config);
        }

        let content =
            std::fs::read_to_string(&config_path).context("Failed to read config file")?;

        let config: Config = toml::from_str(&content).context("Failed to parse config file")?;

        Ok(config)
    }

    pub fn save(&self) -> Result<()> {
        let config_path = Self::config_file_path()?;

        // Ensure configuration directory exists
        if let Some(parent) = config_path.parent() {
            std::fs::create_dir_all(parent).context("Failed to create config directory")?;
        }

        let content = toml::to_string_pretty(self).context("Failed to serialize config")?;

        std::fs::write(&config_path, content).context("Failed to write config file")?;

        Ok(())
    }

    fn config_file_path() -> Result<PathBuf> {
        let home_dir =
            dirs::home_dir().ok_or_else(|| anyhow::anyhow!("Failed to get home directory"))?;

        Ok(home_dir.join(".cmx").join("config.toml"))
    }

    pub fn get_model_name(&self) -> String {
        self.model_name
            .clone()
            .unwrap_or_else(|| "qwen2.5-coder-3b-instruct-q4_k_m.gguf".to_string())
    }

    pub fn get_model_path(&self) -> Option<String> {
        self.model_name.clone()
    }

    pub fn get_default_shell(&self) -> String {
        self.default_shell
            .clone()
            .unwrap_or_else(|| "bash".to_string())
    }

    pub fn get_http_host(&self) -> String {
        self.http
            .as_ref()
            .and_then(|h| h.host.clone())
            .unwrap_or_else(|| "127.0.0.1".to_string())
    }

    pub fn get_http_port(&self) -> u16 {
        self.http.as_ref().and_then(|h| h.port).unwrap_or(9888)
    }

    pub fn get_num_suggestions(&self) -> usize {
        self.generation
            .as_ref()
            .and_then(|g| g.num_suggestions)
            .unwrap_or(1)
    }

    pub fn apply_logging_config(&self) {
        if let Some(ref logging) = self.logging {
            // Set llama.cpp log level
            if let Some(ref level) = logging.level {
                let level_upper = level.to_uppercase();
                match level_upper.as_str() {
                    "OFF" => {
                        std::env::set_var("LLAMA_LOG_LEVEL", "0");
                    }
                    "ERROR" => {
                        std::env::set_var("LLAMA_LOG_LEVEL", "1");
                    }
                    "WARN" => {
                        std::env::set_var("LLAMA_LOG_LEVEL", "2");
                    }
                    "INFO" => {
                        std::env::set_var("LLAMA_LOG_LEVEL", "3");
                    }
                    _ => {
                        std::env::set_var("LLAMA_LOG_LEVEL", "1");
                    }
                }
            }

            // Disable CUDA Graph warnings
            if logging.disable_cuda_graph.unwrap_or(true) {
                std::env::set_var("GGML_CUDA_NO_CUDA_GRAPH", "1");
            }

            // Control initialization info
            if !logging.show_init_info.unwrap_or(true) {
                std::env::set_var("LLAMA_LOG_LEVEL", "0");
            }
        }
    }
}
