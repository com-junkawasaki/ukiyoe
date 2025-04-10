use gftd_core::scene::{NodeId, Scene, VisualData};
use gftd_core::{ElmApp, Message, Model, Update, View};
use gftd_pal::{Event, EventLoop, InputState, VirtualKeyCode, Window, WindowEvent};
use gftd_ui::*; // Use top-level re-exports

/// Example function showing how to create a basic vertical ListView
pub fn create_basic_list_view() -> Element {
    // Create a vertical list with 5 items
    let mut list_view = ListView::new(); // Default is vertical

    // Add items to the list
    for i in 1..=5 {
        let item = Element::new("text")
            .with_attribute(("content".to_string(), format!("Item {}", i).into()));
        list_view.add_item(item);
    }

    // Make it scrollable and set dimensions
    list_view = list_view
        .scrollable(true)
        .with_height(300.into())
        .with_width(200.into())
        .with_item_gap(10.0);

    // Convert to Element
    list_view.into()
}

/// Example function showing how to create a horizontal ListView
pub fn create_horizontal_list_view() -> Element {
    // Create a horizontal list
    let mut list_view = ListView::horizontal();

    // Add some image items (just as example)
    for i in 1..=3 {
        let image = Element::new("image")
            .with_attribute(("src".to_string(), format!("/images/image{}.jpg", i).into()))
            .with_attribute(("width".to_string(), "100px".into()))
            .with_attribute(("height".to_string(), "100px".into()));
        list_view.add_item(image);
    }

    // Make it scrollable with custom dimensions
    list_view = list_view
        .scrollable(true)
        .with_height(120.into())
        .with_width(360.into())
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
        let item = Element::new("text")
            .with_attribute(("content".to_string(), format!("Styled Item {}", i).into()));
        list_view.add_item(item);
    }

    // Apply custom styling
    let style = StyleProperties::new()
        .with_attr("background-color", "#f8f8f8".into())
        .with_attr("border", "1px solid #ddd".into())
        .with_attr("border-radius", "8px".into())
        .with_attr("box-shadow", "0 2px 4px rgba(0,0,0,0.1)".into());

    // Configure the list with styling
    list_view = list_view
        .with_padding(Spacing::All(16.0).into())
        .with_item_gap(12.0)
        .with_style(style);

    // Convert to Element
    list_view.into()
}

/// Example function showing how to create nested ListViews
pub fn create_nested_list_view() -> Element {
    // Create the parent list
    let mut parent_list = ListView::new()
        .with_height(500.into())
        .with_width(300.into())
        .with_padding(Spacing::All(16.0).into())
        .with_item_gap(20.0)
        .scrollable(true);

    // Add a header
    let header = Element::new("text")
        .with_attribute(("content".to_string(), "Parent List Header".into()))
        .with_attribute(("font-weight".to_string(), "bold".into()))
        .with_attribute(("font-size".to_string(), "18px".into()));

    parent_list.add_item(header);

    // Create a nested horizontal list
    let mut nested_list = ListView::horizontal()
        .with_height(120.into())
        .with_width(280.into())
        .with_item_gap(10.0)
        .scrollable(true);

    // Add items to the nested list
    for i in 1..=5 {
        let nested_item = Element::new("container")
            .with_attribute(("width".to_string(), "100px".into()))
            .with_attribute(("height".to_string(), "100px".into()))
            .with_attribute(("background-color".to_string(), "#e0e0e0".into()))
            .with_attribute(("border-radius".to_string(), "4px".into()))
            .with_child(
                Element::new("text")
                    .with_attribute(("content".to_string(), format!("Item {}", i).into()))
                    .with_attribute(("text-align".to_string(), "center".into())),
            );

        nested_list.add_item(nested_item);
    }

    // Add a section container with title and the nested list
    let mut section = Container::new();

    // Add a section title
    let section_title = Element::new("text")
        .with_attribute(("content".to_string(), "Horizontal Nested List".into()))
        .with_attribute(("font-weight".to_string(), "bold".into()));

    section.add_child(section_title);
    section.add_child(nested_list);

    // Add the section to the parent list
    parent_list.add_item(section);

    // Add some more content after the nested list
    for i in 1..=3 {
        let item = Element::new("text").with_attribute((
            "content".to_string(),
            format!("Parent List Item {}", i).into(),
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
            .with_attr("padding", "20px".into())
            .with_attr("gap", "30px".into()),
    );

    // Add a title
    let title = Element::new("text")
        .with_attribute(("content".to_string(), "ListView Component Demo".into()))
        .with_attribute(("font-size".to_string(), "24px".into()))
        .with_attribute(("font-weight".to_string(), "bold".into()))
        .with_attribute(("margin-bottom".to_string(), "20px".into()));

    container.add_child(title);

    // Section 1: Basic Vertical List
    let section1_title = Element::new("text")
        .with_attribute(("content".to_string(), "1. Basic Vertical ListView".into()))
        .with_attribute(("font-weight".to_string(), "bold".into()))
        .with_attribute(("margin-bottom".to_string(), "10px".into()));

    container.add_child(section1_title);
    container.add_child(create_basic_list_view());

    // Section 2: Horizontal List
    let section2_title = Element::new("text")
        .with_attribute(("content".to_string(), "2. Horizontal ListView".into()))
        .with_attribute(("font-weight".to_string(), "bold".into()))
        .with_attribute(("margin".to_string(), "20px 0 10px 0".into()));

    container.add_child(section2_title);
    container.add_child(create_horizontal_list_view());

    // Section 3: Styled List
    let section3_title = Element::new("text")
        .with_attribute(("content".to_string(), "3. Styled ListView".into()))
        .with_attribute(("font-weight".to_string(), "bold".into()))
        .with_attribute(("margin".to_string(), "20px 0 10px 0".into()));

    container.add_child(section3_title);
    container.add_child(create_styled_list_view());

    // Section 4: Nested Lists
    let section4_title = Element::new("text")
        .with_attribute(("content".to_string(), "4. Nested ListView".into()))
        .with_attribute(("font-weight".to_string(), "bold".into()))
        .with_attribute(("margin".to_string(), "20px 0 10px 0".into()));

    container.add_child(section4_title);
    container.add_child(create_nested_list_view());

    // Return the complete demo container
    container.into()
}

/// Model for the ListView example
#[derive(Debug, Clone, PartialEq)]
struct ListViewModel; // Added placeholder struct
