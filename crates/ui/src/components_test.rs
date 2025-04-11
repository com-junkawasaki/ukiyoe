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
            style.background_color(Color::rgba(0.9, 0.9, 0.9, 1.0));
            style.border_width(1.0);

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
                        assert_eq!(style.background_color(), Color::rgba(0.9, 0.9, 0.9, 1.0));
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
    use crate::styling::{Color, Dimension, Style, StyleProperties};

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
            .with_item_gap(10.0)
            .scrollable(true);

        // Convert to Element enum
        let element: Element = list.into();

        // Verify element type
        match element {
            Element::Custom {
                tag,
                attributes,
                children,
                events: _,
            } => {
                // Verify tag
                assert_eq!(tag, "scroll-container");

                // Verify attributes count
                assert!(!attributes.is_empty());

                // Verify children count
                assert_eq!(children.len(), 3);

                // Verify direction through layout attribute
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

                // Verify scrollable through overflow attribute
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
            }
            _ => panic!("Expected Custom element with 'scroll-container' tag"),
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
            Element::Custom {
                tag,
                attributes,
                children: _,
                events: _,
            } => {
                // Verify tag
                assert_eq!(tag, "container");

                // Verify direction through layout attribute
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
                assert_eq!(layout_attr.unwrap(), "horizontal");
            }
            _ => panic!("Expected Custom element with 'container' tag"),
        }
    }

    #[test]
    fn test_list_view_styling() {
        let style = Style::new()
            .background_color(Color::rgba(0.9, 0.9, 0.9, 1.0))
            .border_width(1.0);

        let list_view = ListView::new().with_style(
            StyleProperties::new().with_attr("style", Attribute::Style(style, "".to_string())),
        );

        let element: Element = list_view.into();
        match element {
            Element::Custom {
                tag,
                attributes,
                children: _,
                events: _,
            } => {
                // Verify tag
                assert_eq!(tag, "container");

                let found_style_attr = attributes.iter().find_map(|a| match a {
                    Attribute::Style(s, _) => Some(s),
                    _ => None,
                });
                assert!(found_style_attr.is_some(), "Style attribute not found");
                let s = found_style_attr.unwrap();
                assert_eq!(s.background_color, Some(Color::rgba(0.9, 0.9, 0.9, 1.0)));
                assert_eq!(s.border_width, Some(1.0));
            }
            _ => panic!("Expected Custom element with 'container' tag"),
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
        let modal = Modal::new("Test Modal", vec![])
            .with_is_open(true)
            .with_content(Text::new("Modal content").build())
            .with_width(Dimension::Pixels(400.0))
            .with_height(Dimension::Pixels(300.0));

        // Convert to Element
        let element: Element = modal.into();

        // Verify
        match element {
            Element::Modal {
                attributes,
                title,
                content,
                is_open,
                events: _,
            } => {
                // Basic checks
                assert_eq!(title, "Test Modal");
                assert_eq!(content.len(), 1);
                assert_eq!(is_open, true);

                // Check for overlay attribute
                let overlay_attr = attributes.iter().any(|attr| {
                    matches!(attr, Attribute::String(key, value, _) if key == "class" && value == "modal-overlay")
                });
                assert!(overlay_attr, "Modal should have 'modal-overlay' class");

                // Check for dialog attributes
                let dialog_attr = attributes.iter().any(|attr| {
                    matches!(attr, Attribute::String(key, value, _) if key == "class" && value == "modal-dialog")
                });
                assert!(dialog_attr, "Modal should have 'modal-dialog' class");

                // Check width and height
                let width_attr = attributes.iter().any(|attr| {
                    matches!(attr, Attribute::String(key, value, _) if key == "width" && value == "400")
                });
                assert!(width_attr, "Modal should have width of 400");

                let height_attr = attributes.iter().any(|attr| {
                    matches!(attr, Attribute::String(key, value, _) if key == "height" && value == "300")
                });
                assert!(height_attr, "Modal should have height of 300");
            }
            _ => panic!("Expected Modal element"),
        }
    }

    #[test]
    /// 重要度: 4 - モーダルの表示/非表示制御
    fn test_modal_hidden() {
        let modal = Modal::new("Test Modal", vec![]).with_is_open(false);

        // Convert to Element
        let element: Element = modal.into();

        // Verify
        match element {
            Element::Modal { attributes, .. } => {
                // Check hidden attribute
                let hidden_attr = attributes.iter().any(|attr| {
                    matches!(attr, Attribute::Boolean(key, value, _) if key == "hidden" && *value)
                });
                assert!(hidden_attr, "Modal should be hidden");
            }
            _ => panic!("Expected Modal element"),
        }
    }

    #[test]
    /// 重要度: 4 - イベントハンドラー確認
    fn test_modal_events() {
        let modal = Modal::new("Test Modal", vec![])
            .with_is_open(true)
            .with_on_close(Event {
                name: "click".to_string(),
                event_id: "modal_close".to_string(),
                params: HashMap::new(),
            });

        // Convert to Element
        let element: Element = modal.into();

        // Verify
        match element {
            Element::Modal { events, .. } => {
                assert_eq!(events.len(), 1);
                assert_eq!(events[0].name, "click");
                assert_eq!(events[0].event_id, "modal_close");
            }
            _ => panic!("Expected Modal element"),
        }
    }

    #[test]
    /// 重要度: 3 - カスタムスタイル確認
    fn test_modal_custom_style() {
        let modal = Modal::new("Custom Modal", vec![])
            .with_is_open(true)
            .with_style(Style::new().background_color(Color::rgba(0.0, 0.0, 0.0, 0.5)));

        // Convert to Element
        let element: Element = modal.into();

        // Verify
        match element {
            Element::Modal { attributes, .. } => {
                // Find the style attribute
                let style_attr = attributes.iter().find_map(|attr| {
                    if let Attribute::Style(style, _) = attr {
                        Some(style)
                    } else {
                        None
                    }
                });

                assert!(style_attr.is_some(), "Style attribute not found");
                let style = style_attr.unwrap();
                assert_eq!(
                    style.background_color,
                    Some(Color::rgba(0.0, 0.0, 0.0, 0.5))
                );
            }
            _ => panic!("Expected Modal element"),
        }
    }

    #[test]
    /// 重要度: 3 - モーダルのデフォルト設定確認
    fn test_modal_default_behaviors() {
        let modal_default = Modal::new("Default Modal", vec![]).with_is_open(true);

        // Convert to Element
        let element: Element = modal_default.into();

        // Verify default close-on-outside-click behavior is true
        match element {
            Element::Modal { attributes, .. } => {
                let close_outside_attr = attributes.iter().any(|attr| {
                    matches!(attr, Attribute::Boolean(key, value, _) if key == "close-on-outside-click" && *value)
                });
                assert!(
                    close_outside_attr,
                    "Default modal should close on outside click"
                );
            }
            _ => panic!("Expected Modal element"),
        }

        let modal_disabled = Modal::new("Disabled Modal", vec![])
            .with_is_open(true)
            .with_close_on_outside_click(false);

        let element: Element = modal_disabled.into();
        match element {
            Element::Modal { attributes, .. } => {
                let close_outside_attr = attributes.iter().any(|attr| {
                    matches!(attr, Attribute::Boolean(key, value, _) if key == "close-on-outside-click" && !*value)
                });
                assert!(
                    close_outside_attr,
                    "Modal should not close on outside click"
                );
            }
            _ => panic!("Expected Modal element"),
        }
    }
}

