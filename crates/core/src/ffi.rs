#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

use regex::Regex;
use std::ffi::{CStr, CString};
use std::sync::Mutex;
use crate::config::Config;

// Global thread-local callback storage
thread_local! {
    static STREAM_CALLBACK: Mutex<Option<Box<dyn FnMut(&str) + Send>>> = Mutex::new(None);
}

// Stream output callback wrapper
unsafe extern "C" fn stream_wrapper(token: *const std::os::raw::c_char, _user_data: *mut std::os::raw::c_void) {
    if token.is_null() {
        return;
    }

    // Convert string and copy immediately
    let token_str_copy = {
        let c_str = CStr::from_ptr(token);
        c_str.to_string_lossy().to_string()
    };

    // Use thread-local storage to call callback
    STREAM_CALLBACK.with(|callback| {
        if let Ok(mut cb) = callback.lock() {
            if let Some(ref mut callback) = *cb {
                callback(&token_str_copy);
            }
        }
    });
}

pub struct Model {
    ptr: *mut cmd_model_t,
}

impl Model {
    pub fn load(model_path: &str) -> Option<Self> {
        Self::load_with_config(model_path, &Config::default())
    }

    pub fn load_with_config(model_path: &str, config: &Config) -> Option<Self> {
        // Apply logging config to environment variables (must be done before loading model)
        if let Some(ref logging) = config.logging {
            if let Some(ref level) = logging.level {
                let log_level = match level.to_uppercase().as_str() {
                    "OFF" => "0",
                    "ERROR" => "1",
                    "WARN" => "2",
                    "INFO" => "3",
                    _ => "1",
                };
                std::env::set_var("LLAMA_LOG_LEVEL", log_level);
            }

            if logging.disable_cuda_graph.unwrap_or(true) {
                std::env::set_var("GGML_CUDA_NO_CUDA_GRAPH", "1");
            }
        }

        let c_path = CString::new(model_path).ok()?;

        // Build configuration
        let gen_config = config.generation.as_ref();
        let model_config = config.model.as_ref();

        let c_config = cmd_model_config_t {
            temperature: gen_config.and_then(|g| g.temperature).unwrap_or(0.7),
            top_k: gen_config.and_then(|g| g.top_k).map(|k| k as i32).unwrap_or(40),
            top_p: gen_config.and_then(|g| g.top_p).unwrap_or(0.95),
            n_ctx: gen_config.and_then(|g| g.n_ctx).map(|c| c as i32).unwrap_or(2048),
            n_batch: gen_config.and_then(|g| g.n_batch).map(|b| b as i32).unwrap_or(1024),
            n_ubatch: gen_config.and_then(|g| g.n_ubatch).map(|u| u as i32).unwrap_or(1024),
            n_gpu_layers: model_config.and_then(|m| m.n_gpu_layers).unwrap_or(99),
        };

        let ptr = unsafe { cmd_model_load(c_path.as_ptr(), &c_config) };
        if ptr.is_null() {
            None
        } else {
            Some(Self { ptr })
        }
    }

    pub fn generate(&self, query: &str) -> Option<String> {
        let c_query = CString::new(query).ok()?;
        let result_ptr = unsafe { cmd_generate_json(self.ptr, c_query.as_ptr()) };
        if result_ptr.is_null() {
            return None;
        }
        let result = unsafe { CStr::from_ptr(result_ptr).to_string_lossy().into_owned() };
        unsafe { cmd_free_string(result_ptr) };

        // Convert all special whitespace characters to regular spaces
        let cleaned = result
            .replace('\u{00A0}', " ") // NO-BREAK SPACE
            .replace('\u{00A0}', " ")
            .replace('\u{2002}', " ") // EN SPACE
            .replace('\u{2003}', " ") // EM SPACE
            .replace('\u{2009}', " ") // THIN SPACE
            .replace('\u{010A0}', " ") // Ġ (Stable Code space token)
            .replace('\u{0120}', " "); // GPT-2 space token

        // Then only keep printable ASCII characters and regular spaces
        let re = Regex::new(r"[^\x20-\x7E\n\r\t]").unwrap();
        let cleaned = re.replace_all(&cleaned, "").to_string();

        Some(cleaned)
    }

    pub fn generate_stream<F>(&self, query: &str, mut callback: F)
    where
        F: FnMut(&str) + Send + 'static,
    {
        let c_query = CString::new(query);

        if c_query.is_err() {
            return;
        }

        let c_query = c_query.unwrap();

        // Store callback in thread-local variable
        STREAM_CALLBACK.with(|cb| {
            *cb.lock().unwrap() = Some(Box::new(callback));
        });

        unsafe {
            cmd_generate_json_stream(self.ptr, c_query.as_ptr(), Some(stream_wrapper), std::ptr::null_mut());
        }

        // Clean up callback
        STREAM_CALLBACK.with(|cb| {
            *cb.lock().unwrap() = None;
        });
    }
}

impl Drop for Model {
    fn drop(&mut self) {
        unsafe { cmd_model_free(self.ptr) };
    }
}

// Ensure thread safety
unsafe impl Send for Model {}
unsafe impl Sync for Model {}
