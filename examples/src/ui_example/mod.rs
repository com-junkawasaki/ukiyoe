// UI example module
mod tailwind;
mod tsx_parser;
mod renderer;

use hokusai_ui::UI;
use std::time::Duration;
use std::thread;
use std::io::{self, Write};

// Re-exports
pub use tailwind::TailwindProcessor;
pub use tsx_parser::TsxParser;
pub use renderer::UIRenderer;

// Mock Engine implementation for demo purposes
struct MockEngine;

impl MockEngine {
    fn new() -> Self {
        Self
    }
    
    fn resize(&mut self, _width: u32, _height: u32) {
        // Simulated resize operation
        println!("Resizing window...");
    }
}

pub fn run() {
    println!("Initializing UI example...");
    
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
    
    // Create a mock engine
    let mut engine = MockEngine::new();
    
    // Display mock UI rendering
    println!("\nDisplaying UI component preview:");
    ui_renderer.render(&mut engine, &parsed_component, &processed_styles);
    
    // Interactive demo
    println!("\nUI example is running. Press 'q' to quit or 'r' to re-render the component.");
    loop {
        print!("> ");
        io::stdout().flush().unwrap();
        
        let mut input = String::new();
        if io::stdin().read_line(&mut input).is_ok() {
            match input.trim() {
                "q" => break,
                "r" => {
                    println!("Re-rendering component...");
                    ui_renderer.render(&mut engine, &parsed_component, &processed_styles);
                }
                "resize" => {
                    engine.resize(1024, 768);
                    println!("Re-rendering after resize...");
                    ui_renderer.render(&mut engine, &parsed_component, &processed_styles);
                }
                _ => println!("Unknown command. Use 'q' to quit or 'r' to re-render."),
            }
        }
        
        thread::sleep(Duration::from_millis(100));
    }
    
    println!("UI example completed.");
} 