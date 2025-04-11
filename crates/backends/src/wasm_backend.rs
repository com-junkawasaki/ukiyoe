use anyhow::{anyhow, Result};
use std::any::Any;
use std::collections::HashMap;
use crate::common::*;
use web_sys::HtmlCanvasElement;
use wasm_bindgen::JsValue;
use wasm_bindgen::JsCast;

/// A simplified WebAssembly renderer backend implementation
/// This is a temporary implementation to enable WASM builds
#[cfg(target_arch = "wasm32")]
pub struct WasmBackend {
    canvas: Option<HtmlCanvasElement>,
    target_id: u64,
    width: u32,
    height: u32,
    targets: HashMap<u64, WasmTarget>,
    next_id: u64,
}

#[cfg(target_arch = "wasm32")]
impl WasmBackend {
    pub fn new() -> Result<Self> {
        Ok(Self {
            canvas: None,
            target_id: 0,
            width: 300,
            height: 150,
            targets: HashMap::new(),
            next_id: 1,
        })
    }
    
    fn generate_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    // バッファ関連のヘルパーメソッド
    pub fn create_buffer(
        &mut self,
        _descriptor: &BufferDescriptor,
        _data: Option<&[u8]>,
    ) -> Result<u64> {
        // 簡易実装: ID を生成して返す
        Ok(self.generate_id())
    }

    pub fn update_buffer(
        &mut self,
        _buffer_id: u64,
        _offset: u64,
        _data: &[u8],
    ) -> Result<()> {
        // 簡易実装: 成功を返すだけ
        Ok(())
    }

    pub fn destroy_buffer(&mut self, _buffer_id: u64) -> Result<()> {
        // 簡易実装: 成功を返すだけ
        Ok(())
    }

    pub fn get_buffer_size(&mut self, _buffer_id: u64) -> Result<u64> {
        // 簡易実装: 最大サイズを返す
        Ok(16 * 1024 * 1024) // 16MB
    }

    // バインドグループ関連のヘルパーメソッド
    pub fn create_bind_group_layout(
        &mut self,
        _entries: &[BindGroupLayoutEntry],
    ) -> Result<u64> {
        // 簡易実装: ID を生成して返す
        Ok(self.generate_id())
    }

    pub fn create_bind_group(
        &mut self,
        _descriptor: &BindGroupDescriptor,
    ) -> Result<u64> {
        // 簡易実装: ID を生成して返す
        Ok(self.generate_id())
    }

    // パイプライン関連のヘルパーメソッド
    pub fn create_pipeline(
        &mut self,
        _descriptor: &RenderPipelineDescriptor,
    ) -> Result<u64> {
        // 簡易実装: ID を生成して返す
        Ok(self.generate_id())
    }

    pub fn destroy_pipeline(&mut self, _pipeline_id: u64) -> Result<()> {
        // 簡易実装: 成功を返すだけ
        Ok(())
    }

    // JsValueからサーフェースを作成するヘルパーメソッド
    pub fn create_surface_from_js(
        &mut self,
        js_value: &JsValue,
    ) -> Result<Box<dyn RenderTarget>> {
        // JsValueからHtmlCanvasElementに変換
        let canvas = match js_value.dyn_ref::<HtmlCanvasElement>() {
            Some(canvas) => canvas,
            None => return Err(anyhow!("Value is not an HtmlCanvasElement")),
        };

        // 通常のウィンドウターゲット作成に委譲
        self.create_window_target(canvas)
    }
}

// In WebAssembly, everything is single-threaded so these are safe to implement
#[cfg(target_arch = "wasm32")]
unsafe impl Send for WasmBackend {}

#[cfg(target_arch = "wasm32")]
unsafe impl Sync for WasmBackend {}

// Simple target for WASM rendering
#[cfg(target_arch = "wasm32")]
struct WasmTarget {
    id: u64,
    width: u32,
    height: u32,
}

