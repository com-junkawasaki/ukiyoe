use hokusai_core::types::Engine;
use log::{info, LevelFilter};
use std::sync::{Arc, Mutex, Once};
use winit::{
    event::{Event, WindowEvent},
    event_loop::EventLoop,
    window::WindowBuilder,
};

static INIT: Once = Once::new();

fn setup_logger() {
    INIT.call_once(|| {
        env_logger::builder()
            .filter_level(LevelFilter::Info)
            .init();
    });
}

struct RenderState {
    engine: Engine,
    surface: wgpu::Surface<'static>,
    surface_config: wgpu::SurfaceConfiguration,
    frame_count: u64,
}

async fn run() {
    // Initialize logger
    setup_logger();
    
    // Create window and event loop
    let event_loop = EventLoop::new().unwrap();
    let window = WindowBuilder::new()
        .with_title("Hokusai Desktop")
        .with_inner_size(winit::dpi::LogicalSize::new(800, 600))
        .build(&event_loop)
        .unwrap();
    
    info!("Creating render state");
    
    // Create and configure engine
    let mut engine = Engine::new();
    info!("Configuring engine");
    engine.configure().await.unwrap();
    info!("Starting engine");
    engine.start().unwrap();
    
    // Get device and instance
    let instance = engine.instance.as_ref().unwrap();
    let adapter = engine.adapter.as_ref().unwrap();
    
    // Create surface
    let window = Box::new(window);
    let window_ref: &'static _ = Box::leak(window);
    let surface = instance.create_surface(window_ref).unwrap();
    
    // Configure surface
    let size = window_ref.inner_size();
    let surface_caps = surface.get_capabilities(adapter);
    let surface_format = surface_caps.formats[0];
    
    let surface_config = wgpu::SurfaceConfiguration {
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        format: surface_format,
        width: size.width,
        height: size.height,
        present_mode: wgpu::PresentMode::Fifo,
        alpha_mode: surface_caps.alpha_modes[0],
        view_formats: vec![],
        desired_maximum_frame_latency: 2,
    };
    
    // Configure the surface
    surface.configure(engine.device.as_ref().unwrap(), &surface_config);
    
    let render_state = Arc::new(Mutex::new(RenderState {
        engine,
        surface,
        surface_config,
        frame_count: 0,
    }));
    
    let window_id = window_ref.id();
    
    // Run the event loop
    let _ = event_loop.run(move |event, window_target| {
        let state = Arc::clone(&render_state);
        
        match event {
            Event::WindowEvent { window_id: event_window_id, event } if event_window_id == window_id => {
                match event {
                    WindowEvent::CloseRequested => {
                        info!("Window close requested");
                        window_target.exit();
                    }
                    WindowEvent::Resized(new_size) => {
                        if new_size.width > 0 && new_size.height > 0 {
                            info!("Window resized to: {}x{}", new_size.width, new_size.height);
                            let mut state = state.lock().unwrap();
                            
                            state.surface_config.width = new_size.width;
                            state.surface_config.height = new_size.height;
                            
                            let device = state.engine.device.as_ref().unwrap();
                            state.surface.configure(device, &state.surface_config);
                        }
                    }
                    _ => {}
                }
            }
            Event::AboutToWait => {
                // Request redraw
                window_ref.request_redraw();
            }
            Event::WindowEvent { window_id: event_window_id, event: WindowEvent::RedrawRequested } 
                if event_window_id == window_id => {
                
                // Get current frame count
                let frame_count = {
                    let state = state.lock().unwrap();
                    state.frame_count
                };
                
                // Now do the rendering with a separate mutable borrow
                {
                    let mut state = state.lock().unwrap();
                    let device = state.engine.device.as_ref().unwrap();
                    let queue = state.engine.queue.as_ref().unwrap();
                    
                    let frame = match state.surface.get_current_texture() {
                        Ok(frame) => frame,
                        Err(e) => {
                            info!("Dropped frame: {:?}", e);
                            return;
                        }
                    };
                    
                    let view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
                    
                    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
                        label: Some("Render Encoder"),
                    });
                    
                    {
                        let _render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                            label: Some("Render Pass"),
                            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                                view: &view,
                                resolve_target: None,
                                ops: wgpu::Operations {
                                    load: wgpu::LoadOp::Clear(wgpu::Color {
                                        r: 0.1,
                                        g: 0.2,
                                        b: 0.3,
                                        a: 1.0,
                                    }),
                                    store: wgpu::StoreOp::Store,
                                },
                            })],
                            depth_stencil_attachment: None,
                            occlusion_query_set: None,
                            timestamp_writes: None,
                        });
                    }
                    
                    queue.submit(std::iter::once(encoder.finish()));
                    frame.present();
                    
                    // Update the engine state
                    state.engine.render_frame(frame_count).unwrap();
                    state.frame_count += 1;
                }
            }
            _ => {}
        }
    });
}

fn main() {
    pollster::block_on(run());
} 