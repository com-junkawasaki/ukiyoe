use gftd_ui::dsl::{Attribute, Element, Event};
use gftd_ui::components::Button;
use std::collections::HashMap;

#[test]
fn test_button_creation() {
    // 基本的なボタンの作成テスト
    let button = Button::new("Click Me");
    
    // Convert to Element to test internal state
    let element = Element::from(button);
    
    assert!(matches!(element, Element::Button { .. }));
    
    if let Element::Button { text, .. } = &element {
        assert_eq!(text, "Click Me");
    } else {
        panic!("Expected Button element");
    }
}

#[test]
fn test_button_with_custom_dimensions() {
    // カスタムサイズのボタンテスト
    let button = Button::new("Custom Size")
        .with_width(200.0)
        .with_height(60.0);
    
    // Let's check the implementation by converting to Element
    let element = button.build();
    
    // Element should be a rect with text child
    assert!(matches!(element, Element::Custom { .. }));
    
    if let Element::Custom { attributes, children, .. } = &element {
        // Find width attribute
        let width_attr = attributes.iter().find(|attr| {
            if let Attribute::Number(name, _) = attr {
                name == "width"
            } else {
                false
            }
        });
        
        // Find height attribute
        let height_attr = attributes.iter().find(|attr| {
            if let Attribute::Number(name, _) = attr {
                name == "height"
            } else {
                false
            }
        });
        
        // Check dimensions
        assert!(width_attr.is_some());
        assert!(height_attr.is_some());
        
        if let Attribute::Number(_, value) = width_attr.unwrap() {
            assert_eq!(*value, 200.0);
        }
        
        if let Attribute::Number(_, value) = height_attr.unwrap() {
            assert_eq!(*value, 60.0);
        }
        
        // Verify a text child exists
        assert!(children.iter().any(|child| {
            matches!(child, Element::Text { .. })
        }));
    } else {
        panic!("Expected Custom element for button");
    }
}

#[test]
fn test_button_with_custom_colors() {
    // カスタム色のボタンテスト
    let button = Button::new("Colored")
        .with_bg_color([0.8, 0.2, 0.2, 1.0])
        .with_text_color([1.0, 1.0, 1.0, 1.0]);
    
    let element = button.build();
    
    if let Element::Custom { attributes, children, .. } = &element {
        // Find background color attribute
        let bg_color_attr = attributes.iter().find(|attr| {
            if let Attribute::NumberArray(name, _) = attr {
                name == "color"
            } else {
                false
            }
        });
        
        assert!(bg_color_attr.is_some());
        
        if let Attribute::NumberArray(_, values) = bg_color_attr.unwrap() {
            assert_eq!(values[0], 0.8);
            assert_eq!(values[1], 0.2);
            assert_eq!(values[2], 0.2);
            assert_eq!(values[3], 1.0);
        }
        
        // Verify text with custom color exists
        let text_child = children.iter().find(|child| {
            matches!(child, Element::Text { .. })
        });
        
        assert!(text_child.is_some());
        
        if let Some(Element::Text { attributes, .. }) = text_child {
            let text_color_attr = attributes.iter().find(|attr| {
                if let Attribute::NumberArray(name, _) = attr {
                    name == "color"
                } else {
                    false
                }
            });
            
            assert!(text_color_attr.is_some());
            
            if let Attribute::NumberArray(_, values) = text_color_attr.unwrap() {
                assert_eq!(values[0], 1.0);
                assert_eq!(values[1], 1.0);
                assert_eq!(values[2], 1.0);
                assert_eq!(values[3], 1.0);
            }
        }
    } else {
        panic!("Expected Custom element for button");
    }
}

#[test]
fn test_button_with_click_event() {
    // クリックイベント付きのボタンテスト
    let button = Button::new("Clickable")
        .with_on_click("button_clicked", None);
    
    let element = button.build();
    
    if let Element::Custom { events, .. } = &element {
        assert_eq!(events.len(), 1);
        
        let event = &events[0];
        assert_eq!(event.name, "click");
        assert_eq!(event.event_id, "button_clicked");
    } else {
        panic!("Expected Custom element for button");
    }
}

#[test]
fn test_button_with_click_event_and_params() {
    // パラメータ付きクリックイベントのテスト
    let params = vec![
        ("id".to_string(), "123".to_string()),
        ("action".to_string(), "delete".to_string())
    ];
    
    let button = Button::new("Button with Params")
        .with_on_click("with_params", Some(params));
    
    let element = button.build();
    
    if let Element::Custom { events, .. } = &element {
        assert_eq!(events.len(), 1);
        
        let event = &events[0];
        assert_eq!(event.name, "click");
        assert_eq!(event.event_id, "with_params");
        
        assert_eq!(event.params.get("id").unwrap(), "123");
        assert_eq!(event.params.get("action").unwrap(), "delete");
    } else {
        panic!("Expected Custom element for button");
    }
} 