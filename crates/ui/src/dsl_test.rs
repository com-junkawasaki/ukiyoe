use super::*;

#[cfg(test)]
mod tests {
    use super::*;

    mod element_tests {
        use super::*;
        use crate::styling::Style;

        #[test]
        /// 重要度: 5 - 基本的なエレメント作成
        fn test_element_creation() {
            let element = Element::new("container");

            match element {
                Element::Custom {
                    tag,
                    attributes,
                    events,
                    children,
                } => {
                    assert_eq!(tag, "container");
                    assert!(attributes.is_empty());
                    assert!(events.is_empty());
                    assert!(children.is_empty());
                }
                _ => panic!("Expected a Custom element"),
            }
        }

        #[test]
        /// 重要度: 5 - 属性の追加
        fn test_adding_attributes() {
            let element = Element::new("div")
                .with_attribute(Attribute::String(
                    "class".to_string(),
                    "container".to_string(),
                    "".to_string(),
                ))
                .with_attribute(Attribute::Number(
                    "width".to_string(),
                    100.0,
                    "".to_string(),
                ))
                .with_attribute(Attribute::Boolean(
                    "visible".to_string(),
                    true,
                    "".to_string(),
                ));

            match element {
                Element::Custom { attributes, .. } => {
                    assert_eq!(attributes.len(), 3);

                    // Check string attribute
                    assert!(attributes.iter().any(|attr| matches!(
                        attr,
                        Attribute::String(key, value, _) if key == "class" && value == "container"
                    )));

                    // Check number attribute
                    assert!(attributes.iter().any(|attr| matches!(
                        attr,
                        Attribute::Number(key, value, _) if key == "width" && *value == 100.0
                    )));

                    // Check boolean attribute
                    assert!(attributes.iter().any(|attr| matches!(
                        attr,
                        Attribute::Boolean(key, value, _) if key == "visible" && *value == true
                    )));
                }
                _ => panic!("Expected a Custom element"),
            }
        }

        #[test]
        /// 重要度: 5 - イベントの追加
        fn test_adding_events() {
            let mut params = HashMap::new();
            params.insert("id".to_string(), "123".to_string());

            let event = Event {
                name: "click".to_string(),
                event_id: "handleClick".to_string(),
                params,
            };

            let element = Element::new("button").with_event(event);

            match element {
                Element::Custom { events, .. } => {
                    assert_eq!(events.len(), 1);
                    assert_eq!(events[0].name, "click");
                    assert_eq!(events[0].event_id, "handleClick");
                    assert_eq!(events[0].params.get("id").unwrap(), "123");
                }
                _ => panic!("Expected a Custom element"),
            }
        }

        #[test]
        /// 重要度: 5 - 子要素の追加
        fn test_adding_children() {
            let child1 = Element::new("span");
            let child2 = Element::new("img");

            let element = Element::new("div").with_child(child1).with_child(child2);

            match element {
                Element::Custom { children, .. } => {
                    assert_eq!(children.len(), 2);

                    // Check first child
                    match &children[0] {
                        Element::Custom { tag, .. } => assert_eq!(tag, "span"),
                        _ => panic!("Expected a Custom element for first child"),
                    }

                    // Check second child
                    match &children[1] {
                        Element::Custom { tag, .. } => assert_eq!(tag, "img"),
                        _ => panic!("Expected a Custom element for second child"),
                    }
                }
                _ => panic!("Expected a Custom element"),
            }
        }

        #[test]
        /// 重要度: 4 - テキスト要素の作成
        fn test_text_element() {
            let text_element = Element::new("text").with_attribute(Attribute::String(
                "text".to_string(),
                "Hello World".to_string(),
                "".to_string(),
            ));

            // Simulate conversion to Text element
            let text = match text_element {
                Element::Custom {
                    tag, attributes, ..
                } if tag == "text" => {
                    let text = attributes
                        .iter()
                        .find_map(|attr| {
                            if let Attribute::String(key, value) = attr {
                                if key == "text" {
                                    Some(value.clone())
                                } else {
                                    None
                                }
                            } else {
                                None
                            }
                        })
                        .unwrap_or_default();

                    Element::Text {
                        attributes: attributes.clone(),
                        text,
                    }
                }
                _ => panic!("Expected a text element"),
            };

            match text {
                Element::Text { text, .. } => {
                    assert_eq!(text, "Hello World");
                }
                _ => panic!("Expected a Text element"),
            }
        }

