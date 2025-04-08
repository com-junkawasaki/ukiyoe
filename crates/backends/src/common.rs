use std::any::Any;

/// Shader type enum
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShaderType {
    Vertex,
    Fragment,
    Compute,
}

/// Vertex format enum
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VertexFormat {
    Float32x2,
    Float32x3,
    Float32x4,
    Uint32x1,
    Uint32x2,
    Uint32x4,
}

/// Render target trait
pub trait RenderTarget: Any + Send + Sync {
    /// Get the width of the render target
    fn width(&self) -> u32;
    
    /// Get the height of the render target
    fn height(&self) -> u32;
    
    /// Get the native handle if available
    fn native_handle(&self) -> Option<Box<dyn Any>>;
}

/// Render command enum
#[derive(Debug)]
pub enum RenderCommand {
    Clear {
        color: Option<[f32; 4]>,
        depth: Option<f32>,
        stencil: Option<u32>,
    },
    DrawTriangles {
        vertex_start: u32,
        vertex_count: u32,
        instance_count: u32,
    },
    DrawIndexed {
        index_count: u32,
        instance_count: u32,
        first_index: u32,
        base_vertex: i32,
        first_instance: u32,
    },
    SetScissor {
        x: u32,
        y: u32,
        width: u32,
        height: u32,
    },
    PushDebugGroup {
        name: String,
    },
    PopDebugGroup,
}

/// Common render backend trait
pub trait RenderBackend: Send + Sync {
    /// Initialize the backend
    fn init(&mut self) -> anyhow::Result<()>;
    
    /// Create a window-based render target
    fn create_window_target(&mut self, window: &dyn Any) -> anyhow::Result<Box<dyn RenderTarget>>;
    
    /// Begin a render pass
    fn begin_pass(&mut self, target: &dyn RenderTarget) -> anyhow::Result<()>;
    
    /// End the current render pass
    fn end_pass(&mut self) -> anyhow::Result<()>;
    
    /// Submit a render command
    fn submit_command(&mut self, command: RenderCommand) -> anyhow::Result<()>;
    
    /// Submit a batch of render commands
    fn submit_commands(&mut self, commands: &[RenderCommand]) -> anyhow::Result<()> {
        for cmd in commands {
            self.submit_command(cmd.clone())?;
        }
        Ok(())
    }
    
    /// Flush all pending commands
    fn flush(&mut self) -> anyhow::Result<()>;
    
    /// Resize the render target
    fn resize(&mut self, target: &dyn RenderTarget, width: u32, height: u32) -> anyhow::Result<()>;
    
    /// Create a shader from source code
    fn create_shader(&mut self, source: &str, shader_type: ShaderType) -> anyhow::Result<u64>;
    
    /// Destroy a shader
    fn destroy_shader(&mut self, shader_id: u64) -> anyhow::Result<()>;
    
    /// Get the name of the backend
    fn name(&self) -> &str;
} 