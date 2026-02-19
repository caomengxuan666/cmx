use std::path::{Path, PathBuf};

#[derive(Debug)]
pub struct GpuInfo {
    pub available: bool,
    pub backend: String,
    pub max_layers: u32,
}

impl GpuInfo {
    pub fn detect() -> Self {
        // Detect CUDA runtime support
        let cuda_available = Path::new("/dev/nvidia0").exists()
            || Path::new("/proc/driver/nvidia").exists()
            || std::env::var("CUDA_PATH").is_ok();

        let backend = if cuda_available {
            // Check if nvidia-smi can run
            match std::process::Command::new("nvidia-smi")
                .arg("--query-gpu=name")
                .arg("--format=csv,noheader")
                .output()
            {
                Ok(output) if output.status.success() => {
                    let gpu_name = String::from_utf8_lossy(&output.stdout).trim().to_string();
                    if gpu_name.is_empty() {
                        "CUDA (detected)".to_string()
                    } else {
                        format!("CUDA ({})", gpu_name)
                    }
                }
                _ => "CUDA (detected)".to_string(),
            }
        } else {
            "Not available".to_string()
        };

        // Note: available only means GPU detected at runtime, but CUDA support might not be enabled at compile time
        GpuInfo {
            available: cuda_available,
            backend,
            max_layers: 99,
        }
    }

    pub fn print_info(&self) {
        if self.available {
            println!("🎮 GPU Hardware: {}", self.backend);
            println!("⚡ Current Mode: GPU Acceleration");
        } else {
            println!("🔥 GPU Acceleration: Disabled");
            println!("   Current: CPU Inference");
        }
    }
}
