use rustate::{Machine, MachineBuilder, State, Transition};
use crate::error::Error;
use crate::Result;

/// Buffer usage flags
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BufferUsage {
    /// Vertex buffer
    Vertex,
    /// Index buffer
    Index,
    /// Uniform buffer
    Uniform,
    /// Storage buffer
    Storage,
    /// Indirect buffer
    Indirect,
    /// Multiple usages
    Multiple(Vec<BufferUsage>),
}

/// Buffer mapping mode
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MapMode {
    /// Read from buffer
    Read,
    /// Write to buffer
    Write,
    /// Read and write
    ReadWrite,
}

/// Buffer state machine
#[derive(Debug)]
pub struct BufferSM {
    machine: Machine,
    id: String,
    size: usize,
    usage: Option<BufferUsage>,
    map_mode: Option<MapMode>,
}

impl BufferSM {
    /// Create a new buffer state machine
    pub fn new(id: String) -> Self {
        // Create states
        let uninitialized = State::new("uninitialized");
        let initialized = State::new("initialized");
        let mapped = State::new("mapped");
        
        // Create transitions
        let initialize = Transition::new("uninitialized", "initialize", "initialized");
        let map = Transition::new("initialized", "map", "mapped");
        let unmap = Transition::new("mapped", "unmap", "initialized");
        let destroy_initialized = Transition::new("initialized", "destroy", "uninitialized");
        let destroy_mapped = Transition::new("mapped", "destroy", "uninitialized");
        
        // Create the machine
        let machine = MachineBuilder::new("buffer")
            .state(uninitialized)
            .state(initialized)
            .state(mapped)
            .transition(initialize)
            .transition(map)
            .transition(unmap)
            .transition(destroy_initialized)
            .transition(destroy_mapped)
            .build()
            .unwrap();
        
        Self {
            machine,
            id,
            size: 0,
            usage: None,
            map_mode: None,
        }
    }
    
    /// Get the current state
    pub fn state(&self) -> &str {
        self.machine.current_states.iter().next().unwrap()
    }
    
    /// Get the buffer ID
    pub fn id(&self) -> &str {
        &self.id
    }
    
    /// Get buffer size
    pub fn size(&self) -> usize {
        self.size
    }
    
    /// Get buffer usage
    pub fn usage(&self) -> Option<&BufferUsage> {
        self.usage.as_ref()
    }
    
    /// Get map mode
    pub fn map_mode(&self) -> Option<&MapMode> {
        self.map_mode.as_ref()
    }
    
    /// Initialize the buffer
    pub fn initialize(&mut self, size: usize, usage: BufferUsage) -> Result<()> {
        let result = self.machine.send("initialize")
            .map_err(|_| Error::InvalidStateTransition {
                from: self.state().to_string(),
                event: "Initialize".to_string(),
            })
            .map(|_| ());
        
        if result.is_ok() {
            self.size = size;
            self.usage = Some(usage);
        }
        
        result
    }
    
    /// Map the buffer
    pub fn map(&mut self, map_mode: MapMode) -> Result<()> {
        let result = self.machine.send("map")
            .map_err(|_| Error::InvalidStateTransition {
                from: self.state().to_string(),
                event: "Map".to_string(),
            })
            .map(|_| ());
        
        if result.is_ok() {
            self.map_mode = Some(map_mode);
        }
        
        result
    }
    
    /// Unmap the buffer
    pub fn unmap(&mut self) -> Result<()> {
        let result = self.machine.send("unmap")
            .map_err(|_| Error::InvalidStateTransition {
                from: self.state().to_string(),
                event: "Unmap".to_string(),
            })
            .map(|_| ());
        
        if result.is_ok() {
            self.map_mode = None;
        }
        
        result
    }
    
    /// Destroy the buffer
    pub fn destroy(&mut self) -> Result<()> {
        let result = self.machine.send("destroy")
            .map_err(|_| Error::InvalidStateTransition {
                from: self.state().to_string(),
                event: "Destroy".to_string(),
            })
            .map(|_| ());
        
        if result.is_ok() {
            self.size = 0;
            self.usage = None;
            self.map_mode = None;
        }
        
        result
    }
    
    /// Check if the buffer is uninitialized
    pub fn is_uninitialized(&self) -> bool {
        self.state() == "uninitialized"
    }
    
    /// Check if the buffer is initialized
    pub fn is_initialized(&self) -> bool {
        self.state() == "initialized"
    }
    
    /// Check if the buffer is mapped
    pub fn is_mapped(&self) -> bool {
        self.state() == "mapped"
    }
} 