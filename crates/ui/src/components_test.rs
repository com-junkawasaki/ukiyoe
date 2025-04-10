use super::*;

#[cfg(test)]
mod tests {
    use super::*;

    mod button_tests {
        use super::*;

        #[test]
        /// 重要度: 5 - ボタンは最も基本的なUIコンポーネント
        fn test_button_creation_with_defaults() {
            let button = Button::new("Test Button");
            let element = button.build();

            match element {
                Element::Container { children, .. } => {
                    assert_eq!(children.len(), 2); // rect and text

                    // Verify text content
                    if let Element::Text { attributes, text } = &children[1] {
                        assert_eq!(text, "Test Button");
                    } else {
                        panic!("Second child should be text element");
                    }
                }
                _ => panic!("Button should create a container element"),
            }
        }

        #[test]
        /// 重要度: 5 - スタイリングは重要な機能
        fn test_button_with_custom_styling() {
            let button = Button::new("Test")
                .with_width(200.0)
                .with_height(60.0)
                .with_bg_color([1.0, 0.0, 0.0, 1.0])
                .with_text_color([0.0, 0.0, 0.0, 1.0])
                .with_corner_radius(8.0);

            let element = button.build();

            match element {
                Element::Container { attributes, .. } => {
                    // Verify dimensions
                    assert!(attributes.iter().any(|attr| matches!(
                        attr,
                        Attribute::Number(key, value) if key == "width" && *value == 200.0
                    )));
                    assert!(attributes.iter().any(|attr| matches!(
                        attr,
                        Attribute::Number(key, value) if key == "height" && *value == 60.0
                    )));

                    // Verify colors
                    assert!(attributes.iter().any(|attr| matches!(
                        attr,
                        Attribute::NumberArray(key, value) if key == "color" && value == &vec![1.0, 0.0, 0.0, 1.0]
                    )));
                }
                _ => panic!("Button should create a container element"),
            }
        }

        #[test]
        /// 重要度: 5 - イベントハンドリングは重要な機能
        fn test_button_with_click_event() {
            let button = Button::new("Test").with_on_click(
                "test_click",
                Some(vec![("param1".to_string(), "value1".to_string())]),
            );

            let element = button.build();

            match element {
                Element::Container { events, .. } => {
                    assert_eq!(events.len(), 1);
                    let event = &events[0];
                    assert_eq!(event.name, "click");
                    assert_eq!(event.event_id, "test_click");
                    assert_eq!(event.params.get("param1").unwrap(), "value1");
                }
                _ => panic!("Button should create a container element"),
            }
        }
    }

    mod text_tests {
        use super::*;

        #[test]
        /// 重要度: 4 - テキストは基本的なUIコンポーネント
        fn test_text_creation_with_defaults() {
            let text = Text::new("Test Text");
            let element = text.build();

            match element {
                Element::Text { text, attributes } => {
                    assert_eq!(text, "Test Text");
                    // Verify default font size
                    assert!(attributes.iter().any(|attr| matches!(
                        attr,
                        Attribute::Number(key, value) if key == "fontSize" && *value == 16.0
                    )));
                }
                _ => panic!("Text should create a text element"),
            }
        }

        #[test]
        /// 重要度: 4 - スタイリングは重要な機能
        fn test_text_with_custom_styling() {
            let text = Text::new("Test")
                .with_font_size(24.0)
                .with_color([1.0, 0.0, 0.0, 1.0])
                .with_center(true);

            let element = text.build();

            match element {
                Element::Text { attributes, .. } => {
                    assert!(attributes.iter().any(|attr| matches!(
                        attr,
                        Attribute::Number(key, value) if key == "fontSize" && *value == 24.0
                    )));
                    assert!(attributes.iter().any(|attr| matches!(
                        attr,
                        Attribute::NumberArray(key, value) if key == "color" && value == &vec![1.0, 0.0, 0.0, 1.0]
                    )));
                    assert!(attributes.iter().any(|attr| matches!(
                        attr,
                        Attribute::Boolean(key, value) if key == "centerText" && *value == true
                    )));
                }
                _ => panic!("Text should create a text element"),
            }
        }
    }

    mod container_tests {
        use super::*;

