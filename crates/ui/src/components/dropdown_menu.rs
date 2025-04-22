//! Dropdown Menu Component
//!
//! This module provides a dropdown menu component that can be toggled open/closed
//! and contains a list of selectable items.

use std::collections::HashMap;

use crate::components::Component;
use crate::dsl::{Attribute, Element, Event};
use crate::layout::{AlignItems, FlexDirection, JustifyContent, Layout};
use crate::styling::{Border, Color, Dimension, Spacing, Style, StyleProperties};

/// Dropdown Menu Component
#[derive(Debug, Clone)]
pub struct DropdownMenu {
    /// Label for the dropdown trigger
    pub label: String,
    /// Menu items (label, value) pairs
    pub items: Vec<(String, String)>,
    /// Currently selected item index (if any)
    pub selected_index: Option<usize>,
    /// Whether the dropdown is currently open
    pub is_open: bool,
    /// Width of the dropdown
    pub width: Option<Dimension>,
    /// Maximum height of the dropdown menu (scrolls if items exceed this)
    pub max_height: Option<Dimension>,
    /// Style for the dropdown
    pub style: Option<StyleProperties>,
    /// Event for selection change
    pub on_select: Option<Event>,
    /// Event for dropdown toggle
    pub on_toggle: Option<Event>,
    /// Additional attributes
    pub attributes: Vec<Attribute>,
}

impl Default for DropdownMenu {
    fn default() -> Self {
        Self {
            label: "Select an option".to_string(),
            items: Vec::new(),
            selected_index: None,
            is_open: false,
            width: None,
            max_height: None,
            style: None,
            on_select: None,
            on_toggle: None,
            attributes: Vec::new(),
        }
    }
}

impl DropdownMenu {
    /// Create a new dropdown menu
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            ..Default::default()
        }
    }

    /// Add an item to the dropdown
    pub fn add_item(&mut self, label: impl Into<String>, value: impl Into<String>) {
        self.items.push((label.into(), value.into()));
    }

    /// Add an item to the dropdown (builder pattern)
    pub fn with_item(mut self, label: impl Into<String>, value: impl Into<String>) -> Self {
        self.add_item(label, value);
        self
    }

    /// Add multiple items to the dropdown
    pub fn with_items(mut self, items: Vec<(impl Into<String>, impl Into<String>)>) -> Self {
        for (label, value) in items {
            self.add_item(label, value);
        }
        self
    }

    /// Set the selected item by index
    pub fn with_selected_index(mut self, index: usize) -> Self {
        if index < self.items.len() {
            self.selected_index = Some(index);
        }
        self
    }

    /// Set the dropdown as open or closed
    pub fn with_is_open(mut self, is_open: bool) -> Self {
        self.is_open = is_open;
        self
    }

    /// Set the width of the dropdown
    pub fn with_width(mut self, width: impl Into<Dimension>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// Set the maximum height of the dropdown menu
    pub fn with_max_height(mut self, height: impl Into<Dimension>) -> Self {
        self.max_height = Some(height.into());
        self
    }

    /// Set the style for the dropdown
    pub fn with_style(mut self, style: impl Into<StyleProperties>) -> Self {
        self.style = Some(style.into());
        self
    }

    /// Set the on_select event
    pub fn with_on_select(
        mut self,
        event_id: impl Into<String>,
        params: Option<Vec<(String, String)>>,
    ) -> Self {
        let mut event_params = HashMap::new();
        if let Some(p) = params {
            for (key, value) in p {
                event_params.insert(key, value);
            }
        }

        self.on_select = Some(Event {
            name: "select".to_string(),
            event_id: event_id.into(),
            params: event_params,
        });

        self
    }

    /// Set the on_toggle event
    pub fn with_on_toggle(
        mut self,
        event_id: impl Into<String>,
        params: Option<Vec<(String, String)>>,
    ) -> Self {
        let mut event_params = HashMap::new();
        if let Some(p) = params {
            for (key, value) in p {
                event_params.insert(key, value);
            }
        }

        self.on_toggle = Some(Event {
            name: "toggle".to_string(),
            event_id: event_id.into(),
            params: event_params,
        });

        self
    }
}

impl Component for DropdownMenu {
    fn build(self) -> Element {
        self.into()
    }
}