#[cfg(test)]
mod tab_container_tests {
    use super::*;
    use crate::components::{TabContainer, Text};
    use crate::dsl::Element;
    use crate::styling::{Style, StyleProperties};

    #[test]
    fn test_tab_container_creation() {
        let tab_container = TabContainer::new();
        assert_eq!(tab_container.tabs.len(), 0);
        assert_eq!(tab_container.active_tab, 0);
    }

    #[test]
    fn test_tab_container_with_tabs() {
        let tab1_content = Text::new("Tab 1 Content").into();
        let tab2_content = Text::new("Tab 2 Content").into();
        
        let tab_container = TabContainer::new()
            .with_tab("Tab 1", tab1_content.clone())
            .with_tab("Tab 2", tab2_content.clone());
        
        assert_eq!(tab_container.tabs.len(), 2);
        assert_eq!(tab_container.tabs[0].0, "Tab 1");
        assert_eq!(tab_container.tabs[1].0, "Tab 2");
        assert_eq!(tab_container.active_tab, 0); // Default is first tab
    }

    #[test]
    fn test_tab_container_with_active_tab() {
        let tab1_content = Text::new("Tab 1 Content").into();
        let tab2_content = Text::new("Tab 2 Content").into();
        
        let tab_container = TabContainer::new()
            .with_tab("Tab 1", tab1_content.clone())
            .with_tab("Tab 2", tab2_content.clone())
            .with_active_tab(1);
        
        assert_eq!(tab_container.active_tab, 1);
    }

