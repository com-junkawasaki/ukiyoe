//! UI Components
//!
//! This module provides high-level UI components.

use crate::dsl::{Attribute, Element, Event};
use crate::dsl;
use crate::layout::{AlignItems, FlexDirection, JustifyContent, Layout};
use crate::styling::{Border, Color, Dimension, Spacing, Style, StyleProperties};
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
        // Create the container
        let mut button = Element::new("rect")
            .with_attribute(Attribute::Number("width".to_string(), self.width))
            .with_attribute(Attribute::Number("height".to_string(), self.height))
            .with_attribute(Attribute::NumberArray(
                "color".to_string(),
                vec![
                    self.bg_color[0],
                    self.bg_color[1],
                    self.bg_color[2],
                    self.bg_color[3],
                ],
            ))
            .with_attribute(Attribute::Number(
                "cornerRadius".to_string(),
                self.corner_radius,
            ));

        // Add the text
        let text = Element::new("text")
            .with_attribute(Attribute::String("content".to_string(), self.text))
            .with_attribute(Attribute::Number("fontSize".to_string(), 16.0))
            .with_attribute(Attribute::NumberArray(
                "color".to_string(),
                vec![
                    self.text_color[0],
                    self.text_color[1],
                    self.text_color[2],
                    self.text_color[3],
                ],
            ))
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
            .with_attribute(Attribute::String("content".to_string(), self.content))
            .with_attribute(Attribute::Number("fontSize".to_string(), self.font_size))
            .with_attribute(Attribute::NumberArray(
                "color".to_string(),
                vec![self.color[0], self.color[1], self.color[2], self.color[3]],
            ));

        if self.center {
            text = text.with_attribute(Attribute::Boolean("centerText".to_string(), true));
        }

        if let Some(style) = self.style {
            text = text.with_attribute(Attribute::Style(style));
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
            attributes.push(Attribute::Style(style));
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
        // Convert layout to style properties
        let mut style = StyleProperties::new();

        // Add layout properties to style
        if let Some(direction) = layout.direction {
            self.layout_type = Some(match direction {
                FlexDirection::Row => LayoutType::Horizontal,
                FlexDirection::Column => LayoutType::Vertical,
                FlexDirection::RowReverse => LayoutType::HorizontalReverse,
                FlexDirection::ColumnReverse => LayoutType::VerticalReverse,
            });
        }

        if let Some(gap) = layout.gap {
            style = style.with_attr("gap", Attribute::Number("gap".to_string(), gap as f64));
        }

        if let Some(justify) = layout.justify_content {
            style = style.with_attr("justify-content", Attribute::String("justify-content".to_string(), justify.to_string()));
        }

        if let Some(align) = layout.align_items {
            style = style.with_attr("align-items", Attribute::String("align-items".to_string(), align.to_string()));
        }

        if let Some(direction) = layout.flex_direction {
            style = style.with_attr("flex-direction", Attribute::String("flex-direction".to_string(), direction.to_string()));
        }

        // Merge with existing style
        if let Some(existing_style) = self.style {
            for (key, value) in existing_style.0 {
                style = style.with_attr(key, value);
            }
        }

        self.style = Some(style);
        self
    }

    /// Set the padding using a Spacing value
    pub fn with_padding(mut self, padding: impl Into<Spacing>) -> Self {
        let spacing = padding.into();

        // Create or update style with padding
        let style = if let Some(mut style) = self.style.clone() {
            style
                .0
                .insert("padding".to_string(), Attribute::from(spacing));
            style
        } else {
            StyleProperties::new().with_attr("padding", Attribute::from(spacing))
        };

        self.style = Some(style);
        self
    }

    /// Set additional style properties
    pub fn with_style(mut self, style: impl Into<StyleProperties>) -> Self {
        let new_style = style.into();

        // Merge with existing style if any
        if let Some(existing) = self.style {
            let mut merged = existing;
            for (key, value) in new_style.0 {
                merged.0.insert(key, value);
            }
            self.style = Some(merged);
        } else {
            self.style = Some(new_style);
        }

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

        // Add explicit attributes
        if let Some(width) = comp_container.width {
            attributes.push(("width".to_string(), Attribute::String("width".to_string(), width.to_string())));
        }
        if let Some(height) = comp_container.height {
            attributes.push(("height".to_string(), Attribute::String("height".to_string(), height.to_string())));
        }
        if let Some(bg_color) = comp_container.bg_color {
            attributes.push(("background-color".to_string(), Attribute::String("background-color".to_string(), bg_color.to_string())));
        }
        if let Some(border) = comp_container.border {
            attributes.push(("border".to_string(), Attribute::from(border)));
        }

        // Add layout type if specified
        if let Some(layout_type) = comp_container.layout_type {
            attributes.push(("layout".to_string(), Attribute::String("layout".to_string(), layout_type.into())));
        }

        // Add additional style properties
        if let Some(style) = comp_container.style {
            for (key, value) in style.0 {
                attributes.push((key, value));
            }
        }

        // If the component struct has events, use them, otherwise default to empty
        let events = comp_container.events.unwrap_or_default();

        Element::Container {
            attributes,
            children: comp_container.children,
            events,
        }
    }
}

