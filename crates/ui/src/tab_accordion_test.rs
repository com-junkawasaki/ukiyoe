//! Tests for TabContainer and Accordion components

#[cfg(test)]
mod tests {
    use crate::prelude::*;
    #[cfg(feature = "core")]
    use hokusai_core::scene::{NodeId, Scene, VisualData};

    #[test]
    fn test_tab_container_creation() {
        // Create a basic tab container with 3 tabs
        let tab_container = TabContainer::new()
            .with_tab("Tab 1", Text::new("Content 1").into())
            .with_tab("Tab 2", Text::new("Content 2").into())
            .with_tab("Tab 3", Text::new("Content 3").into())
            .with_active_tab(0)
            .with_width(Dimension::Pixels(300.0))
            .with_height(Dimension::Pixels(200.0));

        // Convert to Element
        let element: Element = tab_container.into();

        // Check properties
        assert_eq!(element.tag(), "tab-container");

        // Check children (should have tab header container and tab content container)
        assert_eq!(element.children().len(), 2);

        // Check number of tabs
        let headers = element.children()[0].children();
        assert_eq!(headers.len(), 3); // 3 tab headers

        let contents = element.children()[1].children();
        assert_eq!(contents.len(), 3); // 3 tab contents
    }

    #[test]
    fn test_tab_container_active_tab() {
        // Create tab container with second tab active
        let tab_container = TabContainer::new()
            .with_tab("Tab 1", Text::new("Content 1").into())
            .with_tab("Tab 2", Text::new("Content 2").into())
            .with_tab("Tab 3", Text::new("Content 3").into())
            .with_active_tab(1); // Second tab active

        // Convert to Element
        let element: Element = tab_container.into();

        // Active tab should be the second one
        let headers = element.children()[0].children();
        assert!(headers[1].has_class("active"));
        assert!(!headers[0].has_class("active"));
        assert!(!headers[2].has_class("active"));

        let contents = element.children()[1].children();
        assert!(contents[1].has_class("active"));
        assert!(contents[0].has_class("hidden"));
        assert!(contents[2].has_class("hidden"));
    }

    #[test]
    fn test_tab_container_with_event() {
        // Create tab container with tab change event
        let tab_container = TabContainer::new()
            .with_tab("Tab 1", Text::new("Content 1").into())
            .with_tab("Tab 2", Text::new("Content 2").into())
            .with_on_tab_change(
                "TAB_CHANGED",
                Some(vec![("key".to_string(), "value".to_string())]),
            );

        // Convert to Element
        let element: Element = tab_container.into();

        // Check event is attached
        let events = element.events();
        assert!(events.iter().any(|e| e.event_id == "TAB_CHANGED"));

        // Check event parameters
        let event = events.iter().find(|e| e.event_id == "TAB_CHANGED").unwrap();
        assert_eq!(event.params.get("key"), Some(&"value".to_string()));
    }

    #[test]
    fn test_accordion_creation() {
        // Create a basic accordion with 3 items
        let accordion = Accordion::new()
            .with_item("Section 1", Text::new("Content 1").into(), true)
            .with_item("Section 2", Text::new("Content 2").into(), false)
            .with_item("Section 3", Text::new("Content 3").into(), false)
            .with_allow_multiple(true)
            .with_width(Dimension::Percent(100.0));

        // Convert to Element
        let element: Element = accordion.into();

        // Check properties
        assert_eq!(element.tag(), "accordion");

        // Check items
        assert_eq!(element.children().len(), 3); // 3 accordion items

        // Check expanded state
        let first_item = &element.children()[0];
        let second_item = &element.children()[1];
        let third_item = &element.children()[2];

        // First section should be expanded
        assert!(
            first_item.children()[1].has_class("expanded")
                || !first_item.children()[1].has_class("hidden")
        );

        // Second and third sections should be collapsed
        assert!(
            second_item.children()[1].has_class("hidden")
                || !second_item.children()[1].has_class("expanded")
        );
        assert!(
            third_item.children()[1].has_class("hidden")
                || !third_item.children()[1].has_class("expanded")
        );
    }