        #[test]
        /// 重要度: 5 - コンテナはレイアウトの基本
        fn test_container_creation_with_defaults() {
            let container = Container::new();
            let element: Element = container.into();

            match element {
                Element::Container {
                    attributes,
                    children,
                } => {
                    assert!(children.is_empty());
                }
                _ => panic!("Container should create a container element"),
            }
        }

        #[test]
        /// 重要度: 5 - 子要素の管理は重要な機能
        fn test_container_with_children() {
            let container = Container::new()
                .with_layout(Layout::new().direction(FlexDirection::Column))
                .with_child(Text::new("Child 1"))
                .with_child(Text::new("Child 2"));

            let element: Element = container.into();

            match element {
                Element::Container {
                    attributes,
                    children,
                    ..
                } => {
                    assert_eq!(children.len(), 2);
                    assert!(attributes.iter().any(|a| matches!(
                        a,
                        Attribute::Layout(l) if l.direction == Some(FlexDirection::Column)
                    )));
                    if let Element::Text { text, .. } = &children[0] {
                        assert_eq!(text, "Child 1");
                    } else {
                        panic!("First child not Text");
                    }
                    if let Element::Text { text, .. } = &children[1] {
                        assert_eq!(text, "Child 2");
                    } else {
                        panic!("Second child not Text");
                    }
                }
                _ => panic!("Expected Container element"),
            }
        }

        #[test]
        /// 重要度: 5 - レイアウトは重要な機能
        fn test_container_with_layout() {
            let layout = Layout {
                direction: Direction::Vertical,
                gap: Some(10.0),
                ..Default::default()
            };

            let container = Container::new().with_layout(layout.clone());

            let element: Element = container.into();

            match element {
                Element::Container { attributes, .. } => {
                    assert!(attributes.iter().any(|attr| matches!(
                        attr,
                        Attribute::Layout(l) if l.direction == Direction::Vertical && l.gap == Some(10.0)
                    )));
                }
                _ => panic!("Container should create a container element"),
            }
        }

        #[test]
        fn test_complex_layout_attribute_parsing() {
            // Example structure with nested layout attributes
            let container = Container::new().with_layout(
                Layout::new()
                    .direction(FlexDirection::Column)
                    .gap_dim(Dimension::Pixels(10.0))
                    .align_items(AlignItems::Center),
            );

            let element: Element = container.into();

            match element {
                Element::Container { attributes, .. } => {
                    assert!(attributes.iter().any(|attr| matches!(
                        attr,
                        Attribute::Layout(l) if l.direction == Some(FlexDirection::Column) && l.gap == Some(Dimension::Pixels(10.0)) && l.align_items == Some(AlignItems::Center)
                    )));
                }
                _ => panic!("Expected Container element"),
            }
        }
    }

    mod grid_container_tests {
        use super::*;

        #[test]
        /// 重要度: 5 - グリッドコンテナの基本機能
        fn test_grid_container_creation() {
            let grid = GridContainer::new()
                .with_rows(vec![
                    GridSize::Fixed(50.0),
                    GridSize::Flex(1.0),
                    GridSize::Auto,
                ])
                .with_columns(vec![GridSize::Fixed(100.0), GridSize::Flex(2.0)])
                .with_gap(10.0);

            let element: Element = grid.into();

            // Verify it's converted to a proper element
            match element {
                Element::Custom { tag, attributes, .. } => {
                    assert_eq!(tag, "gridContainer");

                    // Verify row definitions
                    assert!(attributes.iter().any(|attr| matches!(
                        attr,
                        Attribute::String(key, value) if key == "gridTemplateRows" && value == "50px 1fr auto"
                    )));

                    // Verify column definitions
                    assert!(attributes.iter().any(|attr| matches!(
                        attr,
                        Attribute::String(key, value) if key == "gridTemplateColumns" && value == "100px 2fr"
                    )));

                    // Verify gaps
                    assert!(attributes.iter().any(|attr| matches!(
                        attr,
                        Attribute::Number(key, value) if key == "rowGap" && *value == 10.0
                    )));
                    assert!(attributes.iter().any(|attr| matches!(
                        attr,
                        Attribute::Number(key, value) if key == "columnGap" && *value == 10.0
                    )));
                }
                _ => panic!("GridContainer should be converted to a Custom element with 'gridContainer' tag"),
            }
        }

