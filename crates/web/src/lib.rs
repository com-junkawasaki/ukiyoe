use wasm_bindgen::prelude::*;
use web_sys::{console, HtmlCanvasElement};
use std::cell::RefCell;
use std::rc::Rc;
use anyhow::{Result as AnyhowResult, anyhow};
use rand::Rng;

// Hokusai backend imports for common types
use hokusai_backends::common::{
    RenderBackend, RenderCommand, RenderTarget, ShaderType, VertexFormat,
};

// Import WebAssembly-specific backend
#[cfg(target_arch = "wasm32")]
use hokusai_backends::WasmBackend;

// Import WebAssembly-specific types from the backend
#[cfg(target_arch = "wasm32")]
use hokusai_backends::{
    BlendState, BlendFactor, BlendOperation, BlendComponent,
    VertexAttribute, BufferDescriptor, BufferUsage,
    BindGroupLayoutEntry, BindingResource, BindGroupEntry,
    BindGroupDescriptor, PipelineLayout, RenderPipelineDescriptor,
    ShaderStage, BindingType,
};

// When the `wee_alloc` feature is enabled, use `wee_alloc` as the global allocator.
#[cfg(feature = "wee_alloc")]
#[global_allocator]
static ALLOC: wee_alloc::WeeAlloc = wee_alloc::WeeAlloc::INIT;

// Basic Component trait
trait Component {
    fn render(&self) -> String;
}

// Text component
struct Text {
    content: String,
    size: String,
    color: String,
}

impl Text {
    fn new(content: String) -> Self {
        Self {
            content,
            size: "16px".to_string(),
            color: "#000000".to_string(),
        }
    }

    fn with_size(mut self, size: &str) -> Self {
        self.size = size.to_string();
        self
    }

    fn with_color(mut self, color: &str) -> Self {
        self.color = color.to_string();
        self
    }
}

impl Component for Text {
    fn render(&self) -> String {
        format!(
            r#"<div style="font-size: {}; color: {};">{}</div>"#,
            self.size, self.color, self.content
        )
    }
}

// Button component
struct Button {
    text: String,
    onclick: Option<js_sys::Function>,
}

impl Button {
    fn new(text: String) -> Self {
        Self {
            text,
            onclick: None,
        }
    }

    fn with_onclick(mut self, f: js_sys::Function) -> Self {
        self.onclick = Some(f);
        self
    }
}

impl Component for Button {
    fn render(&self) -> String {
        format!(r#"<button class="hokusai-button" data-id="{}">{}</button>"#, 
            self.text.replace(" ", "-").to_lowercase(), 
            self.text
        )
    }
}

// Particle representation
#[derive(Debug, Clone, Copy)]
struct Particle {
    position: [f32; 2],
    velocity: [f32; 2],
    color: [f32; 4],
    size: f32,
}

impl Particle {
    fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        let mut rng = rand::thread_rng();
        
        // Random position
        let x = rng.gen_range(0.0..width);
        let y = rng.gen_range(0.0..height);
        
        // Random velocity
        let vx = rng.gen_range(-2.0..2.0);
        let vy = rng.gen_range(-2.0..2.0);
        
        // Random color (bright and varied)
        let hue = rng.gen_range(0.0..360.0);
        let color = Self::hsv_to_rgb(hue, 0.7, 0.9);
        
        // Random size
        let size = rng.gen_range(20.0..50.0);
        
