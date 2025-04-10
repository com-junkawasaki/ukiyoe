#[cfg(test)]
mod listview_test {
    use crate::components::{ListDirection, ListView};
    use crate::dsl::{Attribute, Element};
    use crate::styling::{Color, Dimension, Style, StyleProperties};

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
}
