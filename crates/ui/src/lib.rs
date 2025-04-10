//! UI Declaration Parser/DSL for GFTD Render Engine
//!
//! This module provides a declarative way to define UIs that compiles to a scene graph.

pub mod components;
pub mod dsl;
pub mod layout;
pub mod listview_example;
pub mod parser;
pub mod styling;

#[cfg(not(feature = "core"))]
pub mod mock;

#[cfg(test)]
mod components_test;
#[cfg(test)]
mod dsl_test;
#[cfg(test)]
mod layout_test;
#[cfg(test)]
mod listview_test;
#[cfg(test)]
mod listview_test_extended;
#[cfg(test)]
mod listview_test_minimal;
#[cfg(test)]
mod parser_test;
#[cfg(test)]
mod styling_test;
#[cfg(test)]

pub use components::{
    Accordion, AccordionItem, Attribute, Avatar, Border, Border as BorderProperties, BorderRadius,
    Button, Card, Checkbox, Color, Container, Dimension, Dropdown, Element, FlexItem, Grid,
    GridArea, GridContainer, GridItem, GridSize, GridTrack, Icon, Image, Input, Label, LayoutType,
    Link, ListDirection, ListView, OverflowType, Panel, Radio, ScrollableContainer, Select,
    SelectOption, Shadow, Slider, Spacing, StyleProperties, Switch, Text, TextStyle,
};
pub use dsl::{Attribute, Element, Event};
pub use layout::{AlignItems, FlexDirection, JustifyContent, Layout};
pub use listview_example::{
    create_basic_list_view, create_horizontal_list_view, create_nested_list_view,
    create_styled_list_view, list_view_demo_app,
};
pub use parser::Parser;
pub use styling::{Style, StyleSheet};

pub mod prelude {
    pub use crate::components::{
        button, checkbox, container, image, list_view, radio_button, scrollable_container, select,
        text, text_field, Button, Checkbox, Container, GridContainer, Image, ListView, Modal,
        RadioButton, ScrollableContainer, Select, Text, TextField,
    };
    pub use crate::dsl::{Attribute, Element, Event};
    pub use crate::layout::{AlignItems, FlexDirection, JustifyContent, Layout};
    pub use crate::styling::{
        Border, BorderStyle, Color, Dimension, Spacing, Style, StyleProperties, TextAlign,
    };
}

// #[cfg(feature = "test_helpers")]
// pub mod components;
// pub mod dsl;
// pub mod layout;
// pub mod listview_example;
// pub mod parser;
// pub mod styling;

// Re-export key types at the top level for easier use
// pub use components::*;
// pub use dsl::{Attribute, Element, Event};
// pub use layout::{AlignItems, FlexDirection, JustifyContent, Layout};
// pub use styling::{
//     Border, BorderStyle, Color, Dimension, Spacing, Style, StyleProperties, TextAlign,
// };

// #[cfg(test)]
// mod tests {

// Re-export components for easy use
pub use components::BasicContainer;
pub use components::Button;
pub use components::Text;
// Add more exports as they're implemented properly

// Re-exports for types
pub use layout::Layout;
pub use layout::FlexDirection;
pub use styling::Color;
pub use styling::Dimension;
pub use styling::Spacing;
pub use styling::StyleProperties;
