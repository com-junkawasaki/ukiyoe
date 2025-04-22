// UI example module
mod tailwind;
mod tsx_parser;
mod renderer;

use hokusai_core::{Engine, EngineConfig, StateManager};
use hokusai_ui::UI;
use std::sync::Arc;
use winit::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};

// Re-exports
pub use tailwind::TailwindProcessor;
pub use tsx_parser::TsxParser;
pub use renderer::UIRenderer;

pub fn run() {
    env_logger::init();
    
    // Set up the event loop and window
    let event_loop = EventLoop::new().unwrap();
    let window = WindowBuilder::new()
        .with_title("Hokusai TSX & Tailwind Example")
        .with_inner_size(winit::dpi::LogicalSize::new(800.0, 600.0))
        .build(&event_loop)
        .unwrap();
    
    // Create the Hokusai engine
    let engine_config = EngineConfig::default();
    let mut engine = pollster::block_on(Engine::new(
        Arc::new(window),
        &engine_config,
        StateManager::new(),
    ))
    .unwrap();
    
    // Create UI instance
    let ui = UI::new();
    
    // Create our TSX parser and Tailwind processor
    let tsx_parser = TsxParser::new();
    let tailwind_processor = TailwindProcessor::new();
    let ui_renderer = UIRenderer::new();
    
    // Sample TSX component
    let tsx_code = include_str!("sample_component.tsx");
    
    // Sample CSS
    let css_code = include_str!("sample_styles.css");
    
    // Parse the TSX code
    let parsed_component = tsx_parser.parse(tsx_code);
    
    // Process Tailwind classes
    let processed_styles = tailwind_processor.process(&parsed_component, css_code);
    
    // Main event loop
    let _ = event_loop.run(move |event, elwt| {
        elwt.set_control_flow(ControlFlow::Poll);
        
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                elwt.exit();
            }
            Event::WindowEvent {
                event: WindowEvent::Resized(new_size),
                ..
            } => {
                engine.resize(new_size.width, new_size.height);
            }
            Event::AboutToWait => {
                // Render the UI using our specialized renderer
                ui_renderer.render(&mut engine, &parsed_component, &processed_styles);
            }
            _ => {}
        }
    });
} 