//! UI DSL Parser
//!
//! This module provides a parser for the UI DSL.

use anyhow::{Result, anyhow};
use serde_json::Value;
use std::collections::HashMap;

use crate::dsl::{Element, Attribute, Event};
use crate::layout::Layout;
use crate::styling::Style;

/// Parser for UI DSL
pub struct Parser {
    /// Whether to enable debug features
    debug: bool,
}

impl Parser {
    /// Create a new parser
    pub fn new() -> Self {
        Self {
            debug: false,
        }
    }
    
    /// Enable debug features
    pub fn with_debug(mut self) -> Self {
        self.debug = true;
        self
    }
    
    /// Parse a UI DSL string into an element tree
    pub fn parse(&self, input: &str) -> Result<Element> {
        // Simple parsing for now - in a real implementation, this would use a proper parser
        if self.debug {
            log::debug!("Parsing DSL: {}", input);
        }
        
        // For now, just create a simple container
        let element = Element::Container {
            attributes: vec![],
            children: vec![],
        };
        
        Ok(element)
    }
    
    /// Parse a layout string into a layout object
    pub fn parse_layout(&self, input: &str) -> Result<Layout> {
        // Simple parsing for now - in a real implementation, this would parse a full layout syntax
        // Format: "direction:row; justify:flex-start; align:center; padding:10"
        
        let mut layout = Layout::new();
        
        for part in input.split(';') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            
            let key_value: Vec<&str> = part.split(':').collect();
            if key_value.len() != 2 {
                return Err(anyhow!("Invalid layout format: {}", part));
            }
            
            let key = key_value[0].trim();
            let value = key_value[1].trim();
            
            match key {
                "direction" => {
                    layout = layout.direction(match value {
                        "row" => crate::layout::FlexDirection::Row,
                        "column" => crate::layout::FlexDirection::Column,
                        "row-reverse" => crate::layout::FlexDirection::RowReverse,
                        "column-reverse" => crate::layout::FlexDirection::ColumnReverse,
                        _ => return Err(anyhow!("Invalid direction: {}", value)),
                    });
                },
                "justify" => {
                    layout = layout.justify_content(match value {
                        "flex-start" => crate::layout::JustifyContent::FlexStart,
                        "flex-end" => crate::layout::JustifyContent::FlexEnd,
                        "center" => crate::layout::JustifyContent::Center,
                        "space-between" => crate::layout::JustifyContent::SpaceBetween,
                        "space-around" => crate::layout::JustifyContent::SpaceAround,
                        "space-evenly" => crate::layout::JustifyContent::SpaceEvenly,
                        _ => return Err(anyhow!("Invalid justify: {}", value)),
                    });
                },
                "align" => {
                    layout = layout.align_items(match value {
                        "flex-start" => crate::layout::AlignItems::FlexStart,
                        "flex-end" => crate::layout::AlignItems::FlexEnd,
                        "center" => crate::layout::AlignItems::Center,
                        "stretch" => crate::layout::AlignItems::Stretch,
                        "baseline" => crate::layout::AlignItems::Baseline,
                        _ => return Err(anyhow!("Invalid align: {}", value)),
                    });
                },
                "padding" => {
                    if let Ok(padding) = value.parse::<f32>() {
                        layout = layout.padding(padding);
                    } else {
                        return Err(anyhow!("Invalid padding: {}", value));
                    }
                },
                "margin" => {
                    if let Ok(margin) = value.parse::<f32>() {
                        layout = layout.margin(margin);
                    } else {
                        return Err(anyhow!("Invalid margin: {}", value));
                    }
                },
                "gap" => {
                    if let Ok(gap) = value.parse::<f32>() {
                        layout = layout.gap(gap);
                    } else {
                        return Err(anyhow!("Invalid gap: {}", value));
                    }
                },
                "grow" => {
                    if let Ok(grow) = value.parse::<f32>() {
                        layout = layout.grow(grow);
                    } else {
                        return Err(anyhow!("Invalid grow: {}", value));
                    }
                },
                "shrink" => {
                    if let Ok(shrink) = value.parse::<f32>() {
                        layout = layout.shrink(shrink);
                    } else {
                        return Err(anyhow!("Invalid shrink: {}", value));
                    }
                },
                _ => {
                    return Err(anyhow!("Unknown layout property: {}", key));
                }
            }
        }
        
