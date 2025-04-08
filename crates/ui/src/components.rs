//! UI Components
//!
//! This module provides high-level UI components.

use crate::dsl::{Element, Attribute, Event};
use crate::layout::Layout;
use crate::styling::Style;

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

/// A container component
pub struct Container {
    children: Vec<Element>,
    layout: Option<Layout>,
    style: Option<Style>,
}

impl Container {
    /// Create a new container
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
            layout: None,
            style: None,
        }
    }
    
    /// Add a child element
    pub fn with_child(mut self, child: impl Into<Element>) -> Self {
        self.children.push(child.into());
        self
    }
    
    /// Set layout
    pub fn with_layout(mut self, layout: Layout) -> Self {
        self.layout = Some(layout);
        self
    }
    
    /// Set style
    pub fn with_style(mut self, style: Style) -> Self {
        self.style = Some(style);
        self
    }
}

impl From<Container> for Element {
    fn from(container: Container) -> Self {
        let mut attributes = Vec::new();
        
        if let Some(layout) = container.layout {
            attributes.push(Attribute::Layout(layout));
        }
        
        if let Some(style) = container.style {
            attributes.push(Attribute::Style(style));
        }
        
        Element::Container {
            attributes,
            children: container.children,
        }
    }
}

/// A text component
pub struct Text {
    text: String,
    style: Option<Style>,
}

impl Text {
    /// Create a new text element
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            style: None,
        }
    }
    
    /// Set style
    pub fn with_style(mut self, style: Style) -> Self {
        self.style = Some(style);
        self
    }
}

impl From<Text> for Element {
    fn from(text: Text) -> Self {
        let mut attributes = Vec::new();
        
        if let Some(style) = text.style {
            attributes.push(Attribute::Style(style));
        }
        
        Element::Text {
            attributes,
            text: text.text,
        }
    }
}

/// A button component
pub struct Button {
    text: String,
    on_click: Option<Box<dyn std::any::Any>>,
    style: Option<Style>,
}

impl Button {
    /// Create a new button with text
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            on_click: None,
            style: None,
        }
    }
    
    /// Set on-click event
    pub fn on_click<M: Clone + 'static>(mut self, message: M) -> Self {
        self.on_click = Some(Box::new(message));
        self
    }
    
    /// Set style
    pub fn with_style(mut self, style: Style) -> Self {
        self.style = Some(style);
        self
    }
}

impl From<Button> for Element {
    fn from(button: Button) -> Self {
        let mut attributes = Vec::new();
        let mut events = Vec::new();
        
        if let Some(style) = button.style {
            attributes.push(Attribute::Style(style));
        }
        
        if let Some(on_click) = button.on_click {
            events.push(Event::OnClick(on_click));
        }
        
        Element::Button {
            attributes,
            events,
            text: button.text,
        }
    }
}

/// An image component
pub struct Image {
    source: String,
    style: Option<Style>,
}

impl Image {
    /// Create a new image with source
    pub fn new(source: impl Into<String>) -> Self {
        Self {
            source: source.into(),
            style: None,
        }
    }
    
    /// Set style
    pub fn with_style(mut self, style: Style) -> Self {
        self.style = Some(style);
        self
    }
}

impl From<Image> for Element {
    fn from(image: Image) -> Self {
        let mut attributes = Vec::new();
        
        if let Some(style) = image.style {
            attributes.push(Attribute::Style(style));
        }
        
        Element::Image {
            attributes,
            source: image.source,
        }
    }
}

/// A text field component for user input
pub struct TextField {
    placeholder: String,
    value: String,
    style: Option<Style>,
    width: Option<f64>,
    height: Option<f64>,
    on_change: Option<Event>,
    on_submit: Option<Event>,
}

impl TextField {
    /// Create a new text field with placeholder
    pub fn new(placeholder: impl Into<String>) -> Self {
        Self {
            placeholder: placeholder.into(),
            value: String::new(),
            style: None,
            width: None,
            height: None,
            on_change: None,
            on_submit: None,
        }
    }
    
    /// Set initial value
    pub fn with_value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self
    }
    
    /// Set width
    pub fn with_width(mut self, width: f64) -> Self {
        self.width = Some(width);
        self
    }
    
    /// Set height
    pub fn with_height(mut self, height: f64) -> Self {
        self.height = Some(height);
        self
    }
    
    /// Set on-change event
    pub fn with_on_change(mut self, event_id: impl Into<String>, params: Option<Vec<(String, String)>>) -> Self {
        let mut event_params = std::collections::HashMap::new();
        if let Some(p) = params {
            for (key, value) in p {
                event_params.insert(key, value);
            }
        }
        
        self.on_change = Some(Event {
            name: "change".to_string(),
            event_id: event_id.into(),
            params: event_params,
        });
        
        self
    }
    
    /// Set on-submit event
    pub fn with_on_submit(mut self, event_id: impl Into<String>, params: Option<Vec<(String, String)>>) -> Self {
        let mut event_params = std::collections::HashMap::new();
        if let Some(p) = params {
            for (key, value) in p {
                event_params.insert(key, value);
            }
        }
        
        self.on_submit = Some(Event {
            name: "submit".to_string(),
            event_id: event_id.into(),
            params: event_params,
        });
        
        self
    }
    
    /// Set style
    pub fn with_style(mut self, style: Style) -> Self {
        self.style = Some(style);
        self
    }
}

