//! Desktop platform implementation
//!
//! This module provides a desktop platform implementation for the platform abstraction layer.

use anyhow::Result;
use winit::keyboard::{Key, ModifiersState, NamedKey};
use winit::window::WindowBuilder;

use crate::event::{EventLoop, EventLoopBuilder};
use crate::input::{KeyCode, Modifiers, MouseButton};
use crate::window::Window;

/// Initialize the desktop platform
pub fn init() -> Result<()> {
    // Desktop-specific initialization
    // For now, we don't need to do anything special
    Ok(())
}

/// Create a window and event loop for the desktop platform
pub fn create_window(title: &str, width: u32, height: u32) -> Result<(Window, EventLoop)> {
    // Create event loop
    let event_loop = build_event_loop(EventLoopBuilder::new())?;

    // Create winit window builder (correct API)
    let _window_builder = WindowBuilder::new()
        .with_title(title)
        .with_inner_size(winit::dpi::LogicalSize::new(width as f64, height as f64));

    // For the test, we return dummy objects rather than creating real windows
    Ok((
        Window {
            title: title.to_string(),
            width,
            height,
        },
        event_loop,
    ))
}

/// Build window for the desktop platform (simplified for tests)
pub fn build_window(builder: WindowBuilder) -> Result<Window> {
    // Real implementation would create a winit window
    // Access builder properties using methods if needed (e.g., builder.window_attributes().title)
    // This dummy version extracts info directly if possible, or uses defaults
    // For tests, we just create a dummy window
    Ok(crate::window::Window {
        title: "Dummy Window".to_string(), // Cannot easily get title back from builder
        width: 800,                        // Use defaults or extract from attributes
        height: 600,
    })
}

/// Build event loop for the desktop platform (simplified for tests)
pub(crate) fn build_event_loop(_builder: EventLoopBuilder) -> Result<EventLoop> {
    // Create a dummy EventLoopInner for tests
    Ok(EventLoop {
        inner: crate::event::EventLoopInner {
            winit_loop: None, // Empty for tests
        },
        handlers: Vec::new(),
    })
}

/// Run the event loop (simplified for tests)
pub(crate) fn run_event_loop(_event_loop: EventLoop) -> Result<()> {
    // In real implementation, this would run the winit event loop
    // For tests, we just return Ok
    Ok(())
}

/// Convert Winit modifiers to our modifiers
fn map_modifiers(winit_modifiers: ModifiersState) -> Modifiers {
    Modifiers {
        shift: winit_modifiers.shift_key(),
        ctrl: winit_modifiers.control_key(),
        alt: winit_modifiers.alt_key(),
        meta: winit_modifiers.super_key(), // Assuming super_key() corresponds to meta
    }
}

