//! UI Declaration Parser/DSL for GFTD Render Engine
//!
//! This module provides a declarative way to define UIs that compiles to a scene graph.

mod parser;
mod dsl;
mod components;
mod layout;
mod styling;

pub use parser::Parser;
pub use dsl::{Element, Attribute, Event};
pub use components::{
    Accordion, AccordionItem, Avatar, Border, BorderRadius, Border as BorderProperties,
    Button, Card, Checkbox, Color, Container, Dropdown, Element, FlexItem, 
    Grid, GridArea, GridItem, GridTrack, Icon, Image, Input, Label, LayoutType, Link,
    Panel, Radio, Select, SelectOption, Shadow, Slider, Spacing, StyleProperties, Switch, Text, TextStyle,
    Attribute, Dimension, 
    OverflowType, ScrollableContainer, ListView, ListDirection
};
pub use layout::{Layout, FlexDirection, JustifyContent, AlignItems};
pub use styling::{Style, StyleSheet};