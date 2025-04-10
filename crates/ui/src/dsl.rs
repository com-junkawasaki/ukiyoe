//! UI DSL
//!
//! This module defines the core types for the UI DSL.

use anyhow::Result;
use std::collections::HashMap;

#[cfg(not(feature = "core"))]
use crate::mock::scene::{Node, NodeId, Scene, VisualData};
#[cfg(feature = "core")]
use gftd_core::scene::{Node, NodeId, Scene, VisualData};

use crate::layout::Layout;
use crate::styling::Style;

/// Attribute for UI elements
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Attribute {
    /// String attribute
    String(String, String, String),
    /// Number attribute
    Number(String, f64, String),
    /// Boolean attribute
    Boolean(String, bool, String),
    /// Array of strings
    StringArray(String, Vec<String>, String),
    /// Array of numbers
    NumberArray(String, Vec<f64>, String),
    /// Object (nested attributes)
    Object(String, HashMap<String, Attribute>, String),
    /// Layout attribute
    Layout(Layout, String),
    /// Style attribute
    Style(Style, String),
}

/// Event handler for UI elements
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    /// Event name
    pub name: String,
    /// Event ID to dispatch
    pub event_id: String,
    /// Event parameters
    pub params: HashMap<String, String>,
}

/// UI element
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Element {
    /// Container element
    Container {
        attributes: Vec<Attribute>,
        children: Vec<Element>,
        events: Vec<Event>,
    },
    /// Text element
    Text {
        attributes: Vec<Attribute>,
        text: String,
    },
    /// Button element
    Button {
        attributes: Vec<Attribute>,
        events: Vec<Event>,
        text: String,
    },
    /// Image element
    Image {
        attributes: Vec<Attribute>,
        source: String,
    },
    /// Input element
    Input {
        attributes: Vec<Attribute>,
        events: Vec<Event>,
        value: String,
    },
    /// TextField element
    TextField {
        attributes: Vec<Attribute>,
        events: Vec<Event>,
        placeholder: String,
        value: String,
    },
    /// RadioButton element
    RadioButton {
        attributes: Vec<Attribute>,
        events: Vec<Event>,
        group: String,
        value: String,
        label: String,
        selected: bool,
    },
    /// Select/Dropdown element
    Select {
        attributes: Vec<Attribute>,
        events: Vec<Event>,
        options: Vec<(String, String)>, // (label, value) pairs
        selected_value: Option<String>,
        placeholder: String,
    },
    /// Grid Container element
    GridContainer {
        attributes: Vec<Attribute>,
        children: Vec<Element>,
        row_defs: String, // gridTemplateRows value
        col_defs: String, // gridTemplateColumns value
    },
    /// ListView element
    ListView {
        attributes: Vec<Attribute>,
        children: Vec<Element>,
        direction: String, // "vertical" or "horizontal"
        scrollable: bool,
    },
    /// Modal dialog element
    Modal {
        attributes: Vec<Attribute>,
        title: String,
        content: Vec<Element>,
        is_open: bool,
        events: Vec<Event>,
    },
    /// Custom element
    Custom {
        tag: String,
        attributes: Vec<Attribute>,
        events: Vec<Event>,
        children: Vec<Element>,
    },
}

// Legacy Element struct (for compatibility with existing code)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ElementLegacy {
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
    pub children: Vec<ElementLegacy>,
}

impl ElementLegacy {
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
    pub fn with_child(mut self, child: ElementLegacy) -> Self {
        self.children.push(child);
        self
    }

    /// Add multiple child elements
    pub fn with_children(mut self, children: Vec<ElementLegacy>) -> Self {
        self.children.extend(children);
        self
    }