/// A text component
pub struct Text {
    text: String,
    style: Option<Style>,
}

impl Text {
    /// Create a new text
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

        // Add style attributes if present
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
    on_click: Option<dsl::Event>,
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
        // How to wrap message M into dsl::Event?
        // Placeholder: Create a generic click event.
        // This needs a proper way to serialize/represent the message M.
        self.on_click = Some(dsl::Event {
            name: "click".to_string(),
            event_id: "button_click".to_string(), // Needs a way to represent M
            params: HashMap::new(), // Or serialize M here
        });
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

        // Add style attributes if present
        if let Some(style) = button.style {
            attributes.push(Attribute::Style(style));
        }

        // Use the stored dsl::Event directly if Some
        if let Some(click_event) = button.on_click {
            events.push(click_event);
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

        // Add style attributes if present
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
            attributes.push(Attribute::Style(style));
        }

        if let Some(width) = text_field.width {
            attributes.push(Attribute::String("width".to_string(), width.to_string()));
        }

        if let Some(height) = text_field.height {
            attributes.push(Attribute::String("height".to_string(), height.to_string()));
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
        }));

        // Create checkbox visual element
        let mut checkbox = Element::new("rect")
            .with_attribute(Attribute::Number("width".to_string(), 20.0))
            .with_attribute(Attribute::Number("height".to_string(), 20.0))
            .with_attribute(Attribute::Number("cornerRadius".to_string(), 4.0))
            .with_attribute(Attribute::NumberArray(
                "borderColor".to_string(),
                vec![0.7, 0.7, 0.7, 1.0],
            ))
            .with_attribute(Attribute::Number("borderWidth".to_string(), 1.0));

        // If checked, add checkmark
        if self.checked {
            checkbox = checkbox.with_attribute(Attribute::NumberArray(
                "backgroundColor".to_string(),
                vec![0.2, 0.6, 1.0, 1.0],
            ));

            let checkmark = Element::new("path")
                .with_attribute(Attribute::String(
                    "path".to_string(),
                    "M4,10 L8,14 L16,6".to_string(),
                ))
                .with_attribute(Attribute::NumberArray(
                    "strokeColor".to_string(),
                    vec![1.0, 1.0, 1.0, 1.0],
                ))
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
                    .with_attribute(Attribute::NumberArray(
                        "color".to_string(),
                        if checkbox.checked {
                            vec![0.2, 0.6, 1.0, 1.0]
                        } else {
                            vec![1.0, 1.0, 1.0, 1.0]
                        },
                    ))
                    .with_attribute(Attribute::NumberArray(
                        "borderColor".to_string(),
                        vec![0.7, 0.7, 0.7, 1.0],
                    ))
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
        let mut container = Element::new("container").with_attribute(Attribute::Layout(Layout {
            direction: Some(crate::layout::FlexDirection::Row),
            align_items: Some(crate::layout::AlignItems::Center),
            gap: Some(Dimension::Pixels(8.0)),
            ..Default::default()
        }));

        // Create radio button visual element (circle)
        let mut radio = Element::new("circle")
            .with_attribute(Attribute::Number("radius".to_string(), 10.0))
            .with_attribute(Attribute::NumberArray(
                "borderColor".to_string(),
                vec![0.7, 0.7, 0.7, 1.0],
            ))
            .with_attribute(Attribute::Number("borderWidth".to_string(), 1.0));

        // If selected, add inner circle
        if self.selected {
            let inner_circle = Element::new("circle")
                .with_attribute(Attribute::Number("radius".to_string(), 5.0))
                .with_attribute(Attribute::NumberArray(
                    "color".to_string(),
                    vec![0.2, 0.6, 1.0, 1.0],
                ));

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
            attributes.push(Attribute::Style(style));
        }

        if let Some(width) = select.width {
            attributes.push(Attribute::String("width".to_string(), width.to_string()));
        }

        if let Some(height) = select.height {
            attributes.push(Attribute::String("height".to_string(), height.to_string()));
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
            .with_attribute(Attribute::String("width".to_string(), self.width.unwrap_or(200.0).to_string()))
            .with_attribute(Attribute::String("height".to_string(), self.height.unwrap_or(40.0).to_string()))
            .with_attribute(Attribute::NumberArray(
                "color".to_string(),
                vec![1.0, 1.0, 1.0, 1.0],
            ))
            .with_attribute(Attribute::NumberArray(
                "borderColor".to_string(),
                vec![0.7, 0.7, 0.7, 1.0],
            ))
            .with_attribute(Attribute::Number("borderWidth".to_string(), 1.0))
            .with_attribute(Attribute::Number("cornerRadius".to_string(), 4.0));

        // Create the selected text
        let text = Element::new("text")
            .with_attribute(Attribute::String("content".to_string(), selected_label))
            .with_attribute(Attribute::Number("fontSize".to_string(), 16.0))
            .with_attribute(Attribute::Number("x".to_string(), 10.0))
            .with_attribute(Attribute::Number(
                "y".to_string(),
                self.height.unwrap_or(40.0) / 2.0,
            ))
            .with_attribute(Attribute::Boolean("centerVertical".to_string(), true));

        // Create dropdown icon
        let dropdown_icon = Element::new("path")
            .with_attribute(Attribute::String(
                "path".to_string(),
                "M5,10 L10,15 L15,10".to_string(),
            ))
            .with_attribute(Attribute::NumberArray(
                "strokeColor".to_string(),
                vec![0.3, 0.3, 0.3, 1.0],
            ))
            .with_attribute(Attribute::Number("strokeWidth".to_string(), 2.0))
            .with_attribute(Attribute::Number(
                "x".to_string(),
                self.width.unwrap_or(200.0) - 25.0,
            ))
            .with_attribute(Attribute::Number(
                "y".to_string(),
                self.height.unwrap_or(40.0) / 2.0 - 2.5,
            ));

        // Add the text and dropdown icon to the select
        select = select.with_child(text).with_child(dropdown_icon);

        // Add event handler
        if let Some(event) = self.on_change {
            select = select.with_event(event);
        }

        // Add style if provided
        if let Some(style) = self.style {
            select = select.with_attribute(Attribute::Style(style));
        }

        select
    }
}