        Self {
            position: [x, y],
            velocity: [vx, vy],
            color,
            size,
        }
    }
    
    // Create with custom parameters
    fn with_params(x: f32, y: f32, width: f32, height: f32, speed: f32, size_factor: f32) -> Self {
        let mut rng = rand::thread_rng();
        
        // Random position
        let x = rng.gen_range(0.0..width);
        let y = rng.gen_range(0.0..height);
        
        // Scaled velocity
        let vx = rng.gen_range(-2.0..2.0) * speed;
        let vy = rng.gen_range(-2.0..2.0) * speed;
        
        // Random color (bright and varied)
        let hue = rng.gen_range(0.0..360.0);
        let color = Self::hsv_to_rgb(hue, 0.7, 0.9);
        
        // Scaled size
        let size = rng.gen_range(20.0..50.0) * size_factor;
        
        Self {
            position: [x, y],
            velocity: [vx, vy],
            color,
            size,
        }
    }
    
    // Scale velocity by factor
    fn scale_velocity(&mut self, factor: f32) {
        self.velocity[0] *= factor;
        self.velocity[1] *= factor;
    }
    
    // Scale size by factor
    fn scale_size(&mut self, factor: f32) {
        self.size *= factor;
    }
    
    // Update particle position and handle wall bouncing
    fn update(&mut self, width: f32, height: f32) {
        // Update position
        self.position[0] += self.velocity[0];
        self.position[1] += self.velocity[1];
        
        // Bounce off walls
        if self.position[0] < 0.0 || self.position[0] > width {
            self.velocity[0] *= -1.0;
        }
        
        if self.position[1] < 0.0 || self.position[1] > height {
            self.velocity[1] *= -1.0;
        }
    }
    
    // Convert HSV to RGB
    fn hsv_to_rgb(h: f32, s: f32, v: f32) -> [f32; 4] {
        let c = v * s;
        let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
        let m = v - c;
        
        let (r, g, b) = if h < 60.0 {
            (c, x, 0.0)
        } else if h < 120.0 {
            (x, c, 0.0)
        } else if h < 180.0 {
            (0.0, c, x)
        } else if h < 240.0 {
            (0.0, x, c)
        } else if h < 300.0 {
            (x, 0.0, c)
        } else {
            (c, 0.0, x)
        };
        
        [r + m, g + m, b + m, 1.0]
    }
    
    // Convert particle to raw vertex data
    fn as_bytes(&self) -> [u8; 12 * 4] {
        let mut bytes = [0u8; 12 * 4];
        let mut offset = 0;
        
        // Position (2 floats)
        bytes[offset..offset+4].copy_from_slice(&self.position[0].to_le_bytes());
        offset += 4;
        bytes[offset..offset+4].copy_from_slice(&self.position[1].to_le_bytes());
        offset += 4;
        
        // Color (4 floats)
        bytes[offset..offset+4].copy_from_slice(&self.color[0].to_le_bytes());
        offset += 4;
        bytes[offset..offset+4].copy_from_slice(&self.color[1].to_le_bytes());
        offset += 4;
        bytes[offset..offset+4].copy_from_slice(&self.color[2].to_le_bytes());
        offset += 4;
        bytes[offset..offset+4].copy_from_slice(&self.color[3].to_le_bytes());
        offset += 4;
        
        // Size (1 float)
        bytes[offset..offset+4].copy_from_slice(&self.size.to_le_bytes());
        
        bytes
    }
}

// Particle System
struct ParticleSystem {
    particles: Vec<Particle>,
    vertex_data: Vec<u8>,
    updated: bool,
    speed_factor: f32,
    size_factor: f32,
}

impl ParticleSystem {
    fn new(count: usize, width: f32, height: f32) -> Self {
        let mut particles = Vec::with_capacity(count);
        for _ in 0..count {
            particles.push(Particle::new(0.0, 0.0, width, height));
        }
        
        Self {
            particles,
            vertex_data: Vec::new(),
            updated: true, // Mark as updated to force initial buffer update
            speed_factor: 1.0,
            size_factor: 1.0,
        }
    }
    
    fn update(&mut self, width: f32, height: f32) {
        for particle in &mut self.particles {
            particle.update(width, height);
        }
        self.updated = true;
    }
    
    fn set_count(&mut self, count: usize, width: f32, height: f32) {
        // Resize the particle vector
        self.particles.resize_with(count, || {
            if self.speed_factor != 1.0 || self.size_factor != 1.0 {
                Particle::with_params(0.0, 0.0, width, height, self.speed_factor, self.size_factor)
            } else {
                Particle::new(0.0, 0.0, width, height)
            }
        });
        self.updated = true;
    }
    
    fn set_speed(&mut self, speed: f32) {
        self.speed_factor = speed;
        
        // Apply to all existing particles
        for particle in &mut self.particles {
            // Normalize current velocity
            let current_speed = (particle.velocity[0].powi(2) + particle.velocity[1].powi(2)).sqrt();
            if current_speed > 0.0 {
                let normalized_vx = particle.velocity[0] / current_speed;
                let normalized_vy = particle.velocity[1] / current_speed;
                
                // Apply new speed
                let new_speed = current_speed * (speed / self.speed_factor);
                particle.velocity[0] = normalized_vx * new_speed;
                particle.velocity[1] = normalized_vy * new_speed;
            }
        }
        
        self.updated = true;
    }
    
    fn set_size(&mut self, size: f32) {
        let scale_factor = size / self.size_factor;
        self.size_factor = size;
        
        // Apply to all existing particles
        for particle in &mut self.particles {
            particle.size *= scale_factor;
        }
        
        self.updated = true;
    }
    
    fn prepare_buffer_data(&mut self) -> &[u8] {
        if self.updated {
            // Create buffer data from particles
            self.vertex_data.clear();
            for particle in &self.particles {
                self.vertex_data.extend_from_slice(&particle.as_bytes());
            }
            self.updated = false;
        }
        
        &self.vertex_data
    }
}

// WebGPU Resource Management
struct WebGpuResources {
    // Vertex buffer for particles
    particle_buffer_id: Option<u64>,
    
    // Uniform buffer for global values
    uniform_buffer_id: Option<u64>,
    
    // Pipeline resources
    pipeline_id: Option<u64>,
    bind_group_layout_id: Option<u64>,
    bind_group_id: Option<u64>,
    
    // Window target ID
    target_id: Option<u64>,
}

impl WebGpuResources {
    fn new() -> Self {
        Self {
            particle_buffer_id: None,
            uniform_buffer_id: None,
            pipeline_id: None,
            bind_group_layout_id: None,
            bind_group_id: None,
            target_id: None,
        }
    }
    
