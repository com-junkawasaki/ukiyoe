use std::any::Any;

/// Shader type enum
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShaderType {
    Vertex,
    Fragment,
    Compute,
    Wgsl,  // WebGPU Shader Language
}

/// Vertex format enum
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VertexFormat {
    Float32,  // Single 32-bit float
    Float32x2,
    Float32x3,
    Float32x4,
    Uint32x1,
    Uint32x2,
    Uint32x4,
}

/// Texture format enum
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextureFormat {
    RGBA8Unorm,
    RGBA8Srgb,
    BGRA8Unorm,
    BGRA8Srgb,
    R8Unorm,
    RG8Unorm,
    RGB8Unorm,
    RGB8Srgb,
    RGBA16Float,
    RGBA32Float,
    Depth32Float,
    Depth24Stencil8,
}

/// Texture filtering mode
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilterMode {
    Nearest,
    Linear,
}

/// Texture address mode
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddressMode {
    ClampToEdge,
    Repeat,
    MirrorRepeat,
}

/// Texture sampler descriptor
#[derive(Debug, Clone)]
pub struct SamplerDescriptor {
    pub min_filter: FilterMode,
    pub mag_filter: FilterMode,
    pub mipmap_filter: FilterMode,
    pub address_mode_u: AddressMode,
    pub address_mode_v: AddressMode,
    pub address_mode_w: AddressMode,
    pub max_anisotropy: u8,
}

impl Default for SamplerDescriptor {
    fn default() -> Self {
        Self {
            min_filter: FilterMode::Linear,
            mag_filter: FilterMode::Linear,
            mipmap_filter: FilterMode::Linear,
            address_mode_u: AddressMode::ClampToEdge,
            address_mode_v: AddressMode::ClampToEdge,
            address_mode_w: AddressMode::ClampToEdge,
            max_anisotropy: 1,
        }
    }
}

/// Texture descriptor
#[derive(Debug, Clone)]
pub struct TextureDescriptor {
    pub width: u32,
    pub height: u32,
    pub depth: u32,
    pub format: TextureFormat,
    pub mip_level_count: u32,
    pub sample_count: u32,
    pub usage: TextureUsage,
    pub label: Option<String>,
}

impl Default for TextureDescriptor {
    fn default() -> Self {
        Self {
            width: 1,
            height: 1,
            depth: 1,
            format: TextureFormat::RGBA8Unorm,
            mip_level_count: 1,
            sample_count: 1,
            usage: TextureUsage::SHADER_READ,
            label: None,
        }
    }
}

/// Texture usage flags
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextureUsage(u32);

impl TextureUsage {
    pub const SHADER_READ: Self = Self(1 << 0);
    pub const SHADER_WRITE: Self = Self(1 << 1);
    pub const RENDER_TARGET: Self = Self(1 << 2);
    pub const COPY_SRC: Self = Self(1 << 3);
    pub const COPY_DST: Self = Self(1 << 4);

    pub fn is_empty(&self) -> bool {
        self.0 == 0
    }

    pub fn contains(&self, other: Self) -> bool {
        (self.0 & other.0) == other.0
    }

    pub fn union(&self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

impl std::ops::BitOr for TextureUsage {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

/// ImageData for texture upload or update
#[derive(Debug, Clone)]
pub enum ImageData<'a> {
    Bytes(&'a [u8]),
    Vec(Vec<u8>),
}

impl<'a> ImageData<'a> {
    pub fn as_bytes(&self) -> &[u8] {
        match self {
            Self::Bytes(bytes) => bytes,
            Self::Vec(vec) => vec.as_slice(),
        }
    }

    pub fn len(&self) -> usize {
        match self {
            Self::Bytes(bytes) => bytes.len(),
            Self::Vec(vec) => vec.len(),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// Render target trait
pub trait RenderTarget: Any + Send + Sync {
    /// Get a unique identifier for the render target
    fn id(&self) -> u64;

    /// Get the width of the render target
    fn width(&self) -> u32;

    /// Get the height of the render target
    fn height(&self) -> u32;
}

/// Render command enum
#[derive(Debug, Clone)]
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
    BindTexture {
        texture_id: u64,
        slot: u32,
    },
    UnbindTexture {
        slot: u32,
    },
    // For web compatibility
    ClearColor([f32; 4]),
    BindPipeline(u64),
    BindVertexBuffer(u64, u32),
    BindBindGroup(u32, u64),
    DrawInstanced(u32, u32, u32, u32),
}

/// Common render backend trait
pub trait RenderBackend: Send + Sync {
    /// Initialize the backend
    fn init(&mut self) -> anyhow::Result<()> {
        // Default implementation does nothing
        Ok(())
    }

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

    /// Create a texture from descriptor and optional initial data
    fn create_texture(
        &mut self,
        descriptor: &TextureDescriptor,
        data: Option<ImageData<'_>>,
    ) -> anyhow::Result<u64>;

    /// Update a texture with new data
    fn update_texture(
        &mut self,
        texture_id: u64,
        x_offset: u32,
        y_offset: u32,
        z_offset: u32,
        width: u32,
        height: u32,
        depth: u32,
        data: ImageData<'_>,
    ) -> anyhow::Result<()>;

    /// Create a texture from an image path
    fn create_texture_from_path(&mut self, path: &str) -> anyhow::Result<u64> {
        use std::fs::File;
        use std::io::Read;

        // Read the image file
        let mut file = File::open(path)?;
        let mut buffer = Vec::new();
        file.read_to_end(&mut buffer)?;

        // Decode image
        let img = image::load_from_memory(&buffer)?;
        let rgba = img.to_rgba8();
        let width = rgba.width();
        let height = rgba.height();

        // Create texture descriptor
        let descriptor = TextureDescriptor {
            width,
            height,
            depth: 1,
            format: TextureFormat::RGBA8Unorm,
            mip_level_count: 1,
            sample_count: 1,
            usage: TextureUsage::SHADER_READ | TextureUsage::COPY_DST,
            label: Some(path.to_string()),
        };

        // Create texture
        self.create_texture(&descriptor, Some(ImageData::Bytes(rgba.as_raw())))
    }

    /// Create a sampler with the given descriptor
    fn create_sampler(&mut self, descriptor: &SamplerDescriptor) -> anyhow::Result<u64>;

    /// Destroy a texture
    fn destroy_texture(&mut self, texture_id: u64) -> anyhow::Result<()>;

    /// Destroy a sampler
    fn destroy_sampler(&mut self, sampler_id: u64) -> anyhow::Result<()>;

    /// Get the name of the backend
    fn name(&self) -> &str;
    
    /// Convert to Any reference for downcasting
    fn as_any(&self) -> &dyn Any;
    
    /// Convert to mutable Any reference for downcasting
    fn as_any_mut(&mut self) -> &mut dyn Any;
}
