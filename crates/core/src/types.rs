use crate::state::{EngineSM, BufferSM, TextureSM};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Engine configuration options
#[derive(Debug, Clone)]
pub struct EngineOptions {
    /// Power preference for GPU selection
    pub power_preference: wgpu::PowerPreference,
    /// Whether to force fallback adapter
    pub force_fallback_adapter: bool,
    /// Device features to enable
    pub features: wgpu::Features,
    /// Device limits to set
    pub limits: wgpu::Limits,
}

impl Default for EngineOptions {
    fn default() -> Self {
        Self {
            power_preference: wgpu::PowerPreference::HighPerformance,
            force_fallback_adapter: false,
            features: wgpu::Features::empty(),
            limits: wgpu::Limits::default(),
        }
    }
}

/// Engine resource manager
#[derive(Debug)]
pub struct ResourceManager {
    /// Registered buffers
    buffers: HashMap<String, BufferSM>,
    /// Registered textures
    textures: HashMap<String, TextureSM>,
}

impl ResourceManager {
    /// Create a new resource manager
    pub fn new() -> Self {
        Self {
            buffers: HashMap::new(),
            textures: HashMap::new(),
        }
    }
    
    /// Register a buffer with the given ID
    pub fn register_buffer(&mut self, id: String) -> &mut BufferSM {
        self.buffers.insert(id.clone(), BufferSM::new(id.clone()));
        self.buffers.get_mut(&id).unwrap()
    }
    
    /// Get a buffer by ID
    pub fn get_buffer(&self, id: &str) -> Option<&BufferSM> {
        self.buffers.get(id)
    }
    
    /// Get a mutable buffer by ID
    pub fn get_buffer_mut(&mut self, id: &str) -> Option<&mut BufferSM> {
        self.buffers.get_mut(id)
    }
    
    /// Register a texture with the given ID
    pub fn register_texture(&mut self, id: String) -> &mut TextureSM {
        self.textures.insert(id.clone(), TextureSM::new(id.clone()));
        self.textures.get_mut(&id).unwrap()
    }
    
    /// Get a texture by ID
    pub fn get_texture(&self, id: &str) -> Option<&TextureSM> {
        self.textures.get(id)
    }
    
    /// Get a mutable texture by ID
    pub fn get_texture_mut(&mut self, id: &str) -> Option<&mut TextureSM> {
        self.textures.get_mut(id)
    }
}

impl Default for ResourceManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Engine instance
pub struct Engine {
    /// Engine state machine
    pub state_machine: EngineSM,
    /// wgpu instance
    pub instance: Option<wgpu::Instance>,
    /// GPU adapter
    pub adapter: Option<wgpu::Adapter>,
    /// GPU device
    pub device: Option<wgpu::Device>,
    /// GPU queue
    pub queue: Option<wgpu::Queue>,
    /// Resource manager
    pub resources: ResourceManager,
    /// Scene graph
    pub scene_graph: SceneGraph,
}

impl Engine {
    /// Create a new engine instance
    pub fn new() -> Self {
        Self {
            state_machine: EngineSM::new(),
            instance: None,
            adapter: None,
            device: None,
            queue: None,
            resources: ResourceManager::new(),
            scene_graph: SceneGraph::new(),
        }
    }
    
    /// Configure the engine with default options
    pub async fn configure(&mut self) -> crate::Result<()> {
        self.configure_with_options(EngineOptions::default()).await
    }
    
    /// Configure the engine with custom options
    pub async fn configure_with_options(&mut self, options: EngineOptions) -> crate::Result<()> {
        // Initialize wgpu instance
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        });
        
        // Request adapter
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: options.power_preference,
                force_fallback_adapter: options.force_fallback_adapter,
                compatible_surface: None,
            })
            .await
            .ok_or_else(|| crate::Error::InitializationFailed("Failed to find GPU adapter".into()))?;
            
        // Request device and queue
        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    label: Some("Hokusai Device"),
                    required_features: options.features,
                    required_limits: options.limits,
                },
                None,
            )
            .await?;
            
        // Store the wgpu objects
        self.instance = Some(instance);
        self.adapter = Some(adapter);
        self.device = Some(device);
        self.queue = Some(queue);
        
        // Update state machine
        self.state_machine.configure(
            options.power_preference,
            options.force_fallback_adapter,
        )?;
        
        Ok(())
    }
    
    /// Start the engine
    pub fn start(&mut self) -> crate::Result<()> {
        self.state_machine.start()?;
        Ok(())
    }
    
    /// Render a frame
    pub fn render_frame(&mut self, frame_index: u64) -> crate::Result<()> {
        use crate::state::engine_sm::FrameData;
        
        // Create frame data
        let frame_data = FrameData {
            index: frame_index,
            frame: None, // No SwapChainFrame for now
        };
        
        // Update state machine
        self.state_machine.frame(frame_data)?;
        
        Ok(())
    }
    
    /// Get the device
    pub fn device(&self) -> Option<&wgpu::Device> {
        self.device.as_ref()
    }
    
    /// Get the queue
    pub fn queue(&self) -> Option<&wgpu::Queue> {
        self.queue.as_ref()
    }
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

