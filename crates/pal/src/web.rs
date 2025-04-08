//! Web platform implementation
//!
//! This module provides the web (WebAssembly) implementation
//! of the platform abstraction layer using wasm-bindgen.

use anyhow::Result;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Document, Element, HtmlCanvasElement, Window as WebWindow};
use std::cell::RefCell;
use std::rc::Rc;

use crate::window::{Window, WindowBuilder, WindowEvent, WindowInner};
use crate::event::{Event, EventLoop, EventLoopBuilder, ApplicationEvent, InputEvent};
use crate::input::{KeyboardInput, MouseButton, KeyCode, Modifiers, TouchInput, TouchPhase};

/// Initialize the web platform
pub fn init() -> Result<()> {
    // Set up panic hook for better error messages
    console_error_panic_hook::set_once();
    Ok(())
}

/// Create a window for the web platform
pub fn create_window(title: &str, width: u32, height: u32) -> Result<(Window, EventLoop)> {
    let event_loop = build_event_loop(EventLoopBuilder::new())?;
    let window_builder = WindowBuilder::new(title)
        .with_dimensions(width, height);
        
    let window = build_window(window_builder)?;
    
    Ok((window, event_loop))
}

/// Build a window from the WindowBuilder
pub(crate) fn build_window(builder: WindowBuilder) -> Result<Window> {
    let window = web_sys::window()
        .ok_or_else(|| anyhow::anyhow!("No window found"))?;
    
    let document = window.document()
        .ok_or_else(|| anyhow::anyhow!("No document found"))?;
    
    // Try to get an existing canvas element
    let canvas = document.get_element_by_id("gftd-canvas")
        .map(|element| element.dyn_into::<HtmlCanvasElement>().ok())
        .flatten()
        .unwrap_or_else(|| {
            // Create a new canvas if one doesn't exist
            let canvas = document.create_element("canvas")
                .expect("Failed to create canvas")
                .dyn_into::<HtmlCanvasElement>()
                .expect("Failed to cast to canvas");
                
            canvas.set_id("gftd-canvas");
            
            let body = document.body()
                .expect("No body found");
                
            body.append_child(&canvas)
                .expect("Failed to append canvas to body");
                
            canvas
        });
    
    // Set canvas attributes
    canvas.set_width(builder.width);
    canvas.set_height(builder.height);
    
    // Update document title
    document.set_title(&builder.title);
    
    let window = Window {
        title: builder.title,
        width: builder.width,
        height: builder.height,
        inner: WindowInner::Web {
            canvas,
            window,
        },
    };
    
    Ok(window)
}

/// Build an event loop from the EventLoopBuilder
pub(crate) fn build_event_loop(builder: EventLoopBuilder) -> Result<EventLoop> {
    let window = web_sys::window()
        .ok_or_else(|| anyhow::anyhow!("No window found"))?;
    
    let event_loop = EventLoop {
        inner: crate::event::EventLoopInner {
            window,
            handlers: Vec::new(),
        },
        handlers: Vec::new(),
    };
    
    Ok(event_loop)
}

/// Run the event loop
pub(crate) fn run_event_loop(mut event_loop: EventLoop) -> Result<()> {
    // Store event handlers in a RefCell so they can be modified
    let handlers = Rc::new(RefCell::new(event_loop.handlers));
    let window = event_loop.inner.window;
    
    // Set up resize event
    {
        let handlers = handlers.clone();
        let resize_closure = Closure::wrap(Box::new(move |js_event: web_sys::Event| {
            let event = Event::Window(WindowEvent::Resized {
                width: window.inner_width().unwrap().as_f64().unwrap() as u32,
                height: window.inner_height().unwrap().as_f64().unwrap() as u32,
            });
            
            for handler in &mut *handlers.borrow_mut() {
                if handler(&event) {
                    break;
                }
            }
        }) as Box<dyn FnMut(_)>);
        
        window.add_event_listener_with_callback("resize", resize_closure.as_ref().unchecked_ref())?;
        resize_closure.forget(); // Memory leak, but necessary for the callback to live
    }
    
    // Set up focus events
    {
        let handlers = handlers.clone();
        let focus_closure = Closure::wrap(Box::new(move |js_event: web_sys::Event| {
            let event = Event::Window(WindowEvent::FocusGained);
            
            for handler in &mut *handlers.borrow_mut() {
                if handler(&event) {
                    break;
                }
            }
        }) as Box<dyn FnMut(_)>);
        
        window.add_event_listener_with_callback("focus", focus_closure.as_ref().unchecked_ref())?;
        focus_closure.forget();
    }
    
    {
        let handlers = handlers.clone();
        let blur_closure = Closure::wrap(Box::new(move |js_event: web_sys::Event| {
            let event = Event::Window(WindowEvent::FocusLost);
            
            for handler in &mut *handlers.borrow_mut() {
                if handler(&event) {
                    break;
                }
            }
        }) as Box<dyn FnMut(_)>);
        
        window.add_event_listener_with_callback("blur", blur_closure.as_ref().unchecked_ref())?;
        blur_closure.forget();
    }
    
    // Set up keyboard events
    {
        let handlers = handlers.clone();
        let keydown_closure = Closure::wrap(Box::new(move |js_event: web_sys::KeyboardEvent| {
            let key_event = js_event.dyn_ref::<web_sys::KeyboardEvent>().unwrap();
            
            // Very simplified key code conversion
            let key_code = match key_event.key().as_str() {
                "a" | "A" => KeyCode::A,
                "b" | "B" => KeyCode::B,
                // Add more as needed
                _ => KeyCode::Unknown(0),
            };
            
            let modifiers = Modifiers {
                shift: key_event.shift_key(),
                ctrl: key_event.ctrl_key(),
                alt: key_event.alt_key(),
                meta: key_event.meta_key(),
            };
            
            let event = Event::Input(InputEvent::KeyboardInput(KeyboardInput {
                key_code,
                pressed: true,
                modifiers,
            }));
            
            for handler in &mut *handlers.borrow_mut() {
                if handler(&event) {
                    break;
                }
            }
        }) as Box<dyn FnMut(_)>);
        
        window.add_event_listener_with_callback("keydown", keydown_closure.as_ref().unchecked_ref())?;
        keydown_closure.forget();
    }
    
    // Similar setup for mousemove, mousedown, mouseup, etc.
    // ...
    
    // Set up animation frame request for rendering
    let f = Rc::new(RefCell::new(None));
    let g = f.clone();
    
    *g.borrow_mut() = Some(Closure::wrap(Box::new(move || {
        // Request next frame
        request_animation_frame(f.borrow().as_ref().unwrap());
        
        // Here you would typically render a frame
        // ...
        
    }) as Box<dyn FnMut()>));
    
    request_animation_frame(g.borrow().as_ref().unwrap());
    
    Ok(())
}

/// Helper function to request an animation frame
fn request_animation_frame(f: &Closure<dyn FnMut()>) -> Result<i32> {
    web_sys::window()
        .ok_or_else(|| anyhow::anyhow!("No window found"))?
        .request_animation_frame(f.as_ref().unchecked_ref())
        .map_err(|_| anyhow::anyhow!("Failed to request animation frame"))
}