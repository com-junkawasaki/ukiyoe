use std::any::Any;
use std::collections::HashMap;
use anyhow::{Result, anyhow};

use crate::common::{RenderBackend, RenderCommand, RenderTarget, ShaderType};

/// WGPU-based render target
pub struct WgpuTarget {
    width: u32,
    height: u32,
    surface: wgpu::Surface,
    config: wgpu::SurfaceConfiguration,
}

impl WgpuTarget {
    fn new(width: u32, height: u32, surface: wgpu::Surface, adapter: &wgpu::Adapter, device: &wgpu::Device) -> Self {
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface.get_supported_formats(adapter)[0],
            width,
            height,
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
        };
        
        surface.configure(device, &config);
        
        Self {
            width,
            height,
            surface,
            config,
        }
    }
    
    fn get_current_texture(&self) -> Result<wgpu::SurfaceTexture> {
        self.surface.get_current_texture()
            .map_err(|e| anyhow!("Failed to get current texture: {:?}", e))
    }
}

impl RenderTarget for WgpuTarget {
    fn width(&self) -> u32 {
        self.width
    }
    
    fn height(&self) -> u32 {
        self.height
    }
    
    fn native_handle(&self) -> Option<Box<dyn Any>> {
        None // wgpu has no exportable native handle
    }
}

/// WGPU-based rendering backend
pub struct WgpuBackend {
    instance: wgpu::Instance,
    adapter: Option<wgpu::Adapter>,
    device: Option<wgpu::Device>,
    queue: Option<wgpu::Queue>,
    current_encoder: Option<wgpu::CommandEncoder>,
    current_render_pass: Option<wgpu::RenderPass<'static>>,
    shaders: HashMap<u64, wgpu::ShaderModule>,
    next_shader_id: u64,
}

impl WgpuBackend {
    /// Create a new WGPU backend
    pub fn new() -> Result<Self> {
        let instance = wgpu::Instance::new(wgpu::Backends::all());
        
        Ok(Self {
            instance,
            adapter: None,
            device: None,
            queue: None,
            current_encoder: None,
            current_render_pass: None,
            shaders: HashMap::new(),
            next_shader_id: 1,
        })
    }
    
    // Helper method to ensure adapter is initialized
    async fn ensure_adapter(&mut self) -> Result<&wgpu::Adapter> {
        if self.adapter.is_none() {
            let adapter = self.instance.request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::default(),
                compatible_surface: None,
                force_fallback_adapter: false,
            }).await.ok_or_else(|| anyhow!("Failed to find an appropriate adapter"))?;
            
            self.adapter = Some(adapter);
        }
        
        Ok(self.adapter.as_ref().unwrap())
    }
    
    // Helper method to ensure device and queue are initialized
    async fn ensure_device_queue(&mut self) -> Result<(&wgpu::Device, &wgpu::Queue)> {
        if self.device.is_none() || self.queue.is_none() {
            let adapter = self.ensure_adapter().await?;
            
            let (device, queue) = adapter.request_device(
                &wgpu::DeviceDescriptor {
                    features: wgpu::Features::empty(),
                    limits: wgpu::Limits::default(),
                    label: Some("GFTD Render Device"),
                },
                None,
            ).await.map_err(|e| anyhow!("Failed to create device: {:?}", e))?;
            
            self.device = Some(device);
            self.queue = Some(queue);
        }
        
        Ok((self.device.as_ref().unwrap(), self.queue.as_ref().unwrap()))
    }
}

impl RenderBackend for WgpuBackend {
    fn init(&mut self) -> Result<()> {
        // WGPU initialization will be done lazily
        Ok(())
    }
    
    fn create_window_target(&mut self, window: &dyn Any) -> Result<Box<dyn RenderTarget>> {
        // This would need to use an async runtime in practice
        // For simplicity, we're using blocking_async here
        let adapter = futures::executor::block_on(self.ensure_adapter())?;
        let (device, _) = futures::executor::block_on(self.ensure_device_queue())?;
        
        // Extract raw window handle from Any
        let window = match window.downcast_ref::<winit::window::Window>() {
            Some(window) => window,
            None => return Err(anyhow!("Window is not a winit Window")),
        };
        
        let surface = unsafe { self.instance.create_surface(window) };
        let size = window.inner_size();
        
        let target = WgpuTarget::new(size.width, size.height, surface, adapter, device);
        
        Ok(Box::new(target))
    }
    
