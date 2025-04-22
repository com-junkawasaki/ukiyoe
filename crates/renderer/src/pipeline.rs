use hokusai_core::Result;
use crate::shader::{Shader, ShaderProgram};
use std::sync::Arc;

/// Pipeline type
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PipelineType {
    /// Render pipeline
    Render,
    /// Compute pipeline
    Compute,
}

/// Pipeline builder for creating render and compute pipelines
pub struct PipelineBuilder {
    /// Pipeline type
    pipeline_type: PipelineType,
    /// Pipeline label
    label: String,
    /// Shader program
    shader_program: Option<ShaderProgram>,
    /// Pipeline layout
    layout: Option<wgpu::PipelineLayout>,
    /// Primitive settings
    primitive: wgpu::PrimitiveState,
    /// Multisample settings
    multisample: wgpu::MultisampleState,
    /// Depth stencil settings
    depth_stencil: Option<wgpu::DepthStencilState>,
    /// Color target states
    color_states: Vec<Option<wgpu::ColorTargetState>>,
    /// Vertex buffer layouts
    vertex_layouts: Vec<wgpu::VertexBufferLayout<'static>>,
}

impl PipelineBuilder {
    /// Create a new render pipeline builder
    pub fn render() -> Self {
        Self {
            pipeline_type: PipelineType::Render,
            label: "Render Pipeline".to_string(),
            shader_program: None,
            layout: None,
            primitive: wgpu::PrimitiveState::default(),
            multisample: wgpu::MultisampleState::default(),
            depth_stencil: None,
            color_states: vec![Some(wgpu::ColorTargetState {
                format: wgpu::TextureFormat::Bgra8UnormSrgb,
                blend: Some(wgpu::BlendState::REPLACE),
                write_mask: wgpu::ColorWrites::ALL,
            })],
            vertex_layouts: Vec::new(),
        }
    }
    
    /// Create a new compute pipeline builder
    pub fn compute() -> Self {
        Self {
            pipeline_type: PipelineType::Compute,
            label: "Compute Pipeline".to_string(),
            shader_program: None,
            layout: None,
            primitive: wgpu::PrimitiveState::default(),
            multisample: wgpu::MultisampleState::default(),
            depth_stencil: None,
            color_states: Vec::new(),
            vertex_layouts: Vec::new(),
        }
    }
    