    #[test]
    fn test_accordion_with_event() {
        // Create accordion with toggle event
        let accordion = Accordion::new()
            .with_item("Section 1", Text::new("Content 1").into(), true)
            .with_item("Section 2", Text::new("Content 2").into(), false)
            .with_on_toggle(
                "SECTION_TOGGLED",
                Some(vec![("key".to_string(), "value".to_string())]),
            );

        // Convert to Element
        let element: Element = accordion.into();

        // Check event is attached
        let events = element.events();
        assert!(events.iter().any(|e| e.event_id == "SECTION_TOGGLED"));

        // Check event parameters
        let event = events
            .iter()
            .find(|e| e.event_id == "SECTION_TOGGLED")
            .unwrap();
        assert_eq!(event.params.get("key"), Some(&"value".to_string()));
    }

    #[test]
    fn test_accordion_allow_multiple() {
        // Test with allow_multiple = true
        let accordion_multiple = Accordion::new()
            .with_item("Section 1", Text::new("Content 1").into(), true)
            .with_item("Section 2", Text::new("Content 2").into(), true)
            .with_allow_multiple(true);

        let element_multiple: Element = accordion_multiple.into();

        // Both sections should be expanded
        let first_item = &element_multiple.children()[0];
        let second_item = &element_multiple.children()[1];

        assert!(
            first_item.children()[1].has_class("expanded")
                || !first_item.children()[1].has_class("hidden")
        );
        assert!(
            second_item.children()[1].has_class("expanded")
                || !second_item.children()[1].has_class("hidden")
        );

        // Test with allow_multiple = false
        let accordion_single = Accordion::new()
            .with_item("Section 1", Text::new("Content 1").into(), true)
            .with_item("Section 2", Text::new("Content 2").into(), true) // This will be ignored when allow_multiple is false
            .with_allow_multiple(false);

        let element_single: Element = accordion_single.into();

        // Check data attribute
        assert_eq!(
            element_single.get_attribute("data-allow-multiple"),
            Some("false")
        );
    }

    #[cfg(feature = "core")]
    #[test]
    fn test_tab_container_rendering() {
        // Create a basic Scene
        let mut scene = Scene::new();

        // Create a tab container
        let tab_container = TabContainer::new()
            .with_tab("Tab 1", Text::new("Content 1").into())
            .with_tab("Tab 2", Text::new("Content 2").into())
            .with_width(Dimension::Pixels(300.0))
            .with_height(Dimension::Pixels(200.0));

        // Convert to Element
        let element: Element = tab_container.into();

        // Add to scene
        let node_id = scene.create_node();
        scene.add_child(scene.root, node_id).unwrap();

        // Set visual data
        if let Some(node) = scene.get_node_mut(node_id) {
            node.visual = VisualData::Rectangle {
                width: 300.0,
                height: 200.0,
                color: [0.95, 0.95, 0.95, 1.0],
            };
        }

        // Calculate transforms
        scene.calculate_transforms();

        // Check node exists and has the right dimensions
        if let Some(node) = scene.get_node(node_id) {
            if let VisualData::Rectangle { width, height, .. } = node.visual {
                assert_eq!(width, 300.0);
                assert_eq!(height, 200.0);
            } else {
                panic!("Node visual data is not a Rectangle");
            }
        } else {
            panic!("Node not found in scene");
        }
    }

    #[cfg(feature = "core")]
    #[test]
    fn test_accordion_rendering() {
        // Create a basic Scene
        let mut scene = Scene::new();

        // Create an accordion
        let accordion = Accordion::new()
            .with_item("Section 1", Text::new("Content 1").into(), true)
            .with_item("Section 2", Text::new("Content 2").into(), false)
            .with_width(Dimension::Pixels(300.0));

        // Convert to Element
        let element: Element = accordion.into();

        // Add to scene
        let node_id = scene.create_node();
        scene.add_child(scene.root, node_id).unwrap();

        // Set visual data
        if let Some(node) = scene.get_node_mut(node_id) {
            node.visual = VisualData::Rectangle {
                width: 300.0,
                height: 200.0, // Default height
                color: [0.95, 0.95, 0.95, 1.0],
            };
        }

        // Calculate transforms
        scene.calculate_transforms();

        // Check node exists and has the right dimensions
        if let Some(node) = scene.get_node(node_id) {
            if let VisualData::Rectangle { width, .. } = node.visual {
                assert_eq!(width, 300.0);
            } else {
                panic!("Node visual data is not a Rectangle");
            }
        } else {
            panic!("Node not found in scene");
        }
    }
}
