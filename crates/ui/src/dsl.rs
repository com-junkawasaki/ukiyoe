//! UI DSL
//!
//! This module defines the core types for the UI DSL.

use std::collections::HashMap;
use anyhow::Result;
use gftd_core::scene::{Scene, Node, NodeId, VisualData};

/// Attribute for UI elements
#[derive(Debug, Clone)]
pub enum Attribute {
    /// String attribute
    String(String, String),
    /// Number attribute
    Number(String, f64),
    /// Boolean attribute
    Boolean(String, bool),
    /// Array of strings
    StringArray(String, Vec<String>),
    /// Array of numbers
    NumberArray(String, Vec<f64>),
    /// Object (nested attributes)
    Object(String, HashMap<String, Attribute>),
}

/// Event handler for UI elements
#[derive(Debug, Clone)]
pub struct Event {
    /// Event name
    pub name: String,
    /// Event ID to dispatch
    pub event_id: String,
    /// Event parameters
    pub params: HashMap<String, String>,
}

/// UI element
#[derive(Debug, Clone)]
pub struct Element {
    /// Element type
    pub element_type: String,
    /// Element ID
    pub id: Option<String>,
    /// Element class
    pub class: Option<String>,
    /// Element attributes
    pub attributes: Vec<Attribute>,
    /// Event handlers
    pub events: Vec<Event>,
    /// Child elements
    pub children: Vec<Element>,
}

impl Element {
    /// Create a new element
    pub fn new(element_type: impl Into<String>) -> Self {
        Self {
            element_type: element_type.into(),
            id: None,
            class: None,
            attributes: Vec::new(),
            events: Vec::new(),
            children: Vec::new(),
        }
    }
    
    /// Set the element ID
    pub fn with_id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }
    
    /// Set the element class
    pub fn with_class(mut self, class: impl Into<String>) -> Self {
        self.class = Some(class.into());
        self
    }
    
    /// Add an attribute to the element
    pub fn with_attribute(mut self, attribute: Attribute) -> Self {
        self.attributes.push(attribute);
        self
    }
    
    /// Add an event handler to the element
    pub fn with_event(mut self, event: Event) -> Self {
        self.events.push(event);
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
    
    /// Compile the element to a scene graph
    pub fn compile(&self) -> Result<Scene> {
        let mut scene = Scene::new();
        
        // Create a node for this element
        let root_id = scene.create_node();
        
        // Set the node properties
        if let Some(node) = scene.get_node_mut(root_id) {
            // Set node name
            node.name = Some(self.element_type.clone());
            
            // Add visual data based on element type
            match self.element_type.as_str() {
                "rect" => {
                    // Extract width, height, and color attributes
                    let width = self.get_number_attribute("width").unwrap_or(100.0) as f32;
                    let height = self.get_number_attribute("height").unwrap_or(100.0) as f32;
                    let color = self.get_color_attribute("color").unwrap_or([1.0, 1.0, 1.0, 1.0]);
                    
                    node.visual = VisualData::Rectangle {
                        width,
                        height,
                        color,
                    };
                }
                "circle" => {
                    // Extract radius and color attributes
                    let radius = self.get_number_attribute("radius").unwrap_or(50.0) as f32;
                    let color = self.get_color_attribute("color").unwrap_or([1.0, 1.0, 1.0, 1.0]);
                    
                    node.visual = VisualData::Circle {
                        radius,
                        color,
                    };
                }
                "text" => {
                    // Extract text content, font size, and color attributes
                    let content = self.get_string_attribute("content").unwrap_or_else(|| "".to_string());
                    let font_size = self.get_number_attribute("fontSize").unwrap_or(16.0) as f32;
                    let color = self.get_color_attribute("color").unwrap_or([0.0, 0.0, 0.0, 1.0]);
                    
                    node.visual = VisualData::Text {
                        content,
                        font_size,
                        color,
                    };
                }
                "image" => {
                    // Extract image attributes
                    let width = self.get_number_attribute("width").unwrap_or(100.0) as f32;
                    let height = self.get_number_attribute("height").unwrap_or(100.0) as f32;
                    let image_id = self.get_string_attribute("src").unwrap_or_else(|| "".to_string());
                    
                    node.visual = VisualData::Image {
                        width,
                        height,
                        image_id,
                    };
                }
                _ => {
                    // Default to no visual data for container elements
                    node.visual = VisualData::None;
                }
            }
            
            // Set position
            let x = self.get_number_attribute("x").unwrap_or(0.0) as f32;
            let y = self.get_number_attribute("y").unwrap_or(0.0) as f32;
            node.position = glam::Vec2::new(x, y);
            
            // Set rotation
            let rotation = self.get_number_attribute("rotation").unwrap_or(0.0) as f32;
            node.rotation = rotation;
            
            // Set scale
            let scale_x = self.get_number_attribute("scaleX").unwrap_or(1.0) as f32;
            let scale_y = self.get_number_attribute("scaleY").unwrap_or(1.0) as f32;
            node.scale = glam::Vec2::new(scale_x, scale_y);
            
            // Set visibility
            let visible = self.get_boolean_attribute("visible").unwrap_or(true);
            node.visible = visible;
            
            // Set z-index
            let z_index = self.get_number_attribute("zIndex").unwrap_or(0.0) as i32;
            node.z_index = z_index;
        }
        
        // Process child elements
        for child in &self.children {
            // Compile each child
            let child_scene = child.compile()?;
            
            // Get the root node of the child scene
            let child_root_id = child_scene.root;
            let child_root = child_scene.get_node(child_root_id).unwrap().clone();
            
            // Add the child root node to this scene
            scene.nodes.insert(child_root_id, child_root);
            
            // Add all other nodes from the child scene
            for (id, node) in child_scene.nodes {
                if id != child_root_id {
                    scene.nodes.insert(id, node);
                }
            }
            
            // Add the child to this node
            scene.add_child(root_id, child_root_id)?;
        }
        
        // Set the root of the scene
        scene.root = root_id;
        
        // Calculate transforms
        scene.calculate_transforms();
        
        Ok(scene)
    }
    
    /// Get a string attribute value
    pub fn get_string_attribute(&self, name: &str) -> Option<String> {
        for attr in &self.attributes {
            if let Attribute::String(attr_name, value) = attr {
                if attr_name == name {
                    return Some(value.clone());
                }
            }
        }
        None
    }
    
    /// Get a number attribute value
    pub fn get_number_attribute(&self, name: &str) -> Option<f64> {
        for attr in &self.attributes {
            if let Attribute::Number(attr_name, value) = attr {
                if attr_name == name {
                    return Some(*value);
                }
            }
        }
        None
    }
    
    /// Get a boolean attribute value
    pub fn get_boolean_attribute(&self, name: &str) -> Option<bool> {
        for attr in &self.attributes {
            if let Attribute::Boolean(attr_name, value) = attr {
                if attr_name == name {
                    return Some(*value);
                }
            }
        }
        None
    }
    
    /// Get a color attribute value (rgba)
    pub fn get_color_attribute(&self, name: &str) -> Option<[f32; 4]> {
        for attr in &self.attributes {
            if let Attribute::NumberArray(attr_name, values) = attr {
                if attr_name == name && values.len() >= 3 {
                    let r = values[0] as f32;
                    let g = values[1] as f32;
                    let b = values[2] as f32;
                    let a = if values.len() >= 4 { values[3] as f32 } else { 1.0 };
                    return Some([r, g, b, a]);
                }
            }
        }
        None
    }
}