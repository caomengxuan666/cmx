pub mod config;
pub mod download;
pub mod ffi;
pub mod formatter;
pub mod gpu;
pub mod interactive;
pub mod logger;
pub mod safety;
pub mod server;
pub mod session;
pub mod timer;

pub use config::Config;
pub use download::{DownloadError, ModelDownloadConfig, ModelDownloader};
pub use ffi::Model;
pub use formatter::{CommandResult, MultiCommandFormatter};
pub use gpu::GpuInfo;
pub use interactive::{confirm, select_option};
pub use logger::{LogLevel, set_log_level, should_log};
pub use safety::{RiskLevel, SafetyChecker, SafetyResult};
pub use server::{ModelServer, ModelClient};
pub use session::{Session, SessionManager, SessionMessage};
pub use timer::{PerformanceStats, Timer};

// Macro definitions
#[macro_export]
macro_rules! log_verbose {
    ($($arg:tt)*) => {
        if $crate::should_log($crate::LogLevel::Verbose) {
            println!($($arg)*);
        }
    };
}

#[macro_export]
macro_rules! log_debug {
    ($($arg:tt)*) => {
        if $crate::should_log($crate::LogLevel::Debug) {
            eprintln!("[DEBUG] {}", format!($($arg)*));
        }
    };
}

#[macro_export]
macro_rules! log_info {
    ($($arg:tt)*) => {
        if $crate::should_log($crate::LogLevel::Info) {
            println!($($arg)*);
        }
    };
}

#[macro_export]
macro_rules! log_error {
    ($($arg:tt)*) => {
        if $crate::should_log($crate::LogLevel::Error) {
            eprintln!($($arg)*);
        }
    };
}
