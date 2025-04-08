//! UI Components
//!
//! This module provides high-level UI components.

use crate::dsl::{Element, Attribute, Event};

/// Button component
pub struct Button {
    /// Button text
    text: String,
    /// Button width
    width: f64,
    /// Button height
    height: f64,
    /// Background color
    bg_color: [f64; 4],
    /// Text color
    text_color: [f64; 4],
    /// Corner radius
    corner_radius: f64,
    /// On click event
    on_click: Option<Event>,
}

impl Button {
    /// Create a new button
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            width: 120.0,
            height: 40.0,
            bg_color: [0.2, 0.6, 1.0, 1.0],
            text_color: [1.0, 1.0, 1.0, 1.0],
            corner_radius: 4.0,
            on_click: None,
        }
    }
    
    /// Set the button width
    pub fn with_width(mut self, width: f64) -> Self {
        self.width = width;
        self
    }
    
    /// Set the button height
    pub fn with_height(mut self, height: f64) -> Self {
        self.height = height;
        self
    }
    
    /// Set the background color
    pub fn with_bg_color(mut self, color: [f64; 4]) -> Self {
        self.bg_color = color;
        self
    }
    
    /// Set the text color
    pub fn with_text_color(mut self, color: [f64; 4]) -> Self {
        self.text_color = color;
        self
    }
    
    /// Set the corner radius
    pub fn with_corner_radius(mut self, radius: f64) -> Self {
        self.corner_radius = radius;
        self
    }
    
    /// Set the click event
    pub fn with_on_click(mut self, event_id: impl Into<String>, params: Option<Vec<(String, String)>>) -> Self {
        let mut event_params = std::collections::HashMap::new();
        if let Some(p) = params {
            for (key, value) in p {
                event_params.insert(key, value);
            }
        }
        
        self.on_click = Some(Event {
            name: "click".to_string(),
            event_id: event_id.into(),
            params: event_params,
        });
        
        self
    }
    
    /// Build the button element
    pub fn build(self) -> Element {
        // Create the container
        let mut button = Element::new("rect")
            .with_attribute(Attribute::Number("width".to_string(), self.width))
            .with_attribute(Attribute::Number("height".to_string(), self.height))
            .with_attribute(Attribute::NumberArray("color".to_string(), 
                vec![self.bg_color[0], self.bg_color[1], self.bg_color[2], self.bg_color[3]]))
            .with_attribute(Attribute::Number("cornerRadius".to_string(), self.corner_radius));
        
        // Add the text
        let text = Element::new("text")
            .with_attribute(Attribute::String("content".to_string(), self.text))
            .with_attribute(Attribute::Number("fontSize".to_string(), 16.0))
            .with_attribute(Attribute::NumberArray("color".to_string(), 
                vec![self.text_color[0], self.text_color[1], self.text_color[2], self.text_color[3]]))
            .with_attribute(Attribute::Number("x".to_string(), self.width / 2.0))
            .with_attribute(Attribute::Number("y".to_string(), self.height / 2.0))
            .with_attribute(Attribute::Boolean("centerText".to_string(), true));
        
        // Add the text to the button
        button = button.with_child(text);
        
        // Add the click event
        if let Some(event) = self.on_click {
            button = button.with_event(event);
        }
        
        button
    }
}

/// Text component
pub struct Text {
    /// Text content
    content: String,
    /// Font size
    font_size: f64,
    /// Text color
    color: [f64; 4],
    /// Whether to center the text
    center: bool,
}

impl Text {
    /// Create a new text
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            font_size: 16.0,
            color: [0.0, 0.0, 0.0, 1.0],
            center: false,
        }
    }
    
    /// Set the font size
    pub fn with_font_size(mut self, size: f64) -> Self {
        self.font_size = size;
        self
    }
    
    /// Set the text color
    pub fn with_color(mut self, color: [f64; 4]) -> Self {
        self.color = color;
        self
    }
    
    /// Set whether to center the text
    pub fn with_center(mut self, center: bool) -> Self {
        self.center = center;
        self
    }
    
    /// Build the text element
    pub fn build(self) -> Element {
        let mut text = Element::new("text")
            .with_attribute(Attribute::String("content".to_string(), self.content))
            .with_attribute(Attribute::Number("fontSize".to_string(), self.font_size))
            .with_attribute(Attribute::NumberArray("color".to_string(), 
                vec![self.color[0], self.color[1], self.color[2], self.color[3]]));
        
        if self.center {
            text = text.with_attribute(Attribute::Boolean("centerText".to_string(), true));
        }
        
        text
    }
}