        #[test]
        /// 重要度: 5 - グリッドへの子要素の配置
        fn test_grid_container_with_children() {
            let button = Button::new("Grid Button");
            let text = Text::new("Grid Text");

            let grid = GridContainer::new()
                .add_column(100.0)
                .add_column(200.0)
                .add_row(50.0)
                .add_row(100.0)
                .with_child_at(button, 0, 0, 1, 1)
                .with_child_at(text, 1, 1, 1, 1);

            let element: Element = grid.into();

            match element {
                Element::Custom { tag, children, .. } => {
                    assert_eq!(tag, "gridContainer");
                    assert_eq!(children.len(), 2);

                    // Verify first child (button) position
                    match &children[0] {
                        Element::Container { attributes, .. } => {
                            assert!(attributes.iter().any(|attr| matches!(
                                attr,
                                Attribute::Number(key, value) if key == "gridRow" && *value == 0.0
                            )));
                            assert!(attributes.iter().any(|attr| matches!(
                                attr,
                                Attribute::Number(key, value) if key == "gridColumn" && *value == 0.0
                            )));
                        }
                        _ => panic!("First child should be a Container (button)"),
                    }

                    // Verify second child (text) position
                    match &children[1] {
                        Element::Text { attributes, .. } => {
                            assert!(attributes.iter().any(|attr| matches!(
                                attr,
                                Attribute::Number(key, value) if key == "gridRow" && *value == 1.0
                            )));
                            assert!(attributes.iter().any(|attr| matches!(
                                attr,
                                Attribute::Number(key, value) if key == "gridColumn" && *value == 1.0
                            )));
                        }
                        _ => panic!("Second child should be a Text element"),
                    }
                }
                _ => panic!("GridContainer should be converted to a Custom element with 'gridContainer' tag"),
            }
        }

        #[test]
        /// 重要度: 4 - 子要素のスパン設定
        fn test_grid_child_spanning() {
            let container = Container::new();

            let grid = GridContainer::new()
                .add_column(100.0)
                .add_column(100.0)
                .add_column(100.0)
                .add_row(50.0)
                .add_row(50.0)
                .with_child_at(container, 0, 0, 2, 3); // Span 2 rows, 3 columns

            let element: Element = grid.into();

            match element {
                Element::Custom { children, .. } => {
                    assert_eq!(children.len(), 1);

                    // Verify child spanning
                    match &children[0] {
                        Element::Container { attributes, .. } => {
                            assert!(attributes.iter().any(|attr| matches!(
                                attr,
                                Attribute::Number(key, value) if key == "gridRowSpan" && *value == 2.0
                            )));
                            assert!(attributes.iter().any(|attr| matches!(
                                attr,
                                Attribute::Number(key, value) if key == "gridColumnSpan" && *value == 3.0
                            )));
                        }
                        _ => panic!("Child should be a Container element"),
                    }
                }
                _ => panic!("GridContainer should be converted to a Custom element with 'gridContainer' tag"),
            }
        }

        #[test]
        /// 重要度: 3 - グリッドコンテナのスタイル設定
        fn test_grid_container_with_style() {
            let mut style = Style::default();
            style.set_background_color([0.9, 0.9, 0.9, 1.0]);
            style.set_border_width(1.0);

            let grid = GridContainer::new()
                .add_column(100.0)
                .add_row(50.0)
                .with_style(style);

            let element: Element = grid.into();

            match element {
                Element::Custom { attributes, .. } => {
                    // Find the style attribute
                    let style_attr = attributes
                        .iter()
                        .find(|attr| matches!(attr, Attribute::Style(_)));

                    assert!(
                        style_attr.is_some(),
                        "Grid container should have a style attribute"
                    );

                    if let Some(Attribute::Style(style)) = style_attr {
                        assert_eq!(style.background_color(), [0.9, 0.9, 0.9, 1.0]);
                        assert_eq!(style.border_width(), 1.0);
                    }
                }
                _ => panic!("GridContainer should be converted to a Custom element"),
            }
        }
    }
}

#[cfg(test)]
mod test_listview {
    use super::*;
    use crate::components::{ListDirection, ListView};
    use crate::dsl::Element;