    #[test]
    fn test_tab_container_to_element_conversion() {
        let tab1_content = Text::new("Tab 1 Content").into();
        let tab2_content = Text::new("Tab 2 Content").into();
        
        let tab_container = TabContainer::new()
            .with_tab("Tab 1", tab1_content.clone())
            .with_tab("Tab 2", tab2_content.clone());
        
        let element: Element = tab_container.into();
        match element {
            Element::Container { children, .. } => {
                // We expect 2 children: tab header container and content container
                assert_eq!(children.len(), 2);
            },
            _ => panic!("Expected Container element")
        }
    }

    #[test]
    fn test_tab_container_with_style() {
        let style = StyleProperties::new()
            .with_attr("background-color", "#f0f0f0")
            .with_attr("border-radius", "4px");
        
        let tab_container = TabContainer::new()
            .with_tab("Tab 1", Text::new("Content").into())
            .with_style(style);
        
        assert!(tab_container.style.is_some());
    }

    #[test]
    fn test_tab_container_with_dimensions() {
        use crate::styling::Dimension;
        
        let tab_container = TabContainer::new()
            .with_width(Dimension::Percent(100.0))
            .with_height(Dimension::Pixels(300.0));
        
        assert!(tab_container.width.is_some());
        assert!(tab_container.height.is_some());
        assert_eq!(tab_container.width.unwrap(), Dimension::Percent(100.0));
        assert_eq!(tab_container.height.unwrap(), Dimension::Pixels(300.0));
    }

    #[test]
    fn test_tab_container_on_tab_change() {
        let tab_container = TabContainer::new()
            .with_tab("Tab 1", Text::new("Content").into())
            .with_on_tab_change("TAB_CHANGED", None);
        
        assert!(tab_container.on_tab_change.is_some());
        let event = tab_container.on_tab_change.unwrap();
        assert_eq!(event.name, "tabchange");
        assert_eq!(event.event_id, "TAB_CHANGED");
    }
}

#[cfg(test)]
mod accordion_tests {
    use super::*;
    use crate::components::{Accordion, Text};
    use crate::dsl::Element;
    use crate::styling::{Style, StyleProperties};

    #[test]
    fn test_accordion_creation() {
        let accordion = Accordion::new();
        assert_eq!(accordion.items.len(), 0);
        assert_eq!(accordion.allow_multiple, false);
    }

    #[test]
    fn test_accordion_with_items() {
        let item1_content = Text::new("Item 1 Content").into();
        let item2_content = Text::new("Item 2 Content").into();
        
        let accordion = Accordion::new()
            .with_item("Item 1", item1_content, true)
            .with_item("Item 2", item2_content, false);
        
        assert_eq!(accordion.items.len(), 2);
        assert_eq!(accordion.items[0].0, "Item 1");
        assert_eq!(accordion.items[1].0, "Item 2");
        assert_eq!(accordion.items[0].2, true);   // First item expanded
        assert_eq!(accordion.items[1].2, false);  // Second item collapsed
    }

    #[test]
    fn test_accordion_allow_multiple() {
        let accordion = Accordion::new()
            .with_allow_multiple(true);
        
        assert_eq!(accordion.allow_multiple, true);
    }

    #[test]
    fn test_accordion_to_element_conversion() {
        let item1_content = Text::new("Item 1 Content").into();
        let item2_content = Text::new("Item 2 Content").into();
        
        let accordion = Accordion::new()
            .with_item("Item 1", item1_content, true)
            .with_item("Item 2", item2_content, false);
        
        let element: Element = accordion.into();
        match element {
            Element::Container { children, .. } => {
                // We expect 4 children: 2 items * (header + content)
                assert_eq!(children.len(), 4);
            },
            _ => panic!("Expected Container element")
        }
    }

