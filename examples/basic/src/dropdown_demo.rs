// Add dropdown menu to components demo
let dropdown_menu = DropdownMenu::new("Select a Number")
    .with_item("One", "1")
    .with_item("Two", "2")
    .with_item("Three", "3")
    .with_item("Four", "4")
    .with_item("Five", "5")
    .with_width(Dimension::Pixels(250.0))
    .with_max_height(Dimension::Pixels(200.0))
    .with_style(StyleProperties::new()
        .with_attr("border", "1px solid #d0d0d0")
        .with_attr("border-radius", "4px")
        .with_attr("background-color", "#ffffff"))
    .with_on_select("DROPDOWN_SELECTED", None)
    .with_on_toggle("DROPDOWN_TOGGLED", None);

// Add dropdown menu to demo container
let demo_container = demo_container
    .with_child(
        Text::new("Dropdown Menu Example:").with_style(Style::new().font_size(16.0).font_weight("bold").margin_top(20.0))
    )
    .with_child(
        Container::new()
            .with_style(Style::new().margin_top(10.0))
            .with_child(dropdown_menu)
    ); 