/// Scene graph for managing entities and components
pub struct SceneGraph {
    /// All entities in the scene
    entities: HashMap<String, Entity>,
    /// Root entity ID
    root_id: Option<String>,
}

impl SceneGraph {
    /// Create a new scene graph
    pub fn new() -> Self {
        Self {
            entities: HashMap::new(),
            root_id: None,
        }
    }
    
    /// Add entity to the scene graph
    pub fn add_entity(&mut self, id: String) -> &mut Entity {
        let entity = Entity::new(id.clone());
        self.entities.insert(id.clone(), entity);
        
        // If this is the first entity, set it as root
        if self.root_id.is_none() {
            self.root_id = Some(id.clone());
        }
        
        self.entities.get_mut(&id).unwrap()
    }
    
    /// Get entity by ID
    pub fn get_entity(&self, id: &str) -> Option<&Entity> {
        self.entities.get(id)
    }
    
    /// Get mutable entity by ID
    pub fn get_entity_mut(&mut self, id: &str) -> Option<&mut Entity> {
        self.entities.get_mut(id)
    }
    
    /// Get root entity
    pub fn root(&self) -> Option<&Entity> {
        self.root_id.as_ref().and_then(|id| self.entities.get(id))
    }
    
    /// Get mutable root entity
    pub fn root_mut(&mut self) -> Option<&mut Entity> {
        let root_id = self.root_id.clone();
        root_id.and_then(move |id| self.entities.get_mut(&id))
    }
    
    /// Set root entity
    pub fn set_root(&mut self, id: String) -> bool {
        match self.entities.entry(id) {
            std::collections::hash_map::Entry::Occupied(entry) => {
                self.root_id = Some(entry.key().clone());
                true
            }
            std::collections::hash_map::Entry::Vacant(_) => {
                false
            }
        }
    }
}

impl Default for SceneGraph {
    fn default() -> Self {
        Self::new()
    }
}

/// Entity in the scene graph
pub struct Entity {
    /// Entity ID
    id: String,
    /// Entity components
    components: HashMap<String, Arc<Mutex<dyn Component>>>,
    /// Child entity IDs
    children: Vec<String>,
    /// Parent entity ID
    parent: Option<String>,
}

impl Entity {
    /// Create a new entity
    pub fn new(id: String) -> Self {
        Self {
            id,
            components: HashMap::new(),
            children: Vec::new(),
            parent: None,
        }
    }
    
    /// Get entity ID
    pub fn id(&self) -> &str {
        &self.id
    }
    
    /// Add component to entity
    pub fn add_component<T: Component + 'static>(&mut self, name: String, component: T) -> &mut Self {
        self.components.insert(name, Arc::new(Mutex::new(component)));
        self
    }
    
    /// Get component by name
    pub fn get_component(&self, name: &str) -> Option<Arc<Mutex<dyn Component>>> {
        self.components.get(name).cloned()
    }
    
    /// Add child entity
    pub fn add_child(&mut self, child_id: String) -> &mut Self {
        if !self.children.contains(&child_id) {
            self.children.push(child_id);
        }
        self
    }
    
    /// Get child IDs
    pub fn children(&self) -> &[String] {
        &self.children
    }
    
    /// Set parent entity
    pub fn set_parent(&mut self, parent_id: String) -> &mut Self {
        self.parent = Some(parent_id);
        self
    }
    
    /// Get parent ID
    pub fn parent(&self) -> Option<&String> {
        self.parent.as_ref()
    }
}

/// Component trait for entity components
pub trait Component: std::fmt::Debug + Send + Sync {
    /// Get component type name
    fn type_name(&self) -> &'static str;
    
    /// Update component
    fn update(&mut self, delta_time: f32);
} 