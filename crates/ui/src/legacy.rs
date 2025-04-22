/// Legacy HTML rendering functions
///
/// These utility functions render UI elements to HTML.
/// This is mainly for compatibility with older code and should not be used for new projects.

#[derive(Clone, Debug)]
pub enum ElementLegacy {
    Container {
        attributes: Vec<Attribute>,
        children: Vec<ElementLegacy>,
        events: Vec<Event>,
    },
    Text {
        attributes: Vec<Attribute>,
        text: String,
    },
    Button {
        attributes: Vec<Attribute>,
        events: Vec<Event>,
        text: String,
    },
    Input {
        attributes: Vec<Attribute>,
        events: Vec<Event>,
    },
    Image {
        attributes: Vec<Attribute>,
    },
    ListView {
        attributes: Vec<Attribute>,
        items: Vec<String>,
        item_builder: Box<dyn Fn(String) -> ElementLegacy>,
        events: Vec<Event>,
    },
    Modal {
        attributes: Vec<Attribute>,
        title: String,
        content: Vec<ElementLegacy>,
        is_open: bool,
        events: Vec<Event>,
    },
    TabContainer {
        attributes: Vec<Attribute>,
        tabs: Vec<(String, ElementLegacy)>,
        active_tab: usize,
        events: Vec<Event>,
    },
    Accordion {
        attributes: Vec<Attribute>,
        items: Vec<(String, ElementLegacy, bool)>,
        allow_multiple: bool,
        events: Vec<Event>,
    },
    DropdownMenu {
        attributes: Vec<Attribute>,
        label: String,
        items: Vec<(String, String)>, // (label, value)
        selected_index: Option<usize>,
        is_open: bool,
        events: Vec<Event>,
    },
    Custom {
        name: String,
        attributes: Vec<Attribute>,
        children: Vec<ElementLegacy>,
        events: Vec<Event>,
    },
}

