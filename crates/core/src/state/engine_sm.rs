use crate::error::Error;
use crate::Result;

// Replacement for using Rustate state_machine macro
pub mod engine_sm {
    use super::*;
    
    /// Engine states
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum State {
        /// Engine is not initialized
        Uninitialized,
        /// Engine is configured but not running
        Configured { 
            adapter_info: String,
            backend: wgpu::Backend,
        },
        /// Engine is running and ready to render frames
        Running,
    }
    
    /// Engine events
    #[derive(Debug, Clone)]
    pub enum Event {
        /// Configure the engine with device settings
        Configure {
            power_preference: wgpu::PowerPreference,
            force_fallback_adapter: bool,
        },
        /// Start the engine
        Start,
        /// Render a frame
        Frame(FrameData),
        /// Stop the engine
        Stop,
    }
}

/// Data for frame rendering
#[derive(Debug, Clone)]
pub struct FrameData {
    /// Frame index
    pub index: u64,
    /// Surface texture frame reference
    pub frame: Option<SurfaceTextureWrapper>,
}

/// Wrapper around SurfaceTexture for Clone support
#[derive(Debug, Clone)]
pub struct SurfaceTextureWrapper {
    // In a real implementation, this would hold the SurfaceTexture
    // and provide methods to access it. For now, it's a dummy struct.
    _dummy: (),
}

/// Engine state machine
#[derive(Debug)]
pub struct EngineSM {
    current_state: engine_sm::State,
}

impl EngineSM {
    /// Create a new engine state machine
    pub fn new() -> Self {
        Self {
            current_state: engine_sm::State::Uninitialized,
        }
    }
    
    /// Get the current state
    pub fn state(&self) -> &engine_sm::State {
        &self.current_state
    }
    
    /// Configure the engine
    pub fn configure(
        &mut self,
        power_preference: wgpu::PowerPreference,
        force_fallback_adapter: bool,
    ) -> Result<()> {
        match &self.current_state {
            engine_sm::State::Uninitialized => {
                self.current_state = engine_sm::State::Configured { 
                    adapter_info: "Simulated Adapter".to_string(),
                    backend: wgpu::Backend::Empty,
                };
                Ok(())
            }
            _ => Err(Error::InvalidStateTransition {
                from: format!("{:?}", self.current_state),
                event: "Configure".to_string(),
            }),
        }
    }
    
    /// Start the engine
    pub fn start(&mut self) -> Result<()> {
        match &self.current_state {
            engine_sm::State::Configured { .. } => {
                self.current_state = engine_sm::State::Running;
                Ok(())
            }
            _ => Err(Error::InvalidStateTransition {
                from: format!("{:?}", self.current_state),
                event: "Start".to_string(),
            }),
        }
    }
    
    /// Render a frame
    pub fn frame(&mut self, _frame_data: FrameData) -> Result<()> {
        match &self.current_state {
            engine_sm::State::Running => {
                // Stay in Running state
                Ok(())
            }
            _ => Err(Error::InvalidStateTransition {
                from: format!("{:?}", self.current_state),
                event: "Frame".to_string(),
            }),
        }
    }
    
    /// Stop the engine
    pub fn stop(&mut self) -> Result<()> {
        match &self.current_state {
            engine_sm::State::Running => {
                self.current_state = engine_sm::State::Configured { 
                    adapter_info: "Simulated Adapter".to_string(),
                    backend: wgpu::Backend::Empty,
                };
                Ok(())
            }
            _ => Err(Error::InvalidStateTransition {
                from: format!("{:?}", self.current_state),
                event: "Stop".to_string(),
            }),
        }
    }
}

impl Default for EngineSM {
    fn default() -> Self {
        Self::new()
    }
} 