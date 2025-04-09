//! Event handling abstraction
//!
//! This module provides a unified API for event handling across different platforms.

use crate::input::{KeyboardInput, MouseButton, TouchInput};
use crate::window::WindowEvent;
use std::fmt;

/// Represents a platform-agnostic event
#[derive(Debug)]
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

// Implement Clone manually since Box<dyn Any + Send + Sync> doesn't implement Clone
impl Clone for Event {
    fn clone(&self) -> Self {
        match self {
            Event::Window(event) => Event::Window(event.clone()),
            Event::Input(event) => Event::Input(event.clone()),
            Event::Application(event) => Event::Application(event.clone()),
            Event::Custom(id, _) => Event::Custom(*id, Box::new(())), // Can't clone the inner Any, replace with empty value
        }
    }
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
    MouseInput {
        button: MouseButton,
        pressed: bool,
        x: f32,
        y: f32,
    },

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
            InputEvent::MouseInput {
                button,
                pressed,
                x,
                y,
            } => {
                write!(
                    f,
                    "InputEvent::MouseInput {{ button: {:?}, pressed: {}, x: {}, y: {} }}",
                    button, pressed, x, y
                )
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
    pub(crate) handlers: Vec<EventHandler>,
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

    /// Run the event loop once, processing a single batch of events
    pub fn run_once<F>(&mut self, _callback: F)
    where
        F: FnMut(&Event),
    {
        // Implementation will be provided by platform-specific code
        // This is just a stub to make the tests compile
    }

    /// Exit the event loop
    pub fn exit(&mut self) {
        // Implementation will be provided by platform-specific code
        // This is just a stub to make the tests compile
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
        Self { vsync: true }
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
