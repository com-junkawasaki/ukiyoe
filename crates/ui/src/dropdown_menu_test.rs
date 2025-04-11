//! Tests for Dropdown Menu Component

#[cfg(test)]
mod tests {
    use crate::prelude::*;
    use crate::components::DropdownMenu;
    
    #[test]
    fn test_dropdown_menu_creation() {
        // Create a basic dropdown menu
        let dropdown = DropdownMenu::new("Select an item")
            .with_item("Option 1", "value1")
            .with_item("Option 2", "value2")
            .with_item("Option 3", "value3")
            .with_width(Dimension::Pixels(200.0));
            
        // Convert to Element
        let element: Element = dropdown.into();
        
        // Check properties
        assert_eq!(element.tag(), "div");
        assert!(element.has_class("dropdown"));
        
        // Dropdown should have a trigger button
        let trigger = &element.children()[0];
        assert_eq!(trigger.tag(), "button");
        assert!(trigger.has_class("dropdown-trigger"));
        
        // Trigger should have a label with "Select an item" text
        let label = &trigger.children()[0];
        assert_eq!(label.tag(), "span");
        assert_eq!(label.get_attribute("content"), Some("Select an item"));
        
        // Dropdown should be closed by default
        assert_eq!(element.children().len(), 1); // Only trigger, no menu
    }
    
    #[test]
    fn test_dropdown_open_state() {
        // Create dropdown menu in open state
        let dropdown = DropdownMenu::new("Select")
            .with_item("Option 1", "value1")
            .with_item("Option 2", "value2")
            .with_is_open(true); // Open state
            
        // Convert to Element
        let element: Element = dropdown.into();
        
        // Dropdown should have both trigger and menu
        assert_eq!(element.children().len(), 2);
        
        // Second child should be the menu
        let menu = &element.children()[1];
        assert_eq!(menu.tag(), "div");
        assert!(menu.has_class("dropdown-menu"));
        
        // Menu should have 2 items
        assert_eq!(menu.children().len(), 2);
        
        // Arrow in trigger should point up
        let trigger = &element.children()[0];
        let arrow = &trigger.children()[1];
        assert_eq!(arrow.get_attribute("content"), Some("▲"));
    }
    
    #[test]
    fn test_dropdown_selected_item() {
        // Create dropdown with selected item
        let dropdown = DropdownMenu::new("Select")
            .with_item("Option 1", "value1")
            .with_item("Option 2", "value2")
            .with_item("Option 3", "value3")
            .with_selected_index(1) // Second item selected
            .with_is_open(true);
            
        // Convert to Element
        let element: Element = dropdown.into();
        
        // Trigger should show selected item text
        let trigger = &element.children()[0];
        let label = &trigger.children()[0];
        assert_eq!(label.get_attribute("content"), Some("Option 2"));
        
        // In the menu, second item should have selected class
        let menu = &element.children()[1];
        let items = menu.children();
        
        assert!(!items[0].has_class("selected"));
        assert!(items[1].has_class("selected"));
        assert!(!items[2].has_class("selected"));
    }
    
    #[test]
    fn test_dropdown_with_events() {
        // Create dropdown with events
        let dropdown = DropdownMenu::new("Select")
            .with_item("Option 1", "value1")
            .with_item("Option 2", "value2")
            .with_on_toggle("TOGGLE_DROPDOWN", None)
            .with_on_select("ITEM_SELECTED", Some(vec![("key".to_string(), "value".to_string())]))
            .with_is_open(true);
            
        // Convert to Element
        let element: Element = dropdown.into();
        
        // Trigger should have toggle event
        let trigger = &element.children()[0];
        let trigger_events = trigger.events();
        assert!(trigger_events.iter().any(|e| e.event_id == "TOGGLE_DROPDOWN"));
        
        // Menu items should have select event
        let menu = &element.children()[1];
        let first_item = &menu.children()[0];
        let item_events = first_item.events();
        
        assert!(item_events.iter().any(|e| e.event_id == "ITEM_SELECTED"));
        
        // Select event should have item index and value params
        let select_event = item_events.iter().find(|e| e.event_id == "ITEM_SELECTED").unwrap();
        assert_eq!(select_event.params.get("index"), Some(&"0".to_string()));
        assert_eq!(select_event.params.get("value"), Some(&"value1".to_string()));
        assert_eq!(select_event.params.get("key"), Some(&"value".to_string()));
    }
    
    #[test]
    fn test_dropdown_dimensions() {
        // Create dropdown with specific dimensions
        let dropdown = DropdownMenu::new("Select")
            .with_item("Option 1", "value1")
            .with_width(Dimension::Pixels(250.0))
            .with_max_height(Dimension::Pixels(150.0))
            .with_is_open(true);
            
        // Convert to Element
        let element: Element = dropdown.into();
        
        // Check width attribute
        assert_eq!(
            element.get_attribute("width"), 
            Some("250")
        );
        
        // Check max-height attribute on menu
        let menu = &element.children()[1];
        assert_eq!(
            menu.get_attribute("max-height"),
            Some("150")
        );
    }
} 