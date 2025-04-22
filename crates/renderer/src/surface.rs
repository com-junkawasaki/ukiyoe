use hokusai_core::types::Engine;
use wgpu;

/// Surface management for rendering
pub struct Surface<'a> {
    surface: wgpu::Surface<'a>,
    config: wgpu::SurfaceConfiguration,
}

impl<'a> Surface<'a> {
    /// Create a new surface
    pub fn new(engine: &Engine, surface: wgpu::Surface<'a>) -> Self {
        let size = engine.window().inner_size();
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: wgpu::TextureFormat::Bgra8UnormSrgb,
            width: size.width,
            height: size.height,
            present_mode: wgpu::PresentMode::Fifo,
            alpha_mode: wgpu::CompositeAlphaMode::Auto,
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };

        Self { surface, config }
    }

    /// Configure the surface
    pub fn configure(&self, device: &wgpu::Device) {
        self.surface.configure(device, &self.config);
    }

    /// Get the current surface
    pub fn surface(&self) -> &wgpu::Surface<'a> {
        &self.surface
    }

    /// Get the current surface configuration
    pub fn config(&self) -> &wgpu::SurfaceConfiguration {
        &self.config
    }

    /// Resize the surface
    pub fn resize(&mut self, width: u32, height: u32) {
        self.config.width = width;
        self.config.height = height;
    }

    /// Get the next frame's texture
    pub fn get_current_texture(&self) -> Result<wgpu::SurfaceTexture, wgpu::SurfaceError> {
        self.surface.get_current_texture()
    }
}
