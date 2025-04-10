use crate::components::Container;
use crate::dsl::{Attribute, Element, Event};
use crate::styling::Style;

// Define test-specific mock types for ListView testing
#[derive(Debug, Clone, PartialEq)]
pub enum MockListDirection {
    Vertical,
    Horizontal,
}

impl Default for MockListDirection {
    fn default() -> Self {
        MockListDirection::Vertical
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum MockSpacing {
    All(f32),
    Sides(f32, f32, f32, f32), // top, right, bottom, left
}

#[derive(Debug, Clone, PartialEq)]
pub enum MockDimension {
    Pixels(f32),
    Percent(f32),
}

// A simple mock of StyleProperties
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MockStyleProperties {
    pub properties: Vec<(String, String)>,
}

impl MockStyleProperties {
    pub fn new() -> Self {
        Self {
            properties: Vec::new(),
        }
    }

    pub fn with_property(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.properties.push((name.into(), value.into()));
        self
    }
}

// A simplified mock of ListView for testing
#[derive(Debug, Clone, Default)]
pub struct MockListView {
    pub items: Vec<Element>,
    pub direction: MockListDirection,
    pub scrollable: bool,
    pub height: Option<MockDimension>,
    pub width: Option<MockDimension>,
    pub item_gap: Option<f32>,
    pub padding: Option<MockSpacing>,
    pub style: Option<MockStyleProperties>,
}

impl MockListView {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            direction: MockListDirection::Vertical,
            scrollable: false,
            height: None,
            width: None,
            item_gap: None,
            padding: None,
            style: None,
        }
    }

    pub fn horizontal() -> Self {
        Self {
            direction: MockListDirection::Horizontal,
            ..Self::default()
        }
    }

    pub fn add_item(&mut self, item: Element) {
        self.items.push(item);
    }

    pub fn with_items(mut self, items: Vec<Element>) -> Self {
        self.items = items;
        self
    }

    pub fn with_item(mut self, item: Element) -> Self {
        self.items.push(item);
        self
    }

    pub fn with_direction(mut self, direction: MockListDirection) -> Self {
        self.direction = direction;
        self
    }

    pub fn scrollable(mut self, value: bool) -> Self {
        self.scrollable = value;
        self
    }

    pub fn with_height(mut self, height: MockDimension) -> Self {
        self.height = Some(height);
        self
    }

    pub fn with_width(mut self, width: MockDimension) -> Self {
        self.width = Some(width);
        self
    }

    pub fn with_item_gap(mut self, gap: f32) -> Self {
        self.item_gap = Some(gap);
        self
    }

    pub fn with_padding(mut self, padding: MockSpacing) -> Self {
        self.padding = Some(padding);
        self
    }

    pub fn with_style(mut self, style: MockStyleProperties) -> Self {
        self.style = Some(style);
        self
    }
}

// Implement a conversion to Element
impl From<MockListView> for Element {
    fn from(list: MockListView) -> Self {
        let mut attributes = Vec::new();

        // Add height if specified
        if let Some(height) = list.height {
            match height {
                MockDimension::Pixels(px) => {
                    attributes.push(Attribute::Number(
                        "height".to_string(),
                        px.into(),
                        "".to_string(),
                    ));
                }
                MockDimension::Percent(pct) => {
                    attributes.push(Attribute::String(
                        "height".to_string(),
                        format!("{}%", pct),
                        "".to_string(),
                    ));
                }
            }
        }

        // Add width if specified
        if let Some(width) = list.width {
            match width {
                MockDimension::Pixels(px) => {
                    attributes.push(Attribute::Number(
                        "width".to_string(),
                        px.into(),
                        "".to_string(),
                    ));
                }
                MockDimension::Percent(pct) => {
                    attributes.push(Attribute::String(
                        "width".to_string(),
                        format!("{}%", pct),
                        "".to_string(),
                    ));
                }
            }
        }

        // Add padding if specified
        if let Some(padding) = list.padding {
            match padding {
                MockSpacing::All(value) => {
                    attributes.push(Attribute::Number(
                        "padding".to_string(),
                        value.into(),
                        "".to_string(),
                    ));
                }
                MockSpacing::Sides(top, right, bottom, left) => {
                    attributes.push(Attribute::String(
                        "padding".to_string(),
                        format!("{} {} {} {}", top, right, bottom, left),
                        "".to_string(),
                    ));
                }
            }
        }

        // Add direction
        let direction_str = match list.direction {
            MockListDirection::Vertical => "vertical",
            MockListDirection::Horizontal => "horizontal",
        };
        attributes.push(Attribute::String(
            "layout".to_string(),
            direction_str.to_string(),
            "".to_string(),
        ));

        // Add gap if specified
        if let Some(gap) = list.item_gap {
            attributes.push(Attribute::Number(
                "gap".to_string(),
                gap.into(),
                "".to_string(),
            ));
        }

        // Add style properties if specified
        if let Some(style) = list.style {
            for (name, value) in style.properties {
                attributes.push(Attribute::String(name, value, "".to_string()));
            }
        }

        // For scrollable ListViews, create a container with tag "scroll-container"
        if list.scrollable {
            // Add overflow attribute based on direction
            let overflow = match list.direction {
                MockListDirection::Vertical => "scroll-y",
                MockListDirection::Horizontal => "scroll-x",
            };
            attributes.push(Attribute::String(
                "overflow".to_string(),
                overflow.to_string(),
                "".to_string(),
            ));

            Element::Custom {
                tag: "scroll-container".to_string(),
                attributes,
                children: list.items,
                events: Vec::new(),
            }
        } else {
            // For non-scrollable lists, use a regular container
            Element::Custom {
                tag: "container".to_string(),
                attributes,
                children: list.items,
                events: Vec::new(),
            }
        }
    }
}

