pub mod error;
pub mod parser;
pub mod generator;
pub mod tsx;
pub mod aframe;
pub mod css;

use hokusai_core::{Engine, Result};
use hokusai_renderer::pipeline::PipelineManager;

/// DSL runtime interface
pub struct DSL {
    /// Pipeline manager
    pipeline_manager: PipelineManager,
}

impl DSL {
    /// Create a new DSL runtime
    pub fn new() -> Self {
        Self {
            pipeline_manager: PipelineManager::new(),
        }
    }
    
    /// Register pipelines generated from DSL
    pub fn register_pipelines(&self, engine: &Engine) -> Result<()> {
        // This would be implemented by the generated code
        // For now, it's just a placeholder
        Ok(())
    }
    
    /// Register A-Frame scene generated from DSL
    pub fn register_aframe_scene(&self, engine: &mut Engine) -> Result<()> {
        // This would be implemented by the generated code
        // For now, it's just a placeholder
        Ok(())
    }
    
    /// Render UI overlay generated from DSL
    pub fn render_ui(&self, engine: &Engine) -> Result<()> {
        // This would be implemented by the generated code
        // For now, it's just a placeholder
        Ok(())
    }
    
    /// Get pipeline manager
    pub fn pipeline_manager(&self) -> &PipelineManager {
        &self.pipeline_manager
    }
    
    /// Get mutable pipeline manager
    pub fn pipeline_manager_mut(&mut self) -> &mut PipelineManager {
        &mut self.pipeline_manager
    }
}

impl Default for DSL {
    fn default() -> Self {
        Self::new()
    }
} 