impl ElementLegacy {
    pub fn compile(&self) -> String {
        match self {
            ElementLegacy::Container {
                attributes,
                children,
                events,
            } => {
                let mut html = String::from("<div");
                html.push_str(&format_attributes(attributes));
                html.push_str(&format_events(events));
                html.push_str(">");

                for child in children {
                    html.push_str(&child.compile());
                }

                html.push_str("</div>");
                html
            }
            ElementLegacy::Text { attributes, text } => {
                let mut html = String::from("<span");
                html.push_str(&format_attributes(attributes));
                html.push_str(">");
                html.push_str(text);
                html.push_str("</span>");
                html
            }
            ElementLegacy::Button {
                attributes,
                events,
                text,
            } => {
                let mut html = String::from("<button");
                html.push_str(&format_attributes(attributes));
                html.push_str(&format_events(events));
                html.push_str(">");
                html.push_str(text);
                html.push_str("</button>");
                html
            }
            ElementLegacy::Input { attributes, events } => {
                let mut html = String::from("<input");
                html.push_str(&format_attributes(attributes));
                html.push_str(&format_events(events));
                html.push_str(" />");
                html
            }
            ElementLegacy::Image { attributes } => {
                let mut html = String::from("<img");
                html.push_str(&format_attributes(attributes));
                html.push_str(" />");
                html
            }
            ElementLegacy::ListView {
                attributes,
                items,
                item_builder,
                events,
            } => {
                let mut html = String::from("<ul");
                html.push_str(&format_attributes(attributes));
                html.push_str(&format_events(events));
                html.push_str(">");

                for item in items {
                    html.push_str("<li>");
                    let item_element = item_builder(item.clone());
                    html.push_str(&item_element.compile());
                    html.push_str("</li>");
                }

                html.push_str("</ul>");
                html
            }
            ElementLegacy::Modal {
                attributes,
                title,
                content,
                is_open,
                events,
            } => {
                // If modal is not open, return an empty hidden container
                if !is_open {
                    return String::from("<div hidden></div>");
                }

                // Modal overlay with attributes
                let mut html = String::from("<div class=\"modal-overlay\"");

                // Add other attributes (dimensions, colors, etc.)
                html.push_str(&format_attributes(attributes));

                // Add events
                html.push_str(&format_events(events));
                html.push_str(">");

                // Modal dialog
                html.push_str("<div class=\"modal-dialog\">");

                // Modal header with title and close button
                html.push_str("<div class=\"modal-header\">");
                html.push_str(&format!("<span class=\"modal-title\">{}</span>", title));

                // Close button with first event from events (assuming it's the close handler)
                html.push_str("<button class=\"modal-close-button\"");
                if !events.is_empty() {
                    html.push_str(&format_events(&[events[0].clone()]));
                }
                html.push_str(">×</button>");
                html.push_str("</div>");

                // Modal body with content
                html.push_str("<div class=\"modal-body\">");
                for child in content {
                    html.push_str(&child.compile());
                }
                html.push_str("</div>");

                // Close dialog and overlay
                html.push_str("</div></div>");
                html
            }
            ElementLegacy::TabContainer {
                attributes,
                tabs,
                active_tab,
                events,
            } => {
                // Container for the entire tab component
                let mut html = String::from("<div class=\"tab-container\"");
                html.push_str(&format_attributes(attributes));
                html.push_str(&format_events(events));
                html.push_str(">");

                // Tab headers
                html.push_str("<div class=\"tab-headers\">");
                for (index, (label, _)) in tabs.iter().enumerate() {
                    html.push_str(&format!(
                        "<div class=\"tab-header{}\"{}>{}</div>",
                        if index == *active_tab { " active" } else { "" },
                        if !events.is_empty() {
                            format!(
                                " data-tab-index=\"{}\" {}",
                                index,
                                format_events(&[events[0].clone()])
                            )
                        } else {
                            String::new()
                        },
                        label
                    ));
                }
                html.push_str("</div>");

                // Tab content
                html.push_str("<div class=\"tab-content\">");
                for (index, (_, content)) in tabs.iter().enumerate() {
                    html.push_str(&format!(
                        "<div class=\"tab-panel{}\">{}</div>",
                        if index == *active_tab {
                            " active"
                        } else {
                            " hidden"
                        },
                        content.compile()
                    ));
                }
                html.push_str("</div>");

                html.push_str("</div>");
                html
            }
            ElementLegacy::Accordion {
                attributes,
                items,
                allow_multiple,
                events,
            } => {
                // Container for the accordion
                let mut html = String::from("<div class=\"accordion\"");
                html.push_str(&format_attributes(attributes));

                // Add data attribute for allow_multiple
                html.push_str(&format!(
                    " data-allow-multiple=\"{}\"",
                    if *allow_multiple { "true" } else { "false" }
                ));

                html.push_str(&format_events(events));
                html.push_str(">");

                // Accordion items
                for (index, (label, content, is_expanded)) in items.iter().enumerate() {
                    // Item container
                    html.push_str(&format!(
                        "<div class=\"accordion-item\" data-index=\"{}\">",
                        index
                    ));

                    // Item header
                    html.push_str(&format!(
                        "<div class=\"accordion-header\"{}>{}<span class=\"accordion-icon\">{}</span></div>",
                        if !events.is_empty() { format_events(&[events[0].clone()]) } else { String::new() },
                        label,
                        if *is_expanded { "▼" } else { "▶" }
                    ));

                    // Item content
                    html.push_str(&format!(
                        "<div class=\"accordion-content{}\">{}</div>",
                        if *is_expanded { "" } else { " hidden" },
                        content.compile()
                    ));

                    html.push_str("</div>");
                }

                html.push_str("</div>");
                html
            }
            ElementLegacy::DropdownMenu {
                attributes,
                label,
                items,
                selected_index,
                is_open,
                events,
            } => {
                // Main dropdown container
                let mut html = String::from("<div class=\"dropdown\"");
                html.push_str(&format_attributes(attributes));
                html.push_str(&format!(" data-is-open=\"{}\"", is_open));
                html.push_str(">");

                // Get selected item label
                let selected_label = selected_index
                    .and_then(|idx| items.get(idx))
                    .map(|(label, _)| label.clone())
                    .unwrap_or_else(|| label.clone());

                // Dropdown trigger button
                html.push_str("<button class=\"dropdown-trigger\" type=\"button\"");

                // Add toggle event to trigger
                if !events.is_empty() {
                    let toggle_events: Vec<Event> = events
                        .iter()
                        .filter(|e| e.name == "toggle")
                        .cloned()
                        .collect();

                    html.push_str(&format_events(&toggle_events));
                }

                html.push_str(">");

                // Selected text
                html.push_str(&format!(
                    "<span class=\"dropdown-label\">{}</span>",
                    selected_label
                ));

                // Dropdown arrow
                html.push_str(&format!(
                    "<span class=\"dropdown-arrow\">{}</span>",
                    if *is_open { "▲" } else { "▼" }
                ));

                html.push_str("</button>");

                // Create dropdown menu items if open
                if *is_open {
                    html.push_str("<div class=\"dropdown-menu\">");

                    for (index, (label, value)) in items.iter().enumerate() {
                        let is_selected = selected_index.map_or(false, |idx| idx == index);

                        // Item div
                        html.push_str(&format!(
                            "<div class=\"dropdown-item{}\" data-value=\"{}\" data-index=\"{}\"",
                            if is_selected { " selected" } else { "" },
                            value,
                            index
                        ));

                        // Add select event
                        if !events.is_empty() {
                            let select_events: Vec<Event> = events
                                .iter()
                                .filter(|e| e.name == "select")
                                .cloned()
                                .collect();

                            html.push_str(&format_events(&select_events));
                        }

                        html.push_str(">");

                        // Item label
                        html.push_str(&format!("<span>{}</span>", label));

                        html.push_str("</div>");
                    }

                    html.push_str("</div>");
                }

                html.push_str("</div>");
                html
            }
            ElementLegacy::Custom {
                name,
                attributes,
                children,
                events,
            } => {
                let mut html = format!("<{}", name);
                html.push_str(&format_attributes(attributes));
                html.push_str(&format_events(events));
                html.push_str(">");

                for child in children {
                    html.push_str(&child.compile());
                }

                html.push_str(&format!("</{}>", name));
                html
            }
        }
    }
}