/// A grid container component for complex layouts
pub struct GridContainer {
    /// Grid children elements with their row/column positions
    children: Vec<(Element, u32, u32, u32, u32)>, // element, row, column, rowspan, colspan
    /// Row definitions (heights)
    row_defs: Vec<GridSize>,
    /// Column definitions (widths)
    col_defs: Vec<GridSize>,
    /// Gap between rows
    row_gap: f64,
    /// Gap between columns
    col_gap: f64,
    /// Style for the grid container
    style: Option<Style>,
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

impl GridContainer {
    /// Create a new grid container
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
            row_defs: Vec::new(),
            col_defs: Vec::new(),
            row_gap: 0.0,
            col_gap: 0.0,
            style: None,
        }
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
            element.with_attribute(Attribute::String("gridTemplateRows".to_string(), row_defs));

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
        ));

        // Add gaps
        element = element.with_attribute(Attribute::Number("rowGap".to_string(), grid.row_gap));
        element = element.with_attribute(Attribute::Number("columnGap".to_string(), grid.col_gap));

        // Add children with their positions
        for (child, row, column, rowspan, colspan) in grid.children {
            let mut positioned_child = child;

            positioned_child = positioned_child
                .with_attribute(Attribute::Number("gridRow".to_string(), row as f64))
                .with_attribute(Attribute::Number("gridColumn".to_string(), column as f64))
                .with_attribute(Attribute::Number("gridRowSpan".to_string(), rowspan as f64))
                .with_attribute(Attribute::Number(
                    "gridColumnSpan".to_string(),
                    colspan as f64,
                ));

            element = element.with_child(positioned_child);
        }

        // Add style if present
        if let Some(style) = grid.style {
            element = element.with_attribute(Attribute::Style(style));
        }

        element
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

    /// Create a new horizontal list view
    pub fn horizontal() -> Self {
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
}

