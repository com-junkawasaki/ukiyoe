//! ELM Architecture Implementation
//!
//! This module implements the ELM architecture (Model-View-Update).

use std::marker::PhantomData;
use std::collections::HashSet;
use std::time::Instant;
use anyhow::Result;

use crate::model::Model;
use crate::message::Message;
use crate::scene::{Scene, NodeId};
use crate::renderer::{Renderer, RenderContext, RenderStats};

/// Trait for updating a model based on a message
pub trait Update<M, Msg>
where
    M: Model,
    Msg: Message,
{
    /// Update the model based on a message
    fn update(&self, model: &M, message: &Msg) -> Result<M>;
}

/// Trait for creating a view (scene) from a model
pub trait View<M>
where
    M: Model,
{
    /// Create a view (scene) from a model
    fn view(&self, model: &M) -> Result<Scene>;
    
    /// Create a view incrementally, updating only parts affected by model changes
    /// By default, this calls the regular view method, but can be overridden for optimization
    fn view_incremental(&self, old_model: &M, new_model: &M, old_scene: &Scene) -> Result<(Scene, HashSet<NodeId>)> {
        // Default implementation creates a new scene and marks all nodes as modified
        let new_scene = self.view(new_model)?;
        let modified = new_scene.nodes.keys().cloned().collect();
        Ok((new_scene, modified))
    }
}

/// ELM application structure
pub struct ElmApp<M, Msg, U, V>
where
    M: Model,
    Msg: Message,
    U: Update<M, Msg>,
    V: View<M>,
{
    /// Current model (state)
    model: M,
    /// Previous model, for diff calculations
    prev_model: Option<M>,
    /// Update function
    updater: U,
    /// View function
    viewer: V,
    /// Scene created from the model
    scene: Scene,
    /// Set of modified nodes since last render
    modified_nodes: HashSet<NodeId>,
    /// Message queue
    message_queue: Vec<Msg>,
    /// Rendering context
    render_context: RenderContext,
    /// Last render statistics
    last_render_stats: RenderStats,
    /// Whether to use incremental updates
    use_incremental: bool,
    /// App start time
    start_time: Instant,
    /// Last update time
    last_update_time: Instant,
    /// Phantom data for type inference
    _phantom: PhantomData<(M, Msg, U, V)>,
}

impl<M, Msg, U, V> ElmApp<M, Msg, U, V>
where
    M: Model + Clone,
    Msg: Message,
    U: Update<M, Msg>,
    V: View<M>,
{
    /// Create a new ELM application
    pub fn new(model: M, updater: U, viewer: V, width: u32, height: u32) -> Result<Self> {
        let scene = viewer.view(&model)?;
        let modified_nodes = scene.nodes.keys().cloned().collect();
        let now = Instant::now();
        
        Ok(Self {
            model: model.clone(),
            prev_model: None,
            updater,
            viewer,
            scene,
            modified_nodes,
            message_queue: Vec::new(),
            render_context: RenderContext::new(width, height),
            last_render_stats: RenderStats::default(),
            use_incremental: true,
            start_time: now,
            last_update_time: now,
            _phantom: PhantomData,
        })
    }
    
    /// Dispatch a message to the application
    pub fn dispatch(&mut self, message: Msg) {
        self.message_queue.push(message);
    }
    
    /// Process all pending messages and update the model and view
    pub fn process_messages(&mut self) -> Result<()> {
        if self.message_queue.is_empty() {
            return Ok(());
        }
        
        // Store the old model for incremental updates
        let old_model = self.model.clone();
        let had_prev_model = self.prev_model.is_some();
        
        // Process all messages in the queue
        while let Some(message) = self.message_queue.pop() {
            // Update the model
            let new_model = self.updater.update(&self.model, &message)?;
            
            // If the model changed, update the view
            if !self.model.eq(&new_model) {
                // Store the previous model for diffing
                if !had_prev_model {
                    self.prev_model = Some(self.model.clone());
                }
                
                self.model = new_model;
            }
        }
        
        // Update the view if the model changed
        if self.prev_model.is_some() {
            self.update_view(&old_model)?;
            self.prev_model = None;
        }
        
        Ok(())
    }
    
    /// Update the view based on model changes
    fn update_view(&mut self, old_model: &M) -> Result<()> {
        if self.use_incremental {
            // Try to update incrementally
            let (new_scene, modified) = self.viewer.view_incremental(old_model, &self.model, &self.scene)?;
            self.scene = new_scene;
            self.modified_nodes = modified;
        } else {
            // Full update
            self.scene = self.viewer.view(&self.model)?;
            self.modified_nodes = self.scene.nodes.keys().cloned().collect();
        }
        
        Ok(())
    }
    
    /// Render the current scene
    pub fn render(&mut self, renderer: &mut dyn Renderer) -> Result<()> {
        // Update timing
        let now = Instant::now();
        let elapsed = now.duration_since(self.start_time).as_secs_f32();
        let delta = now.duration_since(self.last_update_time).as_secs_f32();
        self.last_update_time = now;
        
        // Update render context
        self.render_context.update(elapsed, delta);
        
        // Choose rendering method
        let stats = if self.use_incremental && !self.modified_nodes.is_empty() && !self.render_context.is_first_frame {
            // Use incremental rendering
            renderer.render_incremental(&self.scene, &self.render_context, &self.modified_nodes)?
        } else {
            // Use full rendering
            renderer.render(&self.scene, &self.render_context)?
        };
        
        // Save render stats
        self.last_render_stats = stats;
        
        // Clear modified nodes
        self.modified_nodes.clear();
        
        Ok(())
    }
    
    /// Resize the viewport
    pub fn resize(&mut self, width: u32, height: u32) -> Result<()> {
        self.render_context.resize(width, height);
        Ok(())
    }
    
    /// Enable or disable incremental updates
    pub fn set_incremental_updates(&mut self, enabled: bool) {
        self.use_incremental = enabled;
    }
    
    /// Get a reference to the current model
    pub fn model(&self) -> &M {
        &self.model
    }
    
    /// Get a reference to the current scene
    pub fn scene(&self) -> &Scene {
        &self.scene
    }
    
    /// Get the last render statistics
    pub fn render_stats(&self) -> &RenderStats {
        &self.last_render_stats
    }
    
    /// Get the current render context
    pub fn render_context(&self) -> &RenderContext {
        &self.render_context
    }
}