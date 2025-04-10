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
mod parser_test;
#[cfg(test)]
mod styling_test;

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
    pub use crate::components::{button, checkbox, container, image, list_view, radio_button, scrollable_container, select, text, text_field, Container, Text, Button, Image, TextField, Checkbox, RadioButton, Select, GridContainer, ListView, ScrollableContainer, Modal};
    pub use crate::dsl::{Attribute, Element, Event};
    pub use crate::layout::{Layout, FlexDirection, JustifyContent, AlignItems};
    pub use crate::styling::{Color, Dimension, Border, BorderStyle, Spacing, Style, StyleProperties, TextAlign};
}

#[cfg(feature="test_helpers")]
pub mod components;
pub mod dsl;
pub mod layout;
pub mod styling;
pub mod parser;
pub mod listview_example;

// Re-export key types at the top level for easier use
pub use components::*;
pub use dsl::{Attribute, Element, Event};
pub use layout::{Layout, FlexDirection, JustifyContent, AlignItems};
pub use styling::{Color, Dimension, Border, BorderStyle, Spacing, Style, StyleProperties, TextAlign};

// #[cfg(test)]
// mod tests {