impl From<ListView> for Element {
    fn from(list: ListView) -> Self {
        if list.scrollable {
            let overflow = match list.direction {
                ListDirection::Vertical => OverflowType::ScrollY,
                ListDirection::Horizontal => OverflowType::ScrollX,
            };

            // Create flex container for the items
            let mut flex_container = Container::new().with_layout_type(match list.direction {
                ListDirection::Vertical => LayoutType::Vertical,
                ListDirection::Horizontal => LayoutType::Horizontal,
            });

            // Add gap between items if specified
            if let Some(gap) = list.item_gap {
                flex_container = flex_container
                    .with_style(StyleProperties::new().with_attr("gap", Attribute::Number("gap".to_string(), gap as f64)));
            }

            // Add the items to the flex container
            for item in list.items {
                flex_container.add_child(item);
            }

            // Create the scrollable container
            let mut scroll_container = ScrollableContainer::new().with_overflow(overflow);

            // Add the flex container as the child of the scroll container
            scroll_container = scroll_container.with_children(vec![flex_container.into()]);

            // Apply dimensions if specified
            if let Some(height) = list.height {
                scroll_container = scroll_container.with_height(height);
            }
            if let Some(width) = list.width {
                scroll_container = scroll_container.with_width(width);
            }
            if let Some(padding) = list.padding {
                scroll_container = scroll_container.with_padding(padding);
            }

            // Apply additional styles
            if let Some(style) = list.style {
                scroll_container = scroll_container.with_style(style);
            }

            scroll_container.into()
        } else {
            // For non-scrollable lists, create a regular container with flex layout
            let mut container = Container::new().with_layout_type(match list.direction {
                ListDirection::Vertical => LayoutType::Vertical,
                ListDirection::Horizontal => LayoutType::Horizontal,
            });

            // Add gap between items if specified
            if let Some(gap) = list.item_gap {
                container = container
                    .with_style(StyleProperties::new().with_attr("gap", Attribute::Number("gap".to_string(), gap as f64)));
            }

            // Apply dimensions if specified
            if let Some(height) = list.height {
                container = container.with_height(height);
            }
            if let Some(width) = list.width {
                container = container.with_width(width);
            }
            if let Some(padding) = list.padding {
                container = container.with_padding(padding);
            }

            // Apply additional styles
            if let Some(style) = list.style {
                container = container.with_style(style);
            }

            // Add the items directly to the container
            for item in list.items {
                container.add_child(item);
            }

            container.into()
        }
    }
}

/// Represents the overflow behavior for scrollable containers
#[derive(Debug, Clone, PartialEq)]
pub enum OverflowType {
    /// No overflow handling (default)
    Visible,
    /// Hidden overflow
    Hidden,
    /// Scrollable in both directions
    Scroll,
    /// Scrollable only in x direction
    ScrollX,
    /// Scrollable only in y direction
    ScrollY,
    /// Auto scrolling (show scrollbars only when needed)
    Auto,
}

impl Default for OverflowType {
    fn default() -> Self {
        Self::Visible
    }
}

impl From<OverflowType> for String {
    fn from(overflow: OverflowType) -> Self {
        match overflow {
            OverflowType::Visible => "visible".to_string(),
            OverflowType::Hidden => "hidden".to_string(),
            OverflowType::Scroll => "scroll".to_string(),
            OverflowType::ScrollX => "scroll-x".to_string(),
            OverflowType::ScrollY => "scroll-y".to_string(),
            OverflowType::Auto => "auto".to_string(),
        }
    }
}

/// A container that can have scrollable content
#[derive(Debug, Clone)]
pub struct ScrollableContainer {
    /// Child elements
    pub children: Vec<Element>,
    /// Width of the container
    pub width: Option<Dimension>,
    /// Height of the container
    pub height: Option<Dimension>,
    /// Padding around the content
    pub padding: Option<Spacing>,
    /// Background color
    pub bg_color: Option<Color>,
    /// Border properties
    pub border: Option<Border>,
    /// Overflow behavior
    pub overflow: OverflowType,
    /// Content width
    pub content_width: Option<Dimension>,
    /// Content height
    pub content_height: Option<Dimension>,
    /// Initial scroll position X
    pub scroll_x: f32,
    /// Initial scroll position Y
    pub scroll_y: f32,
    /// Show scrollbar
    pub show_scrollbar: bool,
    /// Scrollbar width
    pub scrollbar_width: f32,
    /// Scrollbar color
    pub scrollbar_color: Option<Color>,
    /// Additional style properties
    pub style: Option<StyleProperties>,
    /// Events attached to the container
    pub events: Option<Vec<Event>>,
}

