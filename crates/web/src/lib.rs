use wasm_bindgen::prelude::*;
use web_sys::{console, HtmlCanvasElement, Window};
use std::cell::RefCell;
use std::rc::Rc;
use anyhow::{Result as AnyhowResult, anyhow};

// Ukiyoe backend imports
use ukiyoe_backends::common::{
    RenderBackend, RenderCommand, RenderTarget, TextureDescriptor, 
    TextureFormat, TextureUsage, ShaderType, SamplerDescriptor, FilterMode, AddressMode,
    ImageData
};
use ukiyoe_backends::wgpu::WgpuBackend;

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
        format!(r#"<button class="ukiyoe-button" data-id="{}">{}</button>"#, 
            self.text.replace(" ", "-").to_lowercase(), 
            self.text
        )
    }
}

// WebGPU Resource Management
struct WebGpuResources {
    // Vertex and index buffer IDs
    vertex_buffer_id: Option<u64>,
    index_buffer_id: Option<u64>,
    
    // Pipeline resources
    pipeline_id: Option<u64>,
    bind_group_id: Option<u64>,
    
    // Texture resources
    texture_id: Option<u64>,
    sampler_id: Option<u64>,
    
    // Window target ID
    target_id: Option<u64>,
}

impl WebGpuResources {
    fn new() -> Self {
        Self {
            vertex_buffer_id: None,
            index_buffer_id: None,
            pipeline_id: None,
            bind_group_id: None,
            texture_id: None,
            sampler_id: None,
            target_id: None,
        }
    }
    
    // Clean up resources
    fn cleanup(&mut self, backend: &mut WgpuBackend) -> AnyhowResult<()> {
        // Clean up in reverse order of creation
        if let Some(id) = self.bind_group_id {
            // In a real implementation, we would destroy bind groups
            self.bind_group_id = None;
        }
        
        if let Some(id) = self.pipeline_id {
            // In a real implementation, we would destroy pipelines
            self.pipeline_id = None;
        }
        
        if let Some(id) = self.sampler_id {
            backend.destroy_sampler(id)?;
            self.sampler_id = None;
        }
        
        if let Some(id) = self.texture_id {
            backend.destroy_texture(id)?;
            self.texture_id = None;
        }
        
        if let Some(id) = self.index_buffer_id {
            // In a real implementation, we would destroy buffers
            self.index_buffer_id = None;
        }
        
        if let Some(id) = self.vertex_buffer_id {
            // In a real implementation, we would destroy buffers
            self.vertex_buffer_id = None;
        }
        
        Ok(())
    }
}

// Render engine state
struct RenderEngine {
    backend: Option<WgpuBackend>,
    canvas: Option<HtmlCanvasElement>,
    target: Option<Box<dyn RenderTarget>>,
    shader_id: Option<u64>,
    resources: WebGpuResources,
    triangle_initialized: bool,
    width: u32,
    height: u32,
}