    #[test]
    fn test_accordion_with_style() {
        let style = StyleProperties::new()
            .with_attr("background-color", "#f8f8f8")
            .with_attr("box-shadow", "0 2px 4px rgba(0,0,0,0.1)");
        
        let accordion = Accordion::new()
            .with_item("Item 1", Text::new("Content").into(), false)
            .with_style(style);
        
        assert!(accordion.style.is_some());
    }

    #[test]
    fn test_accordion_with_width() {
        use crate::styling::Dimension;
        
        let accordion = Accordion::new()
            .with_width(Dimension::Percent(90.0));
        
        assert!(accordion.width.is_some());
        assert_eq!(accordion.width.unwrap(), Dimension::Percent(90.0));
    }

    #[test]
    fn test_accordion_on_toggle() {
        let accordion = Accordion::new()
            .with_item("Item 1", Text::new("Content").into(), false)
            .with_on_toggle("ITEM_TOGGLED", None);
        
        assert!(accordion.on_toggle.is_some());
        let event = accordion.on_toggle.unwrap();
        assert_eq!(event.name, "toggle");
        assert_eq!(event.event_id, "ITEM_TOGGLED");
    }
}

#[cfg(test)]
mod scroll_area_tests {
    use super::*;
    use crate::components::{ScrollArea, ScrollOrientation, Text};
    use crate::styling::{Color, Dimension};

    #[test]
    fn test_scroll_area_creation() {
        let scroll_area = ScrollArea::new(Text::new("Content").into());
        assert_eq!(scroll_area.orientation, ScrollOrientation::Vertical);
        assert_eq!(scroll_area.show_scrollbar, true);
        assert_eq!(scroll_area.scrollbar_width, 8.0);
    }

    #[test]
    fn test_scroll_area_with_orientation() {
        let scroll_area = ScrollArea::new(Text::new("Content").into())
            .with_orientation(ScrollOrientation::Horizontal);
        assert_eq!(scroll_area.orientation, ScrollOrientation::Horizontal);
        
        // Test convenience methods
        let scroll_area = ScrollArea::new(Text::new("Content").into()).vertical();
        assert_eq!(scroll_area.orientation, ScrollOrientation::Vertical);
        
        let scroll_area = ScrollArea::new(Text::new("Content").into()).horizontal();
        assert_eq!(scroll_area.orientation, ScrollOrientation::Horizontal);
        
        let scroll_area = ScrollArea::new(Text::new("Content").into()).both();
        assert_eq!(scroll_area.orientation, ScrollOrientation::Both);
    }
    
    #[test]
    fn test_scroll_area_scrollbar_properties() {
        let scroll_area = ScrollArea::new(Text::new("Content").into())
            .with_scrollbar_width(10.0)
            .with_scrollbar_color(Color::rgba(0.5, 0.5, 0.5, 0.3))
            .with_scrollbar_thumb_color(Color::rgba(0.2, 0.2, 0.2, 0.8))
            .with_scrollbar_radius(6.0);
            
        assert_eq!(scroll_area.scrollbar_width, 10.0);
        assert_eq!(scroll_area.scrollbar_color.r, 0.5);
        assert_eq!(scroll_area.scrollbar_thumb_color.r, 0.2);
        assert_eq!(scroll_area.scrollbar_radius, 6.0);
    }
    
    #[test]
    fn test_scroll_area_to_element_conversion() {
        let scroll_area = ScrollArea::new(Text::new("Content").into())
            .with_width(Dimension::Pixels(300.0))
            .with_height(Dimension::Pixels(200.0));
            
        let element: Element = scroll_area.into();
        
        // Check that the scroll area has the correct tag and dimensions
        assert_eq!(element.tag(), "div");
        for attr in element.attributes() {
            if attr.name() == "width" {
                assert!(attr.value().contains("300"));
            }
            if attr.name() == "height" {
                assert!(attr.value().contains("200"));
            }
        }
        
        // Check that it has one child (the content)
        assert_eq!(element.children().len(), 1);
    }