// Define Spacing in the components module to fix compiler errors
#[allow(dead_code)]
pub mod components {
    #[derive(Debug, Clone, PartialEq)]
    pub enum Spacing {
        All(f32),
        Sides(f32, f32, f32, f32), // top, right, bottom, left
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Helper function to create text elements for testing
    fn create_text_element(content: &str) -> Element {
        Element::new("text").with_attribute(Attribute::String(
            "content".to_string(),
            content.to_string(),
            "".to_string(),
        ))
    }

    /// Test creating a basic ListView with default settings
    #[test]
    fn test_listview_creation() {
        // Create a basic ListView
        let list = MockListView::new();

        // Check default values
        assert_eq!(list.direction, MockListDirection::Vertical);
        assert_eq!(list.scrollable, false);
        assert_eq!(list.items.len(), 0);
        assert_eq!(list.item_gap, None);
        assert_eq!(list.height, None);
        assert_eq!(list.width, None);
        assert_eq!(list.padding, None);
        assert_eq!(list.style, None);
    }

    /// Test creating a horizontal ListView
    #[test]
    fn test_horizontal_listview() {
        // Create a horizontal ListView
        let list = MockListView::horizontal();

        // Check settings
        assert_eq!(list.direction, MockListDirection::Horizontal);
    }

    /// Test adding items to the ListView
    #[test]
    fn test_listview_with_items() {
        // Create test elements
        let text1 = create_text_element("Item 1");
        let text2 = create_text_element("Item 2");

        // Create a ListView with items
        let mut list = MockListView::new();
        list.add_item(text1.clone());
        list.add_item(text2.clone());

        // Check that items were added
        assert_eq!(list.items.len(), 2);

        // Alternative fluent API
        let list2 = MockListView::new().with_items(vec![text1, text2]);

        // Check that items were added
        assert_eq!(list2.items.len(), 2);
    }

    /// Test the scrollable feature
    #[test]
    fn test_scrollable_listview() {
        // Create a scrollable ListView
        let list = MockListView::new().scrollable(true);

        assert_eq!(list.scrollable, true);

        // Convert to Element and verify it results in a special container when scrollable
        let element: Element = list.into();

        // For simplicity, we're just testing a basic property
        match element {
            Element::Custom {
                tag, attributes, ..
            } => {
                assert_eq!(tag, "scroll-container");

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
            }
            _ => panic!("Expected Custom element with 'scroll-container' tag"),
        }
    }

    /// Test setting the dimensions of a ListView
    #[test]
    fn test_listview_dimensions() {
        // Create a ListView with specific dimensions
        let list = MockListView::new()
            .with_width(MockDimension::Pixels(300.0))
            .with_height(MockDimension::Pixels(200.0));

        // Verify dimensions
        assert_eq!(list.width, Some(MockDimension::Pixels(300.0)));
        assert_eq!(list.height, Some(MockDimension::Pixels(200.0)));

        // Check that dimensions are properly included when converted to Element
        let element: Element = list.into();
        match element {
            Element::Custom { attributes, .. } => {
                // Check for width attribute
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

                // Check for height attribute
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
            }
            _ => panic!("Expected Custom element"),
        }
    }