impl From<DropdownMenu> for Element {
    fn from(dropdown: DropdownMenu) -> Self {
        // Main container
        let mut container_attributes = Vec::new();

        // Add user-defined attributes
        container_attributes.extend(dropdown.attributes.clone());

        // Add width if specified
        if let Some(width) = dropdown.width {
            match width {
                Dimension::Pixels(px) => {
                    container_attributes.push(Attribute::Number(
                        "width".to_string(),
                        px,
                        "px".to_string(),
                    ));
                }
                Dimension::Percent(pct) => {
                    container_attributes.push(Attribute::Number(
                        "width".to_string(),
                        pct,
                        "%".to_string(),
                    ));
                }
                _ => {}
            }
        }

        // Get selected item label
        let selected_label = dropdown
            .selected_index
            .and_then(|idx| dropdown.items.get(idx))
            .map(|(label, _)| label.clone())
            .unwrap_or_else(|| dropdown.label.clone());

        // Create events
        let mut events = Vec::new();
        if let Some(toggle_event) = dropdown.on_toggle {
            events.push(toggle_event);
        }

        // Set data attributes
        container_attributes.push(Attribute::String(
            "data-is-open".to_string(),
            dropdown.is_open.to_string(),
            "".to_string(),
        ));

        // Dropdown trigger button
        let trigger = Element::new("button")
            .with_attributes(vec![
                Attribute::String(
                    "class".to_string(),
                    "dropdown-trigger".to_string(),
                    "".to_string(),
                ),
                Attribute::String("type".to_string(), "button".to_string(), "".to_string()),
            ])
            .with_events(events.clone())
            .with_children(vec![
                // Selected text
                Element::new("span")
                    .with_attribute(Attribute::String(
                        "class".to_string(),
                        "dropdown-label".to_string(),
                        "".to_string(),
                    ))
                    .with_attribute(Attribute::String(
                        "content".to_string(),
                        selected_label,
                        "".to_string(),
                    )),
                // Dropdown arrow
                Element::new("span")
                    .with_attribute(Attribute::String(
                        "class".to_string(),
                        "dropdown-arrow".to_string(),
                        "".to_string(),
                    ))
                    .with_attribute(Attribute::String(
                        "content".to_string(),
                        if dropdown.is_open { "▲" } else { "▼" },
                        "".to_string(),
                    )),
            ]);

        // Create dropdown menu items if open
        let menu_items = if dropdown.is_open {
            let mut items = Vec::new();

            for (index, (label, value)) in dropdown.items.iter().enumerate() {
                let is_selected = dropdown.selected_index.map_or(false, |idx| idx == index);

                // Create item element
                let mut item_events = Vec::new();
                if let Some(select_event) = dropdown.on_select.clone() {
                    let mut event = select_event;
                    event.params.insert("index".to_string(), index.to_string());
                    event.params.insert("value".to_string(), value.clone());
                    item_events.push(event);
                }

                let item = Element::new("div")
                    .with_attributes(vec![
                        Attribute::String(
                            "class".to_string(),
                            format!(
                                "dropdown-item{}",
                                if is_selected { " selected" } else { "" }
                            ),
                            "".to_string(),
                        ),
                        Attribute::String("data-value".to_string(), value.clone(), "".to_string()),
                        Attribute::String(
                            "data-index".to_string(),
                            index.to_string(),
                            "".to_string(),
                        ),
                    ])
                    .with_events(item_events)
                    .with_child(Element::new("span").with_attribute(Attribute::String(
                        "content".to_string(),
                        label.clone(),
                        "".to_string(),
                    )));

                items.push(item);
            }

            // Create dropdown menu container
            let mut menu_attributes = vec![Attribute::String(
                "class".to_string(),
                "dropdown-menu".to_string(),
                "".to_string(),
            )];

            // Add max height if specified
            if let Some(max_height) = dropdown.max_height {
                match max_height {
                    Dimension::Pixels(px) => {
                        menu_attributes.push(Attribute::Number(
                            "max-height".to_string(),
                            px,
                            "px".to_string(),
                        ));
                    }
                    Dimension::Percent(pct) => {
                        menu_attributes.push(Attribute::Number(
                            "max-height".to_string(),
                            pct,
                            "%".to_string(),
                        ));
                    }
                    _ => {}
                }
            }

            // Create menu element with items
            vec![Element::new("div")
                .with_attributes(menu_attributes)
                .with_children(items)]
        } else {
            Vec::new()
        };

        // Create main container with trigger and menu
        Element::new("div")
            .with_attribute(Attribute::String(
                "class".to_string(),
                "dropdown".to_string(),
                "".to_string(),
            ))
            .with_attributes(container_attributes)
            .with_child(trigger)
            .with_children(menu_items)
    }
}
