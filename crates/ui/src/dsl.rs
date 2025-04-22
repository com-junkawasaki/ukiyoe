//! UI DSL
//!
//! This module defines the core types for the UI DSL.

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[cfg(not(feature = "core"))]
use crate::mock::scene::{Node, NodeId, Scene, VisualData};
#[cfg(feature = "core")]
use hokusai_core::scene::{Node, NodeId, Scene, VisualData};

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
    /// Dimension attribute
    Dimension(String, f64, String),
    /// Spacing attribute
    Spacing(String, f64, String),
    /// Color attribute
    Color(String, String, Option<String>),
    /// Child attribute
    Child(u32, Box<Element>),
    /// Reference attribute
    Reference(String, String),
}

/// イベントタイプ
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum EventType {
    /// クリックイベント
    Click,
    /// クリック開始
    MouseDown,
    /// クリック終了
    MouseUp,
    /// マウスが要素に入る
    MouseEnter,
    /// マウスが要素から出る
    MouseLeave,
    /// マウスが要素上で動く
    MouseMove,
    /// フォーカスイベント
    Focus,
    /// フォーカス喪失イベント
    Blur,
    /// キー押下イベント
    KeyDown,
    /// キー押下終了イベント
    KeyUp,
    /// キー入力イベント
    KeyPress,
    /// 入力値変更イベント
    Change,
    /// 入力イベント
    Input,
    /// フォーム送信イベント
    Submit,
    /// スクロールイベント
    Scroll,
    /// ドラッグ開始イベント
    DragStart,
    /// ドラッグ中イベント
    Drag,
    /// ドラッグ終了イベント
    DragEnd,
    /// ドラッグが要素上に入るイベント
    DragEnter,
    /// ドラッグが要素から出るイベント
    DragLeave,
    /// ドラッグが要素上で動くイベント
    DragOver,
    /// ドロップイベント
    Drop,
    /// カスタムイベント
    Custom(String),
}

