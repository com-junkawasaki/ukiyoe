//! UI Declaration Parser/DSL for GFTD Render Engine
//!
//! This module provides a declarative way to define UIs that compiles to a scene graph.

mod parser;
mod dsl;
mod components;
mod layout;
mod styling;

#[cfg(not(feature = "core"))]
mod mock;

#[cfg(test)]
mod dsl_test;
#[cfg(test)]
mod parser_test;
#[cfg(test)]
mod layout_test;
#[cfg(test)]
mod styling_test;
#[cfg(test)]
mod components_test;
#[cfg(test)]
mod listview_test;
#[cfg(test)]
mod listview_test_extended;

pub use parser::Parser;
pub use dsl::{Element, Attribute, Event};
pub use components::{
    Accordion, AccordionItem, Avatar, Border, BorderRadius, Border as BorderProperties,
    Button, Card, Checkbox, Color, Container, Dropdown, Element, FlexItem, 
    Grid, GridArea, GridItem, GridTrack, Icon, Image, Input, Label, LayoutType, Link,
    Panel, Radio, Select, SelectOption, Shadow, Slider, Spacing, StyleProperties, Switch, Text, TextStyle,
    Attribute, Dimension, 
    OverflowType, ScrollableContainer, ListView, ListDirection, GridContainer, GridSize
};
pub use layout::{Layout, FlexDirection, JustifyContent, AlignItems};
pub use styling::{Style, StyleSheet};