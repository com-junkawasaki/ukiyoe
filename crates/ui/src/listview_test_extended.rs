use crate::components::{
    ListDirection, ListView, OverflowType,
};
use crate::dsl::{Attribute, Element, Event};
use crate::styling::{Dimension, Spacing, StyleProperties, Color, Style};

#[cfg(test)]
mod tests {
    use super::*;

    /// Helper function to create a sample ListView with 3 text items
    fn create_sample_list_view(direction: ListDirection) -> ListView {
        let mut list = ListView::new();
        list.direction = direction;

        // Create 3 items for testing
        for i in 1..=3 {
            let text_element = Element::new("text")
                .with_attribute(("content".to_string(), format!("Item {}", i).into()));
            list.add_item(text_element);
        }

        list
    }

    /// Test that vertical ListView correctly converts to an Element with vertical layout
    #[test]
    fn test_vertical_list_view_layout() {
        // Create a vertical list view
        let list = create_sample_list_view(ListDirection::Vertical)
            .with_height(300.into())
            .with_width(200.into())
            .with_item_gap(10.0)
            .scrollable(true);

        // Convert to Element
        let element: Element = list.into();

        // When converted to element, a scrollable vertical ListView should:
        // 1. Create a scroll container with vertical overflow
        // 2. Have a flex container child with vertical layout
        // 3. Have the correct dimensions and gap

        match element {
            Element::Container {
                tag,
                attributes,
                children,
            } => {
                // Should be a scroll container
                assert_eq!(tag, "scroll-container");

                // Should have vertical overflow (ScrollY)
                let overflow_attr = attributes.iter().find(|(key, _)| key == "overflow");
                assert!(overflow_attr.is_some(), "Should have overflow attribute");

                // Should have specified dimensions
                let height_attr = attributes.iter().find(|(key, _)| key == "height");
                assert!(height_attr.is_some(), "Should have height attribute");

                let width_attr = attributes.iter().find(|(key, _)| key == "width");
                assert!(width_attr.is_some(), "Should have width attribute");

                // Should have one child (the flex container)
                assert_eq!(
                    children.len(),
                    1,
                    "Should have exactly one child (the flex container)"
                );

                // Verify the flex container child
                match &children[0] {
                    Element::Container {
                        tag: inner_tag,
                        attributes: inner_attrs,
                        children: inner_children,
                    } => {
                        // Should be a container
                        assert_eq!(*inner_tag, "container");

                        // Should be a vertical layout
                        let layout_attr = inner_attrs.iter().find(|(key, _)| key == "layout");
                        assert!(layout_attr.is_some(), "Should have layout attribute");

                        // Should have a gap attribute
                        let gap_attr = inner_attrs.iter().find(|(key, _)| key == "gap");
                        assert!(gap_attr.is_some(), "Should have gap attribute");

                        // Should have 3 children (our text items)
                        assert_eq!(inner_children.len(), 3, "Should have 3 item children");
                    }
                    _ => panic!("Inner element should be a Container"),
                }
            }
            _ => panic!("Element should be a Container"),
        }
    }

    /// Test that horizontal ListView correctly converts to an Element with horizontal layout
    #[test]
    fn test_horizontal_list_view_layout() {
        // Create a horizontal list view
        let list = create_sample_list_view(ListDirection::Horizontal)
            .with_height(200.into())
            .with_width(500.into())
            .with_item_gap(15.0)
            .scrollable(true);

        // Convert to Element
        let element: Element = list.into();

        // When converted to element, a scrollable horizontal ListView should:
        // 1. Create a scroll container with horizontal overflow
        // 2. Have a flex container child with horizontal layout
        // 3. Have the correct dimensions and gap

        match element {
            Element::Container {
                tag,
                attributes,
                children,
            } => {
                // Should be a scroll container
                assert_eq!(tag, "scroll-container");

                // Should have horizontal overflow (ScrollX)
                let overflow_attr = attributes.iter().find(|(key, _)| key == "overflow");
                assert!(overflow_attr.is_some(), "Should have overflow attribute");

                // Should have one child (the flex container)
                assert_eq!(
                    children.len(),
                    1,
                    "Should have exactly one child (the flex container)"
                );

                // Verify the flex container child
                match &children[0] {
                    Element::Container {
                        tag: inner_tag,
                        attributes: inner_attrs,
                        children: inner_children,
                    } => {
                        // Should be a container
                        assert_eq!(*inner_tag, "container");

                        // Should be a horizontal layout
                        let layout_attr = inner_attrs.iter().find(|(key, _)| key == "layout");
                        assert!(layout_attr.is_some(), "Should have layout attribute");

                        // Should have 3 children (our text items)
                        assert_eq!(inner_children.len(), 3, "Should have 3 item children");
                    }
                    _ => panic!("Inner element should be a Container"),
                }
            }
            _ => panic!("Element should be a Container"),
        }
    }

