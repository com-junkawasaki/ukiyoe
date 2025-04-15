//! UI Components
//!
//! This module provides high-level UI components.

use crate::dsl;
use crate::dsl::{Attribute, Element, Event};
use crate::layout::{AlignItems, FlexDirection, JustifyContent, Layout};
use crate::styling::{Border, Color, Dimension, Spacing, Style, StyleProperties};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Layout type for containers
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LayoutType {
    /// Horizontal layout (row)
    Horizontal,
    /// Vertical layout (column)
    Vertical,
    /// Horizontal layout with reversed order
    HorizontalReverse,
    /// Vertical layout with reversed order
    VerticalReverse,
    /// Grid layout
    Grid,
}

impl From<LayoutType> for String {
    fn from(layout_type: LayoutType) -> Self {
        match layout_type {
            LayoutType::Horizontal => "horizontal".to_string(),
            LayoutType::Vertical => "vertical".to_string(),
            LayoutType::HorizontalReverse => "horizontal-reverse".to_string(),
            LayoutType::VerticalReverse => "vertical-reverse".to_string(),
            LayoutType::Grid => "grid".to_string(),
        }
    }
}

/// Base trait for all UI components
pub trait Component {
    fn build(self) -> Element;
}

/// Basic Container Component
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BasicContainer {
    pub attributes: Vec<Attribute>,
    pub children: Vec<Element>,
    pub events: Vec<Event>,
}

impl BasicContainer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_layout(mut self, layout: Layout) -> Self {
        self.attributes.push(Attribute::Layout(layout, "".to_string()));
        self
    }

    pub fn with_style(self, _style: StyleProperties) -> Self {
        // Need to decide how StyleProperties maps to Attribute::Style
        // For now, just return self unchanged
        self
    }

    pub fn with_attribute(mut self, attribute: Attribute) -> Self {
        self.attributes.push(attribute);
        self
    }

    pub fn with_event(mut self, event: Event) -> Self {
        self.events.push(event);
        self
    }

    pub fn with_child(mut self, child: impl Into<Element>) -> Self {
        self.children.push(child.into());
        self
    }

    pub fn with_children(mut self, children: Vec<impl Into<Element>>) -> Self {
        self.children.extend(children.into_iter().map(|c| c.into()));
        self
    }
}

impl Component for BasicContainer {
    fn build(self) -> Element {
        self.into()
    }
}

impl From<BasicContainer> for Element {
    fn from(container: BasicContainer) -> Self {
        Element::Container {
            attributes: container.attributes,
            children: container.children,
            events: container.events,
        }
    }
}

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
    on_click: Option<dsl::Event>,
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
    pub fn with_on_click(
        mut self,
        event_id: impl Into<String>,
        params: Option<Vec<(String, String)>>,
    ) -> Self {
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
        // Create a rectangular button with rounded corners
        let mut button = Element::new("rect")
            .with_attribute(Attribute::Number("width".to_string(), self.width, "".to_string()))
            .with_attribute(Attribute::Number("height".to_string(), self.height, "".to_string()))
            .with_attribute(Attribute::NumberArray(
                "color".to_string(),
                vec![
                    self.bg_color[0],
                    self.bg_color[1],
                    self.bg_color[2],
                    self.bg_color[3],
                ],
                "".to_string()
            ))
            .with_attribute(Attribute::Number(
                "cornerRadius".to_string(),
                self.corner_radius,
                "".to_string()
            ));

        // Create text for the button
        let text = Element::new("text")
            .with_attribute(Attribute::String("content".to_string(), self.text, "".to_string()))
            .with_attribute(Attribute::Number("fontSize".to_string(), 16.0, "".to_string()))
            .with_attribute(Attribute::NumberArray(
                "color".to_string(),
                vec![
                    self.text_color[0],
                    self.text_color[1],
                    self.text_color[2],
                    self.text_color[3],
                ],
                "".to_string()
            ))
            .with_attribute(Attribute::Number("x".to_string(), self.width / 2.0, "".to_string()))
            .with_attribute(Attribute::Number("y".to_string(), self.height / 2.0, "".to_string()))
            .with_attribute(Attribute::Boolean("centerText".to_string(), true, "".to_string()));

        // Add the text to the button
        button = button.with_child(text);

        // Add the click event
        if let Some(event) = self.on_click {
            button = button.with_event(event);
        }

        button
    }
}

impl Component for Button {
    fn build(self) -> Element {
        self.into()
    }
}

impl From<Button> for Element {
    fn from(button: Button) -> Self {
        Element::Button {
            attributes: vec![],
            events: if let Some(event) = button.on_click {
                vec![event]
            } else {
                vec![]
            },
            text: button.text,
        }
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
    /// Style
    style: Option<Style>,
}

impl Text {
    /// Create a new text
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            font_size: 16.0,
            color: [0.0, 0.0, 0.0, 1.0],
            center: false,
            style: None,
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

    /// Set style
    pub fn with_style(mut self, style: Style) -> Self {
        self.style = Some(style);
        self
    }

