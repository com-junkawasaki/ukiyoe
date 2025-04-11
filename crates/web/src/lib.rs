use wasm_bindgen::prelude::*;
use web_sys::console;
use std::cell::RefCell;
use std::rc::Rc;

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

// Application state
#[wasm_bindgen]
pub struct UkiyoeApp {
    element_id: String,
    buttons: Rc<RefCell<Vec<Button>>>,
}

#[wasm_bindgen]
impl UkiyoeApp {
    #[wasm_bindgen(constructor)]
    pub fn new(element_id: &str) -> Self {
        console::log_1(&"Initializing Ukiyoe WASM module...".into());
        Self {
            element_id: element_id.to_string(),
            buttons: Rc::new(RefCell::new(Vec::new())),
        }
    }

    #[wasm_bindgen]
    pub fn render(&mut self) -> String {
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
    }
}

// This is like the `main` function, called when the WASM module is initialized
#[wasm_bindgen(start)]
pub fn start() -> Result<(), JsValue> {
    // This provides better error messages in debug mode.
    // It's disabled in release mode so it doesn't bloat up the file size.
    #[cfg(debug_assertions)]
    console_error_panic_hook::set_once();
    
    console::log_1(&"Ukiyoe WASM module loaded!".into());
    
    Ok(())
}
