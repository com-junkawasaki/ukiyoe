use rustate::{state_machine, StateMachine};
use crate::error::Error;
use crate::Result;

#[state_machine]
pub mod texture_sm {
    use super::*;
    
    /// Texture states
    #[derive(Debug, Clone, PartialEq, Eq)]
    pub enum State {
        /// Texture is not initialized
        Uninitialized,
        /// Texture is initialized
        Initialized {
            width: u32,
            height: u32,
            format: TextureFormat,
            usage: TextureUsage,
        },
        /// Texture is ready for rendering
        Ready {
            width: u32,
            height: u32,
            format: TextureFormat,
            usage: TextureUsage,
            view_initialized: bool,
        },
    }
    
    /// Texture events
    #[derive(Debug, Clone)]
    pub enum Event {
        /// Initialize texture
        Initialize {
            width: u32,
            height: u32,
            format: TextureFormat,
            usage: TextureUsage,
        },
        /// Create texture view
        CreateView,
        /// Update texture data
        Update {
            data: Vec<u8>,
            offset_x: u32,
            offset_y: u32,
            width: u32,
            height: u32,
        },
        /// Destroy texture
        Destroy,
    }

    impl State {
        /// Handle Initialize event from Uninitialized state
        pub fn on_initialize(
            &self,
            width: u32,
            height: u32,
            format: TextureFormat,
            usage: TextureUsage,
        ) -> Result<State> {
            match self {
                State::Uninitialized => {
                    Ok(State::Initialized { width, height, format, usage })
                }
                _ => Err(Error::InvalidStateTransition {
                    from: format!("{:?}", self),
                    event: "Initialize".to_string(),
                }),
            }
        }

        /// Handle CreateView event from Initialized state
        pub fn on_create_view(&self) -> Result<State> {
            match self {
                State::Initialized { width, height, format, usage } => {
                    Ok(State::Ready { 
                        width: *width,
                        height: *height,
                        format: format.clone(),
                        usage: usage.clone(),
                        view_initialized: true,
                    })
                }
                State::Ready { .. } => {
                    // Already has view, just return current state
                    Ok(self.clone())
                }
                _ => Err(Error::InvalidStateTransition {
                    from: format!("{:?}", self),
                    event: "CreateView".to_string(),
                }),
            }
        }

        /// Handle Update event from Initialized or Ready state
        pub fn on_update(
            &self,
            _data: &[u8],
            _offset_x: u32,
            _offset_y: u32,
            _width: u32,
            _height: u32,
        ) -> Result<State> {
            match self {
                State::Initialized { .. } | State::Ready { .. } => {
                    // Data is updated, but state remains the same
                    Ok(self.clone())
                }
                _ => Err(Error::InvalidStateTransition {
                    from: format!("{:?}", self),
                    event: "Update".to_string(),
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

/// Texture format
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextureFormat {
    /// RGBA8 format (8 bits per channel)
    Rgba8Unorm,
    /// RGBA8 sRGB format (8 bits per channel)
    Rgba8UnormSrgb,
    /// BGRA8 format (8 bits per channel)
    Bgra8Unorm,
    /// BGRA8 sRGB format (8 bits per channel)
    Bgra8UnormSrgb,
    /// R8 format (8 bits)
    R8Unorm,
    /// RG8 format (8 bits per channel)
    Rg8Unorm,
    /// RGB10A2 format (10 bits for RGB, 2 bits for alpha)
    Rgb10a2Unorm,
    /// Depth32Float format
    Depth32Float,
}

/// Texture usage flags
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextureUsage {
    /// Copy source
    CopySource,
    /// Copy destination
    CopyDestination,
    /// Texture binding
    TextureBinding,
    /// Storage binding
    StorageBinding,
    /// Render attachment
    RenderAttachment,
    /// Multiple usages
    Multiple(Vec<TextureUsage>),
}

/// Texture state machine
#[derive(Debug)]
pub struct TextureSM {
    state_machine: StateMachine<texture_sm::State, texture_sm::Event>,
    id: String,
}

impl TextureSM {
    /// Create a new texture state machine
    pub fn new(id: String) -> Self {
        Self {
            state_machine: StateMachine::new(texture_sm::State::Uninitialized),
            id,
        }
    }
    
    /// Get the current state
    pub fn state(&self) -> &texture_sm::State {
        self.state_machine.state()
    }
    
    /// Get the texture ID
    pub fn id(&self) -> &str {
        &self.id
    }
    
    /// Initialize the texture
    pub fn initialize(
        &mut self,
        width: u32,
        height: u32,
        format: TextureFormat,
        usage: TextureUsage,
    ) -> Result<()> {
        self.state_machine.dispatch(texture_sm::Event::Initialize {
            width,
            height,
            format,
            usage,
        })
    }
    
    /// Create texture view
    pub fn create_view(&mut self) -> Result<()> {
        self.state_machine.dispatch(texture_sm::Event::CreateView)
    }
    
    /// Update texture data
    pub fn update(
        &mut self,
        data: Vec<u8>,
        offset_x: u32,
        offset_y: u32,
        width: u32,
        height: u32,
    ) -> Result<()> {
        self.state_machine.dispatch(texture_sm::Event::Update {
            data,
            offset_x,
            offset_y,
            width,
            height,
        })
    }
    
    /// Destroy the texture
    pub fn destroy(&mut self) -> Result<()> {
        self.state_machine.dispatch(texture_sm::Event::Destroy)
    }
} 