//! Input handling abstraction
//!
//! This module provides a unified API for handling keyboard, mouse, and touch inputs
//! across different platforms.

use std::collections::HashMap;

/// Keyboard input event
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct KeyboardInput {
    /// The key code (platform-independent)
    pub key_code: KeyCode,
    /// Whether the key is pressed or released
    pub pressed: bool,
    /// Modifier keys that are active
    pub modifiers: Modifiers,
}

/// Mouse buttons
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MouseButton {
    /// Left mouse button
    Left,
    /// Right mouse button
    Right,
    /// Middle mouse button
    Middle,
    /// Other mouse buttons (e.g., side buttons)
    Other(u8),
}

/// Touch input event
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TouchInput {
    /// Unique identifier for the touch point
    pub id: u64,
    /// Touch location X coordinate
    pub x: f32,
    /// Touch location Y coordinate
    pub y: f32,
    /// Touch phase (started, moved, ended, canceled)
    pub phase: TouchPhase,
}

/// Touch input phases
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TouchPhase {
    /// Touch has begun
    Started,
    /// Touch position has changed
    Moved,
    /// Touch has ended
    Ended,
    /// Touch has been canceled
    Canceled,
}

/// Keyboard key codes (platform-independent)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeyCode {
    // Alphabetic keys
    A,
    B,
    C,
    D,
    E,
    F,
    G,
    H,
    I,
    J,
    K,
    L,
    M,
    N,
    O,
    P,
    Q,
    R,
    S,
    T,
    U,
    V,
    W,
    X,
    Y,
    Z,

    // Numeric keys
    Key0,
    Key1,
    Key2,
    Key3,
    Key4,
    Key5,
    Key6,
    Key7,
    Key8,
    Key9,

    // Function keys
    F1,
    F2,
    F3,
    F4,
    F5,
    F6,
    F7,
    F8,
    F9,
    F10,
    F11,
    F12,

    // Special keys
    Escape,
    Tab,
    CapsLock,
    Shift,
    Control,
    Alt,
    Meta,
    Space,
    Enter,
    Backspace,
    Delete,
    Insert,
    Home,
    End,
    PageUp,
    PageDown,
    Left,
    Right,
    Up,
    Down,

    // Additional special keys
    Plus,
    Minus,
    Period,
    Comma,

    // Unknown key
    Unknown(u32),
}

/// Keyboard modifier keys
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Modifiers {
    /// Shift key is pressed
    pub shift: bool,
    /// Control key is pressed
    pub ctrl: bool,
    /// Alt key is pressed
    pub alt: bool,
    /// Meta key (Command on macOS, Windows key on Windows) is pressed
    pub meta: bool,
}

impl Modifiers {
    /// Create a new empty modifier set
    pub fn new() -> Self {
        Self {
            shift: false,
            ctrl: false,
            alt: false,
            meta: false,
        }
    }
}

impl Default for Modifiers {
    fn default() -> Self {
        Self::new()
    }
}

/// Keyboard state tracking
#[derive(Debug, Clone)]
pub struct KeyboardState {
    /// Key states (pressed or not)
    pub key_states: HashMap<KeyCode, bool>,
    /// Modifier keys state
    pub modifiers: Modifiers,
}

impl Default for KeyboardState {
    fn default() -> Self {
        Self {
            key_states: HashMap::new(),
            modifiers: Modifiers::default(),
        }
    }
}

/// Mouse state tracking
#[derive(Debug, Clone)]
pub struct MouseState {
    /// Mouse button states (pressed or not)
    pub mouse_button_states: HashMap<MouseButton, bool>,
    /// Cursor position (x, y)
    pub cursor_position: (f32, f32),
}

impl Default for MouseState {
    fn default() -> Self {
        Self {
            mouse_button_states: HashMap::new(),
            cursor_position: (0.0, 0.0),
        }
    }
}

/// The current input state
#[derive(Debug, Clone)]
pub struct InputState {
    /// The current keyboard state
    pub keyboard: KeyboardState,
    /// The current mouse state
    pub mouse: MouseState,
    /// The touch points indexed by their id
    pub touch_points: HashMap<u64, TouchInput>,
}

impl Default for InputState {
    fn default() -> Self {
        Self {
            keyboard: KeyboardState::default(),
            mouse: MouseState::default(),
            touch_points: HashMap::new(),
        }
    }
}

impl InputState {
    /// Update keyboard state
    pub fn update_key(&mut self, key: KeyCode, pressed: bool) {
        self.keyboard.key_states.insert(key, pressed);
    }

    /// Update mouse button state
    pub fn update_mouse_button(&mut self, button: MouseButton, pressed: bool) {
        self.mouse.mouse_button_states.insert(button, pressed);
    }

    /// Update cursor position
    pub fn update_cursor_position(&mut self, x: f32, y: f32) {
        self.mouse.cursor_position = (x, y);
    }

    /// Update touch point
    pub fn update_touch(&mut self, touch: TouchInput) {
        if touch.phase == TouchPhase::Ended || touch.phase == TouchPhase::Canceled {
            self.touch_points.remove(&touch.id);
        } else {
            self.touch_points.insert(touch.id, touch);
        }
    }

    /// Update modifier keys
    pub fn update_modifiers(&mut self, modifiers: Modifiers) {
        self.keyboard.modifiers = modifiers;
    }

    /// Check if a key is pressed
    pub fn is_key_pressed(&self, key: KeyCode) -> bool {
        *self.keyboard.key_states.get(&key).unwrap_or(&false)
    }

    /// Check if a mouse button is pressed
    pub fn is_mouse_button_pressed(&self, button: MouseButton) -> bool {
        *self
            .mouse
            .mouse_button_states
            .get(&button)
            .unwrap_or(&false)
    }

    /// Get the current cursor position
    pub fn cursor_position(&self) -> (f32, f32) {
        self.mouse.cursor_position
    }

    /// Get active touch points
    pub fn touch_points(&self) -> impl Iterator<Item = &TouchInput> {
        self.touch_points.values()
    }

    /// Get current modifier keys state
    pub fn modifiers(&self) -> Modifiers {
        self.keyboard.modifiers
    }
}