impl EventType {
    /// イベントタイプの文字列表現を取得
    pub fn as_str(&self) -> String {
        match self {
            EventType::Click => "click".to_string(),
            EventType::MouseDown => "mousedown".to_string(),
            EventType::MouseUp => "mouseup".to_string(),
            EventType::MouseEnter => "mouseenter".to_string(),
            EventType::MouseLeave => "mouseleave".to_string(),
            EventType::MouseMove => "mousemove".to_string(),
            EventType::Focus => "focus".to_string(),
            EventType::Blur => "blur".to_string(),
            EventType::KeyDown => "keydown".to_string(),
            EventType::KeyUp => "keyup".to_string(),
            EventType::KeyPress => "keypress".to_string(),
            EventType::Change => "change".to_string(),
            EventType::Input => "input".to_string(),
            EventType::Submit => "submit".to_string(),
            EventType::Scroll => "scroll".to_string(),
            EventType::DragStart => "dragstart".to_string(),
            EventType::Drag => "drag".to_string(),
            EventType::DragEnd => "dragend".to_string(),
            EventType::DragEnter => "dragenter".to_string(),
            EventType::DragLeave => "dragleave".to_string(),
            EventType::DragOver => "dragover".to_string(),
            EventType::Drop => "drop".to_string(),
            EventType::Custom(name) => name.clone(),
        }
    }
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
    /// イベントタイプ
    #[serde(skip, default)]
    pub event_type: Option<EventType>,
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
    /// Modal dialog element
    Modal {
        attributes: Vec<Attribute>,
        title: String,
        content: Vec<Element>,
        is_open: bool,
        events: Vec<Event>,
    },
    /// Tab container element
    TabContainer {
        attributes: Vec<Attribute>,
        tabs: Vec<(String, Element)>, // (label, content) pairs
        active_tab: usize,
        events: Vec<Event>,
    },
    /// Accordion element
    Accordion {
        attributes: Vec<Attribute>,
        items: Vec<(String, Element, bool)>, // (label, content, is_expanded) tuples
        allow_multiple: bool,
        events: Vec<Event>,
    },
    /// ListView element
    ListView {
        attributes: Vec<Attribute>,
        children: Vec<Element>,
        horizontal: bool,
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

        // Create a root node for this element
        let root_id = scene.root;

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

                    node.visual = VisualData::Rectangle {
                        width,
                        height,
                        color: [0.9, 0.9, 0.9, 1.0],
                    };
                }
                "modal" => {
                    // Use Rectangle visual for modal for now
                    node.visual = VisualData::Rectangle {
                        width: self.get_number_attribute("width").unwrap_or(300.0) as f32,
                        height: self.get_number_attribute("height").unwrap_or(200.0) as f32,
                        color: [0.95, 0.95, 0.95, 1.0],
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
            if let Attribute::Boolean(attr_name, value, _) = attr {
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
            if let Attribute::NumberArray(attr_name, values, _) = attr {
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

    /// Get a number array attribute value
    pub fn get_number_array_attribute(&self, name: &str) -> Option<Vec<f64>> {
        for attr in &self.attributes {
            if let Attribute::NumberArray(attr_name, values, _) = attr {
                if attr_name == name {
                    return Some(values.clone());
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
            "listview" => Element::Custom {
                tag: "container".to_string(),
                attributes: vec![with_string_attr("layout", "vertical")],
                events: Vec::new(),
                children: Vec::new(),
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
            | Element::Modal { attributes, .. }
            | Element::TabContainer { attributes, .. }
            | Element::Accordion { attributes, .. }
            | Element::ListView { attributes, .. }
            | Element::Custom { attributes, .. } => {
                attributes.push(attr);
            }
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
            | Element::TabContainer { events, .. }
            | Element::Accordion { events, .. }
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
            | Element::Custom { children, .. }
            | Element::ListView { children, .. } => {
                children.push(child.into());
            }
            Element::Modal { content, .. } => {
                content.push(child.into());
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
            | Element::Custom { children, .. }
            | Element::ListView { children, .. } => {
                children.append(&mut new_children);
            }
            Element::Modal { content, .. } => {
                content.append(&mut new_children);
            }
            _ => {} // Add default arm for elements without children
        }
        self
    }

    /// Get a reference to the attributes of this element
    pub fn get_attributes(&self) -> &[Attribute] {
        match self {
            Element::Container { attributes, .. } => attributes,
            Element::Text { attributes, .. } => attributes,
            Element::Button { attributes, .. } => attributes,
            Element::Image { attributes, .. } => attributes,
            Element::Input { attributes, .. } => attributes,
            Element::TextField { attributes, .. } => attributes,
            Element::RadioButton { attributes, .. } => attributes,
            Element::Select { attributes, .. } => attributes,
            Element::GridContainer { attributes, .. } => attributes,
            Element::Modal { attributes, .. } => attributes,
            Element::Custom { attributes, .. } => attributes,
            Element::TabContainer { attributes, .. } => attributes,
            Element::Accordion { attributes, .. } => attributes,
            Element::ListView { attributes, .. } => attributes,
        }
    }

    /// Get a mutable reference to the attributes of this element
    pub fn get_attributes_mut(&mut self) -> &mut Vec<Attribute> {
        match self {
            Element::Container { attributes, .. } => attributes,
            Element::Text { attributes, .. } => attributes,
            Element::Button { attributes, .. } => attributes,
            Element::Image { attributes, .. } => attributes,
            Element::Input { attributes, .. } => attributes,
            Element::TextField { attributes, .. } => attributes,
            Element::RadioButton { attributes, .. } => attributes,
            Element::Select { attributes, .. } => attributes,
            Element::GridContainer { attributes, .. } => attributes,
            Element::Modal { attributes, .. } => attributes,
            Element::Custom { attributes, .. } => attributes,
            Element::TabContainer { attributes, .. } => attributes,
            Element::Accordion { attributes, .. } => attributes,
            Element::ListView { attributes, .. } => attributes,
        }
    }

    pub fn get_mut_attributes(&mut self) -> &mut Vec<Attribute> {
        match self {
            Element::Container { attributes, .. } => attributes,
            Element::Text { attributes, .. } => attributes,
            Element::Image { attributes, .. } => attributes,
            Element::Button { attributes, .. } => attributes,
            Element::ListView { attributes, .. } => attributes,
            Element::Custom { attributes, .. } => attributes,
            Element::TabContainer { attributes, .. } => attributes,
            Element::Accordion { attributes, .. } => attributes,
            _ => panic!("Unsupported element type for get_mut_attributes"),
        }
    }

    pub fn get_attributes(&self) -> &Vec<Attribute> {
        match self {
            Element::Container { attributes, .. } => attributes,
            Element::Text { attributes, .. } => attributes,
            Element::Image { attributes, .. } => attributes,
            Element::Button { attributes, .. } => attributes,
            Element::ListView { attributes, .. } => attributes,
            Element::Custom { attributes, .. } => attributes,
            Element::TabContainer { attributes, .. } => attributes,
            Element::Accordion { attributes, .. } => attributes,
            _ => panic!("Unsupported element type for get_attributes"),
        }
    }

    pub fn get_mut_attributes_untyped(&mut self) -> &mut Vec<Attribute> {
        match self {
            Element::Container { attributes, .. } => attributes,
            Element::Text { attributes, .. } => attributes,
            Element::Image { attributes, .. } => attributes,
            Element::Button { attributes, .. } => attributes,
            Element::ListView { attributes, .. } => attributes,
            Element::Custom { attributes, .. } => attributes,
            Element::TabContainer { attributes, .. } => attributes,
            Element::Accordion { attributes, .. } => attributes,
            _ => panic!("Unsupported element type for get_mut_attributes_untyped"),
        }
    }

    // Add other builder methods as needed...
}

// --- From implementations for components --- //

use crate::components; // Make sure components are in scope

// Helper function to convert element variants to use three parameters
fn with_string_attr(key: &str, value: &str) -> Attribute {
    Attribute::String(key.to_string(), value.to_string(), "".to_string())
}

fn with_number_attr(key: &str, value: f64) -> Attribute {
    Attribute::Number(key.to_string(), value, "".to_string())
}

fn with_boolean_attr(key: &str, value: bool) -> Attribute {
    Attribute::Boolean(key.to_string(), value, "".to_string())
}

/*
// NOTE: Commenting out these From implementations because they conflict with implementations in components.rs
impl From<components::Container> for Element {
    fn from(comp: components::Container) -> Self {
        // ...
    }
}

impl From<components::Text> for Element {
    fn from(comp: components::Text) -> Self {
        // ...
    }
}

impl From<components::Button> for Element {
    fn from(comp: components::Button) -> Self {
        // ...
    }
}

impl From<components::Image> for Element {
    fn from(comp: components::Image) -> Self {
        // ...
    }
}

impl From<components::Input> for Element {
    fn from(comp: components::Input) -> Self {
        // ...
    }
}

impl From<components::TextField> for Element {
    fn from(comp: components::TextField) -> Self {
        // ...
    }
}

impl From<components::RadioButton> for Element {
    fn from(comp: components::RadioButton) -> Self {
        // ...
    }
}

impl From<components::Select> for Element {
    fn from(comp: components::Select) -> Self {
        // ...
    }
}

impl From<components::GridContainer> for Element {
    fn from(comp: components::GridContainer) -> Self {
        // ...
    }
}
*/