#[cfg(target_arch = "wasm32")]
impl WasmTarget {
    fn new(id: u64, width: u32, height: u32) -> Self {
        Self {
            id,
            width,
            height,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl RenderTarget for WasmTarget {
    fn id(&self) -> u64 {
        self.id
    }

    fn width(&self) -> u32 {
        self.width
    }

    fn height(&self) -> u32 {
        self.height
    }
}

#[cfg(target_arch = "wasm32")]
impl RenderBackend for WasmBackend {
    fn init(&mut self) -> Result<()> {
        // No special initialization needed for WASM
        Ok(())
    }

    fn create_window_target(&mut self, window: &dyn Any) -> Result<Box<dyn RenderTarget>> {
        // For WASM, we expect an HtmlCanvasElement
        let canvas = match window.downcast_ref::<HtmlCanvasElement>() {
            Some(canvas) => canvas,
            None => return Err(anyhow!("Window is not an HtmlCanvasElement")),
        };

        let width = canvas.width();
        let height = canvas.height();

        // Store the canvas for later use
        self.canvas = Some(canvas.clone());
        self.width = width;
        self.height = height;

        // Create a new target
        let id = self.generate_id();
        let target = WasmTarget::new(id, width, height);
        self.targets.insert(id, target);
        self.target_id = id;

        // Return a boxed copy of the target
        Ok(Box::new(WasmTarget::new(id, width, height)))
    }

    fn begin_pass(&mut self, target: &dyn RenderTarget) -> Result<()> {
        self.target_id = target.id();
        Ok(())
    }

    fn end_pass(&mut self) -> Result<()> {
        // No special handling needed
        Ok(())
    }

    fn submit_command(&mut self, _command: RenderCommand) -> Result<()> {
        // Simplified implementation - just acknowledge the command
        Ok(())
    }

    fn flush(&mut self) -> Result<()> {
        // No special handling needed
        Ok(())
    }

    fn resize(&mut self, target: &dyn RenderTarget, width: u32, height: u32) -> Result<()> {
        let target_id = target.id();
        
        // Update the target
        if let Some(target) = self.targets.get_mut(&target_id) {
            target.width = width;
            target.height = height;
        }
        
        // Also update canvas dimensions if needed
        if self.target_id == target_id {
            self.width = width;
            self.height = height;
            if let Some(canvas) = &mut self.canvas {
                canvas.set_width(width);
                canvas.set_height(height);
            }
        }
        
        Ok(())
    }

    fn create_shader(&mut self, source: &str, shader_type: ShaderType) -> Result<u64> {
        // Just allocate an ID for the shader
        Ok(self.generate_id())
    }

    fn destroy_shader(&mut self, _shader_id: u64) -> Result<()> {
        // No special handling needed
        Ok(())
    }

    fn create_texture(
        &mut self,
        _descriptor: &TextureDescriptor,
        _data: Option<ImageData<'_>>,
    ) -> Result<u64> {
        // Just allocate an ID for the texture
        Ok(self.generate_id())
    }

    fn update_texture(
        &mut self,
        _texture_id: u64,
        _x_offset: u32,
        _y_offset: u32,
        _z_offset: u32,
        _width: u32,
        _height: u32,
        _depth: u32,
        _data: ImageData<'_>,
    ) -> Result<()> {
        // Simplified implementation - just acknowledge the update
        Ok(())
    }

    fn create_sampler(&mut self, _descriptor: &SamplerDescriptor) -> Result<u64> {
        // Just allocate an ID for the sampler
        Ok(self.generate_id())
    }

    fn destroy_texture(&mut self, _texture_id: u64) -> Result<()> {
        // No special handling needed
        Ok(())
    }

    fn destroy_sampler(&mut self, _sampler_id: u64) -> Result<()> {
        // No special handling needed
        Ok(())
    }

    fn name(&self) -> &str {
        "wasm"
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

// Add buffer and pipeline related types
#[cfg(target_arch = "wasm32")]
pub struct BufferDescriptor {
    pub size: u64,
    pub usage: BufferUsage,
    pub label: Option<String>,
}

#[cfg(target_arch = "wasm32")]
pub struct BufferUsage(u32);

#[cfg(target_arch = "wasm32")]
impl BufferUsage {
    pub const VERTEX: Self = Self(1 << 0);
    pub const INDEX: Self = Self(1 << 1);
    pub const UNIFORM: Self = Self(1 << 2);
    pub const STORAGE: Self = Self(1 << 3);
    pub const INDIRECT: Self = Self(1 << 4);
    pub const MAP_READ: Self = Self(1 << 5);
    pub const MAP_WRITE: Self = Self(1 << 6);
    pub const COPY_SRC: Self = Self(1 << 7);
    pub const COPY_DST: Self = Self(1 << 8);
}

#[cfg(target_arch = "wasm32")]
impl std::ops::BitOr for BufferUsage {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self(self.0 | rhs.0)
    }
}

// Pipeline related types
#[cfg(target_arch = "wasm32")]
pub struct VertexAttribute {
    pub offset: u64,
    pub shader_location: u32,
    pub format: VertexFormat,
}

#[cfg(target_arch = "wasm32")]
pub struct PipelineLayout {
    pub bind_group_layouts: Vec<u64>,
    pub push_constant_ranges: Vec<PushConstantRange>,
}

#[cfg(target_arch = "wasm32")]
impl Default for PipelineLayout {
    fn default() -> Self {
        Self {
            bind_group_layouts: Vec::new(),
            push_constant_ranges: Vec::new(),
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub struct RenderPipelineDescriptor {
    pub vertex_shader: u64,
    pub fragment_shader: Option<u64>,
    pub vertex_buffers: Vec<VertexBufferLayout>,
    pub primitive: PrimitiveState,
    pub depth_stencil: Option<DepthStencilState>,
    pub multisample: MultisampleState,
    pub fragment: Option<FragmentState>,
    pub layout: Option<PipelineLayout>,
    pub label: Option<String>,
    
    // Web特有のフィールド
    pub vertex_attributes: Option<Vec<VertexAttribute>>,
    pub stride: Option<u64>,
    pub blend_state: Option<BlendState>,
}

#[cfg(target_arch = "wasm32")]
impl Default for RenderPipelineDescriptor {
    fn default() -> Self {
        Self {
            vertex_shader: 0,
            fragment_shader: None,
            vertex_buffers: Vec::new(),
            primitive: PrimitiveState::default(),
            depth_stencil: None,
            multisample: MultisampleState::default(),
            fragment: None,
            layout: None,
            label: None,
            
            // Web特有のフィールド
            vertex_attributes: None,
            stride: None,
            blend_state: None,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl Default for PrimitiveState {
    fn default() -> Self {
        Self {
            topology: PrimitiveTopology::TriangleList,
            strip_index_format: None,
            front_face: FrontFace::Ccw,
            cull_mode: None,
            polygon_mode: PolygonMode::Fill,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl Default for MultisampleState {
    fn default() -> Self {
        Self {
            count: 1,
            mask: !0,
            alpha_to_coverage_enabled: false,
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub struct VertexBufferLayout {
    pub array_stride: u64,
    pub step_mode: VertexStepMode,
    pub attributes: Vec<VertexAttribute>,
}

#[cfg(target_arch = "wasm32")]
pub enum VertexStepMode {
    Vertex,
    Instance,
}

pub struct PrimitiveState {
    pub topology: PrimitiveTopology,
    pub strip_index_format: Option<IndexFormat>,
    pub front_face: FrontFace,
    pub cull_mode: Option<Face>,
    pub polygon_mode: PolygonMode,
}

pub enum PrimitiveTopology {
    PointList,
    LineList,
    LineStrip,
    TriangleList,
    TriangleStrip,
}

pub enum IndexFormat {
    Uint16,
    Uint32,
}

pub enum FrontFace {
    Ccw,
    Cw,
}

pub enum Face {
    Front,
    Back,
}

pub enum PolygonMode {
    Fill,
    Line,
    Point,
}

pub struct DepthStencilState {
    pub format: TextureFormat,
    pub depth_write_enabled: bool,
    pub depth_compare: CompareFunction,
    pub stencil: StencilState,
    pub bias: DepthBiasState,
}

pub enum CompareFunction {
    Never,
    Less,
    Equal,
    LessEqual,
    Greater,
    NotEqual,
    GreaterEqual,
    Always,
}

pub struct StencilState {
    pub front: StencilFaceState,
    pub back: StencilFaceState,
    pub read_mask: u32,
    pub write_mask: u32,
}

pub struct StencilFaceState {
    pub compare: CompareFunction,
    pub fail_op: StencilOperation,
    pub depth_fail_op: StencilOperation,
    pub pass_op: StencilOperation,
}

pub enum StencilOperation {
    Keep,
    Zero,
    Replace,
    Invert,
    IncrementClamp,
    DecrementClamp,
    IncrementWrap,
    DecrementWrap,
}

pub struct DepthBiasState {
    pub constant: f32,
    pub slope_scale: f32,
    pub clamp: f32,
}

pub struct MultisampleState {
    pub count: u32,
    pub mask: u32,
    pub alpha_to_coverage_enabled: bool,
}

pub struct FragmentState {
    pub targets: Vec<ColorTargetState>,
}

pub struct ColorTargetState {
    pub format: TextureFormat,
    pub blend: Option<BlendState>,
    pub write_mask: ColorWrite,
}

pub struct BlendState {
    pub color: BlendComponent,
    pub alpha: BlendComponent,
}

pub struct BlendComponent {
    pub src_factor: BlendFactor,
    pub dst_factor: BlendFactor,
    pub operation: BlendOperation,
}

#[cfg(target_arch = "wasm32")]
pub enum BlendFactor {
    Zero,
    One,
    SrcColor,
    OneMinusSrcColor,
    SrcAlpha,
    OneMinusSrcAlpha,
    DstColor,
    OneMinusDstColor,
    DstAlpha,
    OneMinusDstAlpha,
    SrcAlphaSaturated,
    Dst,
}

pub enum BlendOperation {
    Add,
    Subtract,
    ReverseSubtract,
    Min,
    Max,
}

pub enum ColorWrite {
    Red = 1,
    Green = 2,
    Blue = 4,
    Alpha = 8,
    All = 15,
}

pub struct PushConstantRange {
    pub stages: ShaderStage,
    pub offset: u32,
    pub size: u32,
}

pub struct ShaderStage(u32);

impl ShaderStage {
    pub const VERTEX: Self = Self(1 << 0);
    pub const FRAGMENT: Self = Self(1 << 1);
    pub const COMPUTE: Self = Self(1 << 2);
}

pub struct BindGroupLayout {
    pub entries: Vec<BindGroupLayoutEntry>,
}

pub struct BindGroupLayoutEntry {
    pub binding: u32,
    pub visibility: ShaderStage,
    pub ty: BindingType,
}

#[cfg(target_arch = "wasm32")]
pub enum BindingType {
    Buffer {
        ty: BufferBindingType,
        has_dynamic_offset: bool,
        min_binding_size: Option<u64>,
    },
    Sampler {
        filtering: bool,
        comparison: bool,
    },
    Texture {
        sample_type: TextureSampleType,
        view_dimension: TextureViewDimension,
        multisampled: bool,
    },
    StorageTexture {
        access: StorageTextureAccess,
        format: TextureFormat,
        view_dimension: TextureViewDimension,
    },
    // 簡易的な実装のための追加
    UniformBuffer,
}

pub enum BufferBindingType {
    Uniform,
    Storage,
    ReadOnlyStorage,
}

pub enum TextureSampleType {
    Float,
    UnfilterableFloat,
    Int,
    Uint,
    Depth,
}

pub enum TextureViewDimension {
    D1,
    D2,
    D2Array,
    Cube,
    CubeArray,
    D3,
}

pub enum StorageTextureAccess {
    WriteOnly,
    ReadOnly,
    ReadWrite,
}

#[cfg(target_arch = "wasm32")]
pub struct BindGroupDescriptor {
    pub layout: u64,
    pub entries: Vec<BindGroupEntry>,
    pub label: Option<String>,
}

#[cfg(target_arch = "wasm32")]
impl Default for BindGroupDescriptor {
    fn default() -> Self {
        Self {
            layout: 0,
            entries: Vec::new(),
            label: None,
        }
    }
}

pub struct BindGroupEntry {
    pub binding: u32,
    pub resource: BindingResource,
}

#[cfg(target_arch = "wasm32")]
pub enum BindingResource {
    Buffer {
        buffer: u64,
        offset: u64,
        size: Option<u64>,
    },
    Sampler(u64),
    TextureView(u64),
    UniformBuffer,
}

pub struct UniformBuffer<T> {
    pub buffer: T,
}

impl<T> UniformBuffer<T> {
    pub fn new(buffer: T) -> Self {
        Self { buffer }
    }
} 