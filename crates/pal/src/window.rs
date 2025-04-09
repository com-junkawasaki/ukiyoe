//! Window management abstraction
//!
//! This module provides a unified API for window management across different platforms.

use std::fmt;

/// Window events
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WindowEvent {
    /// Window close requested
    CloseRequested,
    /// Window resized
    Resized { width: u32, height: u32 },
    /// Window moved
    Moved { x: i32, y: i32 },
    /// Window gained focus
    FocusGained,
    /// Window lost focus
    FocusLost,
    /// Window minimized
    Minimized,
    /// Window maximized
    Maximized,
    /// Window restored
    Restored,
}

impl fmt::Display for WindowEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WindowEvent::CloseRequested => write!(f, "WindowEvent::CloseRequested"),
            WindowEvent::Resized { width, height } => {
                write!(f, "WindowEvent::Resized {{ width: {}, height: {} }}", width, height)
            }
            WindowEvent::Moved { x, y } => {
                write!(f, "WindowEvent::Moved {{ x: {}, y: {} }}", x, y)
            }
            WindowEvent::FocusGained => write!(f, "WindowEvent::FocusGained"),
            WindowEvent::FocusLost => write!(f, "WindowEvent::FocusLost"),
            WindowEvent::Minimized => write!(f, "WindowEvent::Minimized"),
            WindowEvent::Maximized => write!(f, "WindowEvent::Maximized"),
            WindowEvent::Restored => write!(f, "WindowEvent::Restored"),
        }
    }
}

/// Platform-agnostic window
#[derive(Debug, Clone)]
pub struct Window {
    /// Window title
    pub(crate) title: String,
    /// Window width
    pub(crate) width: u32,
    /// Window height
    pub(crate) height: u32,
    // Internal fields will be different for each platform
    // Additional fields will be added as needed
}

impl Window {
    /// Get the window title
    pub fn title(&self) -> &str {
        &self.title
    }
    
    /// Get the window width
    pub fn width(&self) -> u32 {
        self.width
    }
    
    /// Get the window height
    pub fn height(&self) -> u32 {
        self.height
    }
    
    /// Set the window title
    pub fn set_title(&mut self, title: &str) {
        self.title = title.to_string();
        // Platform-specific implementation to update the actual window title
    }
    
    /// Resize the window
    pub fn resize(&mut self, width: u32, height: u32) {
        self.width = width;
        self.height = height;
        // Platform-specific implementation to resize the actual window
    }
    
    /// Request the window to close
    pub fn request_close(&self) {
        // Platform-specific implementation to request window close
    }
}

/// Window builder
#[derive(Debug, Clone)]
pub struct WindowBuilder {
    /// Window title
    pub(crate) title: String,
    /// Window width
    pub(crate) width: u32,
    /// Window height
    pub(crate) height: u32,
    /// Whether the window is resizable
    pub(crate) resizable: bool,
    /// Whether the window is maximized
    pub(crate) maximized: bool,
    /// Whether the window is visible
    pub(crate) visible: bool,
    /// Whether the window is decoraded
    pub(crate) decorated: bool,
    /// Whether the window is transparent
    pub(crate) transparent: bool,
    /// Window position x (if any)
    pub(crate) position_x: Option<i32>,
    /// Window position y (if any)
    pub(crate) position_y: Option<i32>,
}

impl WindowBuilder {
    /// Create a new window builder with a title
    pub fn new(title: &str) -> Self {
        Self {
            title: title.to_string(),
            width: 800,
            height: 600,
            resizable: true,
            maximized: false,
            visible: true,
            decorated: true,
            transparent: false,
            position_x: None,
            position_y: None,
        }
    }
    
    /// Get the window title
    pub fn get_title(&self) -> &str {
        &self.title
    }
    
    /// Get the window width
    pub fn get_width(&self) -> u32 {
        self.width
    }
    
    /// Get the window height
    pub fn get_height(&self) -> u32 {
        self.height
    }
    
    /// Get whether the window is resizable
    pub fn is_resizable(&self) -> bool {
        self.resizable
    }
    
    /// Get whether the window is maximized
    pub fn is_maximized(&self) -> bool {
        self.maximized
    }
    
    /// Get whether the window is visible
    pub fn is_visible(&self) -> bool {
        self.visible
    }
    
    /// Get whether the window has decorations
    pub fn is_decorated(&self) -> bool {
        self.decorated
    }
    
    /// Get whether the window is transparent
    pub fn is_transparent(&self) -> bool {
        self.transparent
    }
    
    /// Get the window position X
    pub fn get_position_x(&self) -> Option<i32> {
        self.position_x
    }
    
    /// Get the window position Y
    pub fn get_position_y(&self) -> Option<i32> {
        self.position_y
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
    
    /// Set whether the window is maximized
    pub fn with_maximized(mut self, maximized: bool) -> Self {
        self.maximized = maximized;
        self
    }
    
    /// Set whether the window is visible
    pub fn with_visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }
    
    /// Set whether the window has decorations
    pub fn with_decorated(mut self, decorated: bool) -> Self {
        self.decorated = decorated;
        self
    }
    
    /// Set whether the window is transparent
    pub fn with_transparent(mut self, transparent: bool) -> Self {
        self.transparent = transparent;
        self
    }
    
    /// Set the window position
    pub fn with_position(mut self, x: i32, y: i32) -> Self {
        self.position_x = Some(x);
        self.position_y = Some(y);
        self
    }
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