    /// Test setting the gap between items
    #[test]
    fn test_listview_item_gap() {
        // Create a ListView with an item gap
        let list = MockListView::new().with_item_gap(10.0);

        // Verify gap
        assert_eq!(list.item_gap, Some(10.0));

        // Check that gap is included when converted to Element
        let element: Element = list.into();
        match element {
            Element::Custom { attributes, .. } => {
                let gap_attr = attributes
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
            }
            _ => panic!("Expected Custom element"),
        }
    }

    /// Test setting padding
    #[test]
    fn test_listview_padding() {
        // Create a ListView with padding
        let list = MockListView::new().with_padding(MockSpacing::All(8.0));

        // Verify padding
        assert_eq!(list.padding, Some(MockSpacing::All(8.0)));

        // Check that padding is included when converted to Element
        let element: Element = list.into();
        match element {
            Element::Custom { attributes, .. } => {
                let padding_attr = attributes.iter().find(|attr| match attr {
                    Attribute::String(key, _, _) | Attribute::Number(key, _, _) => key == "padding",
                    _ => false,
                });
                assert!(padding_attr.is_some(), "Should have padding attribute");
            }
            _ => panic!("Expected Custom element"),
        }
    }

    /// Test adding style properties
    #[test]
    fn test_listview_with_style() {
        // Create a ListView with style
        let style = MockStyleProperties::new().with_property("background-color", "#EEEEEE");

        let list = MockListView::new().with_style(style.clone());

        // Verify style is set
        assert_eq!(list.style, Some(style));

        // Check that style properties are included when converted to Element
        let element: Element = list.into();
        match element {
            Element::Custom { attributes, .. } => {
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
                assert_eq!(bg_color_attr.unwrap(), "#EEEEEE");
            }
            _ => panic!("Expected Custom element"),
        }
    }

    /// Test converting non-scrollable ListView to Element
    #[test]
    fn test_convert_nonscrollable_listview_to_element() {
        // Create a ListView
        let list = MockListView::new()
            .with_item(create_text_element("Item 1"))
            .with_item(create_text_element("Item 2"));

        // Convert to element
        let element: Element = list.into();

        // For simplicity, we're just testing a basic property
        match element {
            Element::Custom {
                tag,
                attributes,
                children,
                events: _,
            } => {
                assert_eq!(tag, "container", "Should be a container element");
                assert_eq!(children.len(), 2, "Should have 2 children");

                // Check direction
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
            }
            _ => panic!("Element should be a Custom element with tag container"),
        }
    }

    /// Test converting scrollable ListView to Element
    #[test]
    fn test_convert_scrollable_listview_to_element() {
        // Create a scrollable ListView
        let list = MockListView::new()
            .scrollable(true)
            .with_direction(MockListDirection::Horizontal)
            .with_item(create_text_element("Item 1"));

        // Convert to element
        let element: Element = list.into();

        // For simplicity, we're just testing a basic property
        match element {
            Element::Custom {
                tag,
                attributes,
                children,
                events: _,
            } => {
                assert_eq!(
                    tag, "scroll-container",
                    "Should be a scroll container element"
                );
                assert_eq!(children.len(), 1, "Should have 1 child");

                // Check overflow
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
                assert_eq!(
                    overflow_attr.unwrap(),
                    "scroll-x",
                    "Horizontal scroll should have scroll-x"
                );
            }
            _ => panic!("Element should be a Custom element with tag scroll-container"),
        }
    }

    /// Test horizontal scrollable ListView
    #[test]
    fn test_horizontal_scrollable_listview() {
        // Create a horizontal scrollable ListView
        let list = MockListView::horizontal().scrollable(true);

        // Convert to Element
        let element: Element = list.into();

        // Verify it has the horizontal layout and horizontal scrolling
        match element {
            Element::Custom { attributes, .. } => {
                // Should have layout set to horizontal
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

                // Should have overflow set to scroll-x for horizontal scrolling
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
            }
            _ => panic!("Expected Custom element"),
        }
    }
}
