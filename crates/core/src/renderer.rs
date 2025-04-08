//! Renderer Interface
//!
//! This module defines the renderer interface and context.

use anyhow::Result;
use crate::scene::{Scene, NodeId};
use std::collections::HashSet;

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
    /// Frame count since start
    pub frame_count: u64,
    /// Whether this is the initial frame
    pub is_first_frame: bool,
}

impl RenderContext {
    /// Create a new render context
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            time: 0.0,
            delta_time: 0.0,
            frame_count: 0,
            is_first_frame: true,
        }
    }
    
    /// Update the render context with new values
    pub fn update(&mut self, time: f32, delta_time: f32) {
        self.time = time;
        self.delta_time = delta_time;
        self.frame_count += 1;
        self.is_first_frame = false;
    }
    
    /// Update the render target size
    pub fn resize(&mut self, width: u32, height: u32) {
        self.width = width;
        self.height = height;
    }
}

/// Render statistics for performance monitoring
#[derive(Debug, Clone, Default)]
pub struct RenderStats {
    /// Time taken to render the frame in milliseconds
    pub render_time_ms: f32,
    /// Number of nodes rendered
    pub node_count: usize,
    /// Number of draw calls
    pub draw_call_count: usize,
    /// Number of triangles rendered
    pub triangle_count: usize,
    /// Number of nodes culled (not rendered)
    pub culled_node_count: usize,
}

impl RenderStats {
    /// Create a new render stats object
    pub fn new() -> Self {
        Self::default()
    }
    
    /// Reset all stats to zero
    pub fn reset(&mut self) {
        self.render_time_ms = 0.0;
        self.node_count = 0;
        self.draw_call_count = 0;
        self.triangle_count = 0;
        self.culled_node_count = 0;
    }
}

/// Trait for renderers
pub trait Renderer {
    /// Initialize the renderer
    fn init(&mut self) -> Result<()>;
    
    /// Render a scene
    fn render(&mut self, scene: &Scene, context: &RenderContext) -> Result<RenderStats>;
    
    /// Render only modified nodes in a scene (incremental rendering)
    fn render_incremental(&mut self, scene: &Scene, context: &RenderContext, 
                         modified_nodes: &HashSet<NodeId>) -> Result<RenderStats>;
    
    /// Resize the renderer's viewport
    fn resize(&mut self, width: u32, height: u32) -> Result<()>;
    
    /// Update the renderer's state
    fn update(&mut self, time: f32, delta_time: f32) -> Result<()>;
    
    /// Clean up renderer resources
    fn cleanup(&mut self) -> Result<()>;
    
    /// Get the current rendering statistics
    fn get_stats(&self) -> RenderStats;
}

/// A default implementation of the Renderer that does nothing but can be used as a placeholder
pub struct NullRenderer {
    stats: RenderStats,
}

impl NullRenderer {
    /// Create a new null renderer
    pub fn new() -> Self {
        Self {
            stats: RenderStats::new(),
        }
    }
}

impl Renderer for NullRenderer {
    fn init(&mut self) -> Result<()> {
        Ok(())
    }
    
    fn render(&mut self, _scene: &Scene, _context: &RenderContext) -> Result<RenderStats> {
        self.stats.reset();
        Ok(self.stats.clone())
    }
    
    fn render_incremental(&mut self, _scene: &Scene, _context: &RenderContext, 
                         _modified_nodes: &HashSet<NodeId>) -> Result<RenderStats> {
        self.stats.reset();
        Ok(self.stats.clone())
    }
    
    fn resize(&mut self, _width: u32, _height: u32) -> Result<()> {
        Ok(())
    }
    
    fn update(&mut self, _time: f32, _delta_time: f32) -> Result<()> {
        Ok(())
    }
    
    fn cleanup(&mut self) -> Result<()> {
        Ok(())
    }
    
    fn get_stats(&self) -> RenderStats {
        self.stats.clone()
    }
}

impl Default for NullRenderer {
    fn default() -> Self {
        Self::new()
    }
}