    #[test]
    fn test_listview_creation() {
        // Create a new vertical ListView
        let list = ListView::new()
            .with_items(vec![
                Element::Text {
                    attributes: vec![],
                    text: "Item 1".to_string(),
                },
                Element::Text {
                    attributes: vec![],
                    text: "Item 2".to_string(),
                },
                Element::Text {
                    attributes: vec![],
                    text: "Item 3".to_string(),
                },
            ])
            .with_height(Dimension::Pixels(200.0))
            .with_width(Dimension::Pixels(300.0))
            .with_item_gap(Dimension::Pixels(10.0))
            .scrollable(true);

        // Convert to Element enum
        let element: Element = list.into();

        // Verify element type
        match element {
            Element::ListView {
                attributes,
                children,
                direction,
                scrollable,
            } => {
                // Verify attributes count
                assert!(!attributes.is_empty());

                // Verify children count
                assert_eq!(children.len(), 3);

                // Verify direction
                assert_eq!(direction, "vertical");

                // Verify scrollable
                assert_eq!(scrollable, true);
            }
            _ => panic!("Expected ListView element"),
        }
    }

    #[test]
    fn test_horizontal_listview() {
        // Create a horizontal ListView
        let list = ListView::horizontal()
            .with_items(vec![
                Element::Text {
                    attributes: vec![],
                    text: "Item 1".to_string(),
                },
                Element::Text {
                    attributes: vec![],
                    text: "Item 2".to_string(),
                },
            ])
            .with_width(Dimension::Pixels(500.0));

        // Convert to Element enum
        let element: Element = list.into();

        // Verify element type
        match element {
            Element::ListView { direction, .. } => {
                // Verify direction
                assert_eq!(direction, "horizontal");
            }
            _ => panic!("Expected ListView element"),
        }
    }

    #[test]
    fn test_list_view_styling() {
        let mut style = Style::new();
        style = style.background_color(Color::rgba(0.9, 0.9, 0.9, 1.0));
        style = style.border_width(1.0);

        let list_view = ListView::new()
            .direction("vertical".to_string())
            .with_style(StyleProperties(
                [(String::from("style"), Attribute::Style(style))]
                    .iter()
                    .cloned()
                    .collect(),
            ));

        let element: Element = list_view.into();
        match element {
            Element::ListView { attributes, .. } => {
                let found_style_attr = attributes.iter().find_map(|a| match a {
                    Attribute::Style(s) => Some(s),
                    _ => None,
                });
                assert!(found_style_attr.is_some(), "Style attribute not found");
                if let Some(s) = found_style_attr {
                    assert_eq!(s.background_color, Some(Color::rgba(0.9, 0.9, 0.9, 1.0)));
                    assert_eq!(s.border_width, Some(1.0));
                }
            }
            _ => panic!("Expected ListView element"),
        }
    }
}

#[cfg(test)]
mod test_modal {
    use super::*;
    use crate::components::{Button, Modal, Text};
    use crate::dsl::{Attribute, Element};
    use std::collections::HashMap;

    #[test]
    /// 重要度: 5 - モーダルの基本動作確認
    fn test_modal_creation() {
        let modal = Modal::new("Test Modal")
            .with_is_open(true)
            .with_content(Text::new("Modal content").build())
            .with_width(Dimension::Pixels(400.0))
            .with_height(Dimension::Pixels(300.0));

        // Convert to Element
        let element: Element = modal.into();

        // Verify
        match element {
            Element::Container {
                attributes,
                children,
                events,
            } => {
                // Check the modal is open
                assert!(attributes.iter().any(|attr| {
                    matches!(attr, Attribute::String(key, value) if key == "class" && value == "modal-overlay")
                }));

                // Verify it has one child (the dialog)
                assert_eq!(children.len(), 1);

                // Check the dialog container
                if let Element::Container {
                    attributes: dialog_attrs,
                    children: dialog_children,
                    ..
                } = &children[0]
                {
                    // Check dialog class
                    assert!(dialog_attrs.iter().any(|attr| {
                        matches!(attr, Attribute::String(key, value) if key == "class" && value == "modal-dialog")
                    }));

                    // Check dimensions
                    assert!(dialog_attrs.iter().any(|attr| {
                        matches!(attr, Attribute::String(key, value) if key == "width" && value == "400")
                    }));

                    assert!(dialog_attrs.iter().any(|attr| {
                        matches!(attr, Attribute::String(key, value) if key == "height" && value == "300")
                    }));

                    // Verify dialog has header and body
                    assert_eq!(dialog_children.len(), 2);
                } else {
                    panic!("Expected Container as dialog child");
                }
            }
            _ => panic!("Expected Container as root element"),
        }
    }

