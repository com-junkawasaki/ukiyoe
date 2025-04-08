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
pub use components::{Button, Text, Image, Container};
pub use layout::{Layout, FlexDirection, JustifyContent, AlignItems};
pub use styling::{Style, StyleSheet};