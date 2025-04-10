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
    /// Layout attribute
    Layout(Layout),
    /// Style attribute
    Style(Style),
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
    /// Create a new element with the given tag
    pub fn new(tag: impl Into<String>) -> Self {
        let tag_str = tag.into();

        if tag_str == "gridContainer" {
            Element::GridContainer {
                attributes: Vec::new(),
                children: Vec::new(),
                row_defs: "".to_string(),
                col_defs: "".to_string(),
            }
        } else {
            Element::Custom {
                tag: tag_str,
                attributes: Vec::new(),
                events: Vec::new(),
                children: Vec::new(),
            }
        }
    }

    /// Add an attribute to the element
    pub fn with_attribute(self, attr: Attribute) -> Self {
        match self {
            Element::Container {
                mut attributes,
                children,
                events: _, // Ignore events in this pattern
            } => {
                attributes.push(attr);
                Element::Container {
                    attributes,
                    children,
                    events: Vec::new(), // Add default empty events
                }
            }
            Element::Text {
                mut attributes,
                text,
            } => {
                attributes.push(attr);
                Element::Text { attributes, text }
            }
            Element::Button {
                mut attributes,
                events,
                text,
            } => {
                attributes.push(attr);
                Element::Button {
                    attributes,
                    events,
                    text,
                }
            }
            Element::Image {
                mut attributes,
                source,
            } => {
                attributes.push(attr);
                Element::Image { attributes, source }
            }
            Element::Input {
                mut attributes,
                events,
                value,
            } => {
                attributes.push(attr);
                Element::Input {
                    attributes,
                    events,
                    value,
                }
            }
            Element::TextField {
                mut attributes,
                events,
                placeholder,
                value,
            } => {
                attributes.push(attr);
                Element::TextField {
                    attributes,
                    events,
                    placeholder,
                    value,
                }
            }
            Element::RadioButton {
                mut attributes,
                events,
                group,
                value,
                label,
                selected,
            } => {
                attributes.push(attr);
                Element::RadioButton {
                    attributes,
                    events,
                    group,
                    value,
                    label,
                    selected,
                }
            }
            Element::Select {
                mut attributes,
                events,
                options,
                selected_value,
                placeholder,
            } => {
                attributes.push(attr);
                Element::Select {
                    attributes,
                    events,
                    options,
                    selected_value,
                    placeholder,
                }
            }
            Element::GridContainer {
                mut attributes,
                children,
                row_defs,
                col_defs,
            } => {
                // Special handling for grid template rows and columns
                match &attr {
                    Attribute::String(key, value) if key == "gridTemplateRows" => {
                        return Element::GridContainer {
                            attributes,
                            children,
                            row_defs: value.clone(),
                            col_defs,
                        };
                    }
                    Attribute::String(key, value) if key == "gridTemplateColumns" => {
                        return Element::GridContainer {
                            attributes,
                            children,
                            row_defs,
                            col_defs: value.clone(),
                        };
                    }
                    _ => {}
                }

                attributes.push(attr);
                Element::GridContainer {
                    attributes,
                    children,
                    row_defs,
                    col_defs,
                }
            }
            Element::Custom {
                tag,
                mut attributes,
                events,
                children,
            } => {
                attributes.push(attr);
                Element::Custom {
                    tag,
                    attributes,
                    events,
                    children,
                }
            }
            Element::ListView { .. } => {
                log::warn!("with_attribute called on ListView element, ignoring.");
                self
            }
            Element::Modal { .. } => {
                log::warn!("with_attribute called on Modal element, ignoring.");
                self
            }
        }
    }

    /// Add an event to the element
    pub fn with_event(self, event: Event) -> Self {
        match self {
            Element::Button {
                attributes,
                mut events,
                text,
            } => {
                events.push(event);
                Element::Button {
                    attributes,
                    events,
                    text,
                }
            }
            Element::Input {
                attributes,
                mut events,
                value,
            } => {
                events.push(event);
                Element::Input {
                    attributes,
                    events,
                    value,
                }
            }
            Element::TextField {
                attributes,
                mut events,
                placeholder,
                value,
            } => {
                events.push(event);
                Element::TextField {
                    attributes,
                    events,
                    placeholder,
                    value,
                }
            }
            Element::RadioButton {
                attributes,
                mut events,
                group,
                value,
                label,
                selected,
            } => {
                events.push(event);
                Element::RadioButton {
                    attributes,
                    events,
                    group,
                    value,
                    label,
                    selected,
                }
            }
            Element::Select {
                attributes,
                mut events,
                options,
                selected_value,
                placeholder,
            } => {
                events.push(event);
                Element::Select {
                    attributes,
                    events,
                    options,
                    selected_value,
                    placeholder,
                }
            }
            Element::Custom {
                tag,
                attributes,
                mut events,
                children,
            } => {
                events.push(event);
                Element::Custom {
                    tag,
                    attributes,
                    events,
                    children,
                }
            }
            Element::ListView { .. } => self,
            Element::Modal {
                attributes,
                title,
                content,
                is_open,
                mut events,
            } => {
                events.push(event);
                Element::Modal {
                    attributes,
                    title,
                    content,
                    is_open,
                    events,
                }
            }
        }
    }

    /// Add a child element
    pub fn with_child(self, child: impl Into<Element>) -> Self {
        match self {
            Element::Container {
                attributes,
                mut children,
                events: _, // Ignore events in this pattern
            } => {
                children.push(child.into());
                Element::Container {
                    attributes,
                    children,
                    events: Vec::new(), // Add default empty events
                }
            }
            Element::GridContainer {
                attributes,
                mut children,
                row_defs,
                col_defs,
            } => {
                children.push(child.into());
                Element::GridContainer {
                    attributes,
                    children,
                    row_defs,
                    col_defs,
                }
            }
            Element::Custom {
                tag,
                attributes,
                events,
                mut children,
            } => {
                children.push(child.into());
                Element::Custom {
                    tag,
                    attributes,
                    events,
                    children,
                }
            }
            Element::ListView { .. } => {
                log::warn!("with_child called on ListView element, ignoring child.");
                self
            }
            Element::Modal { .. } => {
                log::warn!("with_child called on Modal element, ignoring child.");
                self
            }
        }
    }

    /// Add multiple children
    pub fn with_children(self, mut new_children: Vec<Element>) -> Self {
        match self {
            Element::Container {
                attributes,
                mut children,
                events: _, // Ignore events in this pattern
            } => {
                children.append(&mut new_children);
                Element::Container {
                    attributes,
                    children,
                    events: Vec::new(), // Add default empty events
                }
            }
            Element::GridContainer {
                attributes,
                mut children,
                row_defs,
                col_defs,
            } => {
                children.append(&mut new_children);
                Element::GridContainer {
                    attributes,
                    children,
                    row_defs,
                    col_defs,
                }
            }
            Element::Custom {
                tag,
                attributes,
                events,
                mut children,
            } => {
                children.append(&mut new_children);
                Element::Custom {
                    tag,
                    attributes,
                    events,
                    children,
                }
            }
            Element::ListView {
                attributes,
                mut children,
                direction,
                scrollable,
            } => {
                children.append(&mut new_children);
                Element::ListView {
                    attributes,
                    children,
                    direction,
                    scrollable,
                }
            }
            Element::Modal { .. } => {
                log::warn!("with_children called on Modal element, ignoring children.");
                self
            }
        }
    }
}
