//! Application Wrapper
//!
//! This module provides a high-level wrapper for applications.

use std::time::{Duration, Instant};

use anyhow::Result;
use gftd_pal::event::{ApplicationEvent, InputEvent};
use gftd_pal::{Event, EventLoop, InputState, Window, WindowEvent};

use crate::elm::{ElmApp, Update, View};
use crate::message::Message;
use crate::model::Model;
use crate::renderer::{RenderContext, Renderer};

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
    /// Initial model - required
    model: M,
    /// Update function - required
    updater: U,
    /// View function - required
    viewer: V,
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
        // Initialize the renderer if it exists
        if let Some(renderer) = &mut self.renderer {
            renderer.init()?;
        }

        // Mark as running
        self.running = true;

        Ok(())
    }

    /// Run the application main loop
    pub fn run(mut self) -> anyhow::Result<()> {
        // Initialize the application
        self.init()?;

        // Main loop
        let mut last_frame = std::time::Instant::now();

        // Now this call is valid as it consumes self.event_loop
        self.event_loop.run()?;

        // Note: Cleanup might not be reached if event_loop.run blocks indefinitely
        // or exits the process. Consider cleanup strategies if needed.
        // self.cleanup()?;

        Ok(())
    }

    /// Update the application state
    fn update(
        &mut self,
        delta_seconds: f32,
        elapsed_seconds: f32,
        input: &InputState,
    ) -> Result<()> {
        // Update the timer
        self.timer.update();

        // Update the render context
        self.render_context.update(elapsed_seconds, delta_seconds);

        // Update the renderer if it exists
        if let Some(renderer) = &mut self.renderer {
            renderer.update(elapsed_seconds, delta_seconds)?;
        }

        // Update the ELM application if it exists
        if let Some(elm) = &mut self.elm {
            elm.update(input)?;
        }

        Ok(())
    }

    /// Render a frame
    fn render(
        &mut self,
        _delta_seconds: f32,
        _elapsed_seconds: f32,
        _input: &InputState,
    ) -> Result<()> {
        // Render the current scene via the ELM app if it exists
        if let Some(elm) = &mut self.elm {
            if let Some(renderer) = &mut self.renderer {
                elm.render(renderer)?;
            }
        }

        Ok(())
    }

    /// Clean up resources
    fn cleanup(&mut self) -> Result<()> {
        // Clean up the renderer if it exists
        if let Some(renderer) = &mut self.renderer {
            renderer.cleanup()?;
        }

        Ok(())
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
    /// Requires initial model, updater, and viewer
    pub fn new(title: impl Into<String>, model: M, updater: U, viewer: V) -> Self {
        Self {
            title: title.into(),
            width: 800,
            height: 600,
            model,
            updater,
            viewer,
            renderer: None,
        }
    }

    /// Set the window dimensions
    pub fn with_dimensions(mut self, width: u32, height: u32) -> Self {
        self.width = width;
        self.height = height;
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
        let elm = ElmApp::new(self.model, self.updater, self.viewer, app.window.width(), app.window.height())?;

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
