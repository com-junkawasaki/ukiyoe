//! UI DSL Parser
//!
//! This module provides a parser for the UI DSL.

use anyhow::Result;
use serde_json::Value;
use std::collections::HashMap;

use crate::dsl::{Element, Attribute, Event};

/// Parser for UI DSL
pub struct Parser;

impl Parser {
    /// Parse a JSON string into an Element
    pub fn parse_json(json: &str) -> Result<Element> {
        let value: Value = serde_json::from_str(json)?;
        Self::parse_value(&value)
    }
    
    /// Parse a JSON value into an Element
    pub fn parse_value(value: &Value) -> Result<Element> {
        match value {
            Value::Object(obj) => {
                // Get the element type
                let element_type = obj.get("type")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| anyhow::anyhow!("Element must have a 'type' field"))?
                    .to_string();
                
                // Create the element
                let mut element = Element::new(element_type);
                
                // Parse ID
                if let Some(id) = obj.get("id").and_then(|v| v.as_str()) {
                    element.id = Some(id.to_string());
                }
                
                // Parse class
                if let Some(class) = obj.get("class").and_then(|v| v.as_str()) {
                    element.class = Some(class.to_string());
                }
                
                // Parse attributes
                if let Some(attrs) = obj.get("attributes").and_then(|v| v.as_object()) {
                    for (key, value) in attrs {
                        if let Some(attr) = Self::parse_attribute(key, value)? {
                            element.attributes.push(attr);
                        }
                    }
                }
                
                // Parse events
                if let Some(events) = obj.get("events").and_then(|v| v.as_array()) {
                    for event_value in events {
                        if let Some(event) = Self::parse_event(event_value)? {
                            element.events.push(event);
                        }
                    }
                }
                
                // Parse children
                if let Some(children) = obj.get("children").and_then(|v| v.as_array()) {
                    for child_value in children {
                        let child = Self::parse_value(child_value)?;
                        element.children.push(child);
                    }
                }
                
                Ok(element)
            }
            _ => Err(anyhow::anyhow!("Root element must be an object")),
        }
    }
    
    /// Parse a JSON value into an Attribute
    fn parse_attribute(name: &str, value: &Value) -> Result<Option<Attribute>> {
        match value {
            Value::String(s) => Ok(Some(Attribute::String(name.to_string(), s.clone()))),
            Value::Number(n) => Ok(Some(Attribute::Number(name.to_string(), n.as_f64().unwrap_or(0.0)))),
            Value::Bool(b) => Ok(Some(Attribute::Boolean(name.to_string(), *b))),
            Value::Array(arr) => {
                // Check if it's an array of strings or numbers
                if arr.iter().all(|v| v.is_string()) {
                    let strings = arr.iter()
                        .filter_map(|v| v.as_str())
                        .map(|s| s.to_string())
                        .collect();
                    Ok(Some(Attribute::StringArray(name.to_string(), strings)))
                } else if arr.iter().all(|v| v.is_number()) {
                    let numbers = arr.iter()
                        .filter_map(|v| v.as_f64())
                        .collect();
                    Ok(Some(Attribute::NumberArray(name.to_string(), numbers)))
                } else {
                    Err(anyhow::anyhow!("Array must contain all strings or all numbers"))
                }
            }
            Value::Object(obj) => {
                // Recursively parse nested attributes
                let mut nested = HashMap::new();
                for (key, val) in obj {
                    if let Some(attr) = Self::parse_attribute(key, val)? {
                        nested.insert(key.clone(), attr);
                    }
                }
                Ok(Some(Attribute::Object(name.to_string(), nested)))
            }
            Value::Null => Ok(None),
        }
    }
    
    /// Parse a JSON value into an Event
    fn parse_event(value: &Value) -> Result<Option<Event>> {
        match value {
            Value::Object(obj) => {
                // Get the event name
                let name = obj.get("name")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| anyhow::anyhow!("Event must have a 'name' field"))?
                    .to_string();
                
                // Get the event ID
                let event_id = obj.get("eventId")
                    .and_then(|v| v.as_str())
                    .ok_or_else(|| anyhow::anyhow!("Event must have an 'eventId' field"))?
                    .to_string();
                
                // Parse event parameters
                let mut params = HashMap::new();
                if let Some(event_params) = obj.get("params").and_then(|v| v.as_object()) {
                    for (key, val) in event_params {
                        if let Some(value) = val.as_str() {
                            params.insert(key.clone(), value.to_string());
                        }
                    }
                }
                
                Ok(Some(Event {
                    name,
                    event_id,
                    params,
                }))
            }
            _ => Err(anyhow::anyhow!("Event must be an object")),
        }
    }
}