    /// Compile the element to a scene graph
    pub fn compile(&self) -> Result<Scene> {
        let mut scene = Scene::new();

        // Create a node for this element
        let root_id = scene.create_node(NodeId::ROOT);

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
                    let color = self
                        .get_color_attribute("color")
                        .unwrap_or([1.0, 1.0, 1.0, 1.0]);

                    node.visual = VisualData::Rectangle {
                        width,
                        height,
                        color,
                    };
                }
                "circle" => {
                    // Extract radius and color attributes
                    let radius = self.get_number_attribute("radius").unwrap_or(50.0) as f32;
                    let color = self
                        .get_color_attribute("color")
                        .unwrap_or([1.0, 1.0, 1.0, 1.0]);

                    node.visual = VisualData::Circle { radius, color };
                }
                "text" => {
                    // Extract text content, font size, and color attributes
                    let content = self
                        .get_string_attribute("content")
                        .unwrap_or_else(|| "".to_string());
                    let font_size = self.get_number_attribute("fontSize").unwrap_or(16.0) as f32;
                    let color = self
                        .get_color_attribute("color")
                        .unwrap_or([0.0, 0.0, 0.0, 1.0]);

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
                    let image_id = self
                        .get_string_attribute("src")
                        .unwrap_or_else(|| "".to_string());

                    node.visual = VisualData::Image {
                        width,
                        height,
                        image_id,
                    };
                }
                "listview" => {
                    // Extract listview attributes
                    let width = self.get_number_attribute("width").unwrap_or(200.0) as f32;
                    let height = self.get_number_attribute("height").unwrap_or(200.0) as f32;
                    let direction = self
                        .get_string_attribute("direction")
                        .unwrap_or_else(|| "vertical".to_string());
                    let scrollable = self.get_boolean_attribute("scrollable").unwrap_or(false);

                    node.visual = VisualData::Primitive {
                        color: [0.9, 0.9, 0.9, 1.0],
                    };
                }
                "modal" => {
                    // Use Primitive visual for modal for now
                    node.visual = VisualData::Primitive {
                        color: [0.95, 0.95, 0.95, 1.0],
                    };
                }
                _ => {
                    // Default to no visual data for container elements
                    node.visual = VisualData::Primitive {
                        color: [0.8, 0.8, 0.8, 1.0],
                    };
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
            if let Attribute::String(attr_name, value, _) = attr {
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
            if let Attribute::Number(attr_name, value, _) = attr {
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

    /// Get a color attribute value as [f32; 4]
    pub fn get_color_attribute(&self, name: &str) -> Option<[f32; 4]> {
        for attr in &self.attributes {
            if let Attribute::NumberArray(attr_name, values) = attr {
                if attr_name == name && values.len() == 4 {
                    return Some([
                        values[0] as f32,
                        values[1] as f32,
                        values[2] as f32,
                        values[3] as f32,
                    ]);
                }
            }
        }
        None
    }
}

impl Element {
    /// Create a new element
    pub fn new(tag: impl Into<String>) -> Self {
        let tag_str = tag.into();
        
        // Create appropriate element based on tag
        match tag_str.as_str() {
            "container" => Element::Container {
                attributes: Vec::new(),
                children: Vec::new(),
                events: Vec::new(),
            },
            "text" => Element::Text {
                attributes: Vec::new(),
                text: String::new(),
            },
            "button" => Element::Button {
                attributes: Vec::new(),
                events: Vec::new(),
                text: String::new(),
            },
            "image" => Element::Image {
                attributes: Vec::new(),
                source: String::new(),
            },
            "input" => Element::Input {
                attributes: Vec::new(),
                events: Vec::new(),
                value: String::new(),
            },
            "textfield" => Element::TextField {
                attributes: Vec::new(),
                events: Vec::new(),
                placeholder: String::new(),
                value: String::new(),
            },
            "listview" => Element::ListView {
                attributes: Vec::new(),
                children: Vec::new(),
                direction: "vertical".to_string(), // Default direction
                scrollable: false,
            },
            // Default to custom element for unknown tags
            _ => Element::Custom {
                tag: tag_str,
                attributes: Vec::new(),
                events: Vec::new(),
                children: Vec::new(),
            },
        }
    }

    /// Add an attribute to the element
    pub fn with_attribute(mut self, attr: Attribute) -> Self {
        match &mut self {
            Element::Container { attributes, .. }
            | Element::Text { attributes, .. }
            | Element::Button { attributes, .. }
            | Element::Image { attributes, .. }
            | Element::Input { attributes, .. }
            | Element::TextField { attributes, .. }
            | Element::RadioButton { attributes, .. }
            | Element::Select { attributes, .. }
            | Element::GridContainer { attributes, .. }
            | Element::ListView { attributes, .. }
            | Element::Modal { attributes, .. }
            | Element::Custom { attributes, .. } => {
                attributes.push(attr);
            } // _ => {} // No attributes for other types? Add if needed
        }
        self
    }

    /// Add an event handler to the element
    pub fn with_event(mut self, event: Event) -> Self {
        match &mut self {
            Element::Container { events, .. }
            | Element::Button { events, .. }
            | Element::Input { events, .. }
            | Element::TextField { events, .. }
            | Element::RadioButton { events, .. }
            | Element::Select { events, .. }
            | Element::Modal { events, .. }
            | Element::Custom { events, .. } => {
                events.push(event);
            }
            _ => {} // Add default arm for elements without events
        }
        self
    }

    /// Add a child element
    pub fn with_child(mut self, child: impl Into<Element>) -> Self {
        match &mut self {
            Element::Container { children, .. }
            | Element::GridContainer { children, .. }
            | Element::ListView { children, .. }
            // Note: Modal content is Vec<Element>, handle separately if needed
            | Element::Custom { children, .. } => {
                children.push(child.into());
            }
            _ => {} // Add default arm for elements without children
        }
        self
    }

    /// Add multiple child elements
    pub fn with_children(mut self, mut new_children: Vec<Element>) -> Self {
        match &mut self {
            Element::Container { children, .. }
            | Element::GridContainer { children, .. }
            | Element::ListView { children, .. }
            | Element::Custom { children, .. } => {
                children.append(&mut new_children);
            }
            _ => {} // Add default arm for elements without children
        }
        self
    }

    // Add other builder methods as needed...
}

// --- From implementations for components --- //

use crate::components; // Make sure components are in scope

impl From<components::Container> for Element {
    fn from(comp: components::Container) -> Self {
        Element::Container {
            attributes: comp.attributes,
            children: comp.children,
            events: comp.events,
        }
    }
}

impl From<components::Text> for Element {
    fn from(comp: components::Text) -> Self {
        Element::Text {
            attributes: comp.attributes,
            text: comp.text,
        }
    }
}

impl From<components::Button> for Element {
    fn from(comp: components::Button) -> Self {
        Element::Button {
            attributes: comp.attributes,
            events: comp.events.unwrap_or_default(),
            text: comp.text,
        }
    }
}

impl From<components::Image> for Element {
    fn from(comp: components::Image) -> Self {
        Element::Image {
            attributes: comp.attributes,
            source: comp.source,
        }
    }
}

impl From<components::Input> for Element {
    fn from(comp: components::Input) -> Self {
        Element::Input {
            attributes: comp.attributes,
            events: comp.events.unwrap_or_default(),
            value: comp.value,
        }
    }
}

impl From<components::TextField> for Element {
    fn from(comp: components::TextField) -> Self {
        Element::TextField {
            attributes: comp.attributes,
            events: comp.events.unwrap_or_default(),
            placeholder: comp.placeholder,
            value: comp.value,
        }
    }
}

impl From<components::RadioButton> for Element {
    fn from(comp: components::RadioButton) -> Self {
        Element::RadioButton {
            attributes: comp.attributes,
            events: comp.events.unwrap_or_default(),
            group: comp.group,
            value: comp.value,
            label: comp.label,
            selected: comp.selected,
        }
    }
}

impl From<components::Select> for Element {
    fn from(comp: components::Select) -> Self {
        Element::Select {
            attributes: comp.attributes,
            events: comp.events.unwrap_or_default(),
            options: comp.options,
            selected_value: comp.selected_value,
            placeholder: comp.placeholder,
        }
    }
}

impl From<components::GridContainer> for Element {
    fn from(comp: components::GridContainer) -> Self {
        Element::GridContainer {
            attributes: comp.attributes,
            children: comp.children,
            row_defs: comp.row_defs,
            col_defs: comp.col_defs,
        }
    }
}

impl From<components::ListView> for Element {
    fn from(comp: components::ListView) -> Self {
        // Convert the ListView component's direction enum to a string
        let direction_str = match comp.direction {
            components::ListDirection::Vertical => "vertical",
            components::ListDirection::Horizontal => "horizontal",
        }.to_string();
        
        // Create a new ListView element
        Element::ListView {
            attributes: comp.attributes,
            children: comp.items,
            direction: direction_str,
            scrollable: comp.scrollable,
        }
    }
}

impl From<components::Modal> for Element {
    fn from(comp: components::Modal) -> Self {
        Element::Modal {
            attributes: comp.attributes,
            title: comp.title,
            content: comp.content.into_iter().map(Element::from).collect(),
            is_open: comp.is_open,
            events: comp.events.unwrap_or_default(),
        }
    }
}
