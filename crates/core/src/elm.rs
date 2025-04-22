//! ELM Architecture Implementation
//!
//! This module implements the ELM architecture (Model-View-Update).

use anyhow::Result;
use std::collections::HashSet;
use std::marker::PhantomData;
use std::time::Instant;

use crate::model::Model;
use crate::renderer::{RenderContext, RenderStats, Renderer};
use crate::scene::{NodeId, Scene};
use hokusai_pal::InputState;

/// Update trait for ELM applications
pub trait Update<M>
where
    M: Model,
{
    /// Update the model based on input
    fn update(&self, model: &mut M, input: &InputState) -> Result<()>;
}

/// View trait for ELM applications
pub trait View<M>
where
    M: Model,
{
    /// Render the model to a scene
    fn view(&self, model: &M) -> Result<Scene>;

    /// Update an existing scene based on model changes
    fn patch(
        &self,
        old_model: &M,
        new_model: &M,
        old_scene: &Scene,
    ) -> Result<(Scene, HashSet<NodeId>)> {
        // Default implementation just creates a new scene
        let scene = self.view(new_model)?;
        // Return all nodes as modified
        let mut modified = HashSet::new();
        for node_id in scene.nodes.keys() {
            modified.insert(*node_id);
        }
        Ok((scene, modified))
    }
}

/// ELM application
pub struct ElmApp<M, U, V>
where
    M: Model,
    U: Update<M>,
    V: View<M>,
{
    /// Model
    model: M,
    /// Update function
    updater: U,
    /// View function
    viewer: V,
    /// Current scene
    scene: Scene,
    /// Width
    width: u32,
    /// Height
    height: u32,
    /// Previous model, for diff calculations
    prev_model: Option<M>,
    /// Set of modified nodes since last render
    modified_nodes: HashSet<NodeId>,
    /// Message queue
    message_queue: Vec<InputState>,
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
    _phantom: PhantomData<(M, U, V)>,
}

impl<M, U, V> ElmApp<M, U, V>
where
    M: Model + Clone,
    U: Update<M>,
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
            width,
            height,
        })
    }

    /// Dispatch a message to the application
    pub fn dispatch(&mut self, message: InputState) {
        self.message_queue.push(message);
    }

    /// Process all pending input and update the model/view
    pub fn update(&mut self, input: &InputState) -> Result<()> {
        // Update the model based on input
        let old_model = self.model.clone();
        self.updater.update(&mut self.model, input)?;

        // Check if the model changed
        if self.model != old_model {
            // Update the view based on the new model
            self.prev_model = Some(old_model);

            // Update the scene either incrementally or from scratch
            if let Some(old_model) = &self.prev_model {
                // Try to update incrementally
                let (new_scene, modified) =
                    self.viewer.patch(old_model, &self.model, &self.scene)?;
                self.scene = new_scene;
                self.modified_nodes = modified;
            } else {
                // Full update
                self.scene = self.viewer.view(&self.model)?;
                // Mark all nodes as modified
                self.modified_nodes = self.scene.nodes.keys().cloned().collect();
            }
        }

        Ok(())
    }

    /// Render the current scene
    pub fn render(&mut self, renderer: &mut dyn Renderer) -> Result<()> {
        // Render the scene
        let stats = if self.use_incremental && !self.modified_nodes.is_empty() {
            renderer.render_incremental(&self.scene, &self.render_context, &self.modified_nodes)?
        } else {
            renderer.render(&self.scene, &self.render_context)?
        };

        // Update render stats
        self.last_render_stats = stats;

        // Clear the modified nodes set after rendering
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