    // Clean up resources
    fn cleanup(&mut self, backend: &mut WasmBackend) -> AnyhowResult<()> {
        // Clean up in reverse order of creation
        if let Some(id) = self.bind_group_id {
            // Binding groups are cleaned up automatically with pipeline
            self.bind_group_id = None;
        }
        
        if let Some(id) = self.pipeline_id {
            backend.destroy_pipeline(id)?;
            self.pipeline_id = None;
        }
        
        if let Some(id) = self.bind_group_layout_id {
            // Binding group layouts are cleaned up automatically with pipeline
            self.bind_group_layout_id = None;
        }
        
        if let Some(id) = self.uniform_buffer_id {
            backend.destroy_buffer(id)?;
            self.uniform_buffer_id = None;
        }
        
        if let Some(id) = self.particle_buffer_id {
            backend.destroy_buffer(id)?;
            self.particle_buffer_id = None;
        }
        
        Ok(())
    }
}

// Uniform data structure (must match shader)
#[repr(C)]
struct Uniforms {
    view_projection: [f32; 16],
    screen_dimensions: [f32; 2],
    _padding: [f32; 2], // Padding for alignment
}

impl Uniforms {
    fn new(width: f32, height: f32) -> Self {
        // Identity matrix for view projection
        let view_projection = [
            1.0, 0.0, 0.0, 0.0,
            0.0, 1.0, 0.0, 0.0,
            0.0, 0.0, 1.0, 0.0,
            0.0, 0.0, 0.0, 1.0,
        ];
        
        Self {
            view_projection,
            screen_dimensions: [width, height],
            _padding: [0.0, 0.0],
        }
    }
    
    fn as_bytes(&self) -> &[u8] {
        unsafe {
            std::slice::from_raw_parts(
                (self as *const Self) as *const u8,
                std::mem::size_of::<Self>(),
            )
        }
    }
}

// Blend mode type
#[derive(Debug, Clone, Copy, PartialEq)]
enum BlendModeType {
    Normal,
    Additive,
    Subtract,
    Multiply,
}

impl BlendModeType {
    fn to_blend_state(&self) -> BlendState {
        match self {
            Self::Normal => BlendState {
                color: BlendComponent {
                    src_factor: BlendFactor::SrcAlpha,
                    dst_factor: BlendFactor::OneMinusSrcAlpha,
                    operation: BlendOperation::Add,
                },
                alpha: BlendComponent {
                    src_factor: BlendFactor::SrcAlpha,
                    dst_factor: BlendFactor::OneMinusSrcAlpha,
                    operation: BlendOperation::Add,
                },
            },
            Self::Additive => BlendState {
                color: BlendComponent {
                    src_factor: BlendFactor::SrcAlpha,
                    dst_factor: BlendFactor::One,
                    operation: BlendOperation::Add,
                },
                alpha: BlendComponent {
                    src_factor: BlendFactor::SrcAlpha,
                    dst_factor: BlendFactor::One,
                    operation: BlendOperation::Add,
                },
            },
            Self::Subtract => BlendState {
                color: BlendComponent {
                    src_factor: BlendFactor::SrcAlpha,
                    dst_factor: BlendFactor::One,
                    operation: BlendOperation::Subtract,
                },
                alpha: BlendComponent {
                    src_factor: BlendFactor::SrcAlpha,
                    dst_factor: BlendFactor::One,
                    operation: BlendOperation::Subtract,
                },
            },
            Self::Multiply => BlendState {
                color: BlendComponent {
                    src_factor: BlendFactor::Dst,
                    dst_factor: BlendFactor::Zero,
                    operation: BlendOperation::Add,
                },
                alpha: BlendComponent {
                    src_factor: BlendFactor::Dst,
                    dst_factor: BlendFactor::Zero,
                    operation: BlendOperation::Add,
                },
            },
        }
    }
    
    fn from_string(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "additive" => Self::Additive,
            "subtract" => Self::Subtract,
            "multiply" => Self::Multiply,
            _ => Self::Normal,
        }
    }
}

// Render engine state
struct RenderEngine {
    backend: Option<WasmBackend>,
    canvas: Option<HtmlCanvasElement>,
    target: Option<Box<dyn RenderTarget>>,
    shader_id: Option<u64>,
    resources: WebGpuResources,
    particles: ParticleSystem,
    uniforms: Uniforms,
    element_count: usize,
    width: u32,
    height: u32,
    frame_count: u64,
    blend_mode: BlendModeType,
    pipeline_needs_rebuild: bool,
    background_color: [f32; 4],
}

impl RenderEngine {
    fn new() -> Self {
        let default_width = 600;
        let default_height = 400;
        let default_count = 50;
        
        Self {
            backend: None,
            canvas: None,
            target: None,
            shader_id: None,
            resources: WebGpuResources::new(),
            particles: ParticleSystem::new(
                default_count, 
                default_width as f32, 
                default_height as f32
            ),
            uniforms: Uniforms::new(default_width as f32, default_height as f32),
            element_count: default_count,
            width: default_width,
            height: default_height,
            frame_count: 0,
            blend_mode: BlendModeType::Normal,
            pipeline_needs_rebuild: false,
            background_color: [0.1, 0.1, 0.1, 1.0],
        }
    }

