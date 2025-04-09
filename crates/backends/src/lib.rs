//! Rendering Backends for GFTD Render Engine
//!
//! This module provides various rendering backends implementations
//! for different platforms and graphics APIs.

mod common;
mod wgpu;

pub use common::{RenderBackend, RenderCommand, RenderTarget, ShaderType, VertexFormat};
pub use wgpu::WgpuBackend;

/// Create a backend appropriate for the current platform
pub fn create_backend() -> anyhow::Result<Box<dyn RenderBackend>> {
    cfg_if::cfg_if! {
        if #[cfg(any(not(target_arch = "wasm32"), target_feature = "webgpu"))] {
            // Use wgpu on desktop or if WebGPU is available in browser
            Ok(Box::new(wgpu::WgpuBackend::new()?))
        } else {
            // Fallback options will be added later
            Err(anyhow::anyhow!("No suitable rendering backend available"))
        }
    }
}
