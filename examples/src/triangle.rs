use hokusai_core::Engine;
use hokusai_renderer::Renderer;
use hokusai_dsl::DSL;
use winit::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoop},
    window::WindowBuilder,
};

async fn run() {
    // Initialize logger
    env_logger::init();
    
    // Create event loop and window
    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("Hokusai Triangle Example")
        .with_inner_size(winit::dpi::LogicalSize::new(800, 600))
        .build(&event_loop)
        .unwrap();
        
    // Create engine, renderer, and DSL
    let engine = Engine::new();
    let mut renderer = Renderer::new(engine);
    renderer.initialize(&window).await.unwrap();
    
    // Create DSL runtime
    let dsl = DSL::new();
    
    // Register pipelines and A-Frame scene
    dsl.register_pipelines(renderer.engine()).unwrap();
    dsl.register_aframe_scene(renderer.engine_mut()).unwrap();
    
    // Run event loop
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Poll;
        
        match event {
            Event::WindowEvent { event, .. } => match event {
                WindowEvent::CloseRequested => {
                    *control_flow = ControlFlow::Exit;
                }
                WindowEvent::Resized(size) => {
                    renderer.resize(size.width, size.height).unwrap();
                }
                _ => {}
            },
            Event::RedrawRequested(_) => {
                // Render the frame
                match renderer.render() {
                    Ok(_) => {}
                    Err(e) => eprintln!("Render error: {:?}", e),
                }
                
                // Render UI overlay
                if let Err(e) = dsl.render_ui(renderer.engine()) {
                    eprintln!("UI render error: {:?}", e);
                }
            }
            Event::MainEventsCleared => {
                // Request redraw
                window.request_redraw();
            }
            _ => {}
        }
    });
}

fn main() {
    // Run the async main function
    pollster::block_on(run());
} 