    fn init(&mut self, canvas_id: &str) -> AnyhowResult<()> {
        console::log_1(&"Initializing wgpu rendering engine...".into());
        
        // Get the canvas element
        let window = web_sys::window().unwrap();
        let document = window.document().unwrap();
        let canvas = document
            .get_element_by_id(canvas_id)
            .and_then(|el| el.dyn_into::<HtmlCanvasElement>().ok())
            .ok_or_else(|| anyhow!("Canvas element not found"))?;
        
        console::log_1(&format!("Found canvas element: {}x{}", canvas.width(), canvas.height()).into());
        
        // Ensure canvas has proper dimensions
        if canvas.width() == 0 || canvas.height() == 0 {
            canvas.set_width(600);
            canvas.set_height(400);
            console::log_1(&"Canvas had zero dimensions, reset to 600x400".into());
        }
        
        // Create and initialize the wgpu backend
        let mut backend = WasmBackend::new()?;
        console::log_1(&"WgpuBackend created".into());
        
        backend.init()?;
        console::log_1(&"WgpuBackend initialized".into());
        
        // Set canvas dimensions
        self.width = canvas.width();
        self.height = canvas.height();
        self.canvas = Some(canvas.clone());
        
        console::log_1(&format!("Creating WebGPU surface for canvas {}x{}", self.width, self.height).into());
        
        // Create WebGPU surface
        let target = self.create_webgpu_surface(&canvas, &mut backend)?;
        self.target = Some(target);
        
        // Store the backend
        self.backend = Some(backend);
        
        // Initialize rendering resources
        self.initialize_rendering_resources()?;
        
        // Reset particles with correct dimensions
        self.set_element_count(self.element_count);
        
        console::log_1(&"Rendering engine initialized successfully".into());
        Ok(())
    }
    
    fn create_webgpu_surface(
        &self, 
        canvas: &HtmlCanvasElement, 
        backend: &mut WasmBackend
    ) -> AnyhowResult<Box<dyn RenderTarget>> {
        // WebAssembly環境での実装
        #[cfg(target_arch = "wasm32")]
        {
            // JsValueを経由して、WasmBackendのcreate_surface_from_jsメソッドを呼び出す
            let target = backend.create_surface_from_js(
                &wasm_bindgen::JsValue::from(canvas),
            )?;
            
            Ok(target)
        }
        
        // 非WebAssembly環境では未実装（コンパイル時にエラーになるはず）
        #[cfg(not(target_arch = "wasm32"))]
        {
            Err(anyhow!("WebGPU surface creation not implemented for non-WASM targets"))
        }
    }
    
    fn initialize_rendering_resources(&mut self) -> AnyhowResult<()> {
        if let Some(backend) = &mut self.backend {
            console::log_1(&"Initializing rendering resources...".into());
            
            // Load the shader
            let shader_source = include_str!("shader.wgsl");
            let shader_id = backend.create_shader(shader_source, ShaderType::Wgsl)?;
            self.shader_id = Some(shader_id);
            
            // Create vertex attributes for particle rendering
            let vertex_attributes = vec![
                VertexAttribute {
                    format: VertexFormat::Float32x2,
                    offset: 0,
                    shader_location: 0,
                },
                VertexAttribute {
                    format: VertexFormat::Float32x4,
                    offset: 2 * 4, // 2 floats * 4 bytes
                    shader_location: 1,
                },
                VertexAttribute {
                    format: VertexFormat::Float32,
                    offset: (2 + 4) * 4, // (2 position + 4 color) * 4 bytes
                    shader_location: 2,
                },
            ];
            
            // Create uniform buffer
            let uniform_buffer_desc = BufferDescriptor {
                label: Some("Uniform Buffer".to_string()),
                size: std::mem::size_of::<Uniforms>() as u64,
                usage: BufferUsage::UNIFORM | BufferUsage::COPY_DST,
            };
            
            let uniform_buffer_id = backend.create_buffer(&uniform_buffer_desc, Some(self.uniforms.as_bytes()))?;
            self.resources.uniform_buffer_id = Some(uniform_buffer_id);
            
            // Create bind group layout
            let bind_group_layout_entries = vec![
                BindGroupLayoutEntry {
                    binding: 0,
                    visibility: ShaderStage::VERTEX,
                    ty: BindingType::UniformBuffer,
                }
            ];
            
            let bind_group_layout_id = backend.create_bind_group_layout(&bind_group_layout_entries)?;
            self.resources.bind_group_layout_id = Some(bind_group_layout_id);
            
            // Create pipeline layout
            let pipeline_layout = PipelineLayout {
                bind_group_layouts: vec![bind_group_layout_id],
                push_constant_ranges: Vec::new(),
            };
            
            // Create bind group
            let bind_group_entries = vec![
                BindGroupEntry {
                    binding: 0,
                    resource: BindingResource::Buffer {
                        buffer: uniform_buffer_id,
                        offset: 0,
                        size: None,
                    },
                }
            ];
            
            let bind_group_desc = BindGroupDescriptor {
                layout: bind_group_layout_id,
                entries: bind_group_entries,
                label: None,
            };
            
            let bind_group_id = backend.create_bind_group(&bind_group_desc)?;
            self.resources.bind_group_id = Some(bind_group_id);
            
            // Create particle buffer
            let particle_data = self.particles.prepare_buffer_data();
            let buffer_size = std::cmp::max(particle_data.len(), 4) as u64; // Min 4 bytes
            
            let particle_buffer_desc = BufferDescriptor {
                label: Some("Particle Buffer".to_string()),
                size: buffer_size,
                usage: BufferUsage::VERTEX | BufferUsage::COPY_DST,
            };
            
            let particle_buffer_id = backend.create_buffer(&particle_buffer_desc, Some(particle_data))?;
            self.resources.particle_buffer_id = Some(particle_buffer_id);
            
            // Create render pipeline
            self.create_or_update_pipeline()?;
            
            console::log_1(&"Rendering resources initialized".into());
        }
        
        Ok(())
    }
    
