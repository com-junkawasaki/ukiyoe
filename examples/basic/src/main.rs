use anyhow::Result;
use gftd_core::{App, Message, Model};
use gftd_pal::{Event, EventLoop, WindowEvent};
use gftd_backends::RenderBackend;
use gftd_ui::{Button, Container, Element, FlexDirection, Layout, Text};
use std::sync::{Arc, Mutex};

// Define our app's model
#[derive(Debug, Clone)]
struct CounterModel {
    count: i32,
}

impl Model for CounterModel {
    type Message = CounterMessage;
}

// Define our app's messages
#[derive(Debug, Clone)]
enum CounterMessage {
    Increment,
    Decrement,
    Reset,
}

impl Message for CounterMessage {}

// Our app instance
struct CounterApp {
    model: Arc<Mutex<CounterModel>>,
}

impl App for CounterApp {
    type Model = CounterModel;
    
    fn update(&self, message: &CounterMessage) -> Result<()> {
        let mut model = self.model.lock().unwrap();
        
        match message {
            CounterMessage::Increment => {
                model.count += 1;
            },
            CounterMessage::Decrement => {
                model.count -= 1;
            },
            CounterMessage::Reset => {
                model.count = 0;
            },
        }
        
        log::info!("Counter: {}", model.count);
        Ok(())
    }
    
    fn view(&self) -> Element {
        let model = self.model.lock().unwrap();
        
        Container::new()
            .with_layout(Layout::new().direction(FlexDirection::Column))
            .with_child(Text::new(format!("Count: {}", model.count)))
            .with_child(
                Container::new()
                    .with_layout(Layout::new().direction(FlexDirection::Row))
                    .with_child(Button::new("-").on_click(CounterMessage::Decrement))
                    .with_child(Button::new("Reset").on_click(CounterMessage::Reset))
                    .with_child(Button::new("+").on_click(CounterMessage::Increment))
            )
            .into()
    }
}

fn main() -> Result<()> {
    // Initialize logging
    #[cfg(not(target_arch = "wasm32"))]
    env_logger::init();
    
    #[cfg(target_arch = "wasm32")]
    {
        std::panic::set_hook(Box::new(console_error_panic_hook::hook));
        console_log::init_with_level(log::Level::Info).unwrap();
    }
    
    // Initialize platform abstraction layer
    gftd_pal::init()?;
    
    // Create window and event loop
    let (window, event_loop) = gftd_pal::create_window("GFTD Counter Example", 800, 600)?;
    
    // Create backend
    let mut backend = gftd_backends::create_backend()?;
    backend.init()?;
    
    // Create render target
    let target = backend.create_window_target(&window)?;
    
    // Create model
    let model = CounterModel { count: 0 };
    
    // Create app
    let app = CounterApp {
        model: Arc::new(Mutex::new(model)),
    };
    
    // Main event loop
    event_loop.run(move |event, _, control_flow| {
        control_flow.set_poll();
        
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                control_flow.set_exit();
            },
            Event::WindowEvent { event: WindowEvent::Resized(size), .. } => {
                if let Err(e) = backend.resize(&*target, size.width, size.height) {
                    log::error!("Failed to resize: {:?}", e);
                }
            },
            Event::RedrawRequested(_) => {
                // Begin render pass
                if let Err(e) = backend.begin_pass(&*target) {
                    log::error!("Failed to begin render pass: {:?}", e);
                    return;
                }
                
                // End render pass
                if let Err(e) = backend.end_pass() {
                    log::error!("Failed to end render pass: {:?}", e);
                }
                
                window.request_redraw();
            },
            Event::MainEventsCleared => {
                window.request_redraw();
            },
            _ => (),
        }
    });
} 