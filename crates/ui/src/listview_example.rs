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

/// Example function showing how to create a basic vertical ListView
pub fn create_basic_list_view() -> Element {
    // Create a vertical list with 5 items
    let mut list_view = ListView::new(); // Default is vertical

    // Add items to the list
    for i in 1..=5 {
        let item = Element::new("text").with_attribute(Attribute::String(
            "content".to_string(),
            format!("Item {}", i),
            "".to_string(),
        ));
        list_view.add_item(item);
    }

    // Make it scrollable and set dimensions
    list_view = list_view
        .scrollable(true)
        .with_height(Dimension::Pixels(300.0))
        .with_width(Dimension::Pixels(200.0))
        .with_item_gap(10.0);

    // Convert to Element
    list_view.into()
}

/// Example function showing how to create a horizontal ListView
pub fn create_horizontal_list_view() -> Element {
    // Create a horizontal list
    let mut list_view = ListView::new().horizontal();

    // Add some image items (just as example)
    for i in 1..=3 {
        let image = Element::new("image")
            .with_attribute(Attribute::String(
                "src".to_string(),
                format!("/images/image{}.jpg", i),
                "".to_string(),
            ))
            .with_attribute(Attribute::String(
                "width".to_string(),
                "100px".to_string(),
                "".to_string(),
            ))
            .with_attribute(Attribute::String(
                "height".to_string(),
                "100px".to_string(),
                "".to_string(),
            ));
        list_view.add_item(image);
    }

    // Make it scrollable with custom dimensions
    list_view = list_view
        .scrollable(true)
        .with_height(Dimension::Pixels(120.0))
        .with_width(Dimension::Pixels(360.0))
        .with_item_gap(15.0);

    // Convert to Element
    list_view.into()
}

/// Example function showing how to create a ListView with custom styling
pub fn create_styled_list_view() -> Element {
    // Create a list view
    let mut list_view = ListView::new();

    // Add some items
    for i in 1..=4 {
        let item = Element::new("text").with_attribute(Attribute::String(
            "content".to_string(),
            format!("Styled Item {}", i),
            "".to_string(),
        ));
        list_view.add_item(item);
    }

    // Apply custom styling
    let style = StyleProperties::new()
        .with_attr("background-color", "#f8f8f8")
        .with_attr("border", "1px solid #ddd")
        .with_attr("border-radius", "8px")
        .with_attr("box-shadow", "0 2px 4px rgba(0,0,0,0.1)");

    // Configure the list with styling
    list_view = list_view
        .with_padding(Spacing::All(16.0))
        .with_item_gap(12.0)
        .with_style(style.into());

    // Convert to Element
    list_view.into()
}

/// Example function showing how to create nested ListViews
pub fn create_nested_list_view() -> Element {
    // Create the parent list
    let mut parent_list = ListView::new()
        .with_height(Dimension::Pixels(500.0))
        .with_width(Dimension::Pixels(300.0))
        .with_padding(Spacing::All(16.0))
        .with_item_gap(20.0)
        .scrollable(true);

    // Add a header
    let header = Element::new("text")
        .with_attribute(Attribute::String(
            "content".to_string(),
            "Parent List Header".to_string(),
            "".to_string(),
        ))
        .with_attribute(Attribute::String(
            "font-weight".to_string(),
            "bold".to_string(),
            "".to_string(),
        ))
        .with_attribute(Attribute::String(
            "font-size".to_string(),
            "18px".to_string(),
            "".to_string(),
        ));

    parent_list.add_item(header);

    // Create a nested horizontal list
    let mut nested_list = ListView::new()
        .horizontal()
        .with_height(Dimension::Pixels(120.0))
        .with_width(Dimension::Pixels(280.0))
        .with_item_gap(10.0)
        .scrollable(true);

    // Add items to the nested list
    for i in 1..=5 {
        let nested_item = Element::new("container")
            .with_attribute(Attribute::String(
                "width".to_string(),
                "100px".to_string(),
                "".to_string(),
            ))
            .with_attribute(Attribute::String(
                "height".to_string(),
                "100px".to_string(),
                "".to_string(),
            ))
            .with_attribute(Attribute::String(
                "background-color".to_string(),
                "#e0e0e0".to_string(),
                "".to_string(),
            ))
            .with_attribute(Attribute::String(
                "border-radius".to_string(),
                "4px".to_string(),
                "".to_string(),
            ))
            .with_child(
                Element::new("text")
                    .with_attribute(Attribute::String(
                        "content".to_string(),
                        format!("Item {}", i),
                        "".to_string(),
                    ))
                    .with_attribute(Attribute::String(
                        "text-align".to_string(),
                        "center".to_string(),
                        "".to_string(),
                    )),
            );

        nested_list.add_item(nested_item);
    }

    // Add a section container with title and the nested list
    let mut section = Container::new();

    // Add a section title
    let section_title = Element::new("text")
        .with_attribute(Attribute::String(
            "content".to_string(),
            "Horizontal Nested List".to_string(),
            "".to_string(),
        ))
        .with_attribute(Attribute::String(
            "font-weight".to_string(),
            "bold".to_string(),
            "".to_string(),
        ));

    section.add_child(section_title);
    section.add_child(nested_list);

    // Add the section to the parent list
    parent_list.add_item(section);

    // Add some more content after the nested list
    for i in 1..=3 {
        let item = Element::new("text").with_attribute(Attribute::String(
            "content".to_string(),
            format!("Parent List Item {}", i),
            "".to_string(),
        ));
        parent_list.add_item(item);
    }

    // Convert to Element
    parent_list.into()
}