    /// Set pipeline label
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }
    
    /// Set shader program
    pub fn shader(mut self, shader_program: ShaderProgram) -> Self {
        self.shader_program = Some(shader_program);
        self
    }
    
    /// Set pipeline layout
    pub fn layout(mut self, layout: wgpu::PipelineLayout) -> Self {
        self.layout = Some(layout);
        self
    }
    
    /// Set primitive state
    pub fn primitive(mut self, primitive: wgpu::PrimitiveState) -> Self {
        self.primitive = primitive;
        self
    }
    
    /// Set multisample state
    pub fn multisample(mut self, multisample: wgpu::MultisampleState) -> Self {
        self.multisample = multisample;
        self
    }
    
    /// Set depth stencil state
    pub fn depth_stencil(mut self, depth_stencil: wgpu::DepthStencilState) -> Self {
        self.depth_stencil = Some(depth_stencil);
        self
    }
    
    /// Set color target state
    pub fn color_state(mut self, index: usize, state: Option<wgpu::ColorTargetState>) -> Self {
        if index >= self.color_states.len() {
            self.color_states.resize(index + 1, None);
        }
        self.color_states[index] = state;
        self
    }
    
    /// Add vertex buffer layout
    pub fn vertex_layout(mut self, layout: wgpu::VertexBufferLayout<'static>) -> Self {
        self.vertex_layouts.push(layout);
        self
    }
    
    /// Build the pipeline
    pub fn build(self, device: &wgpu::Device) -> Result<Arc<Pipeline>> {
        let shader_program = self.shader_program.ok_or_else(|| {
            hokusai_core::Error::InitializationFailed("Shader program is required".into())
        })?;
        
        let layout = self.layout.unwrap_or_else(|| {
            device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
                label: Some(&format!("{} Layout", self.label)),
                bind_group_layouts: &[],
                push_constant_ranges: &[],
            })
        });
        
        match self.pipeline_type {
            PipelineType::Render => {
                // Ensure we have vertex and fragment shaders
                let vertex = shader_program.vertex();
                let fragment = shader_program.fragment().ok_or_else(|| {
                    hokusai_core::Error::InitializationFailed("Fragment shader is required for render pipeline".into())
                })?;
                
                let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                    label: Some(&self.label),
                    layout: Some(&layout),
                    vertex: wgpu::VertexState {
                        module: vertex.module(),
                        entry_point: vertex.entry_point(),
                        buffers: &self.vertex_layouts,
                    },
                    fragment: Some(wgpu::FragmentState {
                        module: fragment.module(),
                        entry_point: fragment.entry_point(),
                        targets: &self.color_states,
                    }),
                    primitive: self.primitive,
                    depth_stencil: self.depth_stencil,
                    multisample: self.multisample,
                    multiview: None,
                });
                
                Ok(Arc::new(Pipeline::Render(pipeline)))
            }
            PipelineType::Compute => {
                // Ensure we have a compute shader
                let compute = shader_program.compute_shader().unwrap_or_else(|| shader_program.vertex());
                
                let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                    label: Some(&self.label),
                    layout: Some(&layout),
                    module: compute.module(),
                    entry_point: compute.entry_point(),
                });
                
                Ok(Arc::new(Pipeline::Compute(pipeline)))
            }
        }
    }
}

/// Pipeline wrapper for both render and compute pipelines
pub enum Pipeline {
    /// Render pipeline
    Render(wgpu::RenderPipeline),
    /// Compute pipeline
    Compute(wgpu::ComputePipeline),
}

impl Pipeline {
    /// Check if this is a render pipeline
    pub fn is_render(&self) -> bool {
        matches!(self, Self::Render(_))
    }
    
    /// Check if this is a compute pipeline
    pub fn is_compute(&self) -> bool {
        matches!(self, Self::Compute(_))
    }
    
    /// Get the render pipeline, if this is a render pipeline
    pub fn as_render(&self) -> Option<&wgpu::RenderPipeline> {
        match self {
            Self::Render(pipeline) => Some(pipeline),
            _ => None,
        }
    }
    
    /// Get the compute pipeline, if this is a compute pipeline
    pub fn as_compute(&self) -> Option<&wgpu::ComputePipeline> {
        match self {
            Self::Compute(pipeline) => Some(pipeline),
            _ => None,
        }
    }
}

/// Pipeline manager for registering and retrieving pipelines
pub struct PipelineManager {
    /// Registered pipelines
    pipelines: std::collections::HashMap<String, Arc<Pipeline>>,
}

impl PipelineManager {
    /// Create a new pipeline manager
    pub fn new() -> Self {
        Self {
            pipelines: std::collections::HashMap::new(),
        }
    }
    
    /// Register a pipeline
    pub fn register(&mut self, name: impl Into<String>, pipeline: Arc<Pipeline>) {
        self.pipelines.insert(name.into(), pipeline);
    }
    
    /// Get a pipeline by name
    pub fn get(&self, name: &str) -> Option<Arc<Pipeline>> {
        self.pipelines.get(name).cloned()
    }
    
    /// Check if a pipeline exists
    pub fn contains(&self, name: &str) -> bool {
        self.pipelines.contains_key(name)
    }
    
    /// Remove a pipeline
    pub fn remove(&mut self, name: &str) -> Option<Arc<Pipeline>> {
        self.pipelines.remove(name)
    }
    
    /// Clear all pipelines
    pub fn clear(&mut self) {
        self.pipelines.clear();
    }
}

impl Default for PipelineManager {
    fn default() -> Self {
        Self::new()
    }
} 