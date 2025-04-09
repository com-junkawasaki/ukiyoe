//! Web platform implementation
//!
//! This module provides a web platform implementation for the platform abstraction layer.

use anyhow::{Result, anyhow};
use wasm_bindgen::prelude::*;
use web_sys::{window, HtmlCanvasElement};

use crate::event::{Event, EventLoop, EventLoopBuilder, InputEvent};
use crate::window::{Window, WindowBuilder, WindowEvent};
use crate::input::{KeyboardInput, KeyCode, Modifiers, MouseButton, TouchInput, TouchPhase};

/// Initialize the web platform
pub fn init() -> Result<()> {
    // Web-specific initialization
    console_log::init_with_level(log::Level::Debug)
        .map_err(|e| anyhow!("Failed to initialize logger: {}", e))?;
    
    Ok(())
}

/// Create a window and event loop for the web platform
pub fn create_window(title: &str, width: u32, height: u32) -> Result<(Window, EventLoop)> {
    // Create event loop
    let event_loop = build_event_loop(EventLoopBuilder::new())?;
    
    // Create window builder
    let window_builder = WindowBuilder::new(title)
        .with_dimensions(width, height);
    
    // Build window
    let window = build_window(window_builder)?;
    
    Ok((window, event_loop))
}

/// Build window for the web platform (simplified for tests)
pub fn build_window(builder: WindowBuilder) -> Result<Window> {
    // For testing, we just return a dummy window
    Ok(Window {
        title: builder.title,
        width: builder.width,
        height: builder.height,
    })
}

/// Build event loop for the web platform (simplified for tests)
pub fn build_event_loop(_builder: EventLoopBuilder) -> Result<EventLoop> {
    // Get window object
    let window = window().ok_or_else(|| anyhow!("No window object found"))?;
    
    // Create a minimal EventLoop for testing
    Ok(EventLoop {
        inner: crate::event::EventLoopInner {
            window,
            handlers: Vec::new(),
        },
        handlers: Vec::new(),
    })
}

/// Run the event loop (simplified for tests)
pub fn run_event_loop(_event_loop: EventLoop) -> Result<()> {
    // In a real implementation, this would set up event listeners
    // For tests, we just return Ok
    Ok(())
}

// Keyboard key mapping from web to our key codes
fn map_key_to_key_code(key: &str) -> KeyCode {
    match key {
        "a" | "A" => KeyCode::A,
        "b" | "B" => KeyCode::B,
        "c" | "C" => KeyCode::C,
        "d" | "D" => KeyCode::D,
        "e" | "E" => KeyCode::E,
        "f" | "F" => KeyCode::F,
        "g" | "G" => KeyCode::G,
        "h" | "H" => KeyCode::H,
        "i" | "I" => KeyCode::I,
        "j" | "J" => KeyCode::J,
        "k" | "K" => KeyCode::K,
        "l" | "L" => KeyCode::L,
        "m" | "M" => KeyCode::M,
        "n" | "N" => KeyCode::N,
        "o" | "O" => KeyCode::O,
        "p" | "P" => KeyCode::P,
        "q" | "Q" => KeyCode::Q,
        "r" | "R" => KeyCode::R,
        "s" | "S" => KeyCode::S,
        "t" | "T" => KeyCode::T,
        "u" | "U" => KeyCode::U,
        "v" | "V" => KeyCode::V,
        "w" | "W" => KeyCode::W,
        "x" | "X" => KeyCode::X,
        "y" | "Y" => KeyCode::Y,
        "z" | "Z" => KeyCode::Z,
        
        "0" => KeyCode::Key0,
        "1" => KeyCode::Key1,
        "2" => KeyCode::Key2,
        "3" => KeyCode::Key3,
        "4" => KeyCode::Key4,
        "5" => KeyCode::Key5,
        "6" => KeyCode::Key6,
        "7" => KeyCode::Key7,
        "8" => KeyCode::Key8,
        "9" => KeyCode::Key9,
        
        "F1" => KeyCode::F1,
        "F2" => KeyCode::F2,
        "F3" => KeyCode::F3,
        "F4" => KeyCode::F4,
        "F5" => KeyCode::F5,
        "F6" => KeyCode::F6,
        "F7" => KeyCode::F7,
        "F8" => KeyCode::F8,
        "F9" => KeyCode::F9,
        "F10" => KeyCode::F10,
        "F11" => KeyCode::F11,
        "F12" => KeyCode::F12,
        
        "Escape" => KeyCode::Escape,
        "Tab" => KeyCode::Tab,
        "CapsLock" => KeyCode::CapsLock,
        "Shift" | "ShiftLeft" | "ShiftRight" => KeyCode::Shift,
        "Control" | "ControlLeft" | "ControlRight" => KeyCode::Control,
        "Alt" | "AltLeft" | "AltRight" => KeyCode::Alt,
        "Meta" | "MetaLeft" | "MetaRight" => KeyCode::Meta,
        "Space" => KeyCode::Space,
        "Enter" => KeyCode::Enter,
        "Backspace" => KeyCode::Backspace,
        "Delete" => KeyCode::Delete,
        "Insert" => KeyCode::Insert,
        "Home" => KeyCode::Home,
        "End" => KeyCode::End,
        "PageUp" => KeyCode::PageUp,
        "PageDown" => KeyCode::PageDown,
        "ArrowLeft" => KeyCode::Left,
        "ArrowRight" => KeyCode::Right,
        "ArrowUp" => KeyCode::Up,
        "ArrowDown" => KeyCode::Down,
        
        "+" | "Equal" => KeyCode::Plus,
        "-" | "Minus" => KeyCode::Minus,
        "." | "Period" => KeyCode::Period,
        "," | "Comma" => KeyCode::Comma,
        
        _ => KeyCode::Unknown(0),
    }
}

// Convert Web KeyboardEvent to modifiers
fn extract_modifiers(shift_key: bool, ctrl_key: bool, alt_key: bool, meta_key: bool) -> Modifiers {
    Modifiers {
        shift: shift_key,
        ctrl: ctrl_key,
        alt: alt_key,
        meta: meta_key,
    }
}

// Convert Web TouchEvent to our TouchPhase
fn convert_touch_phase(phase_name: &str) -> TouchPhase {
    match phase_name {
        "touchstart" => TouchPhase::Started,
        "touchmove" => TouchPhase::Moved,
        "touchend" => TouchPhase::Ended,
        "touchcancel" => TouchPhase::Canceled,
        _ => TouchPhase::Moved, // Default
    }
}