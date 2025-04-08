//! Desktop platform implementation
//!
//! This module provides the desktop (Windows, macOS, Linux) implementation
//! of the platform abstraction layer using winit.

use anyhow::Result;
use winit::event::{Event as WinitEvent, WindowEvent as WinitWindowEvent};
use winit::event_loop::{EventLoop as WinitEventLoop, ControlFlow};
use winit::window::{WindowBuilder as WinitWindowBuilder};

use crate::window::{Window, WindowBuilder, WindowEvent, WindowInner};
use crate::event::{Event, EventLoop, EventLoopBuilder, ApplicationEvent, InputEvent};
use crate::input::{KeyboardInput, MouseButton, KeyCode, Modifiers};

/// Initialize the desktop platform
pub fn init() -> Result<()> {
    // Nothing to do for desktop initialization
    Ok(())
}

/// Create a window for the desktop platform
pub fn create_window(title: &str, width: u32, height: u32) -> Result<(Window, EventLoop)> {
    let event_loop = build_event_loop(EventLoopBuilder::new())?;
    let window_builder = WindowBuilder::new(title)
        .with_dimensions(width, height);
        
    let window = build_window(window_builder)?;
    
    Ok((window, event_loop))
}

/// Build a window from the WindowBuilder
pub(crate) fn build_window(builder: WindowBuilder) -> Result<Window> {
    let winit_window = WinitWindowBuilder::new()
        .with_title(&builder.title)
        .with_inner_size(winit::dpi::PhysicalSize::new(builder.width, builder.height))
        .with_resizable(builder.resizable)
        .build(&WinitEventLoop::new()?)?;
        
    let window = Window {
        title: builder.title,
        width: builder.width,
        height: builder.height,
        inner: WindowInner::Desktop(winit_window),
    };
    
    Ok(window)
}

/// Build an event loop from the EventLoopBuilder
pub(crate) fn build_event_loop(builder: EventLoopBuilder) -> Result<EventLoop> {
    let winit_loop = WinitEventLoop::new()?;
    
    let event_loop = EventLoop {
        inner: crate::event::EventLoopInner {
            winit_loop: Some(winit_loop),
        },
        handlers: Vec::new(),
    };
    
    Ok(event_loop)
}

/// Run the event loop
pub(crate) fn run_event_loop(mut event_loop: EventLoop) -> Result<()> {
    let winit_loop = event_loop.inner.winit_loop.take()
        .ok_or_else(|| anyhow::anyhow!("EventLoop already running"))?;
        
    winit_loop.run(move |event, _, control_flow| {
        // Set control flow to wait for events
        *control_flow = ControlFlow::Wait;
        
        // Convert winit event to our event type
        if let Some(event) = convert_event(event) {
            // Call all event handlers
            for handler in &mut event_loop.handlers {
                if handler(&event) {
                    // Event was handled, stop propagation
                    break;
                }
            }
            
            // Handle application exit
            if let Event::Application(ApplicationEvent::Exit) = event {
                *control_flow = ControlFlow::Exit;
            }
        }
    })?;
    
    Ok(())
}

/// Convert winit events to our event type
fn convert_event(event: WinitEvent<()>) -> Option<Event> {
    match event {
        WinitEvent::WindowEvent { event, .. } => {
            match event {
                WinitWindowEvent::Resized(size) => {
                    Some(Event::Window(WindowEvent::Resized {
                        width: size.width,
                        height: size.height,
                    }))
                }
                WinitWindowEvent::Moved(position) => {
                    Some(Event::Window(WindowEvent::Moved {
                        x: position.x,
                        y: position.y,
                    }))
                }
                WinitWindowEvent::CloseRequested => {
                    Some(Event::Window(WindowEvent::CloseRequested))
                }
                WinitWindowEvent::Destroyed => {
                    Some(Event::Window(WindowEvent::Destroyed))
                }
                WinitWindowEvent::Focused(focused) => {
                    if focused {
                        Some(Event::Window(WindowEvent::FocusGained))
                    } else {
                        Some(Event::Window(WindowEvent::FocusLost))
                    }
                }
                WinitWindowEvent::KeyboardInput { input, .. } => {
                    // Convert winit key code to our key code
                    // This is a simplified implementation
                    let key_code = match input.virtual_keycode {
                        Some(winit::event::VirtualKeyCode::A) => KeyCode::A,
                        Some(winit::event::VirtualKeyCode::B) => KeyCode::B,
                        // Add more key mappings as needed
                        _ => KeyCode::Unknown(0),
                    };
                    
                    let pressed = match input.state {
                        winit::event::ElementState::Pressed => true,
                        winit::event::ElementState::Released => false,
                    };
                    
                    // Extract modifiers
                    let modifiers = Modifiers::new(); // Simplified for now
                    
                    Some(Event::Input(InputEvent::KeyboardInput(KeyboardInput {
                        key_code,
                        pressed,
                        modifiers,
                    })))
                }
                WinitWindowEvent::CursorMoved { position, .. } => {
                    Some(Event::Input(InputEvent::CursorMoved {
                        x: position.x as f32,
                        y: position.y as f32,
                    }))
                }
                WinitWindowEvent::MouseInput { state, button, .. } => {
                    let pressed = match state {
                        winit::event::ElementState::Pressed => true,
                        winit::event::ElementState::Released => false,
                    };
                    
                    let button = match button {
                        winit::event::MouseButton::Left => MouseButton::Left,
                        winit::event::MouseButton::Right => MouseButton::Right,
                        winit::event::MouseButton::Middle => MouseButton::Middle,
                        winit::event::MouseButton::Other(id) => MouseButton::Other(id),
                    };
                    
                    // Note: we don't have cursor coords here, they'd come from previous CursorMoved
                    // In a real implementation, you'd store the last cursor position
                    Some(Event::Input(InputEvent::MouseInput {
                        button,
                        pressed,
                        x: 0.0, // Placeholder
                        y: 0.0, // Placeholder
                    }))
                }
                // Add more event conversions as needed
                _ => None,
            }
        }
        WinitEvent::DeviceEvent { .. } => {
            // Handle device events (e.g., raw input) if needed
            None
        }
        WinitEvent::MainEventsCleared => {
            // This is a good place to render a frame
            None
        }
        WinitEvent::RedrawRequested(_) => {
            // Handle redraw requests
            None
        }
        WinitEvent::LoopDestroyed => {
            Some(Event::Application(ApplicationEvent::Exit))
        }
        _ => None,
    }
}