    fn create_or_update_pipeline(&mut self) -> AnyhowResult<()> {
        if let Some(backend) = &mut self.backend {
            // Clean up existing pipeline if it exists
            if let Some(pipeline_id) = self.resources.pipeline_id {
                backend.destroy_pipeline(pipeline_id)?;
                self.resources.pipeline_id = None;
            }
            
            // Create pipeline layout
            let pipeline_layout = PipelineLayout {
                bind_group_layouts: vec![self.resources.bind_group_layout_id.unwrap()],
                push_constant_ranges: Vec::new(),
            };
            
            // Create render pipeline with current blend mode
            if let Some(shader_id) = self.shader_id {
                let pipeline_desc = RenderPipelineDescriptor {
                    vertex_shader: shader_id,
                    fragment_shader: Some(shader_id),
                    layout: Some(pipeline_layout),
                    vertex_attributes: Some(vec![
                        VertexAttribute {
                            format: VertexFormat::Float32x2,
                            offset: 0,
                            shader_location: 0,
                        },
                        VertexAttribute {
                            format: VertexFormat::Float32x4,
                            offset: 2 * 4, // 2 floats * 4 bytes
                            shader_location: 1,
                        },
                        VertexAttribute {
                            format: VertexFormat::Float32,
                            offset: (2 + 4) * 4, // (2 position + 4 color) * 4 bytes
                            shader_location: 2,
                        },
                    ]),
                    stride: Some(12 * 4), // 12 floats per particle
                    blend_state: Some(self.blend_mode.to_blend_state()),
                    label: Some("Particle Pipeline".to_string()),
                    ..RenderPipelineDescriptor::default()
                };
                
                let pipeline_id = backend.create_pipeline(&pipeline_desc)?;
                self.resources.pipeline_id = Some(pipeline_id);
                
                console::log_1(&format!("Pipeline created with blend mode: {:?}", self.blend_mode).into());
            }
            
            self.pipeline_needs_rebuild = false;
        }
        Ok(())
    }
    
    fn render_frame(&mut self) -> AnyhowResult<()> {
        if let (Some(backend), Some(target)) = (&mut self.backend, &self.target) {
            // Rebuild pipeline if needed
            if self.pipeline_needs_rebuild {
                // バックエンドとターゲットを一時的に解放
                std::mem::drop(backend);
                std::mem::drop(target);
                
                // パイプラインを再構築
                self.create_or_update_pipeline()?;
                
                // バックエンドとターゲットを再度取得
                if let (Some(backend), Some(target)) = (&mut self.backend, &self.target) {
                    // 以降の処理を続行
                    // Update particles
                    self.particles.update(self.width as f32, self.height as f32);
                    self.frame_count += 1;
                    
                    // Update particle buffer if needed
                    if self.particles.updated {
                        let particle_data = self.particles.prepare_buffer_data();
                        
                        if let Some(buffer_id) = self.resources.particle_buffer_id {
                            // Check if we need to resize the buffer
                            if particle_data.len() as u64 > backend.get_buffer_size(buffer_id)? {
                                // Destroy old buffer
                                backend.destroy_buffer(buffer_id)?;
                                
                                // Create new, larger buffer
                                let buffer_desc = BufferDescriptor {
                                    label: Some("Particle Buffer".to_string()),
                                    size: particle_data.len() as u64,
                                    usage: BufferUsage::VERTEX | BufferUsage::COPY_DST,
                                };
                                
                                let new_buffer_id = backend.create_buffer(&buffer_desc, Some(particle_data))?;
                                self.resources.particle_buffer_id = Some(new_buffer_id);
                            } else {
                                // Update existing buffer
                                backend.update_buffer(buffer_id, 0, particle_data)?;
                            }
                        }
                    }
                    
                    // Begin render pass
                    backend.begin_pass(target.as_ref())?;
                    
                    // Clear the screen with the current background color
                    backend.submit_command(RenderCommand::ClearColor(
                        [
                            self.background_color[0],
                            self.background_color[1],
                            self.background_color[2],
                            self.background_color[3],
                        ]
                    ))?;
                    
                    // Bind the pipeline and resources
                    if let (Some(pipeline_id), Some(particle_buffer_id), Some(bind_group_id)) = (
                        self.resources.pipeline_id, 
                        self.resources.particle_buffer_id,
                        self.resources.bind_group_id
                    ) {
                        backend.submit_command(RenderCommand::BindPipeline(pipeline_id))?;
                        backend.submit_command(RenderCommand::BindVertexBuffer(particle_buffer_id, 0))?;
                        backend.submit_command(RenderCommand::BindBindGroup(0, bind_group_id))?;
                        
                        // Draw the particles (6 vertices per quad, N instances)
                        backend.submit_command(RenderCommand::DrawInstanced(6, self.particles.particles.len() as u32, 0, 0))?;
                    }
                    
                    // End render pass
                    backend.end_pass()?;
                    
                    // Submit commands to GPU
                    backend.flush()?;
                }
            }
        }
        
        Ok(())
    }
    
