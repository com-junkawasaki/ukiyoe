//! Rendering Backends for GFTD Render Engine
//!
//! This module provides various rendering backends implementations
//! for different platforms and graphics APIs.

pub mod common;

// Original WebGPU backend for non-wasm platforms
#[cfg(not(target_arch = "wasm32"))]
pub mod wgpu;

// WASM-specific backend
#[cfg(target_arch = "wasm32")]
pub mod wasm_backend;

pub use common::{RenderBackend, RenderCommand, RenderTarget, ShaderType, VertexFormat};

// Export the appropriate backend based on platform
#[cfg(not(target_arch = "wasm32"))]
pub use wgpu::WgpuBackend;

#[cfg(target_arch = "wasm32")]
pub use wasm_backend::WasmBackend;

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
