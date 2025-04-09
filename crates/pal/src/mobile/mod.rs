//! Mobile platform implementations for iOS and Android
//!
//! This module provides platform-specific implementations for iOS and Android,
//! handling window management, input events, and platform-specific functionality.

#[cfg(target_os = "ios")]
mod ios;

#[cfg(target_os = "android")]
mod android;

use crate::{
    Event, EventLoop, EventLoopBuilder, InputState, KeyboardInput, 
    MouseButton, TouchInput, Window, WindowBuilder
};
use anyhow::Result;

/// Initialize the platform-specific mobile environment
pub fn init() -> Result<()> {
    cfg_if::cfg_if! {
        if #[cfg(target_os = "ios")] {
            ios::init()
        } else if #[cfg(target_os = "android")] {
            android::init()
        } else {
            Err(anyhow::anyhow!("Unsupported mobile platform"))
        }
    }
}

/// Build an event loop for the current mobile platform
pub fn build_event_loop(builder: EventLoopBuilder) -> Result<EventLoop> {
    cfg_if::cfg_if! {
        if #[cfg(target_os = "ios")] {
            ios::build_event_loop(builder)
        } else if #[cfg(target_os = "android")] {
            android::build_event_loop(builder)
        } else {
            Err(anyhow::anyhow!("Unsupported mobile platform"))
        }
    }
}

/// Build a window for the current mobile platform
pub fn build_window(builder: WindowBuilder) -> Result<Window> {
    cfg_if::cfg_if! {
        if #[cfg(target_os = "ios")] {
            ios::build_window(builder)
        } else if #[cfg(target_os = "android")] {
            android::build_window(builder)
        } else {
            Err(anyhow::anyhow!("Unsupported mobile platform"))
        }
    }
}

/// Process an input event for mobile platforms
pub fn process_input_event(event: &Event, input_state: &mut InputState) {
    match event {
        Event::Touch(touch_input) => {
            // Update touch points
            match touch_input.phase {
                crate::TouchPhase::Started => {
                    input_state.touch_points.insert(touch_input.id, *touch_input);
                }
                crate::TouchPhase::Moved => {
                    if let Some(existing) = input_state.touch_points.get_mut(&touch_input.id) {
                        *existing = *touch_input;
                    }
                }
                crate::TouchPhase::Ended | crate::TouchPhase::Cancelled => {
                    input_state.touch_points.remove(&touch_input.id);
                }
            }
        }
        _ => {}
    }
}

/// Convert device pixel coordinates to logical coordinates based on the device's pixel ratio
pub fn device_to_logical(x: f32, y: f32, pixel_ratio: f32) -> (f32, f32) {
    (x / pixel_ratio, y / pixel_ratio)
}

/// Convert logical coordinates to device pixel coordinates based on the device's pixel ratio
pub fn logical_to_device(x: f32, y: f32, pixel_ratio: f32) -> (f32, f32) {
    (x * pixel_ratio, y * pixel_ratio)
} 