impl From<TextField> for Element {
    fn from(text_field: TextField) -> Self {
        let mut attributes = Vec::new();
        let mut events = Vec::new();
        
        if let Some(style) = text_field.style {
            attributes.push(Attribute::Style(style));
        }
        
        if let Some(width) = text_field.width {
            attributes.push(Attribute::Number("width".to_string(), width));
        }
        
        if let Some(height) = text_field.height {
            attributes.push(Attribute::Number("height".to_string(), height));
        }
        
        if let Some(event) = text_field.on_change {
            events.push(event);
        }
        
        if let Some(event) = text_field.on_submit {
            events.push(event);
        }
        
        Element::TextField {
            attributes,
            events,
            placeholder: text_field.placeholder,
            value: text_field.value,
        }
    }
}

/// A checkbox component for boolean input
pub struct Checkbox {
    label: String,
    checked: bool,
    style: Option<Style>,
    on_change: Option<Event>,
}

impl Checkbox {
    /// Create a new checkbox with label
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            checked: false,
            style: None,
            on_change: None,
        }
    }
    
    /// Set initial checked state
    pub fn with_checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }
    
    /// Set on-change event
    pub fn with_on_change(mut self, event_id: impl Into<String>, params: Option<Vec<(String, String)>>) -> Self {
        let mut event_params = std::collections::HashMap::new();
        if let Some(p) = params {
            for (key, value) in p {
                event_params.insert(key, value);
            }
        }
        
        self.on_change = Some(Event {
            name: "change".to_string(),
            event_id: event_id.into(),
            params: event_params,
        });
        
        self
    }
    
    /// Set style
    pub fn with_style(mut self, style: Style) -> Self {
        self.style = Some(style);
        self
    }
    
    /// Build the checkbox element
    pub fn build(self) -> Element {
        // Create container for checkbox and label
        let mut container = Element::new("container")
            .with_attribute(Attribute::Layout(Layout {
                direction: crate::layout::Direction::Horizontal,
                align_items: Some(crate::layout::Alignment::Center),
                gap: Some(8.0),
                ..Default::default()
            }));
        
        // Create checkbox visual element
        let mut checkbox = Element::new("rect")
            .with_attribute(Attribute::Number("width".to_string(), 20.0))
            .with_attribute(Attribute::Number("height".to_string(), 20.0))
            .with_attribute(Attribute::Number("cornerRadius".to_string(), 4.0))
            .with_attribute(Attribute::NumberArray("borderColor".to_string(), 
                vec![0.7, 0.7, 0.7, 1.0]))
            .with_attribute(Attribute::Number("borderWidth".to_string(), 1.0));
        
        // If checked, add checkmark
        if self.checked {
            checkbox = checkbox
                .with_attribute(Attribute::NumberArray("backgroundColor".to_string(), 
                    vec![0.2, 0.6, 1.0, 1.0]));
            
            let checkmark = Element::new("path")
                .with_attribute(Attribute::String("path".to_string(), "M4,10 L8,14 L16,6".to_string()))
                .with_attribute(Attribute::NumberArray("strokeColor".to_string(), 
                    vec![1.0, 1.0, 1.0, 1.0]))
                .with_attribute(Attribute::Number("strokeWidth".to_string(), 2.0));
                
            checkbox = checkbox.with_child(checkmark);
        }
        
        // Create label
        let label = Element::new("text")
            .with_attribute(Attribute::String("content".to_string(), self.label))
            .with_attribute(Attribute::Number("fontSize".to_string(), 16.0));
        
        // Add checkbox and label to container
        container = container.with_child(checkbox).with_child(label);
        
        // Add event handler to container
        if let Some(event) = self.on_change {
            container = container.with_event(event);
        }
        
        // Add style if provided
        if let Some(style) = self.style {
            container = container.with_attribute(Attribute::Style(style));
        }
        
        container
    }
}

