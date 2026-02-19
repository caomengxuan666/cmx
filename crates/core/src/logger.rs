use std::sync::atomic::{AtomicU8, Ordering};

/// Log level
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    /// Silent mode - only show results
    Silent = 0,
    /// Error mode - only show errors and results
    Error = 1,
    /// Concise mode - show key information
    Info = 2,
    /// Verbose mode - show all information
    Verbose = 3,
    /// Debug mode - show debug information
    Debug = 4,
}

impl LogLevel {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "silent" => Some(LogLevel::Silent),
            "error" => Some(LogLevel::Error),
            "info" | "normal" => Some(LogLevel::Info),
            "verbose" | "v" => Some(LogLevel::Verbose),
            "debug" | "vv" => Some(LogLevel::Debug),
            _ => None,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            LogLevel::Silent => "silent",
            LogLevel::Error => "error",
            LogLevel::Info => "info",
            LogLevel::Verbose => "verbose",
            LogLevel::Debug => "debug",
        }
    }
}

impl From<u8> for LogLevel {
    fn from(value: u8) -> Self {
        match value {
            0 => LogLevel::Silent,
            1 => LogLevel::Error,
            2 => LogLevel::Info,
            3 => LogLevel::Verbose,
            _ => LogLevel::Debug,
        }
    }
}

/// Global log level
static LOG_LEVEL: AtomicU8 = AtomicU8::new(LogLevel::Info as u8);

/// Set log level
pub fn set_log_level(level: LogLevel) {
    LOG_LEVEL.store(level as u8, Ordering::SeqCst);
}

/// Get current log level
pub fn get_log_level() -> LogLevel {
    LOG_LEVEL.load(Ordering::SeqCst).into()
}

/// Check if logs of a certain level should be displayed
pub fn should_log(level: LogLevel) -> bool {
    get_log_level() >= level
}