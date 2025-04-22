use rustate::{Machine, MachineBuilder, State, Transition};
use crate::error::Error;
use crate::Result;

/// Engine state machine
#[derive(Debug)]
pub struct EngineSM {
    machine: Machine,
}

/// Engine events
#[derive(Debug, Clone)]
pub enum EngineEvent {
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

impl EngineSM {
    /// Create a new engine state machine
    pub fn new() -> Self {
        // Create states
        let uninitialized = State::new("uninitialized");
        let configured = State::new("configured");
        let running = State::new("running");
        
        // Create transitions
        let configure = Transition::new("uninitialized", "configure", "configured");
        let start = Transition::new("configured", "start", "running");
        let frame = Transition::new("running", "frame", "running");
        let stop = Transition::new("running", "stop", "configured");
        
        // Create the machine
        let machine = MachineBuilder::new("engine")
            .state(uninitialized)
            .state(configured)
            .state(running)
            .transition(configure)
            .transition(start)
            .transition(frame)
            .transition(stop)
            .build()
            .unwrap();
        
        Self {
            machine,
        }
    }
    
    /// Get the current state
    pub fn state(&self) -> &str {
        self.machine.current_states.iter().next().unwrap()
    }
    
    /// Configure the engine
    pub fn configure(
        &mut self,
        _power_preference: wgpu::PowerPreference,
        _force_fallback_adapter: bool,
    ) -> Result<()> {
        self.machine.send("configure")
            .map_err(|_| Error::InvalidStateTransition {
                from: self.state().to_string(),
                event: "Configure".to_string(),
            })
            .map(|_| ())
    }
    
    /// Start the engine
    pub fn start(&mut self) -> Result<()> {
        self.machine.send("start")
            .map_err(|_| Error::InvalidStateTransition {
                from: self.state().to_string(),
                event: "Start".to_string(),
            })
            .map(|_| ())
    }
    
    /// Render a frame
    pub fn frame(&mut self, _frame_data: FrameData) -> Result<()> {
        self.machine.send("frame")
            .map_err(|_| Error::InvalidStateTransition {
                from: self.state().to_string(),
                event: "Frame".to_string(),
            })
            .map(|_| ())
    }
    
    /// Stop the engine
    pub fn stop(&mut self) -> Result<()> {
        self.machine.send("stop")
            .map_err(|_| Error::InvalidStateTransition {
                from: self.state().to_string(),
                event: "Stop".to_string(),
            })
            .map(|_| ())
    }
    
    /// Check if the engine is in the uninitialized state
    pub fn is_uninitialized(&self) -> bool {
        self.state() == "uninitialized"
    }
    
    /// Check if the engine is in the configured state
    pub fn is_configured(&self) -> bool {
        self.state() == "configured"
    }
    
    /// Check if the engine is in the running state
    pub fn is_running(&self) -> bool {
        self.state() == "running"
    }
}

impl Default for EngineSM {
    fn default() -> Self {
        Self::new()
    }
} 