impl From<Checkbox> for Element {
    fn from(checkbox: Checkbox) -> Self {
        let mut attributes = Vec::new();
        let mut events = Vec::new();
        
        if let Some(style) = checkbox.style {
            attributes.push(Attribute::Style(style));
        }
        
        if let Some(event) = checkbox.on_change {
            events.push(event);
        }
        
        // Create a custom element for checkbox
        Element::Custom {
            tag: "checkbox".to_string(),
            attributes: attributes,
            events: events,
            children: vec![
                // Checkbox indicator
                Element::new("rect")
                    .with_attribute(Attribute::Number("width".to_string(), 20.0))
                    .with_attribute(Attribute::Number("height".to_string(), 20.0))
                    .with_attribute(Attribute::Number("cornerRadius".to_string(), 4.0))
                    .with_attribute(Attribute::NumberArray("color".to_string(), 
                        if checkbox.checked { vec![0.2, 0.6, 1.0, 1.0] } else { vec![1.0, 1.0, 1.0, 1.0] }))
                    .with_attribute(Attribute::NumberArray("borderColor".to_string(), 
                        vec![0.7, 0.7, 0.7, 1.0]))
                    .with_attribute(Attribute::Number("borderWidth".to_string(), 1.0)),
                // Label
                Element::new("text")
                    .with_attribute(Attribute::String("content".to_string(), checkbox.label))
                    .with_attribute(Attribute::Number("fontSize".to_string(), 16.0))
                    .with_attribute(Attribute::Number("x".to_string(), 30.0))
                    .with_attribute(Attribute::Number("y".to_string(), 10.0)),
            ],
        }
    }
}

/// A radio button component for mutually exclusive selection
pub struct RadioButton {
    /// Label for the radio button
    label: String,
    /// Value associated with this radio button
    value: String,
    /// Group name for mutually exclusive selection
    group: String,
    /// Whether this radio button is selected
    selected: bool,
    /// Style for the radio button
    style: Option<Style>,
    /// On change event
    on_change: Option<Event>,
}

impl RadioButton {
    /// Create a new radio button with label and value
    pub fn new(label: impl Into<String>, value: impl Into<String>, group: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            group: group.into(),
            selected: false,
            style: None,
            on_change: None,
        }
    }
    
    /// Set whether this radio button is selected
    pub fn with_selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    
    /// Set on-change event
    pub fn with_on_change(mut self, event_id: impl Into<String>, params: Option<Vec<(String, String)>>) -> Self {
        let mut event_params = std::collections::HashMap::new();
        if let Some(p) = params {
            for (key, value) in p {
                event_params.insert(key, value);
            }
        }
        
        // Add radio button value to parameters
        event_params.insert("value".to_string(), self.value.clone());
        
        self.on_change = Some(Event {
            name: "change".to_string(),
            event_id: event_id.into(),
            params: event_params,
        });
        
        self
    }
    
    /// Set style
    pub fn with_style(mut self, style: Style) -> Self {
        self.style = Some(style);
        self
    }
}

impl From<RadioButton> for Element {
    fn from(radio: RadioButton) -> Self {
        let mut attributes = Vec::new();
        let mut events = Vec::new();
        
        if let Some(style) = radio.style {
            attributes.push(Attribute::Style(style));
        }
        
        if let Some(event) = radio.on_change {
            events.push(event);
        }
        
        Element::RadioButton {
            attributes,
            events,
            group: radio.group,
            value: radio.value,
            label: radio.label,
            selected: radio.selected,
        }
    }
}

impl RadioButton {
    /// Build a radio button element manually (legacy method)
    pub fn build(self) -> Element {
        // Create container for radio button and label
        let mut container = Element::new("container")
            .with_attribute(Attribute::Layout(Layout {
                direction: crate::layout::Direction::Horizontal,
                align_items: Some(crate::layout::Alignment::Center),
                gap: Some(8.0),
                ..Default::default()
            }));
        
        // Create radio button visual element (circle)
        let mut radio = Element::new("circle")
            .with_attribute(Attribute::Number("radius".to_string(), 10.0))
            .with_attribute(Attribute::NumberArray("borderColor".to_string(), 
                vec![0.7, 0.7, 0.7, 1.0]))
            .with_attribute(Attribute::Number("borderWidth".to_string(), 1.0));
        
        // If selected, add inner circle
        if self.selected {
            let inner_circle = Element::new("circle")
                .with_attribute(Attribute::Number("radius".to_string(), 5.0))
                .with_attribute(Attribute::NumberArray("color".to_string(), 
                    vec![0.2, 0.6, 1.0, 1.0]));
            
            radio = radio.with_child(inner_circle);
        }
        
        // Create label
        let label = Element::new("text")
            .with_attribute(Attribute::String("content".to_string(), self.label))
            .with_attribute(Attribute::Number("fontSize".to_string(), 16.0));
        
        // Add radio button and label to container
        container = container.with_child(radio).with_child(label);
        
        // Add event handler to container
        if let Some(event) = self.on_change {
            container = container.with_event(event);
        }
        
        // Add style if provided
        if let Some(style) = self.style {
            container = container.with_attribute(Attribute::Style(style));
        }
        
        container
    }
}