    fn handle_resize(&mut self, width: u32, height: u32) -> AnyhowResult<()> {
        if width == self.width && height == self.height {
            return Ok(());  // No resize needed
        }
        
        console::log_1(&format!("Resizing to {}x{}", width, height).into());
        
        if let (Some(backend), Some(target)) = (&mut self.backend, &self.target) {
            // Resize the target
            backend.resize(target.as_ref(), width, height)?;
            
            // Update stored dimensions
            self.width = width;
            self.height = height;
            
            // Update canvas size if needed
            if let Some(canvas) = &self.canvas {
                canvas.set_width(width);
                canvas.set_height(height);
            }
            
            // Update uniforms with new dimensions
            self.uniforms = Uniforms::new(width as f32, height as f32);
            
            // Update uniform buffer
            if let Some(buffer_id) = self.resources.uniform_buffer_id {
                backend.update_buffer(buffer_id, 0, self.uniforms.as_bytes())?;
            }
        }
        
        Ok(())
    }
    
    fn set_element_count(&mut self, count: usize) {
        console::log_1(&format!("Setting element count to {}", count).into());
        self.element_count = count;
        self.particles.set_count(count, self.width as f32, self.height as f32);
    }
    
    fn set_particle_speed(&mut self, speed: f32) {
        console::log_1(&format!("Setting particle speed to {}", speed).into());
        self.particles.set_speed(speed);
    }
    
    fn set_particle_size(&mut self, size: f32) {
        console::log_1(&format!("Setting particle size to {}", size).into());
        self.particles.set_size(size);
    }
    
    fn set_blend_mode(&mut self, mode: &str) {
        let blend_mode = BlendModeType::from_string(mode);
        console::log_1(&format!("Setting blend mode to {:?}", blend_mode).into());
        
        if self.blend_mode != blend_mode {
            self.blend_mode = blend_mode;
            self.pipeline_needs_rebuild = true;
        }
    }
    
    fn set_background_color(&mut self, r: f32, g: f32, b: f32) {
        console::log_1(&format!("Setting background color to [{}, {}, {}]", r, g, b).into());
        self.background_color = [r, g, b, 1.0];
    }
    
    fn cleanup(&mut self) -> AnyhowResult<()> {
        if let Some(backend) = &mut self.backend {
            // Clean up resources
            self.resources.cleanup(backend)?;
            
            // Clean up shader
            if let Some(shader_id) = self.shader_id {
                backend.destroy_shader(shader_id)?;
                self.shader_id = None;
            }
        }
        
        console::log_1(&"Rendering resources cleaned up".into());
        Ok(())
    }
}

// Application state
#[wasm_bindgen]
pub struct HokusaiApp {
    element_id: String,
    buttons: Rc<RefCell<Vec<Button>>>,
    render_engine: Rc<RefCell<RenderEngine>>,
    using_wgpu: bool,
}

#[wasm_bindgen]
impl HokusaiApp {
    #[wasm_bindgen(constructor)]
    pub fn new(element_id: &str) -> Self {
        // Check for WebGPU support
        let using_wgpu = is_webgpu_supported();
        
        console::log_1(&format!("Creating Hokusai WASM app for element: {}", element_id).into());
        console::log_1(&format!("WebGPU support detected: {}", if using_wgpu { "Yes" } else { "No" }).into());
        
        Self {
            element_id: element_id.to_string(),
            buttons: Rc::new(RefCell::new(Vec::new())),
            render_engine: Rc::new(RefCell::new(RenderEngine::new())),
            using_wgpu,
        }
    }

