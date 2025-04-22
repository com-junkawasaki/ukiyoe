//! Tab and Accordion Component Examples
//!
//! This module provides examples of using the TabContainer and Accordion components.

#[cfg(feature = "core")]
use hokusai_core::elm::{ElmApp, Update, View};
#[cfg(feature = "core")]
use hokusai_core::message::Message;
#[cfg(feature = "core")]
use hokusai_core::model::Model;
#[cfg(feature = "core")]
use hokusai_core::scene::{NodeId, Scene, VisualData};
#[cfg(all(feature = "core", feature = "pal"))]
use hokusai_pal::{Event, EventLoop, InputState, VirtualKeyCode, Window, WindowEvent};

#[cfg(not(feature = "core"))]
use crate::mock::scene::{NodeId, Scene, VisualData};

// Use local module imports
use crate::prelude::*;

/// Example function showing how to create a basic TabContainer
pub fn create_basic_tab_container() -> Element {
    // Create a tab container with 3 tabs
    let tab_container = TabContainer::new()
        .with_tab(
            "Home",
            Text::new("This is the home tab content.")
                .with_style(Style::new().font_size(16.0))
                .into(),
        )
        .with_tab(
            "Profile",
            Container::new()
                .with_style(Style::new().padding(10.0))
                .with_child(
                    Text::new("User Profile Information")
                        .with_style(Style::new().font_size(18.0).font_weight("bold")),
                )
                .with_child(Text::new("Name: John Doe").with_style(Style::new().margin_top(10.0)))
                .with_child(
                    Text::new("Email: john@example.com").with_style(Style::new().margin_top(5.0)),
                )
                .into(),
        )
        .with_tab(
            "Settings",
            Container::new()
                .with_style(Style::new().padding(10.0))
                .with_child(
                    Text::new("Application Settings")
                        .with_style(Style::new().font_size(18.0).font_weight("bold")),
                )
                .with_child(
                    Container::new()
                        .with_style(Style::new().margin_top(10.0))
                        .with_child(Text::new("Theme:"))
                        .with_child(
                            Container::new()
                                .with_style(
                                    Style::new()
                                        .flex_direction(FlexDirection::Row)
                                        .margin_top(5.0),
                                )
                                .with_child(Button::new("Light"))
                                .with_child(Button::new("Dark")),
                        ),
                )
                .into(),
        )
        .with_active_tab(0) // Set Home tab as active by default
        .with_width(Dimension::Percent(100.0))
        .with_height(Dimension::Pixels(300.0))
        .with_on_tab_change("TAB_CHANGED", None);

    // Convert to Element
    tab_container.into()
}

/// Example function showing how to create a styled TabContainer
pub fn create_styled_tab_container() -> Element {
    // Define custom style
    let container_style = StyleProperties::new()
        .with_attr("background-color", "#ffffff")
        .with_attr("border", "1px solid #e0e0e0")
        .with_attr("border-radius", "8px")
        .with_attr("box-shadow", "0 2px 4px rgba(0,0,0,0.1)");

    // Create tab container with style
    let tab_container = TabContainer::new()
        .with_tab(
            "Info",
            Text::new("Styled tab content example.")
                .with_style(
                    Style::new()
                        .font_size(16.0)
                        .color(Color::rgb(0.3, 0.3, 0.7)),
                )
                .into(),
        )
        .with_tab(
            "Details",
            Text::new("More details go here.")
                .with_style(
                    Style::new()
                        .font_size(16.0)
                        .color(Color::rgb(0.3, 0.7, 0.3)),
                )
                .into(),
        )
        .with_style(container_style)
        .with_width(Dimension::Percent(90.0))
        .with_height(Dimension::Pixels(250.0));

    // Convert to Element
    tab_container.into()
}

