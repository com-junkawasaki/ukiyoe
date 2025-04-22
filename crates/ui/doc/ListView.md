# ListView Component Developer Guide

## Introduction

The ListView component provides a flexible and efficient way to display collections of items in either a vertical or horizontal layout. This guide covers common usage patterns, configuration options, and best practices.

## Basic Usage

### Creating a ListView

```rust
use hokusai_ui::components::{ListView, Element};

// Create a vertical ListView (default)
let mut list = ListView::new();

// Or create a horizontal ListView
let mut horizontal_list = ListView::horizontal();
```

### Adding Items

```rust
// Add individual items
list.add_item(Element::new("text")
    .with_attribute(("content".to_string(), "Item 1".into())));

// Using the fluent API with multiple items
let list = ListView::new()
    .with_items(vec![
        Element::new("text").with_attribute(("content".to_string(), "Item 1".into())),
        Element::new("text").with_attribute(("content".to_string(), "Item 2".into())),
        Element::new("text").with_attribute(("content".to_string(), "Item 3".into()))
    ]);
```

### Making the ListView Scrollable

```rust
// Configure the ListView to be scrollable
let list = ListView::new()
    .scrollable(true);
```

## Configuration Options

### Setting Dimensions

```rust
// Set specific height and width
let list = ListView::new()
    .with_height(300.into())  // Accepts Dimension values
    .with_width(200.into());
```

### Item Spacing and Padding

```rust
// Set the gap between items
let list = ListView::new()
    .with_item_gap(10.0);

// Set padding around the entire list
let list = ListView::new()
    .with_padding(Spacing::All(16.0).into());

// Or set padding for specific sides
let list = ListView::new()
    .with_padding(Spacing::Sides(10.0, 20.0, 10.0, 20.0).into());  // top, right, bottom, left
```

### Styling

```rust
// Apply custom styles
let list = ListView::new()
    .with_style(
        StyleProperties::new()
            .with_attr("background-color", "#f8f8f8".into())
            .with_attr("border", "1px solid #ddd".into())
            .with_attr("border-radius", "8px".into())
    );
```

## Advanced Usage

### Nested ListViews

You can create complex UI structures by nesting ListViews:

```rust
// Create a parent list
let mut parent_list = ListView::new()
    .with_height(500.into())
    .with_width(300.into())
    .scrollable(true);

// Add a regular item
parent_list.add_item(Element::new("text")
    .with_attribute(("content".to_string(), "Parent Item".into())));

// Create a nested horizontal ListView
let mut nested_list = ListView::horizontal()
    .with_height(120.into())
    .with_width(280.into())
    .with_item_gap(10.0)
    .scrollable(true);

// Add items to the nested list
for i in 1..=3 {
    nested_list.add_item(/* ... */);
}

// Add the nested list as an item in the parent list
parent_list.add_item(nested_list);

// Continue adding items to the parent list
parent_list.add_item(Element::new("text")
    .with_attribute(("content".to_string(), "Another Parent Item".into())));
```

## Converting to Element

To use the ListView in your UI, convert it to an Element:

```rust
// Configure your ListView
let list = ListView::new()
    .with_items(/* ... */)
    .scrollable(true)
    .with_height(300.into());

// Convert to Element for rendering
let element: Element = list.into();
```

## Best Practices

1. **Sizing**: Always provide explicit dimensions when using scrollable ListViews.

2. **Performance**: For large lists, consider using pagination or virtualization techniques.

3. **Nesting**: When nesting ListViews, be mindful of performance implications and ensure proper sizing of both parent and child ListViews.

4. **Direction**: Choose the appropriate direction (vertical or horizontal) based on your content and layout needs.

5. **Styling**: Use consistent styling for list items to maintain visual hierarchy.

## Example Use Cases

- Displaying feed or timeline content (vertical)
- Image galleries or carousels (horizontal)
- Navigation menus (vertical or horizontal)
- Categorized content with nested lists
- Grid-like layouts when combined with other container components

## Complete Example

```rust
use hokusai_ui::components::{ListView, Element, StyleProperties, Spacing};

// Create a styled, scrollable list with custom dimensions
let mut list = ListView::new()
    .with_height(400.into())
    .with_width(300.into())
    .with_padding(Spacing::All(16.0).into())
    .with_item_gap(12.0)
    .scrollable(true)
    .with_style(
        StyleProperties::new()
            .with_attr("background-color", "#ffffff".into())
            .with_attr("border-radius", "8px".into())
            .with_attr("box-shadow", "0 2px 10px rgba(0,0,0,0.1)".into())
    );

// Add items with custom styling
for i in 1..=10 {
    let item = Element::new("container")
        .with_attribute(("padding".to_string(), "12px".into()))
        .with_attribute(("background-color".to_string(), if i % 2 == 0 { "#f5f5f5" } else { "#ffffff" }.into()))
        .with_attribute(("border-radius".to_string(), "4px".into()))
        .with_child(
            Element::new("text")
                .with_attribute(("content".to_string(), format!("List Item {}", i).into()))
        );
    
    list.add_item(item);
}

// Convert to Element for use in your UI
let element: Element = list.into();
```

## See Also

For more advanced usage examples, check out the provided examples:

- `create_basic_list_view()`
- `create_horizontal_list_view()`
- `create_styled_list_view()`
- `create_nested_list_view()`
- `list_view_demo_app()` 