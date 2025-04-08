//! Window management abstraction
//!
//! This module provides a unified API for window management across different platforms.

use std::fmt;

/// Represents a window instance
pub struct Window {
    /// Window title
    pub title: String,
    /// Window width in pixels
    pub width: u32,
    /// Window height in pixels
    pub height: u32,
    /// Internal platform-specific window data
    pub(crate) inner: WindowInner,
}

/// Platform-specific window implementation
#[cfg(not(target_arch = "wasm32"))]
pub(crate) enum WindowInner {
    Desktop(winit::window::Window),
}

#[cfg(target_arch = "wasm32")]
pub(crate) enum WindowInner {
    Web {
        canvas: web_sys::HtmlCanvasElement,
        window: web_sys::Window,
    },
}

/// Builder for window creation
pub struct WindowBuilder {
    /// Window title
    title: String,
    /// Window width in pixels
    width: u32,
    /// Window height in pixels
    height: u32,
    /// Whether the window is resizable
    resizable: bool,
    /// Whether the window is fullscreen
    fullscreen: bool,
}

impl WindowBuilder {
    /// Create a new window builder with default settings
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            width: 800,
            height: 600,
            resizable: true,
            fullscreen: false,
        }
    }
    
    /// Set the window dimensions
    pub fn with_dimensions(mut self, width: u32, height: u32) -> Self {
        self.width = width;
        self.height = height;
        self
    }
    
    /// Set whether the window is resizable
    pub fn with_resizable(mut self, resizable: bool) -> Self {
        self.resizable = resizable;
        self
    }
    
    /// Set whether the window is fullscreen
    pub fn with_fullscreen(mut self, fullscreen: bool) -> Self {
        self.fullscreen = fullscreen;
        self
    }
    
    /// Build the window for the current platform
    pub fn build(self) -> anyhow::Result<Window> {
        cfg_if::cfg_if! {
            if #[cfg(not(target_arch = "wasm32"))] {
                crate::desktop::build_window(self)
            } else if #[cfg(target_arch = "wasm32")] {
                crate::web::build_window(self)
            } else {
                Err(anyhow::anyhow!("Unsupported platform"))
            }
        }
    }
}

/// Events related to window state changes
#[derive(Debug, Clone)]
pub enum WindowEvent {
    /// Window has been resized
    Resized { width: u32, height: u32 },
    /// Window has been moved
    Moved { x: i32, y: i32 },
    /// Window has gained focus
    FocusGained,
    /// Window has lost focus
    FocusLost,
    /// Window close has been requested
    CloseRequested,
    /// Window has been destroyed
    Destroyed,
}

impl fmt::Display for WindowEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WindowEvent::Resized { width, height } => {
                write!(f, "WindowEvent::Resized {{ width: {}, height: {} }}", width, height)
            }
            WindowEvent::Moved { x, y } => {
                write!(f, "WindowEvent::Moved {{ x: {}, y: {} }}", x, y)
            }
            WindowEvent::FocusGained => write!(f, "WindowEvent::FocusGained"),
            WindowEvent::FocusLost => write!(f, "WindowEvent::FocusLost"),
            WindowEvent::CloseRequested => write!(f, "WindowEvent::CloseRequested"),
            WindowEvent::Destroyed => write!(f, "WindowEvent::Destroyed"),
        }
    }
}