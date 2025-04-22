use rustate::{state_machine, StateMachine};
use wgpu::SwapChainFrame;
use crate::error::Error;
use crate::Result;
use std::fmt;

#[state_machine]
pub mod engine_sm {
    use super::*;
    use wgpu::SwapChainFrame;
    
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

    impl State {
        /// Handle Configure event from Uninitialized state
        pub fn on_configure(
            &self,
            power_preference: wgpu::PowerPreference,
            force_fallback_adapter: bool,
        ) -> Result<State> {
            match self {
                State::Uninitialized => {
                    // In real implementation, we would initialize wgpu here
                    // For now, we just transition to Configured state
                    Ok(State::Configured { 
                        adapter_info: "Simulated Adapter".to_string(),
                        backend: wgpu::Backend::Empty,
                    })
                }
                _ => Err(Error::InvalidStateTransition {
                    from: format!("{:?}", self),
                    event: "Configure".to_string(),
                }),
            }
        }

        /// Handle Start event from Configured state
        pub fn on_start(&self) -> Result<State> {
            match self {
                State::Configured { .. } => Ok(State::Running),
                _ => Err(Error::InvalidStateTransition {
                    from: format!("{:?}", self),
                    event: "Start".to_string(),
                }),
            }
        }

        /// Handle Frame event from Running state
        pub fn on_frame(&self, _frame_data: &FrameData) -> Result<State> {
            match self {
                State::Running => Ok(State::Running), // Stay in running state
                _ => Err(Error::InvalidStateTransition {
                    from: format!("{:?}", self),
                    event: "Frame".to_string(),
                }),
            }
        }

        /// Handle Stop event from Running state
        pub fn on_stop(&self) -> Result<State> {
            match self {
                State::Running => Ok(State::Configured { 
                    adapter_info: "Simulated Adapter".to_string(),
                    backend: wgpu::Backend::Empty,
                }),
                _ => Err(Error::InvalidStateTransition {
                    from: format!("{:?}", self),
                    event: "Stop".to_string(),
                }),
            }
        }
    }
}

/// Data for frame rendering
#[derive(Debug, Clone)]
pub struct FrameData {
    /// Frame index
    pub index: u64,
    /// Swap chain frame reference
    pub frame: Option<SwapChainFrameWrapper>,
}

/// Wrapper around SwapChainFrame for Clone support
#[derive(Debug)]
pub struct SwapChainFrameWrapper {
    // In a real implementation, this would hold the SwapChainFrame
    // and provide methods to access it. For now, it's a dummy struct.
    _dummy: (),
}

impl Clone for SwapChainFrameWrapper {
    fn clone(&self) -> Self {
        // This would be a proper implementation in a real scenario
        Self { _dummy: () }
    }
}

/// Engine state machine
pub struct EngineSM {
    state_machine: StateMachine<engine_sm::State, engine_sm::Event>,
}

impl EngineSM {
    /// Create a new engine state machine
    pub fn new() -> Self {
        Self {
            state_machine: StateMachine::new(engine_sm::State::Uninitialized),
        }
    }
    
    /// Get the current state
    pub fn state(&self) -> &engine_sm::State {
        self.state_machine.state()
    }
    
    /// Configure the engine
    pub fn configure(
        &mut self,
        power_preference: wgpu::PowerPreference,
        force_fallback_adapter: bool,
    ) -> Result<()> {
        self.state_machine.dispatch(engine_sm::Event::Configure {
            power_preference,
            force_fallback_adapter,
        })
    }
    
    /// Start the engine
    pub fn start(&mut self) -> Result<()> {
        self.state_machine.dispatch(engine_sm::Event::Start)
    }
    
    /// Render a frame
    pub fn frame(&mut self, frame_data: FrameData) -> Result<()> {
        self.state_machine.dispatch(engine_sm::Event::Frame(frame_data))
    }
    
    /// Stop the engine
    pub fn stop(&mut self) -> Result<()> {
        self.state_machine.dispatch(engine_sm::Event::Stop)
    }
}

impl Default for EngineSM {
    fn default() -> Self {
        Self::new()
    }
} 