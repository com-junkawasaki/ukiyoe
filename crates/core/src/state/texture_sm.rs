use rustate::{Machine, MachineBuilder, State, Transition};
use crate::error::Error;
use crate::Result;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TextureState {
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
pub enum TextureEvent {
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
    machine: Machine,
    id: String,
    width: u32,
    height: u32,
    format: Option<TextureFormat>,
    usage: Option<TextureUsage>,
    view_initialized: bool,
}

impl TextureSM {
    /// Create a new texture state machine
    pub fn new(id: String) -> Self {
        // Create states
        let uninitialized = State::new("uninitialized");
        let initialized = State::new("initialized");
        let ready = State::new("ready");
        
        // Create transitions
        let initialize = Transition::new("uninitialized", "initialize", "initialized");
        let create_view = Transition::new("initialized", "create_view", "ready");
        let update_initialized = Transition::new("initialized", "update", "initialized");
        let update_ready = Transition::new("ready", "update", "ready");
        let destroy_initialized = Transition::new("initialized", "destroy", "uninitialized");
        let destroy_ready = Transition::new("ready", "destroy", "uninitialized");
        
        // Create the machine
        let machine = MachineBuilder::new("texture")
            .state(uninitialized)
            .state(initialized)
            .state(ready)
            .transition(initialize)
            .transition(create_view)
            .transition(update_initialized)
            .transition(update_ready)
            .transition(destroy_initialized)
            .transition(destroy_ready)
            .build()
            .unwrap();
        
        Self {
            machine,
            id,
            width: 0,
            height: 0,
            format: None,
            usage: None,
            view_initialized: false,
        }
    }
    
    /// Get the current state
    pub fn state(&self) -> &str {
        self.machine.current_states.iter().next().unwrap()
    }
    
    /// Get the texture ID
    pub fn id(&self) -> &str {
        &self.id
    }
    
    /// Get texture width
    pub fn width(&self) -> u32 {
        self.width
    }
    
    /// Get texture height
    pub fn height(&self) -> u32 {
        self.height
    }
    
    /// Get texture format
    pub fn format(&self) -> Option<&TextureFormat> {
        self.format.as_ref()
    }
    
    /// Get texture usage
    pub fn usage(&self) -> Option<&TextureUsage> {
        self.usage.as_ref()
    }
    
    /// Check if view is initialized
    pub fn is_view_initialized(&self) -> bool {
        self.view_initialized
    }
    
    /// Initialize the texture
    pub fn initialize(
        &mut self,
        width: u32,
        height: u32,
        format: TextureFormat,
        usage: TextureUsage,
    ) -> Result<()> {
        let result = self.machine.send("initialize")
            .map_err(|_| Error::InvalidStateTransition {
                from: self.state().to_string(),
                event: "Initialize".to_string(),
            })
            .map(|_| ());
        
        if result.is_ok() {
            self.width = width;
            self.height = height;
            self.format = Some(format);
            self.usage = Some(usage);
        }
        
        result
    }
    
    /// Create texture view
    pub fn create_view(&mut self) -> Result<()> {
        let result = self.machine.send("create_view")
            .map_err(|_| Error::InvalidStateTransition {
                from: self.state().to_string(),
                event: "CreateView".to_string(),
            })
            .map(|_| ());
        
        if result.is_ok() {
            self.view_initialized = true;
        }
        
        result
    }
    
    /// Update texture data
    pub fn update(
        &mut self,
        _data: Vec<u8>,
        _offset_x: u32,
        _offset_y: u32,
        _width: u32,
        _height: u32,
    ) -> Result<()> {
        self.machine.send("update")
            .map_err(|_| Error::InvalidStateTransition {
                from: self.state().to_string(),
                event: "Update".to_string(),
            })
            .map(|_| ())
    }
    
    /// Destroy the texture
    pub fn destroy(&mut self) -> Result<()> {
        let result = self.machine.send("destroy")
            .map_err(|_| Error::InvalidStateTransition {
                from: self.state().to_string(),
                event: "Destroy".to_string(),
            })
            .map(|_| ());
        
        if result.is_ok() {
            self.width = 0;
            self.height = 0;
            self.format = None;
            self.usage = None;
            self.view_initialized = false;
        }
        
        result
    }
    
    /// Check if the texture is uninitialized
    pub fn is_uninitialized(&self) -> bool {
        self.state() == "uninitialized"
    }
    
    /// Check if the texture is initialized
    pub fn is_initialized(&self) -> bool {
        self.state() == "initialized"
    }
    
    /// Check if the texture is ready
    pub fn is_ready(&self) -> bool {
        self.state() == "ready"
    }
} 