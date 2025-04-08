//! ELM Architecture Implementation
//!
//! This module implements the ELM architecture (Model-View-Update).

use std::marker::PhantomData;
use anyhow::Result;

use crate::model::Model;
use crate::message::Message;
use crate::scene::Scene;
use crate::renderer::Renderer;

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
    /// Update function
    updater: U,
    /// View function
    viewer: V,
    /// Scene created from the model
    scene: Scene,
    /// Message queue
    message_queue: Vec<Msg>,
    /// Phantom data for type inference
    _phantom: PhantomData<(M, Msg, U, V)>,
}

impl<M, Msg, U, V> ElmApp<M, Msg, U, V>
where
    M: Model,
    Msg: Message,
    U: Update<M, Msg>,
    V: View<M>,
{
    /// Create a new ELM application
    pub fn new(model: M, updater: U, viewer: V) -> Result<Self> {
        let scene = viewer.view(&model)?;
        
        Ok(Self {
            model,
            updater,
            viewer,
            scene,
            message_queue: Vec::new(),
            _phantom: PhantomData,
        })
    }
    
    /// Dispatch a message to the application
    pub fn dispatch(&mut self, message: Msg) {
        self.message_queue.push(message);
    }
    
    /// Process all pending messages and update the model and view
    pub fn process_messages(&mut self) -> Result<()> {
        // Process all messages in the queue
        while let Some(message) = self.message_queue.pop() {
            // Update the model
            let new_model = self.updater.update(&self.model, &message)?;
            
            // If the model changed, update the view
            if !self.model.eq(&new_model) {
                self.model = new_model;
                self.scene = self.viewer.view(&self.model)?;
            }
        }
        
        Ok(())
    }
    
    /// Render the current scene
    pub fn render(&self, renderer: &mut dyn Renderer) -> Result<()> {
        renderer.render(&self.scene)
    }
    
    /// Get a reference to the current model
    pub fn model(&self) -> &M {
        &self.model
    }
    
    /// Get a reference to the current scene
    pub fn scene(&self) -> &Scene {
        &self.scene
    }
}