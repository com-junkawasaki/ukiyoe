//! Timer abstraction
//!
//! This module provides a unified API for timing and frame synchronization
//! across different platforms.

use std::time::{Duration, Instant};

/// Platform-specific timer implementation
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct TimerInner {
    start_time: Instant,
    last_update: Instant,
}

#[cfg(target_arch = "wasm32")]
pub(crate) struct TimerInner {
    start_time: f64,
    last_update: f64,
    performance: web_sys::Performance,
}

/// Cross-platform timer for frame timing
pub struct Timer {
    inner: TimerInner,
    delta_time: Duration,
    elapsed_time: Duration,
    frame_count: u64,
    fps_update_interval: Duration,
    fps_timer: Duration,
    fps: f64,
    frames_since_last_fps_update: u64,
}

impl Timer {
    /// Create a new timer
    pub fn new() -> Self {
        cfg_if::cfg_if! {
            if #[cfg(not(target_arch = "wasm32"))] {
                let now = Instant::now();
                let inner = TimerInner {
                    start_time: now,
                    last_update: now,
                };
            } else if #[cfg(target_arch = "wasm32")] {
                let window = web_sys::window().expect("Window not available");
                let performance = window.performance().expect("Performance not available");
                let now = performance.now();
                let inner = TimerInner {
                    start_time: now,
                    last_update: now,
                    performance,
                };
            }
        }
        
        Self {
            inner,
            delta_time: Duration::from_secs(0),
            elapsed_time: Duration::from_secs(0),
            frame_count: 0,
            fps_update_interval: Duration::from_secs(1),
            fps_timer: Duration::from_secs(0),
            fps: 0.0,
            frames_since_last_fps_update: 0,
        }
    }
    
    /// Update the timer (call once per frame)
    pub fn update(&mut self) {
        cfg_if::cfg_if! {
            if #[cfg(not(target_arch = "wasm32"))] {
                let now = Instant::now();
                self.delta_time = now.duration_since(self.inner.last_update);
                self.elapsed_time = now.duration_since(self.inner.start_time);
                self.inner.last_update = now;
            } else if #[cfg(target_arch = "wasm32")] {
                let now = self.inner.performance.now();
                let delta_ms = now - self.inner.last_update;
                self.delta_time = Duration::from_secs_f64(delta_ms / 1000.0);
                let elapsed_ms = now - self.inner.start_time;
                self.elapsed_time = Duration::from_secs_f64(elapsed_ms / 1000.0);
                self.inner.last_update = now;
            }
        }
        
        // Update FPS calculation
        self.frame_count += 1;
        self.frames_since_last_fps_update += 1;
        self.fps_timer += self.delta_time;
        
        if self.fps_timer >= self.fps_update_interval {
            self.fps = self.frames_since_last_fps_update as f64 / self.fps_timer.as_secs_f64();
            self.fps_timer = Duration::from_secs(0);
            self.frames_since_last_fps_update = 0;
        }
    }
    
    /// Get the time elapsed since the last frame
    pub fn delta_time(&self) -> Duration {
        self.delta_time
    }
    
    /// Get the delta time in seconds
    pub fn delta_seconds(&self) -> f32 {
        self.delta_time.as_secs_f32()
    }
    
    /// Get the total elapsed time since the timer was created
    pub fn elapsed_time(&self) -> Duration {
        self.elapsed_time
    }
    
    /// Get the elapsed time in seconds
    pub fn elapsed_seconds(&self) -> f32 {
        self.elapsed_time.as_secs_f32()
    }
    
    /// Get the total frame count
    pub fn frame_count(&self) -> u64 {
        self.frame_count
    }
    
    /// Get the current FPS (frames per second)
    pub fn fps(&self) -> f64 {
        self.fps
    }
    
    /// Set the FPS update interval
    pub fn set_fps_update_interval(&mut self, interval: Duration) {
        self.fps_update_interval = interval;
    }
}