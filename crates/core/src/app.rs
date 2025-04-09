//! Application Wrapper
//!
//! This module provides a high-level wrapper for applications.

use std::time::{Duration, Instant};

use gftd_pal::{Event, EventLoop, InputState, WindowEvent, Window};
use gftd_pal::event::{InputEvent, ApplicationEvent};
use anyhow::Result;

use crate::elm::{ElmApp, Update, View};
use crate::model::Model;
use crate::message::Message;
use crate::renderer::{Renderer, RenderContext};

/// Application builder
pub struct AppBuilder<M, U, V, R>
where
    M: Model,
    U: Update<M>,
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

/// Application
pub struct App<M, U, V, R>
where
    M: Model,
    U: Update<M>,
    V: View<M>,
    R: Renderer,
{
    /// Main window
    pub window: Window,
    /// Event loop
    pub event_loop: EventLoop,
    /// Input state
    pub input: InputState,
    /// Timer
    pub timer: Timer,
    /// Render context
    pub render_context: RenderContext,
    /// Whether the application is running
    pub running: bool,
    /// Renderer
    pub renderer: Option<R>,
    /// ELM application
    pub elm: Option<ElmApp<M, U, V>>,
}

impl<M, U, V, R> App<M, U, V, R>
where
    M: Model,
    U: Update<M>,
    V: View<M>,
    R: Renderer,
{
    /// Create a new application
    pub fn new(window: Window, event_loop: EventLoop) -> anyhow::Result<Self> {
        let timer = Timer::new();
        
        // Create a new input state
        let input = InputState::default();
        
        let render_context = RenderContext::new(window.width(), window.height());
        
        Ok(Self {
            window,
            event_loop,
            timer,
            input,
            render_context,
            running: true,
            renderer: None,
            elm: None,
        })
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
    pub fn run(&mut self) -> anyhow::Result<()> {
        // Initialize the application
        self.init()?;
        
        // Main loop
        let mut last_frame = std::time::Instant::now();
        
        self.event_loop.run(move |event| {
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
                Event::UpdateFrame => {
                    // Calculate time deltas
                    let now = std::time::Instant::now();
                    let elapsed = now.duration_since(last_frame);
                    let delta_seconds = elapsed.as_secs_f32();
                    last_frame = now;
                    
                    // Update game state
                    self.update(
                        delta_seconds, 
                        elapsed.as_secs_f32(), 
                        &self.input
                    );
                    
                    // Render
                    self.render(
                        delta_seconds,
                        elapsed.as_secs_f32(),
                        &self.input
                    );
                    
                    false
                }
                _ => false,
            }
        })?;
        
        Ok(())
    }
    
    /// Update the application state
    fn update(&mut self, delta_seconds: f32, elapsed_seconds: f32, input: &InputState) -> Result<()> {
        // Update the timer
        self.timer.update();
        
        // Update the render context
        self.render_context.update(
            elapsed_seconds,
            delta_seconds,
        );
        
        // Update the renderer if it exists
        if let Some(renderer) = &mut self.renderer {
            renderer.update(
                elapsed_seconds,
                delta_seconds,
            )?;
        }
        
        // Update the ELM application if it exists
        if let Some(elm) = &mut self.elm {
            elm.update(input)?;
        }
        
        Ok(())
    }
    
    /// Render a frame
    fn render(&mut self, _delta_seconds: f32, _elapsed_seconds: f32, _input: &InputState) -> Result<()> {
        // Render the current scene via the ELM app if it exists
        if let Some(elm) = &mut self.elm {
            if let Some(renderer) = &mut self.renderer {
                elm.render(renderer)?;
            }
        }
        
        Ok(())
    }
    
    /// Clean up application resources
    fn cleanup(&mut self) -> Result<()> {
        // Clean up renderer resources
        self.renderer.cleanup()
    }
}

impl<M, U, V, R> AppBuilder<M, U, V, R>
where
    M: Model,
    U: Update<M>,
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
    pub fn build(self) -> anyhow::Result<App<M, U, V, R>> {
        // Create window and event loop
        let (window, event_loop) = gftd_pal::create_window(&self.title, self.width, self.height)?;
        
        // Create the app
        let mut app = App::new(window, event_loop)?;
        
        // Create the ELM application
        let elm = ElmApp::new(
            self.model, 
            self.updater, 
            self.viewer,
            app.window.width(), 
            app.window.height()
        )?;
        
        app.elm = Some(elm);
        app.renderer = self.renderer;
        
        Ok(app)
    }
}

/// Simple timer implementation
pub struct Timer {
    start_time: std::time::Instant,
    last_update: std::time::Instant,
    delta: std::time::Duration,
}

impl Timer {
    /// Create a new timer
    pub fn new() -> Self {
        let now = std::time::Instant::now();
        Self {
            start_time: now,
            last_update: now,
            delta: std::time::Duration::from_secs(0),
        }
    }
    
    /// Update the timer
    pub fn update(&mut self) {
        let now = std::time::Instant::now();
        self.delta = now.duration_since(self.last_update);
        self.last_update = now;
    }
    
    /// Get elapsed time in seconds since timer creation
    pub fn elapsed_seconds(&self) -> f32 {
        self.start_time.elapsed().as_secs_f32()
    }
    
    /// Get delta time in seconds since last update
    pub fn delta_seconds(&self) -> f32 {
        self.delta.as_secs_f32()
    }
}