    /// Test non-scrollable ListView rendering
    #[test]
    fn test_non_scrollable_list_view() {
        // Create a non-scrollable list view
        let list = create_sample_list_view(ListDirection::Vertical).scrollable(false);

        // Convert to Element
        let element: Element = list.into();

        // A non-scrollable ListView should be rendered as a regular container with flex layout
        match element {
            Element::Container {
                tag,
                attributes,
                children,
            } => {
                // Should be a regular container, not a scroll container
                assert_eq!(tag, "container");

                // Should have a layout attribute for vertical direction
                let layout_attr = attributes.iter().find(|(key, _)| key == "layout");
                assert!(layout_attr.is_some(), "Should have layout attribute");

                // Should have the items directly as children
                assert_eq!(children.len(), 3, "Should have 3 item children");
            }
            _ => panic!("Element should be a Container"),
        }
    }

    /// Test padding application in ListView
    #[test]
    fn test_list_view_with_padding() {
        // Create a list view with padding
        let list = create_sample_list_view(ListDirection::Vertical)
            .with_padding(Spacing::All(10.0).into());

        // Convert to Element
        let element: Element = list.into();

        // ListView with padding should have padding attribute
        match element {
            Element::Container { attributes, .. } => {
                let padding_attr = attributes.iter().find(|(key, _)| key == "padding");
                assert!(padding_attr.is_some(), "Should have padding attribute");
            }
            _ => panic!("Element should be a Container"),
        }
    }

    /// Test custom styling in ListView
    #[test]
    fn test_list_view_with_custom_style() {
        // Create a list view with custom style
        let style = StyleProperties::new()
            .with_attr("background-color", "#f0f0f0".into())
            .with_attr("border-radius", "4px".into());

        let list = create_sample_list_view(ListDirection::Vertical).with_style(style);

        // Convert to Element
        let element: Element = list.into();

        // ListView with custom style should have style attributes
        match element {
            Element::Container { attributes, .. } => {
                let bg_color_attr = attributes.iter().find(|(key, _)| key == "background-color");
                assert!(
                    bg_color_attr.is_some(),
                    "Should have background-color attribute"
                );

                let border_radius_attr = attributes.iter().find(|(key, _)| key == "border-radius");
                assert!(
                    border_radius_attr.is_some(),
                    "Should have border-radius attribute"
                );
            }
            _ => panic!("Element should be a Container"),
        }
    }

    /// Test nested ListViews within a ListView
    #[test]
    fn test_nested_list_views() {
        // Create a parent list view
        let mut parent_list = ListView::new()
            .with_height(500.into())
            .with_width(300.into())
            .scrollable(true);

        // Add some regular items
        parent_list.add_item(
            Element::new("text").with_attribute(("content".to_string(), "Parent Item 1".into())),
        );

        // Create a nested ListView as an item
        let mut nested_list = ListView::new()
            .with_height(200.into())
            .with_width(280.into())
            .with_item_gap(5.0)
            .scrollable(true);

        // Add items to the nested list
        for i in 1..=3 {
            nested_list.add_item(
                Element::new("text")
                    .with_attribute(("content".to_string(), format!("Nested Item {}", i).into())),
            );
        }

        // Add the nested list as an item to the parent list
        parent_list.add_item(nested_list);

        // Add another regular item
        parent_list.add_item(
            Element::new("text").with_attribute(("content".to_string(), "Parent Item 2".into())),
        );

        // Convert to Element
        let element: Element = parent_list.into();

        // Verify the nested structure
        match element {
            Element::Container { tag, children, .. } => {
                // Should be a scroll container
                assert_eq!(tag, "scroll-container");

                // Should have one child (the flex container)
                assert_eq!(
                    children.len(),
                    1,
                    "Should have exactly one child (the flex container)"
                );

                // Verify the flex container child
                match &children[0] {
                    Element::Container {
                        children: inner_children,
                        ..
                    } => {
                        // Should have 3 children (2 text items and 1 nested list)
                        assert_eq!(inner_children.len(), 3, "Should have 3 item children");

                        // The second item should be a nested ListView (scroll container)
                        match &inner_children[1] {
                            Element::Container {
                                tag: nested_tag,
                                children: nested_children,
                                ..
                            } => {
                                // Should be a scroll container
                                assert_eq!(
                                    *nested_tag, "scroll-container",
                                    "The nested item should be a scroll container"
                                );

                                // Should have one child (the flex container of the nested list)
                                assert_eq!(
                                    nested_children.len(),
                                    1,
                                    "Nested list should have one child"
                                );

                                // Verify the nested list's flex container
                                match &nested_children[0] {
                                    Element::Container {
                                        children: items, ..
                                    } => {
                                        // Should have 3 children (the text items of the nested list)
                                        assert_eq!(
                                            items.len(),
                                            3,
                                            "Nested list should have 3 items"
                                        );
                                    }
                                    _ => panic!("Nested list's child should be a Container"),
                                }
                            }
                            _ => panic!("Second child should be a Container"),
                        }
                    }
                    _ => panic!("Inner element should be a Container"),
                }
            }
            _ => panic!("Element should be a Container"),
        }
    }
}
