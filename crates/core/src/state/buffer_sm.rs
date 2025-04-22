use rustate::{state_machine, StateMachine};
use crate::error::Error;
use crate::Result;

#[state_machine]
pub mod buffer_sm {
    use super::*;
    
    /// Buffer states
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum State {
        /// Buffer is not initialized
        Uninitialized,
        /// Buffer is initialized
        Initialized {
            size: usize,
            usage: BufferUsage,
        },
        /// Buffer is mapped for read/write
        Mapped {
            size: usize,
            usage: BufferUsage,
            map_mode: MapMode,
        },
    }
    
    /// Buffer events
    #[derive(Debug, Clone)]
    pub enum Event {
        /// Initialize buffer
        Initialize {
            size: usize,
            usage: BufferUsage,
        },
        /// Map buffer for read/write
        Map {
            map_mode: MapMode,
        },
        /// Unmap buffer
        Unmap,
        /// Destroy buffer
        Destroy,
    }

    impl State {
        /// Handle Initialize event from Uninitialized state
        pub fn on_initialize(&self, size: usize, usage: BufferUsage) -> Result<State> {
            match self {
                State::Uninitialized => {
                    Ok(State::Initialized { size, usage })
                }
                _ => Err(Error::InvalidStateTransition {
                    from: format!("{:?}", self),
                    event: "Initialize".to_string(),
                }),
            }
        }

        /// Handle Map event from Initialized state
        pub fn on_map(&self, map_mode: MapMode) -> Result<State> {
            match self {
                State::Initialized { size, usage } => {
                    Ok(State::Mapped { 
                        size: *size, 
                        usage: usage.clone(),
                        map_mode,
                    })
                }
                _ => Err(Error::InvalidStateTransition {
                    from: format!("{:?}", self),
                    event: "Map".to_string(),
                }),
            }
        }

        /// Handle Unmap event from Mapped state
        pub fn on_unmap(&self) -> Result<State> {
            match self {
                State::Mapped { size, usage, .. } => {
                    Ok(State::Initialized { 
                        size: *size, 
                        usage: usage.clone(),
                    })
                }
                _ => Err(Error::InvalidStateTransition {
                    from: format!("{:?}", self),
                    event: "Unmap".to_string(),
                }),
            }
        }

        /// Handle Destroy event from any state except Uninitialized
        pub fn on_destroy(&self) -> Result<State> {
            match self {
                State::Uninitialized => {
                    Err(Error::InvalidStateTransition {
                        from: format!("{:?}", self),
                        event: "Destroy".to_string(),
                    })
                }
                _ => Ok(State::Uninitialized),
            }
        }
    }
}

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
    state_machine: StateMachine<buffer_sm::State, buffer_sm::Event>,
    id: String,
}

impl BufferSM {
    /// Create a new buffer state machine
    pub fn new(id: String) -> Self {
        Self {
            state_machine: StateMachine::new(buffer_sm::State::Uninitialized),
            id,
        }
    }
    
    /// Get the current state
    pub fn state(&self) -> &buffer_sm::State {
        self.state_machine.state()
    }
    
    /// Get the buffer ID
    pub fn id(&self) -> &str {
        &self.id
    }
    
    /// Initialize the buffer
    pub fn initialize(&mut self, size: usize, usage: BufferUsage) -> Result<()> {
        self.state_machine.dispatch(buffer_sm::Event::Initialize { size, usage })
    }
    
    /// Map the buffer
    pub fn map(&mut self, map_mode: MapMode) -> Result<()> {
        self.state_machine.dispatch(buffer_sm::Event::Map { map_mode })
    }
    
    /// Unmap the buffer
    pub fn unmap(&mut self) -> Result<()> {
        self.state_machine.dispatch(buffer_sm::Event::Unmap)
    }
    
    /// Destroy the buffer
    pub fn destroy(&mut self) -> Result<()> {
        self.state_machine.dispatch(buffer_sm::Event::Destroy)
    }
} 