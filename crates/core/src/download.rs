use futures_util::stream::StreamExt;
use indicatif::{ProgressBar, ProgressStyle};
use reqwest::Client;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct ModelDownloadConfig {
    pub url: String,
    pub model_name: String,
    pub output_dir: PathBuf,
}

impl Default for ModelDownloadConfig {
    fn default() -> Self {
        let home_dir = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
        let output_dir = home_dir.join(".cmx").join("models");

        ModelDownloadConfig {
            url: "https://huggingface.co/Qwen/Qwen2.5-Coder-0.5B-Instruct-GGUF/resolve/main/qwen2.5-coder-0.5b-instruct-q4_k_m.gguf".to_string(),
            model_name: "qwen2.5-coder-0.5b-instruct-q4_k_m.gguf".to_string(),
            output_dir,
        }
    }
}

pub struct ModelDownloader {
    client: Client,
    mirrors: Vec<String>,
}

impl ModelDownloader {
    pub fn new() -> Self {
        // Read system proxy settings
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(600))
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
            .build()
            .expect("Failed to create HTTP client");

        // Define mirror list
        let mirrors = vec![
            "https://hf-mirror.com".to_string(),
            "https://huggingface.co".to_string(),
        ];

        ModelDownloader { client, mirrors }
    }

    // Get mirror URL
    fn get_mirror_url(&self, original_url: &str, mirror: &str) -> String {
        if mirror == "https://huggingface.co" {
            return original_url.to_string();
        }
        original_url.replace("https://huggingface.co", mirror)
    }

    pub async fn download_model(
        &self,
        config: &ModelDownloadConfig,
    ) -> Result<PathBuf, DownloadError> {
        // Create output directory
        fs::create_dir_all(&config.output_dir)?;

        let output_path = config.output_dir.join(&config.model_name);

        // Check if file already exists
        if output_path.exists() {
            println!("Model file already exists: {}", output_path.display());
            return Ok(output_path);
        }

        println!("Starting download: {}", config.model_name);

        // Try each mirror
        for (index, mirror) in self.mirrors.iter().enumerate() {
            let url = self.get_mirror_url(&config.url, mirror);
            println!(
                "Trying mirror {}/{}: {}",
                index + 1,
                self.mirrors.len(),
                mirror
            );
            println!("URL: {}", url);

            match self
                .try_download(&url, &output_path, &config.model_name)
                .await
            {
                Ok(path) => {
                    println!("Download successful! (using mirror: {})", mirror);
                    return Ok(path);
                }
                Err(e) => {
                    eprintln!("Mirror {} download failed: {}", mirror, e);
                    if index < self.mirrors.len() - 1 {
                        println!("Trying next mirror...");
                    }
                }
            }
        }

        Err(DownloadError::DownloadError(
            "All mirrors failed".to_string(),
        ))
    }

    async fn try_download(
        &self,
        url: &str,
        output_path: &PathBuf,
        model_name: &str,
    ) -> Result<PathBuf, DownloadError> {
        // Initiate request
        let response = self
            .client
            .get(url)
            .send()
            .await
            .map_err(|e| DownloadError::RequestError(e.to_string()))?;

        if !response.status().is_success() {
            return Err(DownloadError::HttpError(format!(
                "HTTP error: {}",
                response.status()
            )));
        }

        let total_size = response
            .content_length()
            .ok_or_else(|| DownloadError::HttpError("Failed to get file size".to_string()))?;

        println!("File size: {:.2} MB", total_size as f64 / 1024.0 / 1024.0);

        // Create progress bar
        let pb = ProgressBar::new(total_size);
        pb.set_style(
            ProgressStyle::default_bar()
                .template("{spinner:.green} [{elapsed_precise}] [{wide_bar:.cyan/blue}] {bytes}/{total_bytes} ({eta})")
                .unwrap()
                .progress_chars("#>-"),
        );

        // Download file
        let mut file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(output_path)?;

        let mut downloaded = 0u64;
        let mut stream = response.bytes_stream();

        while let Some(chunk) = stream.next().await {
            let chunk = chunk.map_err(|e| DownloadError::DownloadError(e.to_string()))?;
            file.write_all(&chunk)?;
            downloaded += chunk.len() as u64;
            pb.set_position(downloaded);
        }

        pb.finish_with_message("Download complete!");

        Ok(output_path.clone())
    }

    pub fn get_default_model_path() -> PathBuf {
        let config = ModelDownloadConfig::default();
        config.output_dir.join(&config.model_name)
    }
}

impl Default for ModelDownloader {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug)]
pub enum DownloadError {
    IoError(io::Error),
    RequestError(String),
    HttpError(String),
    DownloadError(String),
}

impl From<io::Error> for DownloadError {
    fn from(error: io::Error) -> Self {
        DownloadError::IoError(error)
    }
}

impl std::fmt::Display for DownloadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DownloadError::IoError(e) => write!(f, "IO error: {}", e),
            DownloadError::RequestError(e) => write!(f, "Request error: {}", e),
            DownloadError::HttpError(e) => write!(f, "HTTP error: {}", e),
            DownloadError::DownloadError(e) => write!(f, "Download error: {}", e),
        }
    }
}

impl std::error::Error for DownloadError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = ModelDownloadConfig::default();
        assert!(!config.url.is_empty());
        assert!(!config.model_name.is_empty());
    }

    #[test]
    fn test_default_model_path() {
        let path = ModelDownloader::get_default_model_path();
        assert!(path.to_string_lossy().contains(".cmx"));
        assert!(path.to_string_lossy().contains("models"));
    }
}
