use crate::surface::Surface;
use wgpu;

/// Manages the swapchain for rendering
pub struct Swapchain<'a> {
    surface: Surface<'a>,
}

impl<'a> Swapchain<'a> {
    /// Create a new swapchain
    pub fn new(surface: Surface<'a>) -> Self {
        Self { surface }
    }

    /// Get the current surface
    pub fn surface(&self) -> &Surface<'a> {
        &self.surface
    }

    /// Get a mutable reference to the surface
    pub fn surface_mut(&mut self) -> &mut Surface<'a> {
        &mut self.surface
    }

    /// Acquires the next image in the swapchain
    pub fn acquire_next_image(&self) -> Result<wgpu::SurfaceTexture, wgpu::SurfaceError> {
        self.surface.get_current_texture()
    }

    /// Present the current image
    pub fn present(texture: wgpu::SurfaceTexture) {
        texture.present();
    }
}