// Legacy HTML rendering functions
//
// These utility functions render UI elements to HTML.
// This is mainly for compatibility with older code and should not be used for new projects.

use crate::dsl::Attribute;
use crate::dsl::Event;
use std::collections::HashMap;

// Import required types
use crate::dsl::{Element, EventType};

/// Formats a list of attributes into an HTML string
fn format_attributes(attributes: &[Attribute]) -> String {
    let mut result = String::new();
    for attr in attributes {
        match attr {
            Attribute::String(name, value, _) => {
                result.push_str(&format!(" {}=\"{}\"", name, value));
            }
            Attribute::Number(name, value, _) => {
                result.push_str(&format!(" {}=\"{}\"", name, value));
            }
            Attribute::Bool(name, value, _) => {
                if *value {
                    result.push_str(&format!(" {}=\"true\"", name));
                }
            }
            Attribute::StringArray(name, values, _) => {
                let joined = values.join(" ");
                result.push_str(&format!(" {}=\"{}\"", name, joined));
            }
            Attribute::NumberArray(name, values, _) => {
                let joined = values
                    .iter()
                    .map(|v| v.to_string())
                    .collect::<Vec<_>>()
                    .join(" ");
                result.push_str(&format!(" {}=\"{}\"", name, joined));
            }
            // For more complex attributes, we'll need more specific handling
            _ => {}
        }
    }
    result
}

/// Format events as HTML data attributes
fn format_events(events: &[Event]) -> String {
    let mut result = String::new();
    for event in events {
        let params_json = if event.params.is_empty() {
            "{}".to_string()
        } else {
            // Convert params to JSON
            let params_str = event
                .params
                .iter()
                .map(|(k, v)| format!("\"{}\":\"{}\"", k, v))
                .collect::<Vec<_>>()
                .join(",");
            format!("{{{}}}", params_str)
        };

        result.push_str(&format!(
            " data-event-{}=\"{}\" data-event-{}-params='{}'",
            event.name, event.event_id, event.name, params_json
        ));
    }
    result
}

