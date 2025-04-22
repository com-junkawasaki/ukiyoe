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

impl EngineEvent {
    // Helper function to convert event to string for the state machine
    fn to_string(&self) -> &'static str {
        match self {
            EngineEvent::Configure { .. } => "configure",
            EngineEvent::Start => "start",
            EngineEvent::Frame(_) => "frame",
            EngineEvent::Stop => "stop",
        }
    }
    
    // Helper function to get a display name for error messages
    fn display_name(&self) -> &'static str {
        match self {
            EngineEvent::Configure { .. } => "Configure",
            EngineEvent::Start => "Start",
            EngineEvent::Frame(_) => "Frame",
            EngineEvent::Stop => "Stop",
        }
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
    
    /// Process an engine event
    pub fn process_event(&mut self, event: EngineEvent) -> Result<()> {
        let event_str = event.to_string();
        self.machine.send(event_str)
            .map_err(|_| Error::InvalidStateTransition {
                from: self.state().to_string(),
                event: event.display_name().to_string(),
            })
            .map(|_| ())
    }
    
    /// Configure the engine
    pub fn configure(
        &mut self,
        power_preference: wgpu::PowerPreference,
        force_fallback_adapter: bool,
    ) -> Result<()> {
        self.process_event(EngineEvent::Configure {
            power_preference,
            force_fallback_adapter,
        })
    }
    
    /// Start the engine
    pub fn start(&mut self) -> Result<()> {
        self.process_event(EngineEvent::Start)
    }
    
    /// Render a frame
    pub fn frame(&mut self, frame_data: FrameData) -> Result<()> {
        self.process_event(EngineEvent::Frame(frame_data))
    }
    
    /// Stop the engine
    pub fn stop(&mut self) -> Result<()> {
        self.process_event(EngineEvent::Stop)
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