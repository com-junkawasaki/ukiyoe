use wasm_bindgen::prelude::*;
use web_sys::{console, HtmlCanvasElement};
use std::cell::RefCell;
use std::rc::Rc;
use anyhow::Result as AnyhowResult;

// Ukiyoe backend imports
use ukiyoe_backends::common::{RenderBackend, RenderCommand, RenderTarget};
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

// Render engine state
struct RenderEngine {
    backend: Option<WgpuBackend>,
    canvas: Option<HtmlCanvasElement>,
    target: Option<Box<dyn RenderTarget>>,
    shader_id: Option<u64>,
    triangle_initialized: bool,
}

impl RenderEngine {
    fn new() -> Self {
        Self {
            backend: None,
            canvas: None,
            target: None,
            shader_id: None,
            triangle_initialized: false,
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
            .ok_or_else(|| anyhow::anyhow!("Canvas element not found"))?;
        
        // Create and initialize the wgpu backend
        let mut backend = WgpuBackend::new()?;
        backend.init()?;
        
        // Set canvas dimensions
        let width = canvas.width();
        let height = canvas.height();
        
        // Create a target based on the canvas
        // Note: In a production environment, we'd need to connect the canvas properly
        // with the WebGPU surface, but for demonstration purposes, we'll use a simple approach.
        self.canvas = Some(canvas);
        self.backend = Some(backend);
        
        // Load shaders - we're using a simple shader for drawing a triangle
        if let Some(backend) = &mut self.backend {
            // WGSL shader code for drawing a simple triangle
            let shader_source = include_str!("shader.wgsl");
            let shader_id = backend.create_shader(shader_source, ukiyoe_backends::common::ShaderType::Vertex)?;
            self.shader_id = Some(shader_id);
        }
        
        console::log_1(&"wgpu rendering engine initialized!".into());
        Ok(())
    }
    
    fn render_frame(&mut self) -> AnyhowResult<()> {
        if let Some(backend) = &mut self.backend {
            // In a real implementation, we would:
            // 1. Create a proper render target from canvas
            // 2. Set up render pass and pipeline
            // 3. Create vertex/index buffers
            // 4. Submit draw commands
            
            // For demonstration, we'll emit a log indicating the frame was rendered
            console::log_1(&"Rendering frame with wgpu...".into());
            
            // A placeholder for render pass begin/end
            // In a real implementation, this would use the actual window target
            // and render a triangle using the shader we loaded
            
            if !self.triangle_initialized {
                console::log_1(&"Triangle rendering initialized!".into());
                self.triangle_initialized = true;
            }
        }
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
            // Note: We need to wait for canvas to be available after rendering
            let element_id = self.element_id.clone();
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
