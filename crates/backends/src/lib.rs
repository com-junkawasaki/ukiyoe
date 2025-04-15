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

// Export WASM-specific types for external use
#[cfg(target_arch = "wasm32")]
pub use wasm_backend::{
    BlendState, BlendComponent, BlendFactor, BlendOperation,
    BufferDescriptor, BufferUsage, VertexAttribute,
    BindGroupLayoutEntry, BindGroupDescriptor, BindGroupEntry,
    BindingResource, PipelineLayout, RenderPipelineDescriptor,
    ShaderStage, BindingType,
};

/// Create a backend appropriate for the current platform
pub fn create_backend() -> anyhow::Result<Box<dyn RenderBackend>> {
    cfg_if::cfg_if! {
        if #[cfg(not(target_arch = "wasm32"))] {
            // Use wgpu on desktop platforms
            Ok(Box::new(wgpu::WgpuBackend::new()?))
        } else if #[cfg(target_arch = "wasm32")] {
            // For WebAssembly, check if WebGPU is available at runtime
            // We'll use the simplified WasmBackend for now
            log::info!("Creating backend for WebAssembly");
            Ok(Box::new(wasm_backend::WasmBackend::new()?))
        } else {
            // Unsupported platform
            Err(anyhow::anyhow!("No suitable rendering backend available for this platform"))
        }
    }
}