        #[test]
        /// 重要度: 4 - レイアウト属性の追加
        fn test_layout_attribute() {
            let layout = Layout::new().direction(FlexDirection::Column).gap(10.0);

            let element =
                Element::new("div").with_attribute(Attribute::Layout(layout, "".to_string()));

            match element {
                Element::Custom { attributes, .. } => {
                    assert_eq!(attributes.len(), 1);

                    // Check layout attribute
                    match &attributes[0] {
                        Attribute::Layout(layout, _) => {
                            assert_eq!(layout.direction, Some(FlexDirection::Column));
                            assert_eq!(layout.gap, Some(Dimension::Pixels(10.0)));
                        }
                        _ => panic!("Expected Layout attribute"),
                    }
                }
                _ => panic!("Expected a Custom element"),
            }
        }

        #[test]
        /// 重要度: 4 - スタイル属性の追加
        fn test_style_attribute() {
            let mut style = Style::new();
            style = style.width(200.0);
            style = style.height(100.0);
            style = style.background_color(Color::rgba(0.2, 0.3, 0.4, 1.0));

            let element = Element::Container {
                attributes: vec![Attribute::Style(style.clone(), "".to_string())],
                children: vec![],
                events: vec![],
            };

            assert_eq!(element.attributes.len(), 1);
            match &element.attributes[0] {
                Attribute::Style(s, _) => {
                    assert_eq!(s.width, Some(Dimension::Pixels(200.0)));
                    assert_eq!(s.height, Some(Dimension::Pixels(100.0)));
                    assert_eq!(s.background_color, Some(Color::rgba(0.2, 0.3, 0.4, 1.0)));
                }
                _ => panic!("Expected Style attribute"),
            }
        }
    }

    mod attribute_tests {
        use super::*;

        #[test]
        /// 重要度: 3 - 属性の作成
        fn test_attribute_creation() {
            let string_attr =
                Attribute::String("class".to_string(), "container".to_string(), "".to_string());
            let number_attr = Attribute::Number("width".to_string(), 100.0, "".to_string());
            let bool_attr = Attribute::Boolean("visible".to_string(), true, "".to_string());
            let str_array_attr = Attribute::StringArray(
                "classes".to_string(),
                vec!["one".to_string(), "two".to_string()],
                "".to_string(),
            );
            let num_array_attr = Attribute::NumberArray(
                "padding".to_string(),
                vec![10.0, 20.0, 10.0, 20.0],
                "".to_string(),
            );

            match string_attr {
                Attribute::String(key, value, _) => {
                    assert_eq!(key, "class");
                    assert_eq!(value, "container");
                }
                _ => panic!("Expected a String attribute"),
            }

            match number_attr {
                Attribute::Number(key, value, _) => {
                    assert_eq!(key, "width");
                    assert_eq!(value, 100.0);
                }
                _ => panic!("Expected a Number attribute"),
            }

            match bool_attr {
                Attribute::Boolean(key, value, _) => {
                    assert_eq!(key, "visible");
                    assert_eq!(value, true);
                }
                _ => panic!("Expected a Boolean attribute"),
            }

            match str_array_attr {
                Attribute::StringArray(key, values, _) => {
                    assert_eq!(key, "classes");
                    assert_eq!(values, vec!["one".to_string(), "two".to_string()]);
                }
                _ => panic!("Expected a StringArray attribute"),
            }

            match num_array_attr {
                Attribute::NumberArray(key, values, _) => {
                    assert_eq!(key, "padding");
                    assert_eq!(values, vec![10.0, 20.0, 10.0, 20.0]);
                }
                _ => panic!("Expected a NumberArray attribute"),
            }
        }
    }

    mod event_tests {
        use super::*;

        #[test]
        /// 重要度: 3 - イベントの作成と検証
        fn test_event_creation() {
            let mut params = HashMap::new();
            params.insert("id".to_string(), "123".to_string());
            params.insert("value".to_string(), "test".to_string());

            let event = Event {
                name: "change".to_string(),
                event_id: "handleChange".to_string(),
                params: params.clone(),
            };

            assert_eq!(event.name, "change");
            assert_eq!(event.event_id, "handleChange");
            assert_eq!(event.params, params);
        }
    }
}