impl Default for ScrollableContainer {
    fn default() -> Self {
        Self {
            children: Vec::new(),
            width: None,
            height: None,
            padding: None,
            bg_color: None,
            border: None,
            overflow: OverflowType::Visible,
            content_width: None,
            content_height: None,
            scroll_x: 0.0,
            scroll_y: 0.0,
            show_scrollbar: true,
            scrollbar_width: 8.0,
            scrollbar_color: None,
            style: None,
            events: None,
        }
    }
}

impl ScrollableContainer {
    /// Create a new scrollable container
    pub fn new() -> Self {
        Self::default()
    }

    /// Create a new scrollable container with the specified overflow type
    pub fn with_overflow(mut self, overflow: OverflowType) -> Self {
        self.overflow = overflow;
        self
    }

    /// Add a child element to the container
    pub fn add_child(&mut self, child: impl Into<Element>) {
        self.children.push(child.into());
    }

    /// Set the children of the container
    pub fn with_children(mut self, children: Vec<Element>) -> Self {
        self.children = children;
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

    /// Set the content width
    pub fn with_content_width(mut self, width: impl Into<Dimension>) -> Self {
        self.content_width = Some(width.into());
        self
    }

    /// Set the content height
    pub fn with_content_height(mut self, height: impl Into<Dimension>) -> Self {
        self.content_height = Some(height.into());
        self
    }

    /// Set the padding around the content
    pub fn with_padding(mut self, padding: impl Into<Spacing>) -> Self {
        self.padding = Some(padding.into());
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

    /// Set the overflow behavior
    pub fn with_overflow_type(mut self, overflow: OverflowType) -> Self {
        self.overflow = overflow;
        self
    }

    /// Set the initial scroll position
    pub fn with_scroll_position(mut self, x: f32, y: f32) -> Self {
        self.scroll_x = x;
        self.scroll_y = y;
        self
    }

    /// Toggle scrollbar visibility
    pub fn with_scrollbar(mut self, show: bool) -> Self {
        self.show_scrollbar = show;
        self
    }

    /// Set the scrollbar width
    pub fn with_scrollbar_width(mut self, width: f32) -> Self {
        self.scrollbar_width = width;
        self
    }

    /// Set the scrollbar color
    pub fn with_scrollbar_color(mut self, color: impl Into<Color>) -> Self {
        self.scrollbar_color = Some(color.into());
        self
    }

    /// Set additional style properties
    pub fn with_style(mut self, style: impl Into<StyleProperties>) -> Self {
        self.style = Some(style.into());
        self
    }

    /// Add an event handler to the container
    pub fn with_event(mut self, event: Event) -> Self {
        self.events = Some(match self.events {
            Some(mut events) => {
                events.push(event);
                events
            }
            None => vec![event],
        });
        self
    }
}

impl From<ScrollableContainer> for Element {
    fn from(container: ScrollableContainer) -> Self {
        let mut attributes = Vec::new();

        if let Some(width) = container.width {
            attributes.push(("width".to_string(), Attribute::String("width".to_string(), width.to_string())));
        }
        if let Some(height) = container.height {
            attributes.push(("height".to_string(), Attribute::String("height".to_string(), height.to_string())));
        }
        if let Some(bg_color) = container.bg_color {
            attributes.push(("background-color".to_string(), Attribute::String("background-color".to_string(), bg_color.to_string())));
        }
        if let Some(padding) = container.padding {
            attributes.push(("padding".to_string(), Attribute::from(padding)));
        }
        if let Some(border) = container.border {
            attributes.push(("border".to_string(), Attribute::from(border)));
        }

        // Overflow settings
        attributes.push((
            "overflow".to_string(),
            Attribute::String("overflow".to_string(), String::from(container.overflow)),
        ));

        if let Some(content_width) = container.content_width {
            attributes.push(("content-width".to_string(), Attribute::String("content-width".to_string(), content_width.to_string())));
        }
        if let Some(content_height) = container.content_height {
            attributes.push((
                "content-height".to_string(),
                Attribute::String("content-height".to_string(), content_height.to_string()),
            ));
        }

        // Scroll position
        if container.scroll_x != 0.0 || container.scroll_y != 0.0 {
            attributes.push((
                "scroll-x".to_string(),
                Attribute::Number("scroll-x".to_string(), container.scroll_x as f64),
            ));
            attributes.push((
                "scroll-y".to_string(),
                Attribute::Number("scroll-y".to_string(), container.scroll_y as f64),
            ));
        }

        // Scrollbar settings
        attributes.push((
            "show-scrollbar".to_string(),
            Attribute::Boolean("show-scrollbar".to_string(), container.show_scrollbar),
        ));
        attributes.push((
            "scrollbar-width".to_string(),
            Attribute::Number("scrollbar-width".to_string(), container.scrollbar_width as f64),
        ));

        if let Some(scrollbar_color) = container.scrollbar_color {
            attributes.push((
                "scrollbar-color".to_string(),
                Attribute::String("scrollbar-color".to_string(), scrollbar_color.to_string()),
            ));
        }

        // Apply additional style properties
        if let Some(style) = container.style {
            for (key, value) in style.0 {
                attributes.push((key, value));
            }
        }

        // If the component struct has events, use them, otherwise default to empty
        let events = container.events.unwrap_or_default();

        Element::Container {
            attributes,
            children: container.children,
            events,
        }
    }
}

/// Modal dialog component
#[derive(Debug, Clone)]
pub struct Modal {
    /// Title of the modal
    pub title: String,
    /// Content of the modal (child elements)
    pub content: Vec<Element>,
    /// Whether the modal is open
    pub is_open: bool,
    /// Width of the modal
    pub width: Option<Dimension>,
    /// Height of the modal
    pub height: Option<Dimension>,
    /// Background color
    pub bg_color: Option<Color>,
    /// Close on outside click
    pub close_on_outside_click: bool,
    /// On close event handler
    pub on_close: Option<Event>,
    /// Additional style properties
    pub style: Option<StyleProperties>,
    /// Events attached to the modal
    pub events: Option<Vec<Event>>,
}

impl Default for Modal {
    fn default() -> Self {
        Self {
            title: String::new(),
            content: Vec::new(),
            is_open: false,
            width: None,
            height: None,
            bg_color: None,
            close_on_outside_click: true,
            on_close: None,
            style: None,
            events: None,
        }
    }
}

impl Modal {
    /// Create a new modal
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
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
        self.width = Some(width.into());
        self
    }

    /// Set the height of the modal
    pub fn with_height(mut self, height: impl Into<Dimension>) -> Self {
        self.height = Some(height.into());
        self
    }

    /// Set the background color of the modal
    pub fn with_bg_color(mut self, color: impl Into<Color>) -> Self {
        self.bg_color = Some(color.into());
        self
    }

    /// Set whether to close on outside click
    pub fn with_close_on_outside_click(mut self, close: bool) -> Self {
        self.close_on_outside_click = close;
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

        self.on_close = Some(Event {
            name: "close".to_string(),
            event_id,
            params: event_params,
        });

        self
    }

    /// Set additional style properties
    pub fn with_style(mut self, style: impl Into<StyleProperties>) -> Self {
        self.style = Some(style.into());
        self
    }
}

impl From<Modal> for Element {
    fn from(modal: Modal) -> Self {
        // Only render if modal is open
        if !modal.is_open {
            return Element::Container {
                attributes: vec![Attribute::Boolean("hidden".to_string(), true)],
                children: vec![],
                events: vec![],
            };
        }

        // Create attributes array
        let mut attributes = vec![];

        // Add dimensions if provided
        if let Some(width) = modal.width {
            attributes.push(Attribute::String("width".to_string(), width.to_string()));
        }

        if let Some(height) = modal.height {
            attributes.push(Attribute::String("height".to_string(), height.to_string()));
        }

        // Add background color if provided
        if let Some(bg_color) = modal.bg_color {
            attributes.push(Attribute::String("background-color".to_string(), bg_color.to_string()));
        }

        // Add close-on-outside-click attribute
        attributes.push(Attribute::Boolean(
            "close-on-outside-click".to_string(),
            modal.close_on_outside_click,
        ));

        // Add style properties if provided
        if let Some(style) = modal.style {
            for (key, value) in style.0 {
                attributes.push(value);
            }
        }

        // If the component struct has events, use them, otherwise default to empty
        let events = modal.events.unwrap_or_default();

        Element::Modal {
            attributes,
            title: modal.title,
            content: modal.content,
            is_open: modal.is_open,
            events,
        }
    }
}

/// Helper function to create a flex container (vertical by default)
pub fn flex_container() -> Container {
    Container::new()
}

