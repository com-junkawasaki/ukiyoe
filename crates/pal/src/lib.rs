//! Platform Abstraction Layer for GFTD Render Engine
//!
//! This module provides a unified API for window management, input events,
//! and timing across different platforms (Desktop, Web, iOS, Android).

pub mod event;
pub mod input;
mod mobile;
mod timer;
pub mod window;

// Re-export public interface
pub use event::{Event, EventLoop, EventLoopBuilder};
pub use input::{
    InputState, KeyCode, KeyboardInput, Modifiers, MouseButton, TouchInput, TouchPhase,
};
pub use timer::Timer;
pub use window::{Window, WindowBuilder, WindowEvent};

/// Platform-specific implementations
#[cfg(all(
    not(target_arch = "wasm32"),
    not(any(target_os = "ios", target_os = "android"))
))]
pub mod desktop;

#[cfg(target_arch = "wasm32")]
pub mod web;

#[cfg(any(target_os = "ios", target_os = "android"))]
pub use mobile;

/// Platform-agnostic initialization
pub fn init() -> anyhow::Result<()> {
    cfg_if::cfg_if! {
        if #[cfg(all(not(target_arch = "wasm32"), not(any(target_os = "ios", target_os = "android"))))] {
            desktop::init()
        } else if #[cfg(target_arch = "wasm32")] {
            web::init()
        } else if #[cfg(any(target_os = "ios", target_os = "android"))] {
            mobile::init()
        } else {
            Err(anyhow::anyhow!("Unsupported platform"))
        }
    }
}

/// Create a window and event loop for the current platform
pub fn create_window(title: &str, width: u32, height: u32) -> anyhow::Result<(Window, EventLoop)> {
    cfg_if::cfg_if! {
        if #[cfg(all(not(target_arch = "wasm32"), not(any(target_os = "ios", target_os = "android"))))] {
            desktop::create_window(title, width, height)
        } else if #[cfg(target_arch = "wasm32")] {
            web::create_window(title, width, height)
        } else if #[cfg(any(target_os = "ios", target_os = "android"))] {
            let event_loop = mobile::build_event_loop(EventLoopBuilder::new())?;
            let window_builder = WindowBuilder::new(title)
                .with_dimensions(width, height);
            let window = mobile::build_window(window_builder)?;
            Ok((window, event_loop))
        } else {
            Err(anyhow::anyhow!("Unsupported platform"))
        }
    }
}
