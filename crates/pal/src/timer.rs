//! Timer abstraction
//!
//! This module provides a unified API for timing and delays across different platforms.

use std::time::{Duration, Instant};

/// Platform-agnostic timer
#[derive(Debug, Clone)]
pub struct Timer {
    /// Start time
    start_time: Instant,
    /// Duration of the timer
    duration: Option<Duration>,
}

impl Timer {
    /// Create a new timer
    pub fn new() -> Self {
        Self {
            start_time: Instant::now(),
            duration: None,
        }
    }
    
    /// Create a new timer with a specific duration
    pub fn with_duration(duration: Duration) -> Self {
        Self {
            start_time: Instant::now(),
            duration: Some(duration),
        }
    }
    
    /// Reset the timer
    pub fn reset(&mut self) {
        self.start_time = Instant::now();
    }
    
    /// Get the elapsed time
    pub fn elapsed(&self) -> Duration {
        self.start_time.elapsed()
    }
    
    /// Check if the timer has elapsed (completed its duration)
    pub fn is_elapsed(&self) -> bool {
        if let Some(duration) = self.duration {
            self.elapsed() >= duration
        } else {
            false
        }
    }
    
    /// Get the progress of the timer (0.0 to 1.0)
    pub fn progress(&self) -> f32 {
        if let Some(duration) = self.duration {
            let elapsed = self.elapsed();
            if elapsed >= duration {
                1.0
            } else {
                elapsed.as_secs_f32() / duration.as_secs_f32()
            }
        } else {
            0.0
        }
    }
    
    /// Set a new duration for the timer
    pub fn set_duration(&mut self, duration: Duration) {
        self.duration = Some(duration);
    }
    
    /// Get the remaining time
    pub fn remaining(&self) -> Option<Duration> {
        if let Some(duration) = self.duration {
            let elapsed = self.elapsed();
            if elapsed < duration {
                Some(duration - elapsed)
            } else {
                Some(Duration::from_secs(0))
            }
        } else {
            None
        }
    }
}

impl Default for Timer {
    fn default() -> Self {
        Self::new()
    }
}

/// Get the current time in seconds
pub fn get_time() -> f64 {
    cfg_if::cfg_if! {
        if #[cfg(not(target_arch = "wasm32"))] {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default();
            now.as_secs_f64()
        } else if #[cfg(target_arch = "wasm32")] {
            let performance = web_sys::window()
                .expect("should have a window")
                .performance()
                .expect("should have performance");
            performance.now() / 1000.0
        } else {
            0.0 // Default for other platforms
        }
    }
}

/// Sleep for a specified duration
pub async fn sleep(duration: Duration) {
    cfg_if::cfg_if! {
        if #[cfg(not(target_arch = "wasm32"))] {
            tokio::time::sleep(duration).await;
        } else if #[cfg(target_arch = "wasm32")] {
            let promise = js_sys::Promise::new(&mut |resolve, _| {
                let window = web_sys::window().expect("should have a window");
                window.set_timeout_with_callback_and_timeout_and_arguments_0(
                    &resolve,
                    duration.as_millis() as i32,
                ).unwrap();
            });
            let _ = wasm_bindgen_futures::JsFuture::from(promise).await;
        } else {
            // Default implementation for other platforms
            // This is a blocking sleep, which is not ideal, but it's the best we can do
            std::thread::sleep(duration);
        }
    }
}