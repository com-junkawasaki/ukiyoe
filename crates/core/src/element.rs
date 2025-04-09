//! Element Types for GFTD Core
//!
//! This module defines the core element types used for UI representation
//! or re-exports them from the UI crate when that feature is enabled.

use std::collections::HashMap;
use anyhow::Result;

// Re-export scene types
pub use crate::scene::{Scene, Node, NodeId, VisualData};

/// Attribute for UI elements
#[derive(Debug, Clone)]
pub enum Attribute {
    /// String attribute
    String(String, String),
    /// Number attribute
    Number(String, f64),
    /// Boolean attribute
    Boolean(String, bool),
    /// Array of strings
    StringArray(String, Vec<String>),
    /// Array of numbers
    NumberArray(String, Vec<f64>),
    /// Object (nested attributes)
    Object(String, HashMap<String, Attribute>),
    /// Layout attribute 
    Layout(String), // Simplified for core - just store layout as string
    /// Style attribute
    Style(String), // Simplified for core - just store style as string
}

/// Event handler for UI elements
#[derive(Debug, Clone)]
pub struct Event {
    /// Event name
    pub name: String,
    /// Event ID to dispatch
    pub event_id: String,
    /// Event parameters
    pub params: HashMap<String, String>,
}

/// UI element
#[derive(Debug, Clone)]
pub enum Element {
    /// Container element
    Container {
        attributes: Vec<Attribute>,
        children: Vec<Element>,
        events: Vec<Event>,
    },
    /// Text element
    Text {
        attributes: Vec<Attribute>,
        text: String,
    },
    /// Button element
    Button {
        attributes: Vec<Attribute>,
        events: Vec<Event>,
        text: String,
    },
    /// Custom element
    Custom(String, Vec<Attribute>, Vec<Element>, Vec<Event>),
}

// Helper methods to make the Element API more convenient
impl Element {
    /// Get the attributes of an element
    pub fn attributes(&self) -> &[Attribute] {
        match self {
            Element::Container { attributes, .. } => attributes,
            Element::Text { attributes, .. } => attributes,
            Element::Button { attributes, .. } => attributes,
            Element::Custom(_, attributes, _, _) => attributes,
        }
    }
    
    /// Get the children of an element if it can have children
    pub fn children(&self) -> &[Element] {
        match self {
            Element::Container { children, .. } => children,
            Element::Custom(_, _, children, _) => children,
            _ => &[],
        }
    }
} 