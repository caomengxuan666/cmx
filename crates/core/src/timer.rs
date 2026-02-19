use std::time::{Duration, Instant};

/// Performance timer
pub struct Timer {
    start: Instant,
    name: String,
}

impl Timer {
    /// Create new timer
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            start: Instant::now(),
            name: name.into(),
        }
    }

    /// Get elapsed time
    pub fn elapsed(&self) -> Duration {
        self.start.elapsed()
    }

    /// Get elapsed milliseconds
    pub fn elapsed_ms(&self) -> u64 {
        self.start.elapsed().as_millis() as u64
    }

    /// Get elapsed seconds (keep 3 decimal places)
    pub fn elapsed_secs(&self) -> f64 {
        self.start.elapsed().as_secs_f64()
    }

    /// Print elapsed time
    pub fn print_elapsed(&self) {
        let elapsed = self.elapsed_secs();
        println!("⏱️  {}: {:.3}s", self.name, elapsed);
    }
}

impl Default for Timer {
    fn default() -> Self {
        Self::new("Timer")
    }
}

/// Performance statistics
#[derive(Debug, Default)]
pub struct PerformanceStats {
    /// Model loading time (milliseconds)
    pub model_load_ms: u64,
    /// Inference time (milliseconds)
    pub inference_ms: u64,
    /// Total time (milliseconds)
    pub total_ms: u64,
    /// Number of generated tokens
    pub tokens_generated: usize,
    /// Tokens generated per second
    pub tokens_per_sec: f64,
}

impl PerformanceStats {
    /// Create new performance statistics
    pub fn new() -> Self {
        Self::default()
    }

    /// Set model loading time
    pub fn with_model_load(mut self, duration: Duration) -> Self {
        self.model_load_ms = duration.as_millis() as u64;
        self
    }

    /// Set inference time
    pub fn with_inference(mut self, duration: Duration) -> Self {
        self.inference_ms = duration.as_millis() as u64;
        self
    }

    /// Set number of generated tokens
    pub fn with_tokens(mut self, count: usize) -> Self {
        self.tokens_generated = count;
        self
    }

    /// Calculate total time
    pub fn calculate_total(&mut self) {
        self.total_ms = self.model_load_ms + self.inference_ms;
    }

    /// Calculate tokens/second
    pub fn calculate_tps(&mut self) {
        if self.inference_ms > 0 {
            self.tokens_per_sec = (self.tokens_generated as f64 * 1000.0) / self.inference_ms as f64;
        }
    }

    /// Print performance statistics
    pub fn print(&self) {
        println!("📊 Performance Statistics:");
        println!("   Model Loading: {}ms", self.model_load_ms);
        println!("   Inference Time: {}ms", self.inference_ms);
        println!("   Total Time: {}ms", self.total_ms);
        if self.tokens_per_sec > 0.0 {
            println!("   Generation Speed: {:.1} tokens/s", self.tokens_per_sec);
        }
    }

    /// Print concise performance information
    pub fn print_simple(&self) {
        println!("⏱️  Elapsed: {}ms (Load: {}ms, Inference: {}ms)", 
            self.total_ms, self.model_load_ms, self.inference_ms);
    }
}