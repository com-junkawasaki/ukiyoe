//! Renderer Interface
//!
//! This module defines the renderer interface and context.

use anyhow::Result;
use crate::scene::Scene;

/// Rendering context containing state for rendering
pub struct RenderContext {
    /// Current width of the render target
    pub width: u32,
    /// Current height of the render target
    pub height: u32,
    /// Current time in seconds
    pub time: f32,
    /// Time since last frame in seconds
    pub delta_time: f32,
}

impl RenderContext {
    /// Create a new render context
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            time: 0.0,
            delta_time: 0.0,
        }
    }
    
    /// Update the render context with new values
    pub fn update(&mut self, time: f32, delta_time: f32) {
        self.time = time;
        self.delta_time = delta_time;
    }
    
    /// Update the render target size
    pub fn resize(&mut self, width: u32, height: u32) {
        self.width = width;
        self.height = height;
    }
}

/// Trait for renderers
pub trait Renderer {
    /// Initialize the renderer
    fn init(&mut self) -> Result<()>;
    
    /// Render a scene
    fn render(&mut self, scene: &Scene) -> Result<()>;
    
    /// Resize the renderer's viewport
    fn resize(&mut self, width: u32, height: u32) -> Result<()>;
    
    /// Update the renderer's state
    fn update(&mut self, time: f32, delta_time: f32) -> Result<()>;
    
    /// Clean up renderer resources
    fn cleanup(&mut self) -> Result<()>;
}