/// Generate HTML for a UI element
pub fn generate_html(element: &Element) -> String {
    match element {
        // ... existing code ...
        Element::Container {
            attributes,
            children,
            events,
        } => {
            let mut html = String::from("<div");
            html.push_str(&format_attributes(attributes));
            html.push_str(&format_events(events));
            html.push_str(">");

            for child in children {
                html.push_str(&generate_html(child));
            }

            html.push_str("</div>");
            html
        }
        Element::Text {
            attributes,
            events,
            content,
        } => {
            let mut html = String::from("<span");
            html.push_str(&format_attributes(attributes));
            html.push_str(&format_events(events));
            html.push_str(">");
            html.push_str(content);
            html.push_str("</span>");
            html
        }
        Element::Image {
            attributes,
            events,
            src,
        } => {
            let mut html = String::from("<img");
            html.push_str(&format!(" src=\"{}\"", src));
            html.push_str(&format_attributes(attributes));
            html.push_str(&format_events(events));
            html.push_str(">");
            html
        }
        Element::Input {
            attributes,
            events,
            value,
            kind,
        } => {
            let mut html = String::from("<input");
            html.push_str(&format!(" type=\"{}\"", kind));
            html.push_str(&format!(" value=\"{}\"", value));
            html.push_str(&format_attributes(attributes));
            html.push_str(&format_events(events));
            html.push_str(">");
            html
        }
        Element::Button {
            attributes,
            events,
            children,
        } => {
            let mut html = String::from("<button");
            html.push_str(&format_attributes(attributes));
            html.push_str(&format_events(events));
            html.push_str(">");

            for child in children {
                html.push_str(&generate_html(child));
            }

            html.push_str("</button>");
            html
        }
        Element::Select {
            attributes,
            events,
            options,
            value,
        } => {
            let mut html = String::from("<select");
            html.push_str(&format_attributes(attributes));

            // For select elements, we usually want the change event
            if !events.is_empty() {
                let mut toggle_events: Vec<Event> = events
                    .iter()
                    .filter(|e| e.name == "change")
                    .cloned()
                    .collect();

                if toggle_events.is_empty() && !events.is_empty() {
                    // If no change event, use the first event
                    toggle_events.push(events[0].clone());
                }

                html.push_str(&format_events(&toggle_events));
            }

            html.push_str(">");

            // Add a placeholder option if provided
            if options.is_empty() {
                html.push_str("<option value=\"\" disabled selected>Select an option</option>");
            }

            // Add all options
            for (option_value, label) in options {
                let selected = if let Some(selected_value) = value {
                    selected_value == option_value
                } else {
                    false
                };

                html.push_str(&format!(
                    "<option value=\"{}\"{}>{}</option>",
                    option_value,
                    if selected { " selected" } else { "" },
                    label
                ));
            }

            html.push_str("</select>");
            html
        }
        Element::TabContainer {
            attributes,
            tabs,
            active_tab,
            events,
        } => {
            let mut html = String::from("<div class=\"tab-container\"");
            html.push_str(&format_attributes(attributes));
            html.push_str(&format_events(events));
            html.push_str(">");

            // Tab headers
            html.push_str("<div class=\"tab-headers\">");

            for (index, (label, _)) in tabs.iter().enumerate() {
                let is_active = *active_tab == index;

                html.push_str(&format!(
                    "<div class=\"tab-header{}\"{}>{}</div>",
                    if is_active { " active" } else { "" },
                    if !events.is_empty() {
                        format!(
                            " data-tab-index=\"{}\" {}",
                            index,
                            format_events(&[events[0].clone()])
                        )
                    } else {
                        String::new()
                    },
                    label
                ));
            }

            html.push_str("</div>");

            // Tab content
            html.push_str("<div class=\"tab-content\">");

            if let Some((_, content)) = tabs.get(*active_tab) {
                html.push_str(&generate_html(content));
            }

            html.push_str("</div>");
            html.push_str("</div>");
            html
        }
        Element::Accordion {
            attributes,
            items,
            events,
            ..
        } => {
            let mut html = String::from("<div class=\"accordion\"");
            html.push_str(&format_attributes(attributes));
            html.push_str(&format_events(events));
            html.push_str(">");

            for (index, (label, content, is_expanded)) in items.iter().enumerate() {
                html.push_str(&format!(
                    "<div class=\"accordion-item\">
                        <div class=\"accordion-header{}\" {}>
                            {}
                            <span class=\"accordion-icon\">{}</span>
                        </div>
                        <div class=\"accordion-content{}\" style=\"{}\">{}</div>
                    </div>",
                    if *is_expanded { " expanded" } else { "" },
                    if !events.is_empty() {
                        format_events(&[events[0].clone()])
                    } else {
                        String::new()
                    },
                    label,
                    if *is_expanded { "−" } else { "+" },
                    if *is_expanded { " expanded" } else { "" },
                    if *is_expanded {
                        "display: block;"
                    } else {
                        "display: none;"
                    },
                    generate_html(content)
                ));
            }

            html.push_str("</div>");
            html
        }
        Element::Dropdown {
            attributes,
            label,
            content,
            is_open,
            events,
        } => {
            let mut html = String::from("<div class=\"dropdown\"");
            html.push_str(&format_attributes(attributes));

            // For dropdowns, we usually want the toggle event
            if !events.is_empty() {
                let mut toggle_events: Vec<Event> = events
                    .iter()
                    .filter(|e| e.name == "toggle")
                    .cloned()
                    .collect();

                if toggle_events.is_empty() && !events.is_empty() {
                    // If no toggle event, use the first event
                    toggle_events.push(events[0].clone());
                }

                html.push_str(&format_events(&toggle_events));
            }

            html.push_str(">");

            // Dropdown label/trigger
            html.push_str(&format!(
                "<div class=\"dropdown-label\">{} <span class=\"dropdown-icon\">{}</span></div>",
                generate_html(label),
                if *is_open { "▲" } else { "▼" }
            ));

            // Dropdown content
            html.push_str(&format!(
                "<div class=\"dropdown-content{}\" style=\"{}\">{}",
                if *is_open { " open" } else { "" },
                if *is_open {
                    "display: block;"
                } else {
                    "display: none;"
                },
                generate_html(content)
            ));

            html.push_str("</div>");
            html.push_str("</div>");
            html
        }
        _ => {
            // For other elements we don't have specific HTML representations yet
            "<div>Unsupported element</div>".to_string()
        }
    }
}