    fn begin_pass(&mut self, target: &dyn RenderTarget) -> Result<()> {
        if self.current_render_pass.is_some() {
            return Err(anyhow!("A render pass is already in progress"));
        }
        
        let (device, _) = futures::executor::block_on(self.ensure_device_queue())?;
        
        let wgpu_target = match target.downcast_ref::<WgpuTarget>() {
            Some(target) => target,
            None => return Err(anyhow!("Target is not a WgpuTarget")),
        };
        
        let frame = wgpu_target.get_current_texture()?;
        let view = frame.texture.create_view(&wgpu::TextureViewDescriptor::default());
        
        let encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Render Encoder"),
        });
        
        self.current_encoder = Some(encoder);
        
        // Using this unsafe block to create a static lifetime for render_pass
        // In a real implementation, this would require more careful handling
        unsafe {
            let render_pass = std::mem::transmute::<_, wgpu::RenderPass<'static>>(
                self.current_encoder.as_mut().unwrap().begin_render_pass(&wgpu::RenderPassDescriptor {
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
                            store: true,
                        },
                    })],
                    depth_stencil_attachment: None,
                })
            );
            
            self.current_render_pass = Some(render_pass);
        }
        
        Ok(())
    }
    
    fn end_pass(&mut self) -> Result<()> {
        if self.current_render_pass.is_none() {
            return Err(anyhow!("No render pass is in progress"));
        }
        
        // Drop the render pass
        self.current_render_pass = None;
        
        // Submit the encoder
        if let Some(encoder) = self.current_encoder.take() {
            let (_, queue) = futures::executor::block_on(self.ensure_device_queue())?;
            queue.submit(std::iter::once(encoder.finish()));
        }
        
        Ok(())
    }
    
    fn submit_command(&mut self, command: RenderCommand) -> Result<()> {
        // For now, just a stub implementation
        match command {
            RenderCommand::Clear { .. } => {
                // Clear is handled during begin_pass
                Ok(())
            },
            _ => Err(anyhow!("Command not implemented yet")),
        }
    }
    
    fn flush(&mut self) -> Result<()> {
        if self.current_render_pass.is_some() {
            self.end_pass()?;
        }
        
        Ok(())
    }
    
    fn resize(&mut self, target: &dyn RenderTarget, width: u32, height: u32) -> Result<()> {
        let wgpu_target = match target.downcast_ref::<WgpuTarget>() {
            Some(target) => target as *const WgpuTarget as *mut WgpuTarget,
            None => return Err(anyhow!("Target is not a WgpuTarget")),
        };
        
        let (device, _) = futures::executor::block_on(self.ensure_device_queue())?;
        
        // Unsafely update the target's dimensions and config
        unsafe {
            (*wgpu_target).width = width;
            (*wgpu_target).height = height;
            (*wgpu_target).config.width = width;
            (*wgpu_target).config.height = height;
            
            (*wgpu_target).surface.configure(device, &(*wgpu_target).config);
        }
        
        Ok(())
    }
    
    fn create_shader(&mut self, source: &str, shader_type: ShaderType) -> Result<u64> {
        let (device, _) = futures::executor::block_on(self.ensure_device_queue())?;
        
        // In a real implementation, we would need to convert the shader source to WGSL or SPIRV
        // For now, just assume it's WGSL
        let shader_module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("GFTD Shader"),
            source: wgpu::ShaderSource::Wgsl(source.into()),
        });
        
        let id = self.next_shader_id;
        self.next_shader_id += 1;
        self.shaders.insert(id, shader_module);
        
        Ok(id)
    }
    
    fn destroy_shader(&mut self, shader_id: u64) -> Result<()> {
        if self.shaders.remove(&shader_id).is_none() {
            return Err(anyhow!("Shader not found: {}", shader_id));
        }
        
        Ok(())
    }
    
    fn name(&self) -> &str {
        "WGPU"
    }
} 