/// Example function showing how to create a basic Accordion
pub fn create_basic_accordion() -> Element {
    // Create an accordion with 3 items
    let accordion = Accordion::new()
        .with_item(
            "Section 1",
            Text::new("This is the content for section 1.")
                .with_style(Style::new().padding(10.0))
                .into(),
            true, // Expanded by default
        )
        .with_item(
            "Section 2",
            Container::new()
                .with_style(Style::new().padding(10.0))
                .with_child(Text::new("Content for section 2."))
                .with_child(
                    Container::new()
                        .with_style(
                            Style::new()
                                .margin_top(10.0)
                                .padding(5.0)
                                .background_color(Color::rgb(0.95, 0.95, 0.95)),
                        )
                        .with_child(Text::new("Additional information.")),
                )
                .into(),
            false, // Collapsed by default
        )
        .with_item(
            "Section 3",
            Text::new("This is the content for section 3.")
                .with_style(Style::new().padding(10.0))
                .into(),
            false, // Collapsed by default
        )
        .with_allow_multiple(true) // Allow multiple sections to be expanded
        .with_width(Dimension::Percent(100.0))
        .with_on_toggle("SECTION_TOGGLED", None);

    // Convert to Element
    accordion.into()
}

/// Example function showing how to create a styled Accordion
pub fn create_styled_accordion() -> Element {
    // Define custom style
    let accordion_style = StyleProperties::new()
        .with_attr("background-color", "#f9f9f9")
        .with_attr("border", "1px solid #d0d0d0")
        .with_attr("border-radius", "6px")
        .with_attr("box-shadow", "0 1px 3px rgba(0,0,0,0.12)");

    // Create styled accordion
    let accordion = Accordion::new()
        .with_item(
            "Features",
            Container::new()
                .with_style(Style::new().padding(15.0))
                .with_child(Text::new("• Feature 1: Responsive design"))
                .with_child(Text::new("• Feature 2: Dark mode support"))
                .with_child(Text::new("• Feature 3: Accessibility"))
                .into(),
            true, // Expanded
        )
        .with_item(
            "Requirements",
            Container::new()
                .with_style(Style::new().padding(15.0))
                .with_child(Text::new("• Requirement 1: Modern browser"))
                .with_child(Text::new("• Requirement 2: JavaScript enabled"))
                .into(),
            false, // Collapsed
        )
        .with_style(accordion_style)
        .with_width(Dimension::Percent(90.0));

    // Convert to Element
    accordion.into()
}

/// Example of using TabContainer and Accordion together
pub fn create_combined_example() -> Element {
    // Create a container for the combined demo
    let container = Container::new()
        .with_style(
            StyleProperties::new()
                .with_attr("padding", "20px")
                .with_attr("display", "flex")
                .with_attr("flex-direction", "column")
                .with_attr("gap", "30px"),
        )
        .with_child(
            Text::new("Tabs and Accordion Components")
                .with_style(Style::new().font_size(24.0).font_weight("bold")),
        )
        .with_child(
            Text::new("Tab Container Example:")
                .with_style(Style::new().font_size(18.0).margin_top(10.0)),
        )
        .with_child(create_basic_tab_container())
        .with_child(
            Text::new("Accordion Example:")
                .with_style(Style::new().font_size(18.0).margin_top(20.0)),
        )
        .with_child(create_basic_accordion());

    // Return the demo container
    container.into()
}

/// Model for tab and accordion example
#[derive(Debug, Clone, PartialEq)]
pub struct TabAccordionModel {
    pub active_tab: usize,
    pub expanded_sections: Vec<bool>,
}

impl Default for TabAccordionModel {
    fn default() -> Self {
        Self {
            active_tab: 0,
            expanded_sections: vec![true, false, false], // First section expanded by default
        }
    }
}

/// Messages for tab and accordion example
#[derive(Debug, Clone, PartialEq)]
pub enum TabAccordionMessage {
    ChangeTab(usize),
    ToggleSection(usize),
}

