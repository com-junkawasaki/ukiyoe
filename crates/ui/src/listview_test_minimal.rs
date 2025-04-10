use crate::{
    components::{ListView, Text},
    dsl::{Attribute, Element, FlexDirection, Layout},
};

#[cfg(test)]
mod listview_minimal_test {
    use super::*;

    #[test]
    fn test_horizontal_listview() {
        // Create a horizontal ListView with two items
        let mut list_view = ListView::new().horizontal();
        list_view.add_item(Text::new("Item 1").into());
        list_view.add_item(Text::new("Item 2").into());
        list_view.width = Some(500.0.into());

        // Convert to Element
        let element: Element = list_view.into();

        // Check that it's a container with horizontal layout
        match element {
            Element::Custom { tag, attributes, children, events } => {
                assert_eq!(tag, "container");
                
                // Find the layout attribute and check it's horizontal
                let layout_attr = attributes.iter().find(|attr| {
                    if let Attribute::Layout(layout, _) = attr {
                        layout.direction == Some(FlexDirection::Row)
                    } else {
                        false
                    }
                });
                
                assert!(layout_attr.is_some(), "Layout attribute not found or not horizontal");
                assert_eq!(children.len(), 2, "Expected 2 child elements");
            }
            _ => panic!("ListView should convert to a Custom element with tag 'container'"),
        }
    }
} 