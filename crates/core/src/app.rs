//! Application Wrapper
//!
//! This module provides a high-level wrapper for applications.

use anyhow::Result;
use std::time::{Duration, Instant};

use gftd_pal as pal;
use pal::{Event, EventLoop, InputState, Timer, Window, WindowEvent};
use pal::event::{InputEvent, ApplicationEvent};

use crate::elm::{ElmApp, Update, View};
use crate::model::Model;
use crate::message::Message;
use crate::renderer::{Renderer, RenderContext};

/// Application wrapper
pub struct App<M, Msg, U, V, R>
where
    M: Model,
    Msg: Message,
    U: Update<M, Msg>,
    V: View<M>,
    R: Renderer,
{
    /// ELM application
    elm: ElmApp<M, Msg, U, V>,
    /// Renderer
    renderer: R,
    /// Window
    window: Window,
    /// Event loop
    event_loop: EventLoop,
    /// Input state
    input: InputState,
    /// Timer for frame timing
    timer: Timer,
    /// Render context
    render_context: RenderContext,
    /// Running flag
    running: bool,
}

impl<M, Msg, U, V, R> App<M, Msg, U, V, R>
where
    M: Model,
    Msg: Message,
    U: Update<M, Msg>,
    V: View<M>,
    R: Renderer,
{
    /// Create a new application
    pub fn new(elm: ElmApp<M, Msg, U, V>, renderer: R, window: Window, event_loop: EventLoop) -> Self {
        let timer = Timer::new();
        let input = InputState::new();
        let render_context = RenderContext::new(window.width, window.height);
        
        Self {
            elm,
            renderer,
            window,
            event_loop,
            input,
            timer,
            render_context,
            running: false,
        }
    }
    
    /// Initialize the application
    pub fn init(&mut self) -> Result<()> {
        // Initialize the renderer
        self.renderer.init()?;
        
        // Mark as running
        self.running = true;
        
        Ok(())
    }
    
    /// Run the application main loop
    pub fn run(mut self) -> Result<()> {
        // Initialize the application
        self.init()?;
        
        // Add event handler to the event loop
        self.event_loop.add_handler(move |event| {
            // Handle the event
            match event {
                Event::Window(WindowEvent::Resized { width, height }) => {
                    self.render_context.resize(*width, *height);
                    if let Err(err) = self.renderer.resize(*width, *height) {
                        log::error!("Error resizing renderer: {}", err);
                    }
                    false
                }
                Event::Window(WindowEvent::CloseRequested) => {
                    self.running = false;
                    false
                }
                Event::Input(input_event) => {
                    // Handle input events
                    // In a real implementation, you'd convert these to messages
                    // and dispatch them to the ELM app
                    match input_event {
                        InputEvent::KeyboardInput(input) => {
                            // Update input state
                            self.input.update_key(input.key_code, input.pressed);
                            
                            // Example message creation (to be implemented properly)
                            // self.elm.dispatch(Msg::KeyPressed(input.key_code));
                            false
                        }
                        // Handle other input events...
                        _ => false,
                    }
                }
                Event::Application(ApplicationEvent::Exit) => {
                    self.running = false;
                    false
                }
                _ => false,
            }
        });
        
        // Run the event loop
        self.event_loop.run()
    }
    
    /// Update the application state
    fn update(&mut self) -> Result<()> {
        // Update the timer
        self.timer.update();
        
        // Update the render context
        self.render_context.update(
            self.timer.elapsed_seconds(),
            self.timer.delta_seconds(),
        );
        
        // Update the renderer
        self.renderer.update(
            self.timer.elapsed_seconds(),
            self.timer.delta_seconds(),
        )?;
        
        // Process all pending messages
        self.elm.process_messages()?;
        
        Ok(())
    }
    
    /// Render a frame
    fn render(&mut self) -> Result<()> {
        // Render the current scene
        self.elm.render(&mut self.renderer)
    }
    
    /// Clean up application resources
    fn cleanup(&mut self) -> Result<()> {
        // Clean up renderer resources
        self.renderer.cleanup()
    }
}

/// Builder for creating applications
pub struct AppBuilder<M, Msg, U, V, R>
where
    M: Model,
    Msg: Message,
    U: Update<M, Msg>,
    V: View<M>,
    R: Renderer,
{
    /// Application title
    title: String,
    /// Window width
    width: u32,
    /// Window height
    height: u32,
    /// Initial model
    model: Option<M>,
    /// Update function
    updater: Option<U>,
    /// View function
    viewer: Option<V>,
    /// Renderer
    renderer: Option<R>,
}

impl<M, Msg, U, V, R> AppBuilder<M, Msg, U, V, R>
where
    M: Model,
    Msg: Message,
    U: Update<M, Msg>,
    V: View<M>,
    R: Renderer,
{
    /// Create a new application builder
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            width: 800,
            height: 600,
            model: None,
            updater: None,
            viewer: None,
            renderer: None,
        }
    }
    
    /// Set the window dimensions
    pub fn with_dimensions(mut self, width: u32, height: u32) -> Self {
        self.width = width;
        self.height = height;
        self
    }
    
    /// Set the initial model
    pub fn with_model(mut self, model: M) -> Self {
        self.model = Some(model);
        self
    }
    
    /// Set the update function
    pub fn with_updater(mut self, updater: U) -> Self {
        self.updater = Some(updater);
        self
    }
    
    /// Set the view function
    pub fn with_viewer(mut self, viewer: V) -> Self {
        self.viewer = Some(viewer);
        self
    }
    
    /// Set the renderer
    pub fn with_renderer(mut self, renderer: R) -> Self {
        self.renderer = Some(renderer);
        self
    }
    
    /// Build the application
    pub fn build(self) -> Result<App<M, Msg, U, V, R>> {
        // Initialize the platform
        pal::init()?;
        
        // Create window and event loop
        let (window, event_loop) = pal::create_window(&self.title, self.width, self.height)?;
        
        // Create the ELM application
        let model = self.model.unwrap_or_else(M::new);
        let updater = self.updater.ok_or_else(|| anyhow::anyhow!("Updater not provided"))?;
        let viewer = self.viewer.ok_or_else(|| anyhow::anyhow!("Viewer not provided"))?;
        let elm = ElmApp::new(model, updater, viewer)?;
        
        // Create the renderer
        let renderer = self.renderer.ok_or_else(|| anyhow::anyhow!("Renderer not provided"))?;
        
        // Create the application
        let app = App::new(elm, renderer, window, event_loop);
        
        Ok(app)
    }
}