impl RenderEngine {
    fn new() -> Self {
        Self {
            backend: None,
            canvas: None,
            target: None,
            shader_id: None,
            resources: WebGpuResources::new(),
            triangle_initialized: false,
            width: 600,
            height: 400,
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
        
        // Create and initialize the wgpu backend
        let mut backend = WgpuBackend::new()?;
        backend.init()?;
        
        // Set canvas dimensions
        self.width = canvas.width();
        self.height = canvas.height();
        
        // Create a proper WebGPU surface from the canvas
        let target = self.create_webgpu_surface(&canvas, &mut backend)?;
        
        self.canvas = Some(canvas);
        self.backend = Some(backend);
        self.target = Some(target);
        
        // Initialize rendering resources
        self.initialize_rendering_resources()?;
        
        console::log_1(&"wgpu rendering engine initialized!".into());
        Ok(())
    }
    
    fn create_webgpu_surface(
        &self, 
        canvas: &HtmlCanvasElement, 
        backend: &mut WgpuBackend
    ) -> AnyhowResult<Box<dyn RenderTarget>> {
        console::log_1(&"Creating WebGPU surface...".into());
        
        // In a real implementation, we would create a WebGPU surface from the canvas
        // However, since we're in a demo environment, we'll create a simulated target
        
        // This is where we would normally pass the canvas to the backend
        // something like: backend.create_canvas_target(canvas)
        // For now, we just create a dummy window target
        let window = web_sys::window().unwrap();
        
        // Cast window to Any to pass to the backend
        let window_any: &dyn std::any::Any = &window;
        let target = backend.create_window_target(window_any)?;
        
        // We would configure the surface here
        // For example: target.configure(width, height, format)
        
        console::log_1(&"WebGPU surface created".into());
        Ok(target)
    }
    
    fn initialize_rendering_resources(&mut self) -> AnyhowResult<()> {
        if let Some(backend) = &mut self.backend {
            console::log_1(&"Initializing rendering resources...".into());
            
            // 1. Load shaders
            let shader_source = include_str!("shader.wgsl");
            let shader_id = backend.create_shader(shader_source, ShaderType::Vertex)?;
            self.shader_id = Some(shader_id);
            
            // 2. Create a test texture
            self.create_test_texture(backend)?;
            
            // 3. Create sampler
            let sampler_desc = SamplerDescriptor {
                address_mode_u: AddressMode::ClampToEdge,
                address_mode_v: AddressMode::ClampToEdge,
                address_mode_w: AddressMode::ClampToEdge,
                mag_filter: FilterMode::Linear,
                min_filter: FilterMode::Linear,
                mipmap_filter: FilterMode::Linear,
            };
            
            let sampler_id = backend.create_sampler(&sampler_desc)?;
            self.resources.sampler_id = Some(sampler_id);
            
            // In a real implementation, we would also:
            // 4. Create vertex and index buffers
            // 5. Create bind groups and pipeline
            
            console::log_1(&"Rendering resources initialized!".into());
            self.triangle_initialized = true;
        }
        
        Ok(())
    }
    
    fn create_test_texture(&mut self, backend: &mut WgpuBackend) -> AnyhowResult<()> {
        // Create a simple 2x2 RGBA texture
        let width = 2;
        let height = 2;
        let data = vec![
            255, 0, 0, 255,     // Red
            0, 255, 0, 255,     // Green
            0, 0, 255, 255,     // Blue
            255, 255, 0, 255,   // Yellow
        ];
        
        let texture_desc = TextureDescriptor {
            width,
            height,
            depth: 1,
            mip_levels: 1,
            format: TextureFormat::RGBA8Unorm,
            usage: TextureUsage::SHADER_READ | TextureUsage::COPY_DST,
        };
        
        let image_data = ImageData::RGBA8(data.as_slice());
        let texture_id = backend.create_texture(&texture_desc, Some(image_data))?;
        self.resources.texture_id = Some(texture_id);
        
        console::log_1(&"Test texture created".into());
        Ok(())
    }
    
    fn render_frame(&mut self) -> AnyhowResult<()> {
        if let (Some(backend), Some(target)) = (&mut self.backend, &self.target) {
            // Begin render pass
            backend.begin_pass(target.as_ref())?;
            
            // In a real implementation, we would:
            // 1. Bind the pipeline
            // 2. Bind vertex/index buffers and resources
            // 3. Issue draw commands
            
            // For now, just draw a clear color to demonstrate the pipeline is working
            backend.submit_command(RenderCommand::ClearColor(0.1, 0.2, 0.3, 1.0))?;
            
            // End render pass
            backend.end_pass()?;
            
            // Submit commands to GPU
            backend.flush()?;
            
            // Log only once that we're rendering
            if !self.triangle_initialized {
                console::log_1(&"First frame rendered!".into());
                self.triangle_initialized = true;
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
        }
        
        Ok(())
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
pub struct UkiyoeApp {
    element_id: String,
    buttons: Rc<RefCell<Vec<Button>>>,
    render_engine: Rc<RefCell<RenderEngine>>,
    using_wgpu: bool,
}

#[wasm_bindgen]
impl UkiyoeApp {
    #[wasm_bindgen(constructor)]
    pub fn new(element_id: &str) -> Self {
        console::log_1(&"Initializing Ukiyoe WASM module...".into());
        
        // Initialize WebGPU feature detection
        let using_wgpu = is_webgpu_supported();
        if using_wgpu {
            console::log_1(&"WebGPU is supported! Will use wgpu rendering.".into());
        } else {
            console::log_1(&"WebGPU not supported, fallback to HTML rendering.".into());
        }
        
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
                <div class="ukiyoe-demo">
                    <div style="font-size: 24px; color: #2c3e50;">Ukiyoe WASM with wgpu</div>
                    <div style="font-size: 16px; color: #666;">This content is rendered using WebGPU!</div>
                    <canvas id="ukiyoe-canvas" width="600" height="400"></canvas>
                </div>
                "#
            );
        }
        
        // Otherwise, fallback to HTML rendering
        let title = Text::new("Ukiyoe WASM Demo".to_string())
            .with_size("24px")
            .with_color("#2c3e50");

        let subtitle = Text::new("This content is rendered by WebAssembly!".to_string())
            .with_size("16px")
            .with_color("#666");

        let buttons = self.buttons.borrow();
        let button_html: String = buttons.iter()
            .map(|btn| btn.render())
            .collect::<Vec<String>>()
            .join("\n");

        format!(
            r#"
            <div class="ukiyoe-demo">
                {}
                {}
                <div class="ukiyoe-buttons">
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
    pub fn init(&self) {
        console::log_1(&"Ukiyoe WASM module initialized!".into());
        
        if self.using_wgpu {
            // Initialize the rendering engine with WebGPU
            let render_engine = self.render_engine.clone();
            
            // Use setTimeout to ensure the canvas is in the DOM
            let window = web_sys::window().unwrap();
            let closure = Closure::once_into_js(move || {
                let mut engine = render_engine.borrow_mut();
                match engine.init("ukiyoe-canvas") {
                    Ok(_) => console::log_1(&"wgpu engine initialized successfully".into()),
                    Err(e) => console::log_1(&format!("Failed to initialize wgpu: {:?}", e).into()),
                }
            });
            
            let _ = window.set_timeout_with_callback_and_timeout_and_arguments_0(
                closure.as_ref().unchecked_ref(),
                100,
            );
            
            // Set up resize observer for the canvas
            self.setup_resize_observer();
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
        let window = web_sys::window().unwrap();
        let document = window.document().unwrap();
        
        // We'll use a simpler approach with window resize event for now
        let render_engine = self.render_engine.clone();
        let app = self.clone();
        
        let closure = Closure::wrap(Box::new(move |_e: web_sys::Event| {
            if let Some(canvas) = document.get_element_by_id("ukiyoe-canvas") {
                if let Some(canvas_elem) = canvas.dyn_into::<HtmlCanvasElement>().ok() {
                    let width = canvas_elem.client_width() as u32;
                    let height = canvas_elem.client_height() as u32;
                    
                    // Only resize if dimensions have changed
                    let do_resize = {
                        let engine = render_engine.borrow();
                        width != engine.width || height != engine.height
                    };
                    
                    if do_resize {
                        if let Err(e) = app.resize(width, height) {
                            console::log_1(&format!("Error in resize handler: {:?}", e).into());
                        }
                    }
                }
            }
        }) as Box<dyn FnMut(_)>);
        
        window.add_event_listener_with_callback(
            "resize",
            closure.as_ref().unchecked_ref(),
        ).unwrap();
        
        // Leaks memory, but needed to keep closure alive
        closure.forget();
    }
}

// Helper function to detect WebGPU support
fn is_webgpu_supported() -> bool {
    let window = web_sys::window();
    if let Some(window) = window {
        if let Some(navigator) = window.navigator() {
            // Check if the GPU property exists on navigator
            return js_sys::Reflect::has(&navigator, &JsValue::from_str("gpu")).unwrap_or(false);
        }
    }
    false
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
    
    console::log_1(&"Ukiyoe WASM module loaded!".into());
    console::log_1(&format!("WebGPU support: {}", if is_webgpu_supported() { "Yes" } else { "No" }).into());
    
    Ok(())
}