    #[wasm_bindgen]
    pub fn render(&mut self) -> String {
        // If using WebGPU, we just return a canvas element
        if self.using_wgpu {
            return format!(
                r#"
                <div class="hokusai-demo">
                    <div style="font-size: 24px; color: #2c3e50;">Hokusai WASM with wgpu</div>
                    <div style="font-size: 16px; color: #666;">This content is rendered using WebGPU!</div>
                    <canvas id="hokusai-canvas" width="600" height="400"></canvas>
                </div>
                "#
            );
        }
        
        // Otherwise, fallback to HTML rendering
        let title = Text::new("Hokusai a WASM Demo".to_string())
            .with_size("24px")
            .with_color("#2c3e50");

        let subtitle = Text::new("This a content is rendered by WebAssembly!".to_string())
            .with_size("16px")
            .with_color("#666");

        let buttons = self.buttons.borrow();
        let button_html: String = buttons.iter()
            .map(|btn| btn.render())
            .collect::<Vec<String>>()
            .join("\n");

        format!(
            r#"
            <div class="hokusai-demo">
                {}
                {}
                <div class="hokusai-buttons">
                    {}
                </div>
            </div>
            "#,
            title.render(),
            subtitle.render(),
            button_html
        )
    }

    #[wasm_bindgen]
    pub fn add_button(&mut self, text: &str, callback: &js_sys::Function) {
        console::log_1(&format!("Adding button: {}", text).into());
        let callback_clone = js_sys::Function::from(callback.clone());
        
        let button = Button::new(text.to_string())
            .with_onclick(callback_clone);
            
        self.buttons.borrow_mut().push(button);
    }