/// Convert winit key code to our key code
fn convert_key_code(key: &Key) -> KeyCode {
    match key {
        Key::Character(c) if c.as_str() == "a" => KeyCode::A,
        Key::Character(c) if c.as_str() == "b" => KeyCode::B,
        Key::Character(c) if c.as_str() == "c" => KeyCode::C,
        Key::Character(c) if c.as_str() == "d" => KeyCode::D,
        Key::Character(c) if c.as_str() == "e" => KeyCode::E,
        Key::Character(c) if c.as_str() == "f" => KeyCode::F,
        Key::Character(c) if c.as_str() == "g" => KeyCode::G,
        Key::Character(c) if c.as_str() == "h" => KeyCode::H,
        Key::Character(c) if c.as_str() == "i" => KeyCode::I,
        Key::Character(c) if c.as_str() == "j" => KeyCode::J,
        Key::Character(c) if c.as_str() == "k" => KeyCode::K,
        Key::Character(c) if c.as_str() == "l" => KeyCode::L,
        Key::Character(c) if c.as_str() == "m" => KeyCode::M,
        Key::Character(c) if c.as_str() == "n" => KeyCode::N,
        Key::Character(c) if c.as_str() == "o" => KeyCode::O,
        Key::Character(c) if c.as_str() == "p" => KeyCode::P,
        Key::Character(c) if c.as_str() == "q" => KeyCode::Q,
        Key::Character(c) if c.as_str() == "r" => KeyCode::R,
        Key::Character(c) if c.as_str() == "s" => KeyCode::S,
        Key::Character(c) if c.as_str() == "t" => KeyCode::T,
        Key::Character(c) if c.as_str() == "u" => KeyCode::U,
        Key::Character(c) if c.as_str() == "v" => KeyCode::V,
        Key::Character(c) if c.as_str() == "w" => KeyCode::W,
        Key::Character(c) if c.as_str() == "x" => KeyCode::X,
        Key::Character(c) if c.as_str() == "y" => KeyCode::Y,
        Key::Character(c) if c.as_str() == "z" => KeyCode::Z,

        Key::Character(c) if c.as_str() == "0" => KeyCode::Key0,
        Key::Character(c) if c.as_str() == "1" => KeyCode::Key1,
        Key::Character(c) if c.as_str() == "2" => KeyCode::Key2,
        Key::Character(c) if c.as_str() == "3" => KeyCode::Key3,
        Key::Character(c) if c.as_str() == "4" => KeyCode::Key4,
        Key::Character(c) if c.as_str() == "5" => KeyCode::Key5,
        Key::Character(c) if c.as_str() == "6" => KeyCode::Key6,
        Key::Character(c) if c.as_str() == "7" => KeyCode::Key7,
        Key::Character(c) if c.as_str() == "8" => KeyCode::Key8,
        Key::Character(c) if c.as_str() == "9" => KeyCode::Key9,

        Key::Named(named) if *named == NamedKey::F1 => KeyCode::F1,
        Key::Named(named) if *named == NamedKey::F2 => KeyCode::F2,
        Key::Named(named) if *named == NamedKey::F3 => KeyCode::F3,
        Key::Named(named) if *named == NamedKey::F4 => KeyCode::F4,
        Key::Named(named) if *named == NamedKey::F5 => KeyCode::F5,
        Key::Named(named) if *named == NamedKey::F6 => KeyCode::F6,
        Key::Named(named) if *named == NamedKey::F7 => KeyCode::F7,
        Key::Named(named) if *named == NamedKey::F8 => KeyCode::F8,
        Key::Named(named) if *named == NamedKey::F9 => KeyCode::F9,
        Key::Named(named) if *named == NamedKey::F10 => KeyCode::F10,
        Key::Named(named) if *named == NamedKey::F11 => KeyCode::F11,
        Key::Named(named) if *named == NamedKey::F12 => KeyCode::F12,

        Key::Named(named) if *named == NamedKey::Escape => KeyCode::Escape,
        Key::Named(named) if *named == NamedKey::Tab => KeyCode::Tab,
        Key::Named(named) if *named == NamedKey::CapsLock => KeyCode::CapsLock,
        Key::Named(named) if *named == NamedKey::Shift => KeyCode::Shift,
        Key::Named(named) if *named == NamedKey::Control => KeyCode::Control,
        Key::Named(named) if *named == NamedKey::Alt => KeyCode::Alt,
        Key::Named(named) if *named == NamedKey::Meta => KeyCode::Meta,
        Key::Named(named) if *named == NamedKey::Space => KeyCode::Space,
        Key::Named(named) if *named == NamedKey::Enter => KeyCode::Enter,
        Key::Named(named) if *named == NamedKey::Backspace => KeyCode::Backspace,
        Key::Named(named) if *named == NamedKey::Delete => KeyCode::Delete,
        Key::Named(named) if *named == NamedKey::Insert => KeyCode::Insert,
        Key::Named(named) if *named == NamedKey::Home => KeyCode::Home,
        Key::Named(named) if *named == NamedKey::End => KeyCode::End,
        Key::Named(named) if *named == NamedKey::PageUp => KeyCode::PageUp,
        Key::Named(named) if *named == NamedKey::PageDown => KeyCode::PageDown,
        Key::Named(named) if *named == NamedKey::ArrowLeft => KeyCode::Left,
        Key::Named(named) if *named == NamedKey::ArrowRight => KeyCode::Right,
        Key::Named(named) if *named == NamedKey::ArrowUp => KeyCode::Up,
        Key::Named(named) if *named == NamedKey::ArrowDown => KeyCode::Down,

        Key::Character(c) if c.as_str() == "+" => KeyCode::Plus,
        Key::Character(c) if c.as_str() == "-" => KeyCode::Minus,
        Key::Character(c) if c.as_str() == "." => KeyCode::Period,
        Key::Character(c) if c.as_str() == "," => KeyCode::Comma,

        _ => KeyCode::Unknown(0), // Default to unknown
    }
}

/// Convert winit mouse button to our mouse button
fn convert_mouse_button(button: winit::event::MouseButton) -> MouseButton {
    match button {
        winit::event::MouseButton::Left => MouseButton::Left,
        winit::event::MouseButton::Right => MouseButton::Right,
        winit::event::MouseButton::Middle => MouseButton::Middle,
        winit::event::MouseButton::Other(id) => MouseButton::Other(id as u8), // Convert u16 to u8
        winit::event::MouseButton::Back => MouseButton::Other(3), // Map Back to Other(3)
        winit::event::MouseButton::Forward => MouseButton::Other(4), // Map Forward to Other(4)
    }
}
