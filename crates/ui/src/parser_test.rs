use super::*;

#[cfg(test)]
mod tests {
    use super::*;

    mod parser_tests {
        use super::*;

        #[test]
        /// 重要度: 5 - 基本的なDSLパース機能
        fn test_parse_basic_element() {
            let input = r#"
                Button {
                    text: "Click me",
                    width: 100,
                    height: 40
                }
            "#;

            let result = parse(input);
            assert!(result.is_ok());

            let element = result.unwrap();
            match element {
                Element::Container {
                    attributes,
                    children,
                    ..
                } => {
                    // Verify button attributes
                    assert!(attributes.iter().any(|attr| matches!(
                        attr,
                        Attribute::Number(key, value) if key == "width" && *value == 100.0
                    )));
                    assert!(attributes.iter().any(|attr| matches!(
                        attr,
                        Attribute::Number(key, value) if key == "height" && *value == 40.0
                    )));

                    // Verify text child
                    assert_eq!(children.len(), 2); // rect and text
                    if let Element::Text { text, .. } = &children[1] {
                        assert_eq!(text, "Click me");
                    } else {
                        panic!("Second child should be text element");
                    }
                }
                _ => panic!("Button should parse to a container element"),
            }
        }

        #[test]
        /// 重要度: 5 - ネストされた要素のパース
        fn test_parse_nested_elements() {
            let input = r#"
                Container {
                    layout: { direction: vertical, gap: 10 },
                    children: [
                        Text {
                            text: "Header",
                            fontSize: 24
                        },
                        Button {
                            text: "Click me",
                            onClick: "button_click"
                        }
                    ]
                }
            "#;

            let result = parse(input);
            assert!(result.is_ok());

            let element = result.unwrap();
            match element {
                Element::Container {
                    attributes,
                    children,
                    ..
                } => {
                    // Verify layout
                    assert!(attributes.iter().any(|attr| matches!(
                        attr,
                        Attribute::Layout(l) if l.direction == Some(FlexDirection::Column) && l.gap == Some(Dimension::Pixels(10.0))
                    )));

                    // Verify children
                    assert_eq!(children.len(), 2);
                    match &children[0] {
                        Element::Text { text, attributes } => {
                            assert_eq!(text, "Header");
                            assert!(attributes.iter().any(|attr| matches!(
                                attr,
                                Attribute::Number(key, value) if key == "fontSize" && *value == 24.0
                            )));
                        }
                        _ => panic!("First child should be text element"),
                    }

                    match &children[1] {
                        Element::Container { children, .. } => {
                            assert_eq!(children.len(), 2); // rect and text
                            if let Element::Text { text, .. } = &children[1] {
                                assert_eq!(text, "Click me");
                            } else {
                                panic!("Button's second child should be text element");
                            }
                        }
                        _ => panic!("Second child should be button (container) element"),
                    }
                }
                _ => panic!("Root should be a container element"),
            }
        }

        #[test]
        /// 重要度: 5 - スタイリング属性のパース
        fn test_parse_styling_attributes() {
            let input = r#"
                Text {
                    text: "Styled Text",
                    color: [1.0, 0.0, 0.0, 1.0],
                    fontSize: 18,
                    fontWeight: bold,
                    centerText: true
                }
            "#;

            let result = parse(input);
            assert!(result.is_ok());

            let element = result.unwrap();
            match element {
                Element::Text { text, attributes } => {
                    assert_eq!(text, "Styled Text");

                    // Verify styling attributes
                    assert!(attributes.iter().any(|attr| matches!(
                        attr,
                        Attribute::NumberArray(key, value) if key == "color" && value == &vec![1.0, 0.0, 0.0, 1.0]
                    )));
                    assert!(attributes.iter().any(|attr| matches!(
                        attr,
                        Attribute::Number(key, value) if key == "fontSize" && *value == 18.0
                    )));
                    assert!(attributes.iter().any(|attr| matches!(
                        attr,
                        Attribute::String(key, value) if key == "fontWeight" && value == "bold"
                    )));
                    assert!(attributes.iter().any(|attr| matches!(
                        attr,
                        Attribute::Boolean(key, value) if key == "centerText" && *value == true
                    )));
                }
                _ => panic!("Should parse to a text element"),
            }
        }

        #[test]
        /// 重要度: 5 - エラーハンドリング
        fn test_parse_error_handling() {
            let invalid_inputs = vec![
                // 未終了の括弧
                "Button {
                    text: \"Click me\"",
                // 無効な属性値
                "Button {
                    text: \"Click me\",
                    width: invalid
                }",
                // 存在しない要素タイプ
                "InvalidElement {
                    text: \"Test\"
                }",
                // 無効な配列構文
                "Container {
                    children: [
                        Text { text: \"Test\" },
                    ]
                }",
            ];

            for input in invalid_inputs {
                let result = parse(input);
                assert!(
                    result.is_err(),
                    "Should fail to parse invalid input: {}",
                    input
                );
            }
        }
    }
}
