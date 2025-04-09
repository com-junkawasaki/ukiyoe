//! Mobile platform implementation (iOS and Android)
//!
//! This module provides the implementation for mobile platforms
//! using platform-specific bindings and abstractions.

use anyhow::Result;
use std::cell::RefCell;
use std::rc::Rc;

use crate::window::{Window, WindowBuilder, WindowEvent, WindowInner};
use crate::event::{Event, EventLoop, EventLoopBuilder, ApplicationEvent, InputEvent};
use crate::input::{KeyboardInput, MouseButton, KeyCode, Modifiers, TouchInput, TouchPhase};

/// Inner platform-specific implementation details
#[cfg(target_os = "ios")]
mod ios;

#[cfg(target_os = "android")]
mod android;

/// Initialize the mobile platform
pub fn init() -> Result<()> {
    #[cfg(target_os = "ios")]
    return ios::init();
    
    #[cfg(target_os = "android")]
    return android::init();
    
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    return Err(anyhow::anyhow!("Unsupported mobile platform"));
}

/// Create a window for the mobile platform
pub fn create_window(title: &str, width: u32, height: u32) -> Result<(Window, EventLoop)> {
    let event_loop = build_event_loop(EventLoopBuilder::new())?;
    let window_builder = WindowBuilder::new(title)
        .with_dimensions(width, height);
        
    let window = build_window(window_builder)?;
    
    Ok((window, event_loop))
}

/// Build a window from the WindowBuilder
pub(crate) fn build_window(builder: WindowBuilder) -> Result<Window> {
    #[cfg(target_os = "ios")]
    return ios::build_window(builder);
    
    #[cfg(target_os = "android")]
    return android::build_window(builder);
    
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    return Err(anyhow::anyhow!("Unsupported mobile platform"));
}

/// Build an event loop from the EventLoopBuilder
pub(crate) fn build_event_loop(builder: EventLoopBuilder) -> Result<EventLoop> {
    #[cfg(target_os = "ios")]
    return ios::build_event_loop(builder);
    
    #[cfg(target_os = "android")]
    return android::build_event_loop(builder);
    
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    return Err(anyhow::anyhow!("Unsupported mobile platform"));
}

/// Run the event loop
pub(crate) fn run_event_loop(event_loop: EventLoop) -> Result<()> {
    #[cfg(target_os = "ios")]
    return ios::run_event_loop(event_loop);
    
    #[cfg(target_os = "android")]
    return android::run_event_loop(event_loop);
    
    #[cfg(not(any(target_os = "ios", target_os = "android")))]
    return Err(anyhow::anyhow!("Unsupported mobile platform"));
}

/// Process touch events
pub fn process_touch_event(phase: TouchPhase, x: f32, y: f32, id: u64) -> Event {
    Event::Input(InputEvent::TouchInput(TouchInput {
        phase,
        location: (x, y),
        id,
        device_id: 0, // Default device ID
    }))
}

/// Handle device orientation changes
pub fn handle_orientation_change(is_landscape: bool) -> Event {
    let event = if is_landscape {
        WindowEvent::OrientationChanged { orientation: "landscape".to_string() }
    } else {
        WindowEvent::OrientationChanged { orientation: "portrait".to_string() }
    };
    
    Event::Window(event)
}

/// Handle application lifecycle events
pub fn handle_lifecycle_event(state: &str) -> Event {
    match state {
        "resume" => Event::Application(ApplicationEvent::Resumed),
        "pause" => Event::Application(ApplicationEvent::Suspended),
        "active" => Event::Window(WindowEvent::FocusGained),
        "inactive" => Event::Window(WindowEvent::FocusLost),
        _ => Event::Application(ApplicationEvent::Unknown),
    }
} 