    #[test]
    /// 重要度: 4 - モーダルが閉じている場合の動作確認
    fn test_modal_closed() {
        let modal = Modal::new("Test Modal").with_is_open(false);

        // Convert to Element
        let element: Element = modal.into();

        // Verify hidden container is returned
        match element {
            Element::Container {
                attributes,
                children,
                ..
            } => {
                // Check the hidden attribute
                assert!(attributes.iter().any(|attr| {
                    matches!(attr, Attribute::Boolean(key, value) if key == "hidden" && *value)
                }));

                // Verify no children when closed
                assert_eq!(children.len(), 0);
            }
            _ => panic!("Expected Container as root element"),
        }
    }

    #[test]
    /// 重要度: 5 - モーダルのイベントハンドリング確認
    fn test_modal_with_close_event() {
        let modal = Modal::new("Test Modal").with_is_open(true).with_on_close(
            "modal_close",
            Some(vec![("param1".to_string(), "value1".to_string())]),
        );

        // Convert to Element
        let element: Element = modal.into();

        // Verify event handler is set
        match element {
            Element::Container { events, .. } => {
                assert_eq!(events.len(), 1);
                assert_eq!(events[0].name, "close");
                assert_eq!(events[0].event_id, "modal_close");
                assert_eq!(events[0].params.get("param1").unwrap(), "value1");
            }
            _ => panic!("Expected Container as root element"),
        }
    }

    #[test]
    /// 重要度: 4 - モーダルのカスタムコンテンツ確認
    fn test_modal_with_custom_content() {
        let button = Button::new("Action Button").build();
        let text = Text::new("Description text").build();

        let modal = Modal::new("Custom Modal")
            .with_is_open(true)
            .with_contents(vec![text, button]);

        // Convert to Element
        let element: Element = modal.into();

        // Verify custom content
        match element {
            Element::Container { children, .. } => {
                if let Element::Container {
                    children: dialog_children,
                    ..
                } = &children[0]
                {
                    // Get the body container (second child of dialog)
                    if let Element::Container {
                        children: body_children,
                        ..
                    } = &dialog_children[1]
                    {
                        // Verify body has our custom content
                        assert_eq!(body_children.len(), 2);

                        // First item should be the text
                        match &body_children[0] {
                            Element::Text { text, .. } => {
                                assert_eq!(text, "Description text");
                            }
                            _ => panic!("Expected Text as first content item"),
                        }

                        // Second item should be the button
                        match &body_children[1] {
                            Element::Container { .. } => {
                                // Button creates a container with nested elements
                            }
                            _ => panic!("Expected Container for button"),
                        }
                    } else {
                        panic!("Expected Container as body");
                    }
                } else {
                    panic!("Expected Container as dialog");
                }
            }
            _ => panic!("Expected Container as root element"),
        }
    }

    #[test]
    /// 重要度: 3 - モーダルの外側クリック設定確認
    fn test_modal_close_on_outside_click() {
        // Test with default (true)
        let modal_default = Modal::new("Default Modal").with_is_open(true);

        let element_default: Element = modal_default.into();
        match element_default {
            Element::Container { attributes, .. } => {
                assert!(attributes.iter().any(|attr| {
                    matches!(attr, Attribute::Boolean(key, value) if key == "close-on-outside-click" && *value)
                }));
            }
            _ => panic!("Expected Container"),
        }

        // Test with explicitly disabled
        let modal_disabled = Modal::new("Disabled Modal")
            .with_is_open(true)
            .with_close_on_outside_click(false);

        let element_disabled: Element = modal_disabled.into();
        match element_disabled {
            Element::Container { attributes, .. } => {
                assert!(attributes.iter().any(|attr| {
                    matches!(attr, Attribute::Boolean(key, value) if key == "close-on-outside-click" && !*value)
                }));
            }
            _ => panic!("Expected Container"),
        }
    }
}