        Ok(layout)
    }
    
    /// Parse a style string into a style object
    pub fn parse_style(&self, input: &str) -> Result<Style> {
        // Simple parsing for now - in a real implementation, this would parse CSS-like syntax
        // Format: "background-color:#ff0000; color:#000000; border-radius:5"
        
        let mut style = Style::new();
        
        for part in input.split(';') {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            
            let key_value: Vec<&str> = part.split(':').collect();
            if key_value.len() != 2 {
                return Err(anyhow!("Invalid style format: {}", part));
            }
            
            let key = key_value[0].trim();
            let value = key_value[1].trim();
            
            match key {
                "background-color" | "background" => {
                    if let Some(color) = parse_color(value) {
                        style = style.background_color(color);
                    } else {
                        return Err(anyhow!("Invalid color: {}", value));
                    }
                },
                "color" | "foreground-color" => {
                    if let Some(color) = parse_color(value) {
                        style = style.foreground_color(color);
                    } else {
                        return Err(anyhow!("Invalid color: {}", value));
                    }
                },
                "border-color" => {
                    if let Some(color) = parse_color(value) {
                        style = style.border_color(color);
                    } else {
                        return Err(anyhow!("Invalid color: {}", value));
                    }
                },
                "border-width" => {
                    if let Ok(width) = value.parse::<f32>() {
                        style = style.border_width(width);
                    } else {
                        return Err(anyhow!("Invalid border width: {}", value));
                    }
                },
                "border-radius" => {
                    if let Ok(radius) = value.parse::<f32>() {
                        style = style.border_radius(radius);
                    } else {
                        return Err(anyhow!("Invalid border radius: {}", value));
                    }
                },
                "width" => {
                    if let Ok(width) = value.parse::<f32>() {
                        style = style.width(width);
                    } else {
                        return Err(anyhow!("Invalid width: {}", value));
                    }
                },
                "height" => {
                    if let Ok(height) = value.parse::<f32>() {
                        style = style.height(height);
                    } else {
                        return Err(anyhow!("Invalid height: {}", value));
                    }
                },
                "font-size" => {
                    if let Ok(size) = value.parse::<f32>() {
                        style = style.font_size(size);
                    } else {
                        return Err(anyhow!("Invalid font size: {}", value));
                    }
                },
                "opacity" => {
                    if let Ok(opacity) = value.parse::<f32>() {
                        style = style.opacity(opacity);
                    } else {
                        return Err(anyhow!("Invalid opacity: {}", value));
                    }
                },
                _ => {
                    return Err(anyhow!("Unknown style property: {}", key));
                }
            }
        }
        
        Ok(style)
    }
}

/// Parse a color string into a Color object
fn parse_color(input: &str) -> Option<crate::styling::Color> {
    // Handle hex colors
    if input.starts_with('#') {
        return crate::styling::Color::from_hex(input);
    }
    
    // Handle rgb/rgba function syntax
    if input.starts_with("rgb(") || input.starts_with("rgba(") {
        let is_rgba = input.starts_with("rgba(");
        let content = if is_rgba {
            input.trim_start_matches("rgba(").trim_end_matches(')')
        } else {
            input.trim_start_matches("rgb(").trim_end_matches(')')
        };
        
        let parts: Vec<&str> = content.split(',').collect();
        
        if (is_rgba && parts.len() == 4) || (!is_rgba && parts.len() == 3) {
            let r = parts[0].trim().parse::<f32>().ok()? / 255.0;
            let g = parts[1].trim().parse::<f32>().ok()? / 255.0;
            let b = parts[2].trim().parse::<f32>().ok()? / 255.0;
            
            if is_rgba {
                let a = parts[3].trim().parse::<f32>().ok()?;
                Some(crate::styling::Color::rgba(r, g, b, a))
            } else {
                Some(crate::styling::Color::rgb(r, g, b))
            }
        } else {
            None
        }
    } else {
        // Handle named colors
        match input {
            "black" => Some(crate::styling::Color::rgb(0.0, 0.0, 0.0)),
            "white" => Some(crate::styling::Color::rgb(1.0, 1.0, 1.0)),
            "red" => Some(crate::styling::Color::rgb(1.0, 0.0, 0.0)),
            "green" => Some(crate::styling::Color::rgb(0.0, 1.0, 0.0)),
            "blue" => Some(crate::styling::Color::rgb(0.0, 0.0, 1.0)),
            "yellow" => Some(crate::styling::Color::rgb(1.0, 1.0, 0.0)),
            "cyan" => Some(crate::styling::Color::rgb(0.0, 1.0, 1.0)),
            "magenta" => Some(crate::styling::Color::rgb(1.0, 0.0, 1.0)),
            "gray" | "grey" => Some(crate::styling::Color::rgb(0.5, 0.5, 0.5)),
            "transparent" => Some(crate::styling::Color::rgba(0.0, 0.0, 0.0, 0.0)),
            _ => None,
        }
    }
}