/// Example of a more complete application with state management
pub fn tab_accordion_demo_app(model: &TabAccordionModel) -> Element {
    // Create the main container
    let container = Container::new()
        .with_style(
            StyleProperties::new()
                .with_attr("padding", "20px")
                .with_attr("max-width", "800px")
                .with_attr("margin", "0 auto")
                .with_attr("background-color", "#f5f5f5")
                .with_attr("border-radius", "8px"),
        )
        .with_child(
            Text::new("Tab and Accordion Demo").with_style(
                Style::new()
                    .font_size(24.0)
                    .font_weight("bold")
                    .margin_bottom(20.0),
            ),
        );

    // Create tabs with state from the model
    let tabs = vec![
        ("Information", 
            Text::new("This demo shows how to use TabContainer and Accordion components with state management.")
                .with_style(Style::new().line_height(1.5))
                .into()
        ),
        ("Examples", 
            Container::new()
                .with_style(Style::new().gap(20.0))
                .with_child(Text::new("Here are some example uses:").with_style(Style::new().font_weight("bold")))
                .with_child(Text::new("• Navigation between pages"))
                .with_child(Text::new("• Settings panels"))
                .with_child(Text::new("• User profiles"))
                .into()
        ),
        ("Documentation", 
            Text::new("Check the code documentation for more details on how to implement these components.")
                .with_style(Style::new().font_style("italic"))
                .into()
        ),
    ];

    // Create a tab container with the current active tab from the model
    let mut tab_container = TabContainer::new()
        .with_active_tab(model.active_tab)
        .with_width(Dimension::Percent(100.0))
        .with_height(Dimension::Pixels(200.0))
        .with_on_tab_change(
            "TAB_CHANGED",
            Some(vec![("action".to_string(), "change_tab".to_string())]),
        );

    // Add tabs to the container
    for (i, (label, content)) in tabs.into_iter().enumerate() {
        tab_container = tab_container.with_tab(label, content);
    }

    // Create accordion items based on model state
    let sections = vec![
        (
            "Getting Started",
            Container::new()
                .with_style(Style::new().padding(10.0))
                .with_child(Text::new("1. Import the components"))
                .with_child(Text::new("2. Create instances"))
                .with_child(Text::new("3. Add to your UI"))
                .into(),
        ),
        (
            "Configuration",
            Container::new()
                .with_style(Style::new().padding(10.0))
                .with_child(Text::new("Configure the components using with_* methods"))
                .with_child(
                    Container::new()
                        .with_style(
                            Style::new()
                                .margin_top(10.0)
                                .background_color(Color::rgb(0.9, 0.9, 0.9))
                                .padding(5.0),
                        )
                        .with_child(Text::new(
                            "Example: tab_container.with_width(Dimension::Percent(100.0))",
                        )),
                )
                .into(),
        ),
        (
            "Event Handling",
            Container::new()
                .with_style(Style::new().padding(10.0))
                .with_child(Text::new(
                    "Add event handlers using with_on_tab_change() and with_on_toggle()",
                ))
                .with_child(Text::new("Process events in your update function"))
                .into(),
        ),
    ];

    // Create accordion with expanded state from model
    let mut accordion = Accordion::new()
        .with_allow_multiple(true)
        .with_width(Dimension::Percent(100.0))
        .with_on_toggle(
            "SECTION_TOGGLED",
            Some(vec![("action".to_string(), "toggle_section".to_string())]),
        );

    // Add sections with their expanded state from the model
    for (i, (label, content)) in sections.into_iter().enumerate() {
        let is_expanded = if i < model.expanded_sections.len() {
            model.expanded_sections[i]
        } else {
            false
        };
        accordion = accordion.with_item(label, content, is_expanded);
    }

    // Add tab container and accordion to the main container
    let container = container
        .with_child(tab_container)
        .with_child(
            Text::new("Component Documentation").with_style(
                Style::new()
                    .font_size(18.0)
                    .margin_top(30.0)
                    .margin_bottom(10.0),
            ),
        )
        .with_child(accordion);

    // Return the complete UI
    container.into()
}

/// Update function for the tab and accordion demo
pub fn update_tab_accordion(model: &mut TabAccordionModel, message: TabAccordionMessage) {
    match message {
        TabAccordionMessage::ChangeTab(index) => {
            model.active_tab = index;
        }
        TabAccordionMessage::ToggleSection(index) => {
            if index < model.expanded_sections.len() {
                model.expanded_sections[index] = !model.expanded_sections[index];
            }
        }
    }
}
