pub mod pipeline;
pub mod shader;
pub mod surface;
pub mod swapchain;

use hokusai_core::{Result, types::Engine};
use winit::window::Window;

/// Renderer for Hokusai engine
pub struct Renderer<'a> {
    /// Engine reference
    engine: Engine,
    /// Surface for rendering
    surface: Option<wgpu::Surface<'a>>,
    /// Surface configuration
    surface_config: Option<wgpu::SurfaceConfiguration>,
    /// Current frame count
    frame_count: u64,
}

impl<'a> Renderer<'a> {
    /// Create a new renderer with the given engine
    pub fn new(engine: Engine) -> Self {
        Self {
            engine,
            surface: None,
            surface_config: None,
            frame_count: 0,
        }
    }
    
    /// Initialize the renderer with a window surface
    pub async fn initialize(&mut self, window: &Window) -> Result<()> {
        // Make sure engine is configured
        if self.engine.device().is_none() {
            self.engine.configure().await?;
        }
        
        // Create surface
        let instance = self.engine.instance.as_ref().unwrap();
        let surface = unsafe { instance.create_surface(window) }.unwrap();
        
        // Configure surface
        let size = window.inner_size();
        let capabilities = surface.get_capabilities(self.engine.adapter.as_ref().unwrap());
        let format = capabilities.formats.iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(capabilities.formats[0]);
            
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width,
            height: size.height,
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        
        surface.configure(self.engine.device.as_ref().unwrap(), &config);
        
        // Store surface and config
        self.surface = Some(surface);
        self.surface_config = Some(config);
        
        // Start the engine
        self.engine.start()?;
        
        Ok(())
    }
    
    /// Resize the renderer surface
    pub fn resize(&mut self, width: u32, height: u32) -> Result<()> {
        if let Some(config) = &mut self.surface_config {
            config.width = width;
            config.height = height;
            
            if let Some(surface) = &self.surface {
                surface.configure(self.engine.device.as_ref().unwrap(), config);
            }
        }
        
        Ok(())
    }
    
    /// Render a frame
    pub fn render(&mut self) -> Result<()> {
        // Get current frame
        let surface = self.surface.as_ref().unwrap();
        let frame = surface
            .get_current_texture()
            .map_err(|e| hokusai_core::Error::Gpu(e))?;
            
        // Get view for the frame
        let view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
        
        // Create command encoder
        let device = self.engine.device.as_ref().unwrap();
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Render Encoder"),
        });
        
        // Clear the frame
        {
            let _render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Main Render Pass"),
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
            
            // Render pipelines will be added here
        }
        
        // Submit command buffer
        self.engine.queue.as_ref().unwrap().submit(std::iter::once(encoder.finish()));
        frame.present();
        
        // Update frame count
        self.frame_count += 1;
        
        // Update engine state
        self.engine.render_frame(self.frame_count)?;
        
        Ok(())
    }
    
    /// Get surface size
    pub fn size(&self) -> Option<(u32, u32)> {
        self.surface_config.as_ref().map(|config| (config.width, config.height))
    }
    
    /// Get frame count
    pub fn frame_count(&self) -> u64 {
        self.frame_count
    }
    
    /// Get engine reference
    pub fn engine(&self) -> &Engine {
        &self.engine
    }
    
    /// Get mutable engine reference
    pub fn engine_mut(&mut self) -> &mut Engine {
        &mut self.engine
    }
} 