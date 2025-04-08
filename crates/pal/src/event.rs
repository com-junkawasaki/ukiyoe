//! Event handling abstraction
//!
//! This module provides a unified API for event handling across different platforms.

use std::fmt;
use crate::window::WindowEvent;
use crate::input::{KeyboardInput, MouseButton, TouchInput};

/// Represents a platform-agnostic event
#[derive(Debug, Clone)]
pub enum Event {
    /// Window events
    Window(WindowEvent),
    
    /// Input events
    Input(InputEvent),
    
    /// Application lifecycle events
    Application(ApplicationEvent),
    
    /// Custom user-defined events
    Custom(u64, Box<dyn std::any::Any + Send + Sync>),
}

impl fmt::Display for Event {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Event::Window(event) => write!(f, "Event::Window({})", event),
            Event::Input(event) => write!(f, "Event::Input({})", event),
            Event::Application(event) => write!(f, "Event::Application({})", event),
            Event::Custom(id, _) => write!(f, "Event::Custom({})", id),
        }
    }
}

/// Input-related events
#[derive(Debug, Clone)]
pub enum InputEvent {
    /// Keyboard key press/release
    KeyboardInput(KeyboardInput),
    
    /// Mouse button press/release
    MouseInput { button: MouseButton, pressed: bool, x: f32, y: f32 },
    
    /// Mouse cursor movement
    CursorMoved { x: f32, y: f32 },
    
    /// Mouse wheel scroll
    MouseWheel { delta: f32 },
    
    /// Touch input
    TouchInput(TouchInput),
}

impl fmt::Display for InputEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InputEvent::KeyboardInput(input) => write!(f, "InputEvent::KeyboardInput({:?})", input),
            InputEvent::MouseInput { button, pressed, x, y } => {
                write!(f, "InputEvent::MouseInput {{ button: {:?}, pressed: {}, x: {}, y: {} }}", 
                       button, pressed, x, y)
            }
            InputEvent::CursorMoved { x, y } => {
                write!(f, "InputEvent::CursorMoved {{ x: {}, y: {} }}", x, y)
            }
            InputEvent::MouseWheel { delta } => {
                write!(f, "InputEvent::MouseWheel {{ delta: {} }}", delta)
            }
            InputEvent::TouchInput(input) => write!(f, "InputEvent::TouchInput({:?})", input),
        }
    }
}

/// Application lifecycle events
#[derive(Debug, Clone)]
pub enum ApplicationEvent {
    /// The application is about to exit
    Exit,
    
    /// The application has been suspended (e.g., mobile app in background)
    Suspended,
    
    /// The application has been resumed
    Resumed,
    
    /// The application memory warning (mainly for mobile platforms)
    MemoryWarning,
}

impl fmt::Display for ApplicationEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ApplicationEvent::Exit => write!(f, "ApplicationEvent::Exit"),
            ApplicationEvent::Suspended => write!(f, "ApplicationEvent::Suspended"),
            ApplicationEvent::Resumed => write!(f, "ApplicationEvent::Resumed"),
            ApplicationEvent::MemoryWarning => write!(f, "ApplicationEvent::MemoryWarning"),
        }
    }
}

/// Event handler callback type
pub type EventHandler = Box<dyn FnMut(&Event) -> bool + 'static>;

/// Platform-specific event loop implementation
#[cfg(not(target_arch = "wasm32"))]
pub(crate) struct EventLoopInner {
    pub winit_loop: Option<winit::event_loop::EventLoop<()>>,
}

#[cfg(target_arch = "wasm32")]
pub(crate) struct EventLoopInner {
    pub window: web_sys::Window,
    pub handlers: Vec<(String, Box<dyn FnMut(web_sys::Event)>)>,
}

/// Cross-platform event loop
pub struct EventLoop {
    pub(crate) inner: EventLoopInner,
    handlers: Vec<EventHandler>,
}

impl EventLoop {
    /// Register an event handler
    pub fn add_handler<F>(&mut self, handler: F)
    where
        F: FnMut(&Event) -> bool + 'static,
    {
        self.handlers.push(Box::new(handler));
    }
    
    /// Run the event loop
    pub fn run(self) -> anyhow::Result<()> {
        cfg_if::cfg_if! {
            if #[cfg(not(target_arch = "wasm32"))] {
                crate::desktop::run_event_loop(self)
            } else if #[cfg(target_arch = "wasm32")] {
                crate::web::run_event_loop(self)
            } else {
                Err(anyhow::anyhow!("Unsupported platform"))
            }
        }
    }
}

/// Builder for event loop creation
pub struct EventLoopBuilder {
    // Options for event loop configuration
    pub(crate) vsync: bool,
}

impl EventLoopBuilder {
    /// Create a new event loop builder with default settings
    pub fn new() -> Self {
        Self {
            vsync: true,
        }
    }
    
    /// Set whether to use vsync
    pub fn with_vsync(mut self, vsync: bool) -> Self {
        self.vsync = vsync;
        self
    }
    
    /// Build the event loop for the current platform
    pub fn build(self) -> anyhow::Result<EventLoop> {
        cfg_if::cfg_if! {
            if #[cfg(not(target_arch = "wasm32"))] {
                crate::desktop::build_event_loop(self)
            } else if #[cfg(target_arch = "wasm32")] {
                crate::web::build_event_loop(self)
            } else {
                Err(anyhow::anyhow!("Unsupported platform"))
            }
        }
    }
}

impl Default for EventLoopBuilder {
    fn default() -> Self {
        Self::new()
    }
}