    #[wasm_bindgen]
    pub fn set_element_count(&self, count: usize) {
        console::log_1(&format!("HokusaiApp::set_element_count({}) called", count).into());
        
        if self.using_wgpu {
            // RefCell直接参照を避け、単純に関数コールのみ行う
            let engine = self.render_engine.clone();
            
            // クロージャでレンダーエンジンを操作
            let window = web_sys::window().unwrap();
            let closure = Closure::once_into_js(move || {
                if let Ok(mut engine) = engine.try_borrow_mut() {
                    engine.set_element_count(count);
                    console::log_1(&"Successfully set element count".into());
                } else {
                    console::error_1(&"Failed to borrow render engine".into());
                }
            });
            
            // 非同期実行でエラーを回避
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                closure.as_ref().unchecked_ref(),
                0, // すぐに実行
            );
        } else {
            // フォールバック: WebGPUがない場合でもUIを反応させる
            console::log_1(&"WebGPU not available, using fallback for particle count".into());
            
            // スタイル変更のみを行う
            if let Some(window) = web_sys::window() {
                if let Some(document) = window.document() {
                    // 古いアクティブなボタンから.activeクラスを削除
                    if let Ok(buttons) = document.query_selector_all(".demo-buttons button.active") {
                        for i in 0..buttons.length() {
                            if let Some(button) = buttons.get(i) {
                                if let Some(element) = button.dyn_ref::<web_sys::Element>() {
                                    let _ = element.class_list().remove_1("active");
                                }
                            }
                        }
                    }
                    
                    // 新しく選択されたボタンに.activeクラスを追加
                    let button_id = format!("particles-{}", count);
                    if let Some(button) = document.get_element_by_id(&button_id) {
                        if let Some(element) = button.dyn_ref::<web_sys::Element>() {
                            let _ = element.class_list().add_1("active");
                        }
                    }
                }
            }
        }
    }

    #[wasm_bindgen]
    pub fn init(&self) {
        console::log_1(&"Initializing Hokusai WASM module...".into());
        
        if self.using_wgpu {
            // Initialize the rendering engine with WebGPU
            let render_engine = self.render_engine.clone();
            
            // Use setTimeout to ensure the canvas is in the DOM
            let window = web_sys::window().unwrap();
            let closure = Closure::once_into_js(move || {
                let mut engine = render_engine.borrow_mut();
                match engine.init("hokusai-canvas") {
                    Ok(_) => console::log_1(&"wgpu engine initialized successfully".into()),
                    Err(e) => {
                        // Detailed error logging
                        console::log_1(&format!("Failed to initialize wgpu: {:?}", e).into());
                        
                        // More specific error if canvas not found
                        if e.to_string().contains("Canvas") {
                            console::log_1(&"Canvas element not found. Make sure the element with id 'hokusai-canvas' exists in the DOM".into());
                        } else if e.to_string().contains("WebGPU") {
                            console::log_1(&"WebGPU not supported by this browser. Using fallback rendering.".into());
                        }
                    }
                }
            });
            
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                closure.as_ref().unchecked_ref(),
                100, // shorter delay to catch errors faster
            );
            
            // Set up resize observer for the canvas
            self.setup_resize_observer();
        } else {
            console::log_1(&"WebGPU not supported, using HTML fallback rendering".into());
        }
    }
    
    #[wasm_bindgen]
    pub fn render_wgpu_frame(&self) -> Result<(), JsValue> {
        if self.using_wgpu {
            let render_engine = self.render_engine.clone();
            let mut engine = render_engine.borrow_mut();
            
            if let Err(e) = engine.render_frame() {
                console::log_1(&format!("Error rendering frame: {:?}", e).into());
                return Err(JsValue::from_str(&format!("Render error: {:?}", e)));
            }
        }
        // If not using wgpu, this is a no-op
        // This allows the animation loop to work regardless of render mode
        Ok(())
    }
    
    #[wasm_bindgen]
    pub fn resize(&self, width: u32, height: u32) -> Result<(), JsValue> {
        if self.using_wgpu {
            let render_engine = self.render_engine.clone();
            let mut engine = render_engine.borrow_mut();
            
            if let Err(e) = engine.handle_resize(width, height) {
                console::log_1(&format!("Error resizing: {:?}", e).into());
                return Err(JsValue::from_str(&format!("Resize error: {:?}", e)));
            }
        }
        Ok(())
    }
    
    #[wasm_bindgen]
    pub fn cleanup(&self) -> Result<(), JsValue> {
        if self.using_wgpu {
            let render_engine = self.render_engine.clone();
            let mut engine = render_engine.borrow_mut();
            
            if let Err(e) = engine.cleanup() {
                console::log_1(&format!("Error during cleanup: {:?}", e).into());
                return Err(JsValue::from_str(&format!("Cleanup error: {:?}", e)));
            }
        }
        Ok(())
    }
    
    // Setup a resize observer for the canvas
    fn setup_resize_observer(&self) {
        let window = web_sys::window().expect("no global window exists");
        let document = window.document().expect("should have a document on window");
        
        if let Some(canvas_element) = document.get_element_by_id("hokusai-canvas") {
            if let Some(element) = canvas_element.dyn_into::<web_sys::Element>().ok() {
                // If we already set up a resize observer, we don't need to do it again
                if let Some(observer_attr) = element.get_attribute("data-has-resize-observer") {
                    if observer_attr == "true" {
                        return;
                    }
                }
                
                // Mark this element as having a resize observer
                element.set_attribute("data-has-resize-observer", "true").unwrap_or_else(|_| {
                    console::warn_1(&"Failed to set resize observer attribute".into());
                });
                
                let render_engine = self.render_engine.clone();
                
                // Create a closure that will be called when the canvas is resized
                let closure = Closure::wrap(Box::new(move |_e: web_sys::Event| {
                    if let Some(canvas) = document.get_element_by_id("hokusai-canvas") {
                        if let Some(canvas_elem) = canvas.dyn_into::<HtmlCanvasElement>().ok() {
                            let width = canvas_elem.client_width() as u32;
                            let height = canvas_elem.client_height() as u32;
                            
                            // Adjust the canvas dimensions
                            canvas_elem.set_width(width);
                            canvas_elem.set_height(height);
                            
                            // Let the engine know about the resize
                            if let Ok(mut engine) = render_engine.try_borrow_mut() {
                                if let Err(e) = engine.handle_resize(width, height) {
                                    console::error_1(&format!("Failed to handle resize: {:?}", e).into());
                                }
                            }
                        }
                    }
                }) as Box<dyn FnMut(_)>);
                
                // Set up resize observer if available
                if let Ok(resize_observer) = web_sys::ResizeObserver::new(closure.as_ref().unchecked_ref()) {
                    resize_observer.observe(&element);
                }
                
                // Leaks memory, but for a resize observer that lives for
                // the lifetime of the application, this is acceptable
                closure.forget();
            }
        }
    }
    
    #[wasm_bindgen]
    pub fn set_particle_speed(&self, speed: f32) {
        if self.using_wgpu {
            let render_engine = self.render_engine.clone();
            let mut engine = render_engine.borrow_mut();
            engine.set_particle_speed(speed);
        }
    }
    
    #[wasm_bindgen]
    pub fn set_particle_size(&self, size: f32) {
        if self.using_wgpu {
            let render_engine = self.render_engine.clone();
            let mut engine = render_engine.borrow_mut();
            engine.set_particle_size(size);
        }
    }

    #[wasm_bindgen]
    pub fn set_blend_mode(&self, mode: &str) {
        if self.using_wgpu {
            let render_engine = self.render_engine.clone();
            let mut engine = render_engine.borrow_mut();
            engine.set_blend_mode(mode);
        }
    }
    
    #[wasm_bindgen]
    pub fn set_background_color(&self, r: f32, g: f32, b: f32) {
        if self.using_wgpu {
            let render_engine = self.render_engine.clone();
            let mut engine = render_engine.borrow_mut();
            engine.set_background_color(r, g, b);
        }
    }
}

// Helper function to detect WebGPU support
fn is_webgpu_supported() -> bool {
    if let Some(window) = web_sys::window() {
        // Get navigator
        let navigator = window.navigator();
        // Check if WebGPU is supported
        if let Ok(gpu) = js_sys::Reflect::get(&navigator, &JsValue::from_str("gpu")) {
            !gpu.is_undefined()
        } else {
            false
        }
    } else {
        false
    }
}

// This is like the `main` function, called when the WASM module is initialized
#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    // This provides better error messages in debug mode.
    // It's disabled in release mode so it doesn't bloat up the file size.
    #[cfg(debug_assertions)]
    console_error_panic_hook::set_once();
    
    // Initialize logging
    wasm_logger::init(wasm_logger::Config::default());
    
    console::log_1(&"Hokusai WASM module loaded!".into());
    console::log_1(&format!("WebGPU support: {}", if is_webgpu_supported() { "Yes" } else { "No" }).into());
    
    Ok(())
}
