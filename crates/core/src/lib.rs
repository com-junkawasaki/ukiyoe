// GFTD Render Core Library
//
// This module provides the core rendering functionality for the GFTD engine.

// Re-export core modules
pub mod app;
pub mod elm;
pub mod message;
pub mod model;
pub mod renderer;
pub mod scene;

// Module with element definitions
// These will be used by the hokusai-ui crate
pub mod element;

// Note: wgpu_renderer module is planned but not implemented yet
