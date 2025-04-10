use crate::components::{ListDirection, ListView, OverflowType};
use crate::dsl::{Attribute, Element, Event};
use crate::styling::{Color, Dimension, Spacing, Style, StyleProperties};

#[cfg(test)]
mod tests {
    use super::*;

    /// Helper function to create a sample ListView with 3 text items
    fn create_sample_list_view(direction: ListDirection) -> ListView {
        let mut list = ListView::new();
        list.direction = direction;

        // Create 3 items for testing
        for i in 1..=3 {
            let text_element = Element::new("text").with_attribute(Attribute::String(
                "content".to_string(),
                format!("Item {}", i),
                "".to_string(),
            ));
            list.add_item(text_element);
        }

        list
    }

    /// Test that vertical ListView correctly converts to an Element with vertical layout
    #[test]
    fn test_vertical_list_view_layout() {
        // Create a vertical list view
        let list = create_sample_list_view(ListDirection::Vertical)
            .with_height(Dimension::Pixels(300.0))
            .with_width(Dimension::Pixels(200.0))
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
                attributes,
                children,
                events: _,
            } => {
                // Should have overflow attribute set to scroll-y (for vertical list)
                let overflow_attr = attributes
                    .iter()
                    .find(|attr| {
                        if let Attribute::String(key, _, _) = attr {
                            key == "overflow"
                        } else {
                            false
                        }
                    })
                    .map(|attr| {
                        if let Attribute::String(_, value, _) = attr {
                            value
                        } else {
                            ""
                        }
                    });

                assert!(overflow_attr.is_some(), "Should have overflow attribute");
                assert_eq!(overflow_attr.unwrap(), "scroll-y");

                // Check that height is set to 300px
                let height_attr = attributes
                    .iter()
                    .find(|attr| {
                        if let Attribute::Number(key, _, _) = attr {
                            key == "height"
                        } else {
                            false
                        }
                    })
                    .map(|attr| {
                        if let Attribute::Number(_, value, _) = attr {
                            value
                        } else {
                            &0.0
                        }
                    });

                assert!(height_attr.is_some(), "Should have height attribute");
                assert_eq!(*height_attr.unwrap(), 300.0);

                // Check that width is set to 200px
                let width_attr = attributes
                    .iter()
                    .find(|attr| {
                        if let Attribute::Number(key, _, _) = attr {
                            key == "width"
                        } else {
                            false
                        }
                    })
                    .map(|attr| {
                        if let Attribute::Number(_, value, _) = attr {
                            value
                        } else {
                            &0.0
                        }
                    });

                assert!(width_attr.is_some(), "Should have width attribute");
                assert_eq!(*width_attr.unwrap(), 200.0);

                // Check children
                assert_eq!(children.len(), 1, "Should have 1 child (nested container)");

                // Check inner container
                match &children[0] {
                    Element::Container {
                        attributes: inner_attrs,
                        children: inner_children,
                        events: _,
                    } => {
                        // Check layout - should be vertical
                        let layout_attr = inner_attrs
                            .iter()
                            .find(|attr| {
                                if let Attribute::String(key, _, _) = attr {
                                    key == "layout"
                                } else {
                                    false
                                }
                            })
                            .map(|attr| {
                                if let Attribute::String(_, value, _) = attr {
                                    value
                                } else {
                                    ""
                                }
                            });

                        assert!(layout_attr.is_some(), "Should have layout attribute");
                        assert_eq!(layout_attr.unwrap(), "vertical");

                        // Check gap
                        let gap_attr = inner_attrs
                            .iter()
                            .find(|attr| {
                                if let Attribute::Number(key, _, _) = attr {
                                    key == "gap"
                                } else {
                                    false
                                }
                            })
                            .map(|attr| {
                                if let Attribute::Number(_, value, _) = attr {
                                    value
                                } else {
                                    &0.0
                                }
                            });

                        assert!(gap_attr.is_some(), "Should have gap attribute");
                        assert_eq!(*gap_attr.unwrap(), 10.0);

                        // Check there are 3 items
                        assert_eq!(inner_children.len(), 3, "Should have 3 item children");
                    }
                    _ => panic!("Expected Container as child of ScrollContainer"),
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
            .with_height(Dimension::Pixels(200.0))
            .with_width(Dimension::Pixels(500.0))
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
                attributes,
                children,
                events: _,
            } => {
                // Should have overflow attribute set to scroll-x for horizontal scrolling
                let overflow_attr = attributes
                    .iter()
                    .find(|attr| {
                        if let Attribute::String(key, _, _) = attr {
                            key == "overflow"
                        } else {
                            false
                        }
                    })
                    .map(|attr| {
                        if let Attribute::String(_, value, _) = attr {
                            value
                        } else {
                            ""
                        }
                    });

                assert!(overflow_attr.is_some(), "Should have overflow attribute");
                assert_eq!(overflow_attr.unwrap(), "scroll-x");

                // Check children
                assert_eq!(children.len(), 1, "Should have 1 child (nested container)");

                // Check inner container
                match &children[0] {
                    Element::Container {
                        attributes: inner_attrs,
                        children: inner_children,
                        events: _,
                    } => {
                        // Check layout - should be horizontal
                        let layout_attr = inner_attrs
                            .iter()
                            .find(|attr| {
                                if let Attribute::String(key, _, _) = attr {
                                    key == "layout"
                                } else {
                                    false
                                }
                            })
                            .map(|attr| {
                                if let Attribute::String(_, value, _) = attr {
                                    value
                                } else {
                                    ""
                                }
                            });

                        assert!(layout_attr.is_some(), "Should have layout attribute");
                        assert_eq!(layout_attr.unwrap(), "horizontal");

                        // Check there are 3 items
                        assert_eq!(inner_children.len(), 3, "Should have 3 item children");
                    }
                    _ => panic!("Expected Container as child of ScrollContainer"),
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
                attributes,
                children,
                events: _,
            } => {
                // Should have layout set to vertical
                let layout_attr = attributes
                    .iter()
                    .find(|attr| {
                        if let Attribute::String(key, _, _) = attr {
                            key == "layout"
                        } else {
                            false
                        }
                    })
                    .map(|attr| {
                        if let Attribute::String(_, value, _) = attr {
                            value
                        } else {
                            ""
                        }
                    });

                assert!(layout_attr.is_some(), "Should have layout attribute");
                assert_eq!(layout_attr.unwrap(), "vertical");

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
        let padding = Spacing {
            top: Dimension::Pixels(10.0),
            right: Dimension::Pixels(10.0),
            bottom: Dimension::Pixels(10.0),
            left: Dimension::Pixels(10.0),
        };

        let list = create_sample_list_view(ListDirection::Vertical).with_padding(padding);

        // Convert to Element
        let element: Element = list.into();

        // ListView with padding should have padding attribute
        match element {
            Element::Container {
                attributes,
                events: _,
                children: _,
            } => {
                let padding_attr = attributes
                    .iter()
                    .find(|attr| {
                        if let Attribute::Number(key, _, _) = attr {
                            key == "padding"
                        } else {
                            false
                        }
                    })
                    .map(|attr| {
                        if let Attribute::Number(_, value, _) = attr {
                            value
                        } else {
                            &0.0
                        }
                    });

                assert!(padding_attr.is_some(), "Should have padding attribute");
                assert_eq!(*padding_attr.unwrap(), 10.0);
            }
            _ => panic!("Element should be a Container"),
        }
    }

    /// Test custom styling in ListView
    #[test]
    fn test_list_view_with_custom_style() {
        // Create a list view with custom style
        let mut style = StyleProperties::new();
        style.0.insert(
            "background-color".to_string(),
            Attribute::String(
                "background-color".to_string(),
                "#f0f0f0".to_string(),
                "".to_string(),
            ),
        );
        style.0.insert(
            "border-radius".to_string(),
            Attribute::String(
                "border-radius".to_string(),
                "4px".to_string(),
                "".to_string(),
            ),
        );

        let list = create_sample_list_view(ListDirection::Vertical).with_style(style);

        // Convert to Element
        let element: Element = list.into();

        // ListView with custom style should have style attributes
        match element {
            Element::Container {
                attributes,
                events: _,
                children: _,
            } => {
                let bg_color_attr = attributes
                    .iter()
                    .find(|attr| {
                        if let Attribute::String(key, _, _) = attr {
                            key == "background-color"
                        } else {
                            false
                        }
                    })
                    .map(|attr| {
                        if let Attribute::String(_, value, _) = attr {
                            value
                        } else {
                            ""
                        }
                    });

                assert!(
                    bg_color_attr.is_some(),
                    "Should have background-color attribute"
                );
                assert_eq!(bg_color_attr.unwrap(), "#f0f0f0");

                let border_radius_attr = attributes
                    .iter()
                    .find(|attr| {
                        if let Attribute::String(key, _, _) = attr {
                            key == "border-radius"
                        } else {
                            false
                        }
                    })
                    .map(|attr| {
                        if let Attribute::String(_, value, _) = attr {
                            value
                        } else {
                            ""
                        }
                    });

                assert!(
                    border_radius_attr.is_some(),
                    "Should have border-radius attribute"
                );
                assert_eq!(border_radius_attr.unwrap(), "4px");
            }
            _ => panic!("Element should be a Container"),
        }
    }

    /// Test nested ListViews within a ListView
    #[test]
    fn test_nested_list_views() {
        // Create a parent list view
        let mut parent_list = ListView::new()
            .with_height(Dimension::Pixels(500.0))
            .with_width(Dimension::Pixels(300.0))
            .scrollable(true);

        // Add some regular items
        parent_list.add_item(Element::new("text").with_attribute(Attribute::String(
            "content".to_string(),
            "Parent Item 1".to_string(),
            "".to_string(),
        )));

        // Create a nested ListView as an item
        let mut nested_list = ListView::new()
            .with_height(Dimension::Pixels(200.0))
            .with_width(Dimension::Pixels(280.0))
            .with_item_gap(5.0)
            .scrollable(true);

        // Add items to the nested list
        for i in 1..=3 {
            nested_list.add_item(Element::new("text").with_attribute(Attribute::String(
                "content".to_string(),
                format!("Nested Item {}", i),
                "".to_string(),
            )));
        }

        // Add the nested list as an item to the parent list
        parent_list.add_item(nested_list);

        // Add another regular item
        parent_list.add_item(Element::new("text").with_attribute(Attribute::String(
            "content".to_string(),
            "Parent Item 2".to_string(),
            "".to_string(),
        )));

        // Convert to Element
        let element: Element = parent_list.into();

        // Verify the nested structure
        match element {
            Element::Container {
                children,
                events: _,
                attributes: _,
            } => {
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
                        events: _,
                        attributes: _,
                    } => {
                        // Should have 3 children (2 text items and 1 nested list)
                        assert_eq!(inner_children.len(), 3, "Should have 3 item children");

                        // The second item should be a nested ListView (scroll container)
                        match &inner_children[1] {
                            Element::Container {
                                children: nested_children,
                                events: _,
                                attributes: _,
                            } => {
                                // Should have one child (the flex container of the nested list)
                                assert_eq!(
                                    nested_children.len(),
                                    1,
                                    "Nested list should have one child"
                                );

                                // Verify the nested list's flex container
                                match &nested_children[0] {
                                    Element::Container {
                                        children: items,
                                        events: _,
                                        attributes: _,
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