    #[test]
    fn test_scroll_area_with_events() {
        let scroll_area = ScrollArea::new(Text::new("Content").into())
            .with_on_scroll("SCROLL_EVENT", Some(vec![("data".to_string(), "test".to_string())]));
            
        assert!(scroll_area.on_scroll.is_some());
        let event = scroll_area.on_scroll.unwrap();
        assert_eq!(event.event_id, "SCROLL_EVENT");
        assert_eq!(event.params.get("data"), Some(&"test".to_string()));
    }
}

#[cfg(test)]
mod tooltip_tests {
    use super::*;
    use crate::components::{Tooltip, TooltipPosition, Text, Button};
    use crate::styling::{Dimension, StyleProperties};

    #[test]
    fn test_tooltip_creation() {
        let content = Button::new("Hover me");
        let tooltip = Tooltip::new(content.into(), "This is a tooltip");
        
        assert_eq!(tooltip.text, "This is a tooltip");
        assert_eq!(tooltip.position, TooltipPosition::Top);
        assert_eq!(tooltip.show_delay, 300);
        assert_eq!(tooltip.hide_delay, 100);
    }

    #[test]
    fn test_tooltip_position() {
        let content = Button::new("Hover me");
        
        let tooltip = Tooltip::new(content.clone().into(), "Top tooltip")
            .with_position(TooltipPosition::Top);
        assert_eq!(tooltip.position, TooltipPosition::Top);
        
        let tooltip = Tooltip::new(content.clone().into(), "Bottom tooltip")
            .with_position(TooltipPosition::Bottom);
        assert_eq!(tooltip.position, TooltipPosition::Bottom);
        
        let tooltip = Tooltip::new(content.clone().into(), "Left tooltip")
            .with_position(TooltipPosition::Left);
        assert_eq!(tooltip.position, TooltipPosition::Left);
        
        let tooltip = Tooltip::new(content.clone().into(), "Right tooltip")
            .with_position(TooltipPosition::Right);
        assert_eq!(tooltip.position, TooltipPosition::Right);
        
        // Test convenience methods
        let tooltip = Tooltip::new(content.clone().into(), "Top tooltip").top();
        assert_eq!(tooltip.position, TooltipPosition::Top);
        
        let tooltip = Tooltip::new(content.clone().into(), "Bottom tooltip").bottom();
        assert_eq!(tooltip.position, TooltipPosition::Bottom);
        
        let tooltip = Tooltip::new(content.clone().into(), "Left tooltip").left();
        assert_eq!(tooltip.position, TooltipPosition::Left);
        
        let tooltip = Tooltip::new(content.into(), "Right tooltip").right();
        assert_eq!(tooltip.position, TooltipPosition::Right);
    }
    
    #[test]
    fn test_tooltip_delay() {
        let tooltip = Tooltip::new(Button::new("Hover me").into(), "Tooltip")
            .with_show_delay(500)
            .with_hide_delay(200);
            
        assert_eq!(tooltip.show_delay, 500);
        assert_eq!(tooltip.hide_delay, 200);
    }
    
    #[test]
    fn test_tooltip_to_element_conversion() {
        let tooltip = Tooltip::new(Button::new("Hover me").into(), "Tooltip")
            .with_width(Dimension::Pixels(150.0))
            .with_style(StyleProperties::new().with_attr("color", "red"));
            
        let element: Element = tooltip.into();
        
        // Check that the tooltip container has the correct tag
        assert_eq!(element.tag(), "div");
        
        // Check that it has two children (the content and the tooltip)
        assert_eq!(element.children().len(), 2);
    }
    
    #[test]
    fn test_tooltip_attributes() {
        let tooltip = Tooltip::new(Button::new("Hover me").into(), "Tooltip")
            .with_attribute(Attribute::String("data-test".to_string(), "value".to_string(), "".to_string()));
            
        let element: Element = tooltip.into();
        
        // Check that the attribute is present
        let attrs = element.attributes();
        let has_attr = attrs.iter().any(|attr| attr.name() == "data-test" && attr.value() == "value");
        assert!(has_attr);
    }
}