/// Example of usage in an application
pub fn list_view_demo_app() -> Element {
    // Create a container for the demo
    let mut container = Container::new().with_style(
        StyleProperties::new()
            .with_attr("padding", "20px")
            .with_attr("gap", "30px").into(),
    );

    // Add a title
    let title = Element::new("text")
        .with_attribute(Attribute::String(
            "content".to_string(),
            "ListView Component Demo".to_string(),
            "".to_string(),
        ))
        .with_attribute(Attribute::String(
            "font-size".to_string(),
            "24px".to_string(),
            "".to_string(),
        ))
        .with_attribute(Attribute::String(
            "font-weight".to_string(),
            "bold".to_string(),
            "".to_string(),
        ))
        .with_attribute(Attribute::String(
            "margin-bottom".to_string(),
            "20px".to_string(),
            "".to_string(),
        ));

    container.add_child(title);

    // Section 1: Basic Vertical List
    let section1_title = Element::new("text")
        .with_attribute(Attribute::String(
            "content".to_string(),
            "1. Basic Vertical ListView".to_string(),
            "".to_string(),
        ))
        .with_attribute(Attribute::String(
            "font-weight".to_string(),
            "bold".to_string(),
            "".to_string(),
        ))
        .with_attribute(Attribute::String(
            "margin-bottom".to_string(),
            "10px".to_string(),
            "".to_string(),
        ));

    container.add_child(section1_title);
    container.add_child(create_basic_list_view());

    // Section 2: Horizontal List
    let section2_title = Element::new("text")
        .with_attribute(Attribute::String(
            "content".to_string(),
            "2. Horizontal ListView".to_string(),
            "".to_string(),
        ))
        .with_attribute(Attribute::String(
            "font-weight".to_string(),
            "bold".to_string(),
            "".to_string(),
        ))
        .with_attribute(Attribute::String(
            "margin".to_string(),
            "20px 0 10px 0".to_string(),
            "".to_string(),
        ));

    container.add_child(section2_title);
    container.add_child(create_horizontal_list_view());

    // Section 3: Styled List
    let section3_title = Element::new("text")
        .with_attribute(Attribute::String(
            "content".to_string(),
            "3. Styled ListView".to_string(),
            "".to_string(),
        ))
        .with_attribute(Attribute::String(
            "font-weight".to_string(),
            "bold".to_string(),
            "".to_string(),
        ))
        .with_attribute(Attribute::String(
            "margin".to_string(),
            "20px 0 10px 0".to_string(),
            "".to_string(),
        ));

    container.add_child(section3_title);
    container.add_child(create_styled_list_view());

    // Section 4: Nested Lists
    let section4_title = Element::new("text")
        .with_attribute(Attribute::String(
            "content".to_string(),
            "4. Nested ListView".to_string(),
            "".to_string(),
        ))
        .with_attribute(Attribute::String(
            "font-weight".to_string(),
            "bold".to_string(),
            "".to_string(),
        ))
        .with_attribute(Attribute::String(
            "margin".to_string(),
            "20px 0 10px 0".to_string(),
            "".to_string(),
        ));

    container.add_child(section4_title);
    container.add_child(create_nested_list_view());

    // Return the complete demo container
    container.into()
}

/// Model for the ListView example
#[derive(Debug, Clone, PartialEq)]
struct ListViewModel; // Added placeholder struct
