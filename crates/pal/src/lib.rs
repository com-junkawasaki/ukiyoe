//! Platform Abstraction Layer for GFTD Render Engine
//!
//! This module provides a unified API for window management, input events,
//! and timing across different platforms (Desktop, Web, iOS, Android).

mod window;
mod event;
mod input;
mod timer;

pub use window::{Window, WindowBuilder, WindowEvent};
pub use event::{Event, EventLoop, EventLoopBuilder};
pub use input::{InputState, KeyboardInput, MouseButton, TouchInput};
pub use timer::Timer;

/// Platform-specific implementations
#[cfg(not(target_arch = "wasm32"))]
pub mod desktop;

#[cfg(target_arch = "wasm32")]
pub mod web;

// iOS and Android modules will be added later

/// Platform-agnostic initialization
pub fn init() -> anyhow::Result<()> {
    cfg_if::cfg_if! {
        if #[cfg(not(target_arch = "wasm32"))] {
            desktop::init()
        } else if #[cfg(target_arch = "wasm32")] {
            web::init()
        } else {
            Err(anyhow::anyhow!("Unsupported platform"))
        }
    }
}

/// Create a window and event loop for the current platform
pub fn create_window(title: &str, width: u32, height: u32) -> anyhow::Result<(Window, EventLoop)> {
    cfg_if::cfg_if! {
        if #[cfg(not(target_arch = "wasm32"))] {
            desktop::create_window(title, width, height)
        } else if #[cfg(target_arch = "wasm32")] {
            web::create_window(title, width, height)
        } else {
            Err(anyhow::anyhow!("Unsupported platform"))
        }
    }
}