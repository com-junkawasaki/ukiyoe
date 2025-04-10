use gftd_ui::dsl::{Attribute, Element};
use gftd_ui::components::BasicContainer;
use gftd_ui::layout::Layout;

#[test]
fn test_basic_container_creation() {
    // 基本的なコンテナの作成テスト
    let container = BasicContainer::new();
    assert!(container.attributes.is_empty());
    assert!(container.children.is_empty());
    assert!(container.events.is_empty());
}

#[test]
fn test_basic_container_with_child() {
    // コンテナに子要素を追加するテスト
    let text_element = Element::Text {
        attributes: vec![],
        text: "Test Text".to_string(),
    };
    
    let container = BasicContainer::new().with_child(text_element.clone());
    
    assert_eq!(container.children.len(), 1);
    assert!(matches!(container.children[0], Element::Text { .. }));
    
    if let Element::Text { text, .. } = &container.children[0] {
        assert_eq!(text, "Test Text");
    } else {
        panic!("Expected Text element");
    }
}

#[test]
fn test_basic_container_with_layout() {
    // レイアウトを設定したコンテナのテスト
    let layout = Layout::default();
    let container = BasicContainer::new().with_layout(layout);
    
    assert_eq!(container.attributes.len(), 1);
    assert!(matches!(container.attributes[0], Attribute::Layout(_)));
}

#[test]
fn test_basic_container_with_multiple_children() {
    // 複数の子要素を持つコンテナのテスト
    let text1 = Element::Text {
        attributes: vec![],
        text: "First".to_string(),
    };
    
    let text2 = Element::Text {
        attributes: vec![],
        text: "Second".to_string(), 
    };
    
    let container = BasicContainer::new()
        .with_child(text1)
        .with_child(text2);
    
    assert_eq!(container.children.len(), 2);
    
    if let Element::Text { text, .. } = &container.children[0] {
        assert_eq!(text, "First");
    } else {
        panic!("Expected Text element");
    }
    
    if let Element::Text { text, .. } = &container.children[1] {
        assert_eq!(text, "Second");
    } else {
        panic!("Expected Text element");
    }
}

#[test]
fn test_basic_container_conversion_to_element() {
    // コンテナがElementに正しく変換されるかのテスト
    let container = BasicContainer::new();
    let element = Element::from(container);
    
    assert!(matches!(element, Element::Container { .. }));
    
    if let Element::Container { attributes, children, events } = element {
        assert!(attributes.is_empty());
        assert!(children.is_empty());
        assert!(events.is_empty());
    } else {
        panic!("Expected Container element");
    }
} 