/// Image component
pub struct Image {
    /// Image source
    src: String,
    /// Image width
    width: f64,
    /// Image height
    height: f64,
}

impl Image {
    /// Create a new image
    pub fn new(src: impl Into<String>) -> Self {
        Self {
            src: src.into(),
            width: 100.0,
            height: 100.0,
        }
    }
    
    /// Set the image width
    pub fn with_width(mut self, width: f64) -> Self {
        self.width = width;
        self
    }
    
    /// Set the image height
    pub fn with_height(mut self, height: f64) -> Self {
        self.height = height;
        self
    }
    
    /// Build the image element
    pub fn build(self) -> Element {
        Element::new("image")
            .with_attribute(Attribute::String("src".to_string(), self.src))
            .with_attribute(Attribute::Number("width".to_string(), self.width))
            .with_attribute(Attribute::Number("height".to_string(), self.height))
    }
}

/// Container component
pub struct Container {
    /// Width
    width: Option<f64>,
    /// Height
    height: Option<f64>,
    /// Background color
    bg_color: Option<[f64; 4]>,
    /// Border color
    border_color: Option<[f64; 4]>,
    /// Border width
    border_width: Option<f64>,
    /// Corner radius
    corner_radius: Option<f64>,
    /// Children
    children: Vec<Element>,
}

impl Container {
    /// Create a new container
    pub fn new() -> Self {
        Self {
            width: None,
            height: None,
            bg_color: None,
            border_color: None,
            border_width: None,
            corner_radius: None,
            children: Vec::new(),
        }
    }
    
    /// Set the container width
    pub fn with_width(mut self, width: f64) -> Self {
        self.width = Some(width);
        self
    }
    
    /// Set the container height
    pub fn with_height(mut self, height: f64) -> Self {
        self.height = Some(height);
        self
    }
    
    /// Set the background color
    pub fn with_bg_color(mut self, color: [f64; 4]) -> Self {
        self.bg_color = Some(color);
        self
    }
    
    /// Set the border color
    pub fn with_border_color(mut self, color: [f64; 4]) -> Self {
        self.border_color = Some(color);
        self
    }
    
    /// Set the border width
    pub fn with_border_width(mut self, width: f64) -> Self {
        self.border_width = Some(width);
        self
    }
    
    /// Set the corner radius
    pub fn with_corner_radius(mut self, radius: f64) -> Self {
        self.corner_radius = Some(radius);
        self
    }
    
    /// Add a child element
    pub fn with_child(mut self, child: Element) -> Self {
        self.children.push(child);
        self
    }
    
    /// Add multiple child elements
    pub fn with_children(mut self, children: Vec<Element>) -> Self {
        self.children.extend(children);
        self
    }
    
    /// Build the container element
    pub fn build(self) -> Element {
        let mut container = Element::new("container");
        
        // Add attributes
        if let Some(width) = self.width {
            container = container.with_attribute(Attribute::Number("width".to_string(), width));
        }
        
        if let Some(height) = self.height {
            container = container.with_attribute(Attribute::Number("height".to_string(), height));
        }
        
        if let Some(color) = self.bg_color {
            container = container.with_attribute(Attribute::NumberArray("backgroundColor".to_string(), 
                vec![color[0], color[1], color[2], color[3]]));
        }
        
        if let Some(color) = self.border_color {
            container = container.with_attribute(Attribute::NumberArray("borderColor".to_string(), 
                vec![color[0], color[1], color[2], color[3]]));
        }
        
        if let Some(width) = self.border_width {
            container = container.with_attribute(Attribute::Number("borderWidth".to_string(), width));
        }
        
        if let Some(radius) = self.corner_radius {
            container = container.with_attribute(Attribute::Number("cornerRadius".to_string(), radius));
        }
        
        // Add children
        container = container.with_children(self.children);
        
        container
    }
}