    /// Build the text element
    pub fn build(self) -> Element {
        let mut text = Element::new("text")
            .with_attribute(Attribute::String("content".to_string(), self.content, "".to_string()))
            .with_attribute(Attribute::Number("fontSize".to_string(), self.font_size, "".to_string()))
            .with_attribute(Attribute::NumberArray(
                "color".to_string(),
                vec![self.color[0], self.color[1], self.color[2], self.color[3]],
                "".to_string()
            ));

        if self.center {
            text = text.with_attribute(Attribute::Boolean("centerText".to_string(), true, "".to_string()));
        }

        if let Some(style) = self.style {
            text = text.with_attribute(Attribute::Style(style, "".to_string()));
        }

        text
    }
}

impl Component for Text {
    fn build(self) -> Element {
        self.into()
    }
}

impl From<Text> for Element {
    fn from(text: Text) -> Self {
        // Build the element with all necessary attributes
        let mut attributes = Vec::new();
        
        // Add content - use clone to avoid moving the value 
        attributes.push(Attribute::String("content".to_string(), text.content.clone(), "".to_string()));
        
        // Add font size
        attributes.push(Attribute::Number("fontSize".to_string(), text.font_size, "".to_string()));
        
        // Add color
        attributes.push(Attribute::NumberArray(
            "color".to_string(),
            vec![text.color[0], text.color[1], text.color[2], text.color[3]],
            "".to_string()
        ));
        
        // Add center text if needed
        if text.center {
            attributes.push(Attribute::Boolean("centerText".to_string(), true, "".to_string()));
        }
        
        // Add style if present
        if let Some(style) = text.style {
            attributes.push(Attribute::Style(style, "".to_string()));
        }
        
        // Create the Text variant of Element
        Element::Text {
            attributes,
            text: text.content,
        }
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
    /// Style
    style: Option<Style>,
}

impl Image {
    /// Create a new image
    pub fn new(src: impl Into<String>) -> Self {
        Self {
            src: src.into(),
            width: 100.0,
            height: 100.0,
            style: None,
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

    /// Set style
    pub fn with_style(mut self, style: Style) -> Self {
        self.style = Some(style);
        self
    }

    /// Build the image element
    pub fn build(self) -> Element {
        let mut attributes = Vec::new();

        // Add style attributes if present
        if let Some(style) = self.style {
            attributes.push(Attribute::Style(style, "".to_string()));
        }

        Element::Image {
            attributes,
            source: self.src,
        }
    }
}

/// A generic container component that can hold child elements
#[derive(Debug, Clone)]
pub struct Container {
    /// Child elements
    pub children: Vec<Element>,
    /// Width of the container
    pub width: Option<Dimension>,
    /// Height of the container
    pub height: Option<Dimension>,
    /// Background color
    pub bg_color: Option<Color>,
    /// Border properties
    pub border: Option<Border>,
    /// Layout type
    pub layout_type: Option<LayoutType>,
    /// Additional style properties
    pub style: Option<StyleProperties>,
    /// Events attached to the container
    pub events: Option<Vec<Event>>,
}

impl Default for Container {
    fn default() -> Self {
        Self {
            children: Vec::new(),
            width: None,
            height: None,
            bg_color: None,
            border: None,
            layout_type: None,
            style: None,
            events: None,
        }
    }
}

impl Container {
    /// Create a new container
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a child element to the container
    pub fn add_child(&mut self, child: impl Into<Element>) {
        self.children.push(child.into());
    }

    /// Add a child element to the container (fluent API)
    pub fn with_child(mut self, child: impl Into<Element>) -> Self {
        self.children.push(child.into());
        self
    }

    /// Set the width of the container
    pub fn with_width(mut self, width: impl Into<Dimension>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Set the height of the container
    pub fn with_height(mut self, height: impl Into<Dimension>) -> Self {
        self.height = Some(height.into());
        self
    }

    /// Set the background color
    pub fn with_bg_color(mut self, color: impl Into<Color>) -> Self {
        self.bg_color = Some(color.into());
        self
    }

    /// Set the border properties
    pub fn with_border(mut self, border: impl Into<Border>) -> Self {
        self.border = Some(border.into());
        self
    }

    /// Set the layout type
    pub fn with_layout_type(mut self, layout_type: LayoutType) -> Self {
        self.layout_type = Some(layout_type);
        self
    }

    /// Set the layout properties (gap, justify, align, etc)
    pub fn with_layout(mut self, layout: Layout) -> Self {
        // Convert the layout direction to a layout type
        if let Some(direction) = layout.direction {
            match direction {
                FlexDirection::Row => self.layout_type = Some(LayoutType::Horizontal),
                FlexDirection::Column => self.layout_type = Some(LayoutType::Vertical),
                FlexDirection::RowReverse => self.layout_type = Some(LayoutType::HorizontalReverse), 
                FlexDirection::ColumnReverse => self.layout_type = Some(LayoutType::VerticalReverse),
            }
        }
        
        // Create style properties for layout
        let mut layout_style = StyleProperties::new();
        
        // Add layout properties to style
        if let Some(justify) = layout.justify_content {
            layout_style = layout_style.with_attr("justify-content", format!("{}", justify));
        }
        
        if let Some(align) = layout.align_items {
            layout_style = layout_style.with_attr("align-items", format!("{}", align));
        }
        
        if let Some(gap_dim) = layout.gap {
            layout_style = layout_style.with_attr("gap", format!("{}", gap_dim));
        }
        
        // Set or update style
        if self.style.is_none() {
            self.style = Some(layout_style);
        } else {
            // Start with existing style
            let existing_style = self.style.take().unwrap();
            
            // Create new style to combine both
            let mut combined_style = StyleProperties::new();
            
            // Add all properties from existing_style
            for (key, attr) in existing_style.0.iter() {
                match attr {
                    Attribute::String(k, v, s) => {
                        combined_style = combined_style.with_attr(k.clone(), v.clone());
                    },
                    // Add other attribute types as needed
                    _ => {
                        // We can't directly add non-string attributes this way,
                        // but in this simplified version we'll focus on strings
                    }
                }
            }
            
            // Add all properties from layout_style
            for (key, attr) in layout_style.0.iter() {
                match attr {
                    Attribute::String(k, v, s) => {
                        combined_style = combined_style.with_attr(k.clone(), v.clone());
                    },
                    // Add other attribute types as needed
                    _ => {
                        // We can't directly add non-string attributes this way,
                        // but in this simplified version we'll focus on strings
                    }
                }
            }
            
            self.style = Some(combined_style);
        }
        
        self
    }

    /// Set the padding using a Spacing value
    pub fn with_padding(mut self, padding: impl Into<Spacing>) -> Self {
        let spacing = padding.into();
        
        // Create a padding style
        let padding_style = StyleProperties::new()
            .with_attr("padding", format!("{} {} {} {}", 
                           spacing.top, spacing.right, spacing.bottom, spacing.left));
        
        // Add as style, merging with existing style if present
        if let Some(existing_style) = self.style.take() {
            // Create a new combined StyleProperties
            let mut combined_style = StyleProperties::new();
            
            // Add existing style properties
            for (key, attr) in existing_style.0.iter() {
                if let Attribute::String(k, v, _) = attr {
                    combined_style = combined_style.with_attr(k.clone(), v.clone());
                }
                // Add handling for other attribute types as needed
            }
            
            // Add the padding property
            combined_style = combined_style.with_attr("padding", format!("{} {} {} {}", 
                              spacing.top, spacing.right, spacing.bottom, spacing.left));
            
            self.style = Some(combined_style);
        } else {
            // Just set the new padding style
            self.style = Some(padding_style);
        }
        
        self
    }

    /// Set additional style properties
    pub fn with_style(mut self, style: impl Into<StyleProperties>) -> Self {
        self.style = Some(style.into());
        self
    }

    /// Add an event handler to the container
    pub fn with_event(mut self, event: Event) -> Self {
        if let Some(ref mut events) = self.events {
            events.push(event);
        } else {
            self.events = Some(vec![event]);
        }
        self
    }
}

impl From<Container> for Element {
    fn from(comp_container: Container) -> Self {
        let mut attributes = Vec::new();

        // Add dimensions if specified
        if let Some(width) = comp_container.width {
            attributes.push(Attribute::Dimension("width".to_string(), width.to_pixels().into(), "".to_string()));
        }

        if let Some(height) = comp_container.height {
            attributes.push(Attribute::Dimension("height".to_string(), height.to_pixels().into(), "".to_string()));
        }

        // Add background color if specified
        if let Some(bg_color) = comp_container.bg_color {
            attributes.push(Attribute::String("background-color".to_string(), bg_color.to_string(), "".to_string()));
        }

        // Add border if specified
        if let Some(border) = comp_container.border {
            attributes.push(border.into());
        }

        // Add layout type if specified
        if let Some(layout_type) = comp_container.layout_type {
            attributes.push(Attribute::String("layout".to_string(), layout_type.into(), "".to_string()));
        }

        // Apply style if specified
        if let Some(style_props) = comp_container.style {
            let style: Style = style_props.into();
            attributes.push(Attribute::Style(style, "".to_string()));
        }

        let events = comp_container.events.unwrap_or_default();

        // Create container with attributes and children
        Element::Container {
            attributes,
            children: comp_container.children,
            events,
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
    pub fn with_on_change(
        mut self,
        event_id: impl Into<String>,
        params: Option<Vec<(String, String)>>,
    ) -> Self {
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
    pub fn with_on_submit(
        mut self,
        event_id: impl Into<String>,
        params: Option<Vec<(String, String)>>,
    ) -> Self {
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
            attributes.push(Attribute::Style(style, "".to_string()));
        }

        if let Some(width) = text_field.width {
            attributes.push(Attribute::String("width".to_string(), width.to_string(), "".to_string()));
        }

        if let Some(height) = text_field.height {
            attributes.push(Attribute::String("height".to_string(), height.to_string(), "".to_string()));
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
    pub fn with_on_change(
        mut self,
        event_id: impl Into<String>,
        params: Option<Vec<(String, String)>>,
    ) -> Self {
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
        let mut container = Element::new("container").with_attribute(Attribute::Layout(Layout {
            direction: Some(crate::layout::FlexDirection::Row),
            align_items: Some(crate::layout::AlignItems::Center),
            gap: Some(Dimension::Pixels(8.0)),
            ..Default::default()
        }, "".to_string()));

        // Create a rounded rectangle for the checkbox
        let checkbox = Element::new("rect")
            .with_attribute(Attribute::Number("width".to_string(), 20.0, "".to_string()))
            .with_attribute(Attribute::Number("height".to_string(), 20.0, "".to_string()))
            .with_attribute(Attribute::Number("cornerRadius".to_string(), 4.0, "".to_string()))
            .with_attribute(Attribute::NumberArray(
                "color".to_string(),
                if self.checked {
                    vec![0.2, 0.6, 1.0, 1.0]
                } else {
                    vec![1.0, 1.0, 1.0, 1.0]
                },
                "".to_string()
            ))
            .with_attribute(Attribute::NumberArray(
                "borderColor".to_string(),
                vec![0.7, 0.7, 0.7, 1.0],
                "".to_string()
            ))
            .with_attribute(Attribute::Number("borderWidth".to_string(), 1.0, "".to_string()));

        // Add a text label for the checkbox
        let label = Element::new("text")
            .with_attribute(Attribute::String("content".to_string(), self.label, "".to_string()))
            .with_attribute(Attribute::Number("fontSize".to_string(), 16.0, "".to_string()))
            .with_attribute(Attribute::Number("x".to_string(), 30.0, "".to_string()))
            .with_attribute(Attribute::Number("y".to_string(), 10.0, "".to_string()));

        // Add checkbox and label to container
        container = container.with_child(checkbox).with_child(label);

        // Add event handler to container
        if let Some(event) = self.on_change {
            container = container.with_event(event);
        }

        // Add style if provided
        if let Some(style) = self.style {
            container = container.with_attribute(Attribute::Style(style, "".to_string()));
        }

        container
    }
}

impl From<Checkbox> for Element {
    fn from(checkbox: Checkbox) -> Self {
        let mut attributes = Vec::new();
        let mut events = Vec::new();

        if let Some(style) = checkbox.style {
            attributes.push(Attribute::Style(style, "".to_string()));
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
                    .with_attribute(Attribute::Number("width".to_string(), 20.0, "".to_string()))
                    .with_attribute(Attribute::Number("height".to_string(), 20.0, "".to_string()))
                    .with_attribute(Attribute::Number("cornerRadius".to_string(), 4.0, "".to_string()))
                    .with_attribute(Attribute::NumberArray(
                        "color".to_string(),
                        if checkbox.checked {
                            vec![0.2, 0.6, 1.0, 1.0]
                        } else {
                            vec![1.0, 1.0, 1.0, 1.0]
                        },
                        "".to_string()
                    )),
                // Label
                Element::new("text")
                    .with_attribute(Attribute::String("content".to_string(), checkbox.label, "".to_string()))
                    .with_attribute(Attribute::Number("fontSize".to_string(), 16.0, "".to_string()))
                    .with_attribute(Attribute::Number("x".to_string(), 30.0, "".to_string()))
                    .with_attribute(Attribute::Number("y".to_string(), 10.0, "".to_string())),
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
    pub fn new(
        label: impl Into<String>,
        value: impl Into<String>,
        group: impl Into<String>,
    ) -> Self {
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
    pub fn with_on_change(
        mut self,
        event_id: impl Into<String>,
        params: Option<Vec<(String, String)>>,
    ) -> Self {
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
            attributes.push(Attribute::Style(style, "".to_string()));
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
        // Create container for radio button
        let mut container = Element::new("container").with_attribute(Attribute::Layout(Layout {
            direction: Some(crate::layout::FlexDirection::Row),
            align_items: Some(crate::layout::AlignItems::Center),
            gap: Some(Dimension::Pixels(8.0)),
            ..Default::default()
        }, "".to_string()));

        // Create radio circle
        let mut radio_circle = Element::new("rect")
            .with_attribute(Attribute::Number("radius".to_string(), 10.0, "".to_string()))
            .with_attribute(Attribute::NumberArray(
                "borderColor".to_string(),
                vec![0.7, 0.7, 0.7, 1.0],
                "".to_string()
            ))
            .with_attribute(Attribute::Number("borderWidth".to_string(), 1.0, "".to_string()));

        // If selected, add a dot in the center
        if self.selected {
            let dot = Element::new("rect")
                .with_attribute(Attribute::Number("radius".to_string(), 5.0, "".to_string()))
                .with_attribute(Attribute::NumberArray(
                    "color".to_string(),
                    vec![0.2, 0.6, 1.0, 1.0],
                    "".to_string()
                ));
            radio_circle = radio_circle.with_child(dot);
        }

        // Create label
        let label = Element::new("text")
            .with_attribute(Attribute::String("content".to_string(), self.label, "".to_string()))
            .with_attribute(Attribute::Number("fontSize".to_string(), 16.0, "".to_string()));

        // Add radio button and label to container
        container = container.with_child(radio_circle).with_child(label);

        // Add event handler to container
        if let Some(event) = self.on_change {
            container = container.with_event(event);
        }

        // Add style if provided
        if let Some(style) = self.style {
            container = container.with_attribute(Attribute::Style(style, "".to_string()));
        }

        container
    }
}

/// A select/dropdown component for selecting from a list of options
pub struct Select {
    /// Options as (label, value) pairs
    options: Vec<(String, String)>,
    /// Currently selected value
    selected_value: Option<String>,
    /// Placeholder text when nothing is selected
    placeholder: String,
    /// Style for the select
    style: Option<Style>,
    /// On change event
    on_change: Option<Event>,
    /// Width of the select
    width: Option<f64>,
    /// Height of the select
    height: Option<f64>,
}

impl Select {
    /// Create a new select with placeholder
    pub fn new(placeholder: impl Into<String>) -> Self {
        Self {
            options: Vec::new(),
            selected_value: None,
            placeholder: placeholder.into(),
            style: None,
            on_change: None,
            width: None,
            height: None,
        }
    }

    /// Add an option to the select
    pub fn with_option(mut self, label: impl Into<String>, value: impl Into<String>) -> Self {
        self.options.push((label.into(), value.into()));
        self
    }

    /// Add multiple options to the select
    pub fn with_options(mut self, options: Vec<(impl Into<String>, impl Into<String>)>) -> Self {
        for (label, value) in options {
            self.options.push((label.into(), value.into()));
        }
        self
    }

    /// Set the selected value
    pub fn with_selected_value(mut self, value: impl Into<String>) -> Self {
        self.selected_value = Some(value.into());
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
    pub fn with_on_change(
        mut self,
        event_id: impl Into<String>,
        params: Option<Vec<(String, String)>>,
    ) -> Self {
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
}

impl From<Select> for Element {
    fn from(select: Select) -> Self {
        let mut attributes = Vec::new();
        let mut events = Vec::new();

        if let Some(style) = select.style {
            attributes.push(Attribute::Style(style, "".to_string()));
        }

        if let Some(width) = select.width {
            attributes.push(Attribute::String("width".to_string(), width.to_string(), "".to_string()));
        }

        if let Some(height) = select.height {
            attributes.push(Attribute::String("height".to_string(), height.to_string(), "".to_string()));
        }

        if let Some(event) = select.on_change {
            events.push(event);
        }

        Element::Select {
            attributes,
            events,
            options: select.options,
            selected_value: select.selected_value,
            placeholder: select.placeholder,
        }
    }
}

impl Select {
    /// Build a select element manually (legacy method)
    pub fn build(self) -> Element {
        // Get selected label if any
        let selected_label = if let Some(selected_value) = &self.selected_value {
            self.options
                .iter()
                .find(|(_, value)| value == selected_value)
                .map(|(label, _)| label.clone())
                .unwrap_or_else(|| self.placeholder.clone())
        } else {
            self.placeholder.clone()
        };

        // Create the select container
        let mut select = Element::new("rect")
            .with_attribute(Attribute::String(
                "width".to_string(),
                self.width.unwrap_or(200.0).to_string(),
                "".to_string()
            ))
            .with_attribute(Attribute::String(
                "height".to_string(),
                self.height.unwrap_or(40.0).to_string(),
                "".to_string()
            ))
            .with_attribute(Attribute::NumberArray(
                "color".to_string(),
                vec![1.0, 1.0, 1.0, 1.0],
                "".to_string()
            ))
            .with_attribute(Attribute::NumberArray(
                "borderColor".to_string(),
                vec![0.7, 0.7, 0.7, 1.0],
                "".to_string()
            ))
            .with_attribute(Attribute::Number("borderWidth".to_string(), 1.0, "".to_string()))
            .with_attribute(Attribute::Number("cornerRadius".to_string(), 4.0, "".to_string()));

        // Create the selected text
        let text = Element::new("text")
            .with_attribute(Attribute::String("content".to_string(), selected_label, "".to_string()))
            .with_attribute(Attribute::Number("fontSize".to_string(), 16.0, "".to_string()))
            .with_attribute(Attribute::Number("x".to_string(), 10.0, "".to_string()))
            .with_attribute(Attribute::Number(
                "y".to_string(),
                self.height.unwrap_or(40.0) / 2.0,
                "".to_string()
            ))
            .with_attribute(Attribute::Boolean("centerVertical".to_string(), true, "".to_string()));

        // Create dropdown icon
        let dropdown_icon = Element::new("path")
            .with_attribute(Attribute::String(
                "path".to_string(),
                "M5,10 L10,15 L15,10".to_string(),
                "".to_string()
            ))
            .with_attribute(Attribute::NumberArray(
                "strokeColor".to_string(),
                vec![0.3, 0.3, 0.3, 1.0],
                "".to_string()
            ))
            .with_attribute(Attribute::Number("strokeWidth".to_string(), 2.0, "".to_string()))
            .with_attribute(Attribute::Number(
                "x".to_string(),
                self.width.unwrap_or(200.0) - 25.0,
                "".to_string()
            ))
            .with_attribute(Attribute::Number(
                "y".to_string(),
                self.height.unwrap_or(40.0) / 2.0 - 2.5,
                "".to_string()
            ));

        // Add the text and dropdown icon to the select
        select = select.with_child(text).with_child(dropdown_icon);

        // Add event handler
        if let Some(event) = self.on_change {
            select = select.with_event(event);
        }

        // Add style if provided
        if let Some(style) = self.style {
            select = select.with_attribute(Attribute::Style(style, "".to_string()));
        }

        select
    }
}

/// Grid container for creating grid layouts
pub struct GridContainer {
    /// Rows in the grid
    pub row_defs: Vec<GridSize>,
    /// Columns in the grid
    pub col_defs: Vec<GridSize>,
    /// Row gap
    pub row_gap: f64,
    /// Column gap
    pub col_gap: f64,
    /// Child elements with their positions (element, row, column, rowspan, colspan)
    pub children: Vec<(Element, u32, u32, u32, u32)>,
    /// Additional style properties
    pub style: Option<Style>,
    /// Additional attributes
    pub attributes: Vec<Attribute>, // Added attributes field
}

/// Size definition for grid rows/columns
#[derive(Clone, Debug)]
pub enum GridSize {
    /// Fixed size in pixels
    Fixed(f64),
    /// Flexible size (takes remaining space proportionally)
    Flex(f64),
    /// Auto size (based on content)
    Auto,
}

impl Default for GridContainer {
    fn default() -> Self {
        Self {
            row_defs: Vec::new(),
            col_defs: Vec::new(),
            row_gap: 0.0,
            col_gap: 0.0,
            children: Vec::new(),
            style: None,
            attributes: Vec::new(), // Initialize attributes
        }
    }
}

impl GridContainer {
    /// Create a new grid container
    pub fn new() -> Self {
        Self::default()
    }

    /// Define row sizes
    pub fn with_rows(mut self, rows: Vec<GridSize>) -> Self {
        self.row_defs = rows;
        self
    }

    /// Define column sizes
    pub fn with_columns(mut self, columns: Vec<GridSize>) -> Self {
        self.col_defs = columns;
        self
    }

    /// Add a row with fixed size
    pub fn add_row(mut self, height: f64) -> Self {
        self.row_defs.push(GridSize::Fixed(height));
        self
    }

    /// Add a flexible row
    pub fn add_flex_row(mut self, flex: f64) -> Self {
        self.row_defs.push(GridSize::Flex(flex));
        self
    }

    /// Add an auto-sized row
    pub fn add_auto_row(mut self) -> Self {
        self.row_defs.push(GridSize::Auto);
        self
    }

    /// Add a column with fixed size
    pub fn add_column(mut self, width: f64) -> Self {
        self.col_defs.push(GridSize::Fixed(width));
        self
    }

    /// Add a flexible column
    pub fn add_flex_column(mut self, flex: f64) -> Self {
        self.col_defs.push(GridSize::Flex(flex));
        self
    }

    /// Add an auto-sized column
    pub fn add_auto_column(mut self) -> Self {
        self.col_defs.push(GridSize::Auto);
        self
    }

    /// Set row gap
    pub fn with_row_gap(mut self, gap: f64) -> Self {
        self.row_gap = gap;
        self
    }

    /// Set column gap
    pub fn with_col_gap(mut self, gap: f64) -> Self {
        self.col_gap = gap;
        self
    }

    /// Set both row and column gaps
    pub fn with_gap(mut self, gap: f64) -> Self {
        self.row_gap = gap;
        self.col_gap = gap;
        self
    }

    /// Add a child element at the specified position
    pub fn with_child_at(
        mut self,
        child: impl Into<Element>,
        row: u32,
        column: u32,
        rowspan: u32,
        colspan: u32,
    ) -> Self {
        self.children
            .push((child.into(), row, column, rowspan, colspan));
        self
    }

    /// Add a child that spans a single cell
    pub fn with_child_at_pos(self, child: impl Into<Element>, row: u32, column: u32) -> Self {
        self.with_child_at(child, row, column, 1, 1)
    }

    /// Set style
    pub fn with_style(mut self, style: Style) -> Self {
        self.style = Some(style);
        self
    }

    /// Set the number of columns in the grid
    pub fn with_cols(mut self, columns: i32) -> Self {
        self.attributes.push(Attribute::String(
            "grid-template-columns".to_string(),
            format!("repeat({}, 1fr)", columns),
            "".to_string()
        ));
        self
    }
}

impl From<GridContainer> for Element {
    fn from(grid: GridContainer) -> Self {
        let mut element = Element::new("gridContainer");

        // Add row definitions
        let row_defs = grid
            .row_defs
            .iter()
            .map(|size| match size {
                GridSize::Fixed(value) => format!("{}px", value),
                GridSize::Flex(value) => format!("{}fr", value),
                GridSize::Auto => "auto".to_string(),
            })
            .collect::<Vec<String>>()
            .join(" ");

        element =
            element.with_attribute(Attribute::String("gridTemplateRows".to_string(), row_defs, "".to_string()));

        // Add column definitions
        let col_defs = grid
            .col_defs
            .iter()
            .map(|size| match size {
                GridSize::Fixed(value) => format!("{}px", value),
                GridSize::Flex(value) => format!("{}fr", value),
                GridSize::Auto => "auto".to_string(),
            })
            .collect::<Vec<String>>()
            .join(" ");

        element = element.with_attribute(Attribute::String(
            "gridTemplateColumns".to_string(),
            col_defs,
            "".to_string()
        ));

        // Add gaps
        element = element.with_attribute(Attribute::Number("rowGap".to_string(), grid.row_gap, "".to_string()));
        element = element.with_attribute(Attribute::Number("columnGap".to_string(), grid.col_gap, "".to_string()));

        // Add children with their positions
        for (child, row, column, rowspan, colspan) in grid.children {
            let mut positioned_child = child;

            positioned_child = positioned_child
                .with_attribute(Attribute::Number("gridRow".to_string(), row as f64, "".to_string()))
                .with_attribute(Attribute::Number("gridColumn".to_string(), column as f64, "".to_string()))
                .with_attribute(Attribute::Number("gridRowSpan".to_string(), rowspan as f64, "".to_string()))
                .with_attribute(Attribute::Number(
                    "gridColumnSpan".to_string(),
                    colspan as f64,
                    "".to_string()
                ));

            element = element.with_child(positioned_child);
        }

        // Add style if present
        if let Some(style) = grid.style {
            element = element.with_attribute(Attribute::Style(style, "".to_string()));
        }

        element
    }
}

impl Component for GridContainer {
    fn build(self) -> Element {
        self.into()
    }
}

/// A list view component for displaying a collection of items
pub struct ListView {
    /// Items in the list
    pub items: Vec<Element>,
    /// Direction of the list (vertical or horizontal)
    pub direction: ListDirection,
    /// Whether the list is scrollable
    pub scrollable: bool,
    /// Height of the list container
    pub height: Option<Dimension>,
    /// Width of the list container
    pub width: Option<Dimension>,
    /// Gap between items
    pub item_gap: Option<f32>,
    /// Padding inside the list container
    pub padding: Option<Spacing>,
    /// Style for the list container
    pub style: Option<StyleProperties>,
}

/// Direction of the list view
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListDirection {
    /// Vertical list (items stack top to bottom)
    Vertical,
    /// Horizontal list (items stack left to right)
    Horizontal,
}

impl Default for ListDirection {
    fn default() -> Self {
        ListDirection::Vertical
    }
}

impl ListView {
    /// Create a new vertical list view
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            direction: ListDirection::Vertical,
            scrollable: false,
            height: None,
            width: None,
            item_gap: None,
            padding: None,
            style: None,
        }
    }

    /// Set the direction to horizontal
    pub fn horizontal(mut self) -> Self {
        self.direction = ListDirection::Horizontal;
        self
    }

    /// Set whether the list is scrollable
    pub fn scrollable(mut self, value: bool) -> Self {
        self.scrollable = value;
        self
    }

    /// Add an item to the list
    pub fn add_item(&mut self, item: impl Into<Element>) {
        self.items.push(item.into());
    }

    /// Add an item to the list (fluent API)
    pub fn with_item(mut self, item: impl Into<Element>) -> Self {
        self.items.push(item.into());
        self
    }

    /// Add multiple items to the list
    pub fn with_items<T: Into<Element>>(mut self, items: Vec<T>) -> Self {
        for item in items {
            self.items.push(item.into());
        }
        self
    }

    /// Set the height of the list container
    pub fn with_height(mut self, height: impl Into<Dimension>) -> Self {
        self.height = Some(height.into());
        self
    }

    /// Set the width of the list container
    pub fn with_width(mut self, width: impl Into<Dimension>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Set the gap between items
    pub fn with_item_gap(mut self, gap: f32) -> Self {
        self.item_gap = Some(gap);
        self
    }

    /// Set the padding inside the list container
    pub fn with_padding(mut self, padding: impl Into<Spacing>) -> Self {
        self.padding = Some(padding.into());
        self
    }

    /// Set the style for the list container
    pub fn with_style(mut self, style: StyleProperties) -> Self {
        self.style = Some(style);
        self
    }

    /// Create a new horizontal list view (static method)
    pub fn new_horizontal() -> Self {
        Self {
            items: Vec::new(),
            direction: ListDirection::Horizontal,
            scrollable: false,
            height: None,
            width: None,
            item_gap: None,
            padding: None,
            style: None,
        }
    }
}

impl Component for ListView {
    fn build(self) -> Element {
        self.into()
    }
}

impl From<ListView> for Element {
    fn from(list_view: ListView) -> Self {
        // Determine the flex direction based on list direction
        let direction = match list_view.direction {
            ListDirection::Vertical => FlexDirection::Column,
            ListDirection::Horizontal => FlexDirection::Row,
        };

        // Create a layout for the list
        let mut layout = Layout::new().direction(direction);
        
        // Apply gap if specified
        if let Some(gap) = list_view.item_gap {
            layout = layout.gap(gap.into());
        }

        // Create a container for the list
        let mut container = if list_view.scrollable {
            // If scrollable, wrap in a scroll container
            Element::new("scrollable-container")
        } else {
            Element::new("container")
        };

        // Add layout
        container = container.with_attribute(Attribute::Layout(layout, "".to_string()));

        // Add dimensions if specified
        if let Some(height) = list_view.height {
            container = container.with_attribute(Attribute::Dimension("height".to_string(), height.to_pixels().into(), "".to_string()));
        }
        
        if let Some(width) = list_view.width {
            container = container.with_attribute(Attribute::Dimension("width".to_string(), width.to_pixels().into(), "".to_string()));
        }

        // Add padding if specified
        if let Some(padding) = list_view.padding {
            container = container.with_attribute(Attribute::Spacing("padding".to_string(), padding.to_pixels().into(), "".to_string()));
        }

        // Add all items as children
        for item in list_view.items {
            container = container.with_child(item);
        }

        // Add style if specified
        if let Some(style) = list_view.style {
            // Convert StyleProperties to Style
            let style_obj = Style::new();  // This needs proper conversion
            container = container.with_attribute(Attribute::Style(style_obj, "".to_string()));
        }

        container
    }
}

/// Modal dialog component
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Modal {
    pub attributes: Vec<Attribute>,
    pub title: String,
    pub content: Vec<Element>, // Should be Vec<Element> to match From impl
    pub is_open: bool,
    pub events: Option<Vec<Event>>, // Make Option
    // Add width/height fields if they are part of Modal state
    pub width: Option<Dimension>,
    pub height: Option<Dimension>,
}

impl Modal {
    /// Create a new modal
    pub fn new(title: impl Into<String>, content: Vec<Element>) -> Self {
        Self {
            title: title.into(),
            content,
            ..Default::default()
        }
    }

    /// Set whether the modal is open
    pub fn with_is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    /// Add content to the modal
    pub fn with_content(mut self, content: impl Into<Element>) -> Self {
        self.content.push(content.into());
        self
    }

    /// Add multiple content elements to the modal
    pub fn with_contents(mut self, content: Vec<Element>) -> Self {
        self.content.extend(content);
        self
    }

    /// Set the width of the modal
    pub fn with_width(mut self, width: impl Into<Dimension>) -> Self {
        let dim = width.into();
        self.width = Some(dim);
        self.attributes.push(Attribute::Style(
            Style::new().width_dim(dim),
            "width".to_string(),
        )); // Example
        self
    }

    /// Set the height of the modal
    pub fn with_height(mut self, height: impl Into<Dimension>) -> Self {
        let dim = height.into();
        self.height = Some(dim);
        self.attributes.push(Attribute::Style(
            Style::new().height_dim(dim),
            "height".to_string(),
        )); // Example
        self
    }

    /// Set the background color of the modal
    pub fn with_bg_color(mut self, color: impl Into<Color>) -> Self {
        self.attributes.push(Attribute::String(
            "background-color".to_string(),
            color.into().to_string(),
            "backgroundColor".to_string(),
        ));
        self
    }

    /// Set the on close event handler
    pub fn with_on_close(
        mut self,
        event_id: impl Into<String>,
        params: Option<Vec<(String, String)>>,
    ) -> Self {
        let event_id = event_id.into();
        let mut event_params = HashMap::new();

        if let Some(params) = params {
            for (key, value) in params {
                event_params.insert(key, value);
            }
        }

        self.events = Some(vec![Event {
            name: "close".to_string(),
            event_id,
            params: event_params,
        }]);

        self
    }

    /// Set additional style properties
    pub fn with_style(mut self, style: impl Into<StyleProperties>) -> Self {
        let style_props = style.into();
        let style: Style = Style::from(style_props);
        self.attributes.push(Attribute::Style(style, "".to_string()));
        self
    }

    /// Set whether clicking outside the modal should close it
    pub fn with_close_on_outside_click(mut self, enabled: bool) -> Self {
        self.attributes.push(Attribute::Boolean("closeOnOutsideClick".to_string(), enabled, "".to_string()));
        self
    }
}

impl Component for Modal {
    fn build(self) -> Element {
        self.into()
    }
}

impl From<Modal> for Element {
    fn from(modal: Modal) -> Self {
        // Create a modal container
        let mut element = Element::Modal {
            attributes: modal.attributes,
            title: modal.title,
            content: modal.content,
            is_open: modal.is_open,
            events: modal.events.unwrap_or_default(),
        };

        // Add dimensions if they are available
        if let Some(width) = modal.width {
            // We need to access the attributes field of the Modal variant
            match &mut element {
                Element::Modal { attributes, .. } => {
                    attributes.push(Attribute::Dimension("width".to_string(), width.to_pixels().into(), "".to_string()));
                }
                _ => {} // This should never happen
            }
        }

        if let Some(height) = modal.height {
            match &mut element {
                Element::Modal { attributes, .. } => {
                    attributes.push(Attribute::Dimension("height".to_string(), height.to_pixels().into(), "".to_string()));
                }
                _ => {} // This should never happen
            }
        }

        element
    }
}

/// Helper function to create a flex container (vertical by default)
pub fn flex_container() -> Container {
    Container::new()
}

/// Tab container component
#[derive(Debug, Clone, Default)]
pub struct TabContainer {
    /// Tab items (label, content) pairs
    pub tabs: Vec<(String, Element)>,
    /// Currently active tab index
    pub active_tab: usize,
    /// Style for the tab container
    pub style: Option<StyleProperties>,
    /// Width of the tab container
    pub width: Option<Dimension>,
    /// Height of the tab container
    pub height: Option<Dimension>,
    /// Event for tab change
    pub on_tab_change: Option<Event>,
    /// Event for keyboard navigation
    pub on_key_navigation: Option<Event>,
    /// Additional attributes
    pub attributes: Vec<Attribute>,
}

impl Default for TabContainer {
    fn default() -> Self {
        Self {
            tabs: Vec::new(),
            active_tab: 0,
            style: None,
            width: None,
            height: None,
            on_tab_change: None,
            on_key_navigation: None,
            attributes: Vec::new(),
        }
    }
}

impl TabContainer {
    /// Create a new tab container
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a tab to the container
    pub fn add_tab(&mut self, label: impl Into<String>, content: impl Into<Element>) {
        self.tabs.push((label.into(), content.into()));
    }

    /// Add a tab to the container (builder pattern)
    pub fn with_tab(mut self, label: impl Into<String>, content: impl Into<Element>) -> Self {
        self.add_tab(label, content);
        self
    }

    /// Set the active tab index
    pub fn with_active_tab(mut self, index: usize) -> Self {
        self.active_tab = index;
        self
    }

    /// Set the style for the tab container
    pub fn with_style(mut self, style: impl Into<StyleProperties>) -> Self {
        self.style = Some(style.into());
        self
    }

    /// Set the width of the tab container
    pub fn with_width(mut self, width: impl Into<Dimension>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Set the height of the tab container
    pub fn with_height(mut self, height: impl Into<Dimension>) -> Self {
        self.height = Some(height.into());
        self
    }

    /// Set the event handler for tab change
    pub fn with_on_tab_change(
        mut self,
        event_id: impl Into<String>,
        params: Option<Vec<(String, String)>>,
    ) -> Self {
        let event_id = event_id.into();
        let mut event_params = std::collections::HashMap::new();

        if let Some(params) = params {
            for (key, value) in params {
                event_params.insert(key, value);
            }
        }

        self.on_tab_change = Some(Event {
            name: "tabchange".to_string(),
            event_id,
            params: event_params,
        });

        self
    }
    
    /// Set the event handler for keyboard navigation
    pub fn with_keyboard_navigation(
        mut self,
        event_id: impl Into<String>,
        params: Option<Vec<(String, String)>>,
    ) -> Self {
        let event_id = event_id.into();
        let mut event_params = std::collections::HashMap::new();

        if let Some(params) = params {
            for (key, value) in params {
                event_params.insert(key, value);
            }
        }

        // Add keyboard attribute
        self.attributes.push(Attribute::String(
            "data-keyboard-nav".to_string(),
            "true".to_string(),
            "".to_string(),
        ));

        self.on_key_navigation = Some(Event {
            name: "keydown".to_string(),
            event_id,
            params: event_params,
        });

        self
    }
}

impl Component for TabContainer {
    fn build(self) -> Element {
        self.into()
    }
}

impl From<TabContainer> for Element {
    fn from(tabs: TabContainer) -> Self {
        // Create the main container
        let mut container = Container::new()
            .with_style(
                Style::new()
                    .flex_direction(FlexDirection::Column)
                    .width_dim(tabs.width.unwrap_or(Dimension::Percent(100.0)))
                    .height_dim(tabs.height.unwrap_or(Dimension::Auto))
            );

        // Add any custom styles
        if let Some(style) = tabs.style {
            container = container.with_style(style);
        }

        // Add any attributes including keyboard navigation
        for attr in tabs.attributes.clone() {
            container = container.with_attribute(attr);
        }
        
        // Add keyboard navigation event if specified
        if let Some(key_event) = tabs.on_key_navigation {
            container = container.with_event(key_event);
            // Add tabindex attribute to make the container focusable
            container = container.with_attribute(Attribute::String(
                "tabindex".to_string(),
                "0".to_string(),
                "".to_string(),
            ));
        }

        // Create tab headers
        let mut tab_headers = Container::new()
            .with_style(
                Style::new()
                    .flex_direction(FlexDirection::Row)
                    .border_bottom(1.0, Color::rgba(0.8, 0.8, 0.8, 1.0))
            )
            .with_attribute(Attribute::String(
                "role".to_string(),
                "tablist".to_string(),
                "".to_string(),
            ));

        // Create tab content container
        let mut content_container = Container::new()
            .with_style(
                Style::new()
                    .padding(10.0)
                    .flex_grow(1.0)
            );

        // Add each tab
        for (index, (label, content)) in tabs.tabs.into_iter().enumerate() {
            let is_active = index == tabs.active_tab;
            
            // Create tab header
            let tab_header = Container::new()
                .with_style(
                    Style::new()
                        .padding(10.0)
                        .background_color(if is_active {
                            Color::rgba(1.0, 1.0, 1.0, 1.0)
                        } else {
                            Color::rgba(0.9, 0.9, 0.9, 1.0)
                        })
                        .border_bottom(if is_active { 2.0 } else { 0.0 }, Color::rgba(0.4, 0.6, 1.0, 1.0))
                )
                .with_child(Text::new(label.clone()))
                .with_attribute(Attribute::String(
                    "role".to_string(),
                    "tab".to_string(),
                    "".to_string(),
                ))
                .with_attribute(Attribute::String(
                    "aria-selected".to_string(),
                    if is_active { "true" } else { "false" }.to_string(),
                    "".to_string(),
                ))
                .with_attribute(Attribute::String(
                    "id".to_string(),
                    format!("tab-{}", index),
                    "".to_string(),
                ))
                .with_attribute(Attribute::String(
                    "aria-controls".to_string(),
                    format!("panel-{}", index),
                    "".to_string(),
                ))
                .with_attribute(Attribute::String(
                    "tabindex".to_string(),
                    if is_active { "0" } else { "-1" }.to_string(),
                    "".to_string(),
                ));

            // Add event for tab switching if provided
            if let Some(ref event) = tabs.on_tab_change {
                let mut tab_event = event.clone();
                tab_event.params.insert("tabIndex".to_string(), index.to_string());
                tab_event.params.insert("tabLabel".to_string(), label);
                tab_headers = tab_headers.with_child(
                    Container::new()
                        .with_child(tab_header)
                        .with_event(tab_event)
                );
            } else {
                tab_headers = tab_headers.with_child(tab_header);
            }

            // Create tab panel with accessibility attributes
            let panel = Container::new()
                .with_child(content)
                .with_attribute(Attribute::String(
                    "role".to_string(),
                    "tabpanel".to_string(),
                    "".to_string(),
                ))
                .with_attribute(Attribute::String(
                    "id".to_string(),
                    format!("panel-{}", index),
                    "".to_string(),
                ))
                .with_attribute(Attribute::String(
                    "aria-labelledby".to_string(),
                    format!("tab-{}", index),
                    "".to_string(),
                ))
                .with_attribute(Attribute::String(
                    "tabindex".to_string(),
                    "0".to_string(),
                    "".to_string(),
                ))
                .with_style(
                    if !is_active {
                        Style::new().display("none")
                    } else {
                        Style::new()
                    }
                );

            // Add to content container
            content_container = content_container.with_child(panel);
        }

        // Assemble the final container
        container = container
            .with_child(tab_headers)
            .with_child(content_container);

        container.into()
    }
}

/// Accordion component
#[derive(Debug, Clone, Default)]
pub struct Accordion {
    /// Accordion items (label, content, is_expanded) tuples
    pub items: Vec<(String, Element, bool)>,
    /// Whether multiple items can be expanded at once
    pub allow_multiple: bool,
    /// Style for the accordion
    pub style: Option<StyleProperties>,
    /// Width of the accordion
    pub width: Option<Dimension>,
    /// Event for item expansion/collapse
    pub on_toggle: Option<Event>,
    /// Event for keyboard navigation
    pub on_key_navigation: Option<Event>,
    /// Additional attributes
    pub attributes: Vec<Attribute>,
    /// Custom animation duration in milliseconds
    pub animation_duration: Option<u32>,
}

impl Accordion {
    /// Create a new accordion
    pub fn new() -> Self {
        Self::default()
    }

    /// Add an item to the accordion
    pub fn add_item(&mut self, label: impl Into<String>, content: impl Into<Element>, expanded: bool) {
        self.items.push((label.into(), content.into(), expanded));
    }

    /// Add an item to the accordion (builder pattern)
    pub fn with_item(mut self, label: impl Into<String>, content: impl Into<Element>, expanded: bool) -> Self {
        self.items.push((label.into(), content.into(), expanded));
        self
    }

    /// Set whether multiple items can be expanded at once
    pub fn with_allow_multiple(mut self, allow: bool) -> Self {
        self.allow_multiple = allow;
        self
    }

    /// Set the style for the accordion
    pub fn with_style(mut self, style: impl Into<StyleProperties>) -> Self {
        self.style = Some(style.into());
        self
    }

    /// Set the width of the accordion
    pub fn with_width(mut self, width: impl Into<Dimension>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Set the animation duration in milliseconds
    pub fn with_animation_duration(mut self, duration: u32) -> Self {
        self.animation_duration = Some(duration);
        self
    }

    /// Set the event handler for item toggle
    pub fn with_on_toggle(
        mut self,
        event_id: impl Into<String>,
        params: Option<Vec<(String, String)>>,
    ) -> Self {
        let event_id = event_id.into();
        let mut event_params = std::collections::HashMap::new();

        if let Some(params) = params {
            for (key, value) in params {
                event_params.insert(key, value);
            }
        }

        self.on_toggle = Some(Event {
            name: "toggle".to_string(),
            event_id,
            params: event_params,
        });

        self
    }
    
    /// Set the event handler for keyboard navigation
    pub fn with_keyboard_navigation(
        mut self,
        event_id: impl Into<String>,
        params: Option<Vec<(String, String)>>,
    ) -> Self {
        let event_id = event_id.into();
        let mut event_params = std::collections::HashMap::new();

        if let Some(params) = params {
            for (key, value) in params {
                event_params.insert(key, value);
            }
        }

        // Add keyboard attribute
        self.attributes.push(Attribute::String(
            "data-keyboard-nav".to_string(),
            "true".to_string(),
            "".to_string(),
        ));

        self.on_key_navigation = Some(Event {
            name: "keydown".to_string(),
            event_id,
            params: event_params,
        });

        self
    }
}

impl Component for Accordion {
    fn build(self) -> Element {
        self.into()
    }
}

impl From<Accordion> for Element {
    fn from(accordion: Accordion) -> Self {
        // Create the main container
        let mut container = Container::new()
            .with_style(
                Style::new()
                    .flex_direction(FlexDirection::Column)
                    .width_dim(accordion.width.unwrap_or(Dimension::Percent(100.0)))
                    .border(1.0, Color::rgba(0.8, 0.8, 0.8, 1.0))
                    .border_radius(4.0)
            );

        // Add any custom styles
        if let Some(style) = accordion.style {
            container = container.with_style(style);
        }
        
        // Add attributes to container
        for attr in accordion.attributes.clone() {
            container = container.with_attribute(attr);
        }
        
        // Add allow_multiple data attribute
        container = container.with_attribute(Attribute::String(
            "data-allow-multiple".to_string(),
            accordion.allow_multiple.to_string(),
            "".to_string(),
        ));
        
        // Add animation duration if specified
        if let Some(duration) = accordion.animation_duration {
            container = container.with_attribute(Attribute::String(
                "data-animation-duration".to_string(),
                duration.to_string(),
                "".to_string(),
            ));
        }
        
        // Add keyboard navigation event if specified
        if let Some(key_event) = accordion.on_key_navigation {
            container = container.with_event(key_event);
        }
        
        // Add ARIA attributes
        container = container.with_attribute(Attribute::String(
            "role".to_string(),
            "presentation".to_string(),
            "".to_string(),
        ));

        // Add each accordion item
        for (index, (label, content, is_expanded)) in accordion.items.into_iter().enumerate() {
            // Create item container
            let mut item_container = Container::new()
                .with_style(
                    Style::new()
                        .border_bottom(if index > 0 { 1.0 } else { 0.0 }, Color::rgba(0.8, 0.8, 0.8, 0.5))
                        .flex_direction(FlexDirection::Column)
                )
                .with_attribute(Attribute::String(
                    "data-index".to_string(),
                    index.to_string(),
                    "".to_string(),
                ));
            
            // Create header
            let header = Container::new()
                .with_style(
                    Style::new()
                        .padding(10.0)
                        .background_color(Color::rgba(0.95, 0.95, 0.95, 1.0))
                        .cursor("pointer")
                )
                .with_attribute(Attribute::String(
                    "role".to_string(),
                    "button".to_string(), 
                    "".to_string(),
                ))
                .with_attribute(Attribute::String(
                    "aria-expanded".to_string(),
                    is_expanded.to_string(),
                    "".to_string(),
                ))
                .with_attribute(Attribute::String(
                    "aria-controls".to_string(),
                    format!("accordion-content-{}", index),
                    "".to_string(),
                ))
                .with_attribute(Attribute::String(
                    "id".to_string(),
                    format!("accordion-header-{}", index),
                    "".to_string(),
                ))
                .with_attribute(Attribute::String(
                    "tabindex".to_string(),
                    "0".to_string(),
                    "".to_string(),
                ))
                .with_child(
                    Container::new()
                        .with_style(
                            Style::new()
                                .flex_direction(FlexDirection::Row)
                                .align_items(AlignItems::Center)
                                .justify_content(JustifyContent::SpaceBetween)
                        )
                        .with_child(Text::new(label))
                        .with_child(
                            Text::new(if is_expanded { "▼" } else { "▶" })
                                .with_style(Style::new().font_size(12.0))
                                .with_attribute(Attribute::String(
                                    "aria-hidden".to_string(),
                                    "true".to_string(),
                                    "".to_string(),
                                ))
                        )
                );

            // Add event for toggling if provided
            let mut header_container = Container::new().with_child(header);
            if let Some(ref event) = accordion.on_toggle {
                let mut toggle_event = event.clone();
                toggle_event.params.insert("sectionIndex".to_string(), index.to_string());
                toggle_event.params.insert("isExpanded".to_string(), (!is_expanded).to_string());
                header_container = header_container.with_event(toggle_event);
            }

            // Create content container with accessibility attributes
            let content_container = Container::new()
                .with_style(
                    Style::new()
                        .padding(if is_expanded { 10.0 } else { 0.0 })
                        .background_color(Color::rgba(1.0, 1.0, 1.0, 1.0))
                        .max_height(if is_expanded { Dimension::None } else { Dimension::Pixels(0.0) })
                        .overflow("hidden")
                        .transition(format!("max-height {}ms, padding {}ms", 
                            accordion.animation_duration.unwrap_or(300),
                            accordion.animation_duration.unwrap_or(300)
                        ))
                )
                .with_attribute(Attribute::String(
                    "role".to_string(),
                    "region".to_string(),
                    "".to_string(),
                ))
                .with_attribute(Attribute::String(
                    "id".to_string(),
                    format!("accordion-content-{}", index),
                    "".to_string(),
                ))
                .with_attribute(Attribute::String(
                    "aria-labelledby".to_string(),
                    format!("accordion-header-{}", index),
                    "".to_string(),
                ))
                .with_attribute(Attribute::String(
                    "aria-hidden".to_string(),
                    (!is_expanded).to_string(),
                    "".to_string(),
                ))
                .with_child(content);

            // Add header and content to the item container
            item_container = item_container
                .with_child(header_container)
                .with_child(content_container);

            // Add item to main container
            container = container
                .with_child(item_container);
        }

        container.into()
    }
}

// AnimatedButton コンポーネントを追加
pub mod components;
pub use components::animated_button::{AnimatedButton, AnimatedButtonOptions, AnimationPreset};

/// ScrollArea component with custom scrollbar
#[derive(Debug, Clone)]
pub struct ScrollArea {
    /// Child content to make scrollable
    pub content: Element,
    /// Width of the scroll area
    pub width: Option<Dimension>,
    /// Height of the scroll area
    pub height: Option<Dimension>,
    /// Whether to show the scrollbar
    pub show_scrollbar: bool,
    /// Scrollbar width in pixels
    pub scrollbar_width: f64,
    /// Scrollbar color
    pub scrollbar_color: Color,
    /// Scrollbar thumb color
    pub scrollbar_thumb_color: Color,
    /// Scrollbar corner radius
    pub scrollbar_radius: f64,
    /// Orientation of the scroll (vertical, horizontal, or both)
    pub orientation: ScrollOrientation,
    /// Style for the scroll area
    pub style: Option<StyleProperties>,
    /// Event for scroll
    pub on_scroll: Option<Event>,
    /// Additional attributes
    pub attributes: Vec<Attribute>,
}

/// Scroll orientation options
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ScrollOrientation {
    /// Vertical scrolling only
    Vertical,
    /// Horizontal scrolling only
    Horizontal,
    /// Both vertical and horizontal scrolling
    Both,
}

impl Default for ScrollArea {
    fn default() -> Self {
        Self {
            content: Element::default(),
            width: None,
            height: None,
            show_scrollbar: true,
            scrollbar_width: 8.0,
            scrollbar_color: Color::rgba(0.8, 0.8, 0.8, 0.2),
            scrollbar_thumb_color: Color::rgba(0.5, 0.5, 0.5, 0.6),
            scrollbar_radius: 4.0,
            orientation: ScrollOrientation::Vertical,
            style: None,
            on_scroll: None,
            attributes: Vec::new(),
        }
    }
}

impl ScrollArea {
    /// Create a new scroll area
    pub fn new(content: impl Into<Element>) -> Self {
        Self {
            content: content.into(),
            ..Default::default()
        }
    }

    /// Set the width of the scroll area
    pub fn with_width(mut self, width: impl Into<Dimension>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Set the height of the scroll area
    pub fn with_height(mut self, height: impl Into<Dimension>) -> Self {
        self.height = Some(height.into());
        self
    }

    /// Set whether to show the scrollbar
    pub fn with_show_scrollbar(mut self, show: bool) -> Self {
        self.show_scrollbar = show;
        self
    }

    /// Set the scrollbar width
    pub fn with_scrollbar_width(mut self, width: f64) -> Self {
        self.scrollbar_width = width;
        self
    }

    /// Set the scrollbar color
    pub fn with_scrollbar_color(mut self, color: impl Into<Color>) -> Self {
        self.scrollbar_color = color.into();
        self
    }

    /// Set the scrollbar thumb color
    pub fn with_scrollbar_thumb_color(mut self, color: impl Into<Color>) -> Self {
        self.scrollbar_thumb_color = color.into();
        self
    }

    /// Set the scrollbar corner radius
    pub fn with_scrollbar_radius(mut self, radius: f64) -> Self {
        self.scrollbar_radius = radius;
        self
    }

    /// Set the scroll orientation
    pub fn with_orientation(mut self, orientation: ScrollOrientation) -> Self {
        self.orientation = orientation;
        self
    }
    
    /// Set to vertical orientation (convenience method)
    pub fn vertical(mut self) -> Self {
        self.orientation = ScrollOrientation::Vertical;
        self
    }
    
    /// Set to horizontal orientation (convenience method)
    pub fn horizontal(mut self) -> Self {
        self.orientation = ScrollOrientation::Horizontal;
        self
    }
    
    /// Set to both orientations (convenience method)
    pub fn both(mut self) -> Self {
        self.orientation = ScrollOrientation::Both;
        self
    }

    /// Set the style for the scroll area
    pub fn with_style(mut self, style: impl Into<StyleProperties>) -> Self {
        self.style = Some(style.into());
        self
    }

    /// Set the event handler for scroll
    pub fn with_on_scroll(
        mut self,
        event_id: impl Into<String>,
        params: Option<Vec<(String, String)>>,
    ) -> Self {
        let event_id = event_id.into();
        let mut event_params = std::collections::HashMap::new();

        if let Some(params) = params {
            for (key, value) in params {
                event_params.insert(key, value);
            }
        }

        self.on_scroll = Some(Event {
            name: "scroll".to_string(),
            event_id,
            params: event_params,
        });

        self
    }
    
    /// Add an attribute to the scroll area
    pub fn with_attribute(mut self, attribute: Attribute) -> Self {
        self.attributes.push(attribute);
        self
    }
}

impl Component for ScrollArea {
    fn build(self) -> Element {
        self.into()
    }
}

impl From<ScrollArea> for Element {
    fn from(scroll_area: ScrollArea) -> Self {
        // Determine overflow style based on orientation
        let overflow = match scroll_area.orientation {
            ScrollOrientation::Vertical => "auto hidden",
            ScrollOrientation::Horizontal => "hidden auto",
            ScrollOrientation::Both => "auto",
        };

        // Create main container
        let mut container = Container::new()
            .with_style(
                Style::new()
                    .position("relative")
                    .width_dim(scroll_area.width.unwrap_or(Dimension::Percent(100.0)))
                    .height_dim(scroll_area.height.unwrap_or(Dimension::Percent(100.0)))
                    .overflow_custom(overflow)
            );

        // Add custom scrollbar styles
        if scroll_area.show_scrollbar {
            let scrollbar_styles = StyleProperties::new()
                // Webkit scrollbar styles
                .with_attr("::-webkit-scrollbar", &format!("width: {}px; height: {}px;", 
                    scroll_area.scrollbar_width, scroll_area.scrollbar_width))
                .with_attr("::-webkit-scrollbar-track", &format!("background: {}; border-radius: {}px;",
                    scroll_area.scrollbar_color.to_css_string(),
                    scroll_area.scrollbar_radius))
                .with_attr("::-webkit-scrollbar-thumb", &format!("background: {}; border-radius: {}px;",
                    scroll_area.scrollbar_thumb_color.to_css_string(),
                    scroll_area.scrollbar_radius))
                .with_attr("::-webkit-scrollbar-corner", &format!("background: {};",
                    scroll_area.scrollbar_color.to_css_string()));
                    
            container = container.with_style(scrollbar_styles);
        }

        // Add any custom styles
        if let Some(style) = scroll_area.style {
            container = container.with_style(style);
        }

        // Add attributes
        for attr in scroll_area.attributes {
            container = container.with_attribute(attr);
        }

        // Add scroll event if provided
        if let Some(scroll_event) = scroll_area.on_scroll {
            container = container.with_event(scroll_event);
        }

        // Add accessibility attributes
        container = container
            .with_attribute(Attribute::String(
                "role".to_string(),
                "scrollbox".to_string(),
                "".to_string(),
            ))
            .with_attribute(Attribute::String(
                "tabindex".to_string(),
                "0".to_string(),
                "".to_string(),
            ));

        // Add content
        container = container.with_child(scroll_area.content);

        container.into()
    }
}

/// Tooltip component
#[derive(Debug, Clone)]
pub struct Tooltip {
    /// Content to show tooltip for
    pub content: Element,
    /// Tooltip text
    pub text: String,
    /// Position of the tooltip
    pub position: TooltipPosition,
    /// Width of the tooltip
    pub width: Option<Dimension>,
    /// Delay before showing tooltip (in milliseconds)
    pub show_delay: u32,
    /// Delay before hiding tooltip (in milliseconds)
    pub hide_delay: u32,
    /// Style for the tooltip
    pub style: Option<StyleProperties>,
    /// Additional attributes
    pub attributes: Vec<Attribute>,
}

/// Tooltip position options
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TooltipPosition {
    /// Above the element
    Top,
    /// Below the element
    Bottom,
    /// To the left of the element
    Left,
    /// To the right of the element
    Right,
}

impl Default for Tooltip {
    fn default() -> Self {
        Self {
            content: Element::default(),
            text: String::new(),
            position: TooltipPosition::Top,
            width: None,
            show_delay: 300,
            hide_delay: 100,
            style: None,
            attributes: Vec::new(),
        }
    }
}

impl Tooltip {
    /// Create a new tooltip
    pub fn new(content: impl Into<Element>, text: impl Into<String>) -> Self {
        Self {
            content: content.into(),
            text: text.into(),
            ..Default::default()
        }
    }

    /// Set the position of the tooltip
    pub fn with_position(mut self, position: TooltipPosition) -> Self {
        self.position = position;
        self
    }
    
    /// Set position to top (convenience method)
    pub fn top(mut self) -> Self {
        self.position = TooltipPosition::Top;
        self
    }
    
    /// Set position to bottom (convenience method)
    pub fn bottom(mut self) -> Self {
        self.position = TooltipPosition::Bottom;
        self
    }
    
    /// Set position to left (convenience method)
    pub fn left(mut self) -> Self {
        self.position = TooltipPosition::Left;
        self
    }
    
    /// Set position to right (convenience method)
    pub fn right(mut self) -> Self {
        self.position = TooltipPosition::Right;
        self
    }

    /// Set the width of the tooltip
    pub fn with_width(mut self, width: impl Into<Dimension>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Set the delay before showing tooltip
    pub fn with_show_delay(mut self, delay: u32) -> Self {
        self.show_delay = delay;
        self
    }

    /// Set the delay before hiding tooltip
    pub fn with_hide_delay(mut self, delay: u32) -> Self {
        self.hide_delay = delay;
        self
    }

    /// Set the style for the tooltip
    pub fn with_style(mut self, style: impl Into<StyleProperties>) -> Self {
        self.style = Some(style.into());
        self
    }
    
    /// Add an attribute to the tooltip
    pub fn with_attribute(mut self, attribute: Attribute) -> Self {
        self.attributes.push(attribute);
        self
    }
}

impl Component for Tooltip {
    fn build(self) -> Element {
        self.into()
    }
}

impl From<Tooltip> for Element {
    fn from(tooltip: Tooltip) -> Self {
        // Position class based on tooltip position
        let position_class = match tooltip.position {
            TooltipPosition::Top => "tooltip-top",
            TooltipPosition::Bottom => "tooltip-bottom",
            TooltipPosition::Left => "tooltip-left",
            TooltipPosition::Right => "tooltip-right",
        };

        // Create tooltip container
        let mut container = Container::new()
            .with_style(
                Style::new()
                    .position("relative")
                    .display("inline-block")
            );

        // Add any attributes
        for attr in tooltip.attributes {
            container = container.with_attribute(attr);
        }

        // Add data attributes
        container = container
            .with_attribute(Attribute::String(
                "data-tooltip-position".to_string(),
                position_class.to_string(),
                "".to_string(),
            ))
            .with_attribute(Attribute::String(
                "data-tooltip-show-delay".to_string(),
                tooltip.show_delay.to_string(),
                "".to_string(),
            ))
            .with_attribute(Attribute::String(
                "data-tooltip-hide-delay".to_string(),
                tooltip.hide_delay.to_string(),
                "".to_string(),
            ));

        // Create tooltip content element
        let tooltip_element = Container::new()
            .with_style(
                Style::new()
                    .position("absolute")
                    .background_color(Color::rgba(0.1, 0.1, 0.1, 0.9))
                    .foreground_color(Color::rgba(1.0, 1.0, 1.0, 1.0))
                    .padding(8.0)
                    .border_radius(4.0)
                    .width_dim(tooltip.width.unwrap_or(Dimension::Pixels(200.0)))
                    .display("none")
                    .with_attr("z-index", "10000")
                    .with_attr("pointer-events", "none")
                    .with_attr("transition", "opacity 0.2s ease-in-out")
            )
            .with_child(Text::new(tooltip.text));

        // Apply position-specific styles
        match tooltip.position {
            TooltipPosition::Top => {
                tooltip_element = tooltip_element.with_style(StyleProperties::new()
                    .with_attr("bottom", "100%")
                    .with_attr("left", "50%")
                    .with_attr("transform", "translateX(-50%)")
                    .with_attr("margin-bottom", "5px"));
            },
            TooltipPosition::Bottom => {
                tooltip_element = tooltip_element.with_style(StyleProperties::new()
                    .with_attr("top", "100%")
                    .with_attr("left", "50%")
                    .with_attr("transform", "translateX(-50%)")
                    .with_attr("margin-top", "5px"));
            },
            TooltipPosition::Left => {
                tooltip_element = tooltip_element.with_style(StyleProperties::new()
                    .with_attr("right", "100%")
                    .with_attr("top", "50%")
                    .with_attr("transform", "translateY(-50%)")
                    .with_attr("margin-right", "5px"));
            },
            TooltipPosition::Right => {
                tooltip_element = tooltip_element.with_style(StyleProperties::new()
                    .with_attr("left", "100%")
                    .with_attr("top", "50%")
                    .with_attr("transform", "translateY(-50%)")
                    .with_attr("margin-left", "5px"));
            },
        }

        // Apply custom styles if provided
        if let Some(style) = tooltip.style {
            tooltip_element = tooltip_element.with_style(style);
        }

        // Assemble the tooltip
        container = container
            .with_child(tooltip.content)
            .with_child(tooltip_element);

        container.into()
    }
}

// CustomScrollbar コンポーネントを追加
pub use components::custom_scrollbar::{CustomScrollbar, ScrollbarAppearance, ScrollOrientation};
