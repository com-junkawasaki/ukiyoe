//! Basic UI Components
//!
//! This module contains fundamental UI components
//! that are used to build more complex components.

use crate::dsl;
use crate::dsl::{Attribute, Element, Event};
use crate::layout::{AlignItems, FlexDirection, JustifyContent, Layout};
use crate::styling::{
    Border, BorderStyle, Color, Dimension, Spacing, Style, StyleProperties, TextAlign,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// Re-export all types
pub use self::button::*;
pub use self::container::*;
pub use self::layout_types::*;
pub use self::text::*;

mod layout_types {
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
}

/// Base trait for all UI components
pub trait Component {
    fn build(self) -> Element;
}

mod container {
    use super::*;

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
            self.attributes
                .push(Attribute::Layout(layout, "".to_string()));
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
}

mod button {
    use super::*;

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
        pub fn on_click<T>(mut self, message: T) -> Self
        where
            T: Into<String> + Clone,
        {
            let event_id = message.into();

            self.on_click = Some(Event {
                name: "click".to_string(),
                event_id,
                params: HashMap::new(),
            });

            self
        }

        /// Set the click event with parameters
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
    }

    impl Component for Button {
        fn build(self) -> Element {
            self.into()
        }
    }

    impl From<Button> for Element {
        fn from(button: Button) -> Self {
            let mut container = Element::new("rect")
                .with_attribute(Attribute::Number(
                    "width".to_string(),
                    button.width,
                    "".to_string(),
                ))
                .with_attribute(Attribute::Number(
                    "height".to_string(),
                    button.height,
                    "".to_string(),
                ))
                .with_attribute(Attribute::NumberArray(
                    "color".to_string(),
                    vec![
                        button.bg_color[0],
                        button.bg_color[1],
                        button.bg_color[2],
                        button.bg_color[3],
                    ],
                    "".to_string(),
                ))
                .with_attribute(Attribute::Number(
                    "cornerRadius".to_string(),
                    button.corner_radius,
                    "".to_string(),
                ));

            // Add text child
            let text = Element::new("text")
                .with_attribute(Attribute::String(
                    "text".to_string(),
                    button.text,
                    "".to_string(),
                ))
                .with_attribute(Attribute::NumberArray(
                    "color".to_string(),
                    vec![
                        button.text_color[0],
                        button.text_color[1],
                        button.text_color[2],
                        button.text_color[3],
                    ],
                    "".to_string(),
                ))
                .with_attribute(Attribute::Number(
                    "fontSize".to_string(),
                    16.0,
                    "".to_string(),
                ))
                .with_attribute(Attribute::Bool("center".to_string(), true, "".to_string()));

            // Add as child
            container = container.with_child(text);

            // Add click event if present
            if let Some(event) = button.on_click {
                container = container.with_event(event);
            }

            container
        }
    }
}

mod text {
    use super::*;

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
        /// Create a new text element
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

        /// Center the text
        pub fn with_center(mut self, center: bool) -> Self {
            self.center = center;
            self
        }

        /// Set the style
        pub fn with_style(mut self, style: Style) -> Self {
            self.style = Some(style);
            self
        }
    }

    impl Component for Text {
        fn build(self) -> Element {
            self.into()
        }
    }

    impl From<Text> for Element {
        fn from(text: Text) -> Self {
            let mut element = Element::new("text")
                .with_attribute(Attribute::String(
                    "text".to_string(),
                    text.content,
                    "".to_string(),
                ))
                .with_attribute(Attribute::Number(
                    "fontSize".to_string(),
                    text.font_size,
                    "".to_string(),
                ))
                .with_attribute(Attribute::NumberArray(
                    "color".to_string(),
                    vec![text.color[0], text.color[1], text.color[2], text.color[3]],
                    "".to_string(),
                ))
                .with_attribute(Attribute::Bool(
                    "center".to_string(),
                    text.center,
                    "".to_string(),
                ));

            // Apply style if provided
            if let Some(style) = text.style {
                // Convert Style to Attributes
                // This is a simplified version
                if let Some(color) = style.color.as_ref() {
                    element = element.with_attribute(Attribute::Color(
                        "color".to_string(),
                        color.clone(),
                        "".to_string(),
                    ));
                }

                if let Some(font_size) = style.font_size {
                    element = element.with_attribute(Attribute::Number(
                        "fontSize".to_string(),
                        font_size,
                        "".to_string(),
                    ));
                }
            }

            element
        }
    }
}
