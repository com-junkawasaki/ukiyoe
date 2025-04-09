//! UI Declaration Parser/DSL for GFTD Render Engine
//!
//! This module provides a declarative way to define UIs that compiles to a scene graph.

mod components;
mod dsl;
mod layout;
mod listview_example;
mod parser;
mod styling;

#[cfg(not(feature = "core"))]
mod mock;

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
