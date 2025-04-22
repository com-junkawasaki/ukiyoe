use hokusai_core::Result;
use std::borrow::Cow;

/// Shader types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ShaderType {
    /// Vertex shader
    Vertex,
    /// Fragment shader
    Fragment,
    /// Compute shader
    Compute,
}

impl ShaderType {
    /// Get shader stage from shader type
    pub fn to_wgpu_stage(self) -> wgpu::ShaderStages {
        match self {
            Self::Vertex => wgpu::ShaderStages::VERTEX,
            Self::Fragment => wgpu::ShaderStages::FRAGMENT,
            Self::Compute => wgpu::ShaderStages::COMPUTE,
        }
    }
    
    /// Get shader stage name
    pub fn to_string(self) -> &'static str {
        match self {
            Self::Vertex => "vertex",
            Self::Fragment => "fragment",
            Self::Compute => "compute",
        }
    }
}

/// Shader source
#[derive(Debug, Clone)]
pub enum ShaderSource {
    /// WGSL source code
    Wgsl(String),
    /// GLSL source code
    Glsl(String),
    /// SPIR-V binary
    SpirV(Vec<u32>),
}

impl ShaderSource {
    /// Create a new WGSL shader source
    pub fn wgsl(source: impl Into<String>) -> Self {
        Self::Wgsl(source.into())
    }
    
    /// Create a new GLSL shader source
    pub fn glsl(source: impl Into<String>) -> Self {
        Self::Glsl(source.into())
    }
    
    /// Create a new SPIR-V shader source
    pub fn spirv(source: Vec<u32>) -> Self {
        Self::SpirV(source)
    }
    
    /// Convert to wgpu shader source
    pub fn to_wgpu_source(&self) -> wgpu::ShaderSource {
        match self {
            Self::Wgsl(source) => wgpu::ShaderSource::Wgsl(Cow::Borrowed(source)),
            Self::Glsl(source) => wgpu::ShaderSource::Glsl(Cow::Borrowed(source)),
            Self::SpirV(source) => wgpu::ShaderSource::SpirV(Cow::Borrowed(bytemuck::cast_slice(source))),
        }
    }
}

/// Shader module wrapper
pub struct Shader {
    /// Shader module
    module: wgpu::ShaderModule,
    /// Shader entry point
    entry_point: String,
    /// Shader type
    shader_type: ShaderType,
}

impl Shader {
    /// Create a new shader
    pub fn new(
        device: &wgpu::Device,
        source: &ShaderSource,
        entry_point: impl Into<String>,
        shader_type: ShaderType,
    ) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some(&format!("{} shader", shader_type.to_string())),
            source: source.to_wgpu_source(),
        });
        
        Self {
            module,
            entry_point: entry_point.into(),
            shader_type,
        }
    }
    
    /// Get shader module
    pub fn module(&self) -> &wgpu::ShaderModule {
        &self.module
    }
    
    /// Get shader entry point
    pub fn entry_point(&self) -> &str {
        &self.entry_point
    }
    
    /// Get shader type
    pub fn shader_type(&self) -> ShaderType {
        self.shader_type
    }
    
    /// Create a new shader from WGSL source
    pub fn from_wgsl(
        device: &wgpu::Device,
        source: impl Into<String>,
        entry_point: impl Into<String>,
        shader_type: ShaderType,
    ) -> Self {
        Self::new(device, &ShaderSource::wgsl(source), entry_point, shader_type)
    }
}

/// Shader program with vertex and fragment shaders
pub struct ShaderProgram {
    /// Vertex shader
    vertex: Shader,
    /// Fragment shader
    fragment: Option<Shader>,
    /// Compute shader
    compute: Option<Shader>,
}

impl ShaderProgram {
    /// Create a new shader program with vertex and fragment shaders
    pub fn new(vertex: Shader, fragment: Shader) -> Self {
        Self {
            vertex,
            fragment: Some(fragment),
            compute: None,
        }
    }
    
    /// Create a new compute shader program
    pub fn compute(compute: Shader) -> Self {
        Self {
            vertex: compute,
            fragment: None,
            compute: None,
        }
    }
    
    /// Get vertex shader
    pub fn vertex(&self) -> &Shader {
        &self.vertex
    }
    
    /// Get fragment shader
    pub fn fragment(&self) -> Option<&Shader> {
        self.fragment.as_ref()
    }
    
    /// Get compute shader
    pub fn compute(&self) -> Option<&Shader> {
        self.compute.as_ref()
    }
    
    /// Create a simple shader program from WGSL source
    pub fn from_wgsl(
        device: &wgpu::Device,
        source: impl Into<String>,
        vertex_entry: impl Into<String>,
        fragment_entry: impl Into<String>,
    ) -> Self {
        let source = source.into();
        let vertex = Shader::from_wgsl(
            device,
            source.clone(),
            vertex_entry,
            ShaderType::Vertex,
        );
        let fragment = Shader::from_wgsl(
            device,
            source,
            fragment_entry,
            ShaderType::Fragment,
        );
        
        Self::new(vertex, fragment)
    }
} 