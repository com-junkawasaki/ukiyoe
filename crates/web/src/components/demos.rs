use sycamore::prelude::*;
use crate::components::ui::list_view::{ListView, ListViewProps};
use crate::components::ui::container::{Container, ContainerProps};

// Demo types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DemoType {
    ListView,
    Container,
    Text,
    Modal,
}

#[component]
pub fn DemoSelector<G: GenericNode>() -> Template<G> {
    // Current selected demo
    let selected_demo = create_signal(DemoType::ListView);
    
    // Create list items for the list view demo
    let list_items = create_signal(vec![
        "List Item 1".to_string(),
        "List Item 2".to_string(),
        "List Item 3".to_string(),
        "List Item 4".to_string(),
        "List Item 5".to_string(),
    ]);

    let handle_item_click = |index: usize| {
        // In a real application, you'd handle the click here
        log::info!("Clicked on item {}", index);
    };

    template! {
        div(class="demo-container") {
            div(class="demo-selector") {
                h2 { "Select Demo" }
                div(class="demo-buttons") {
                    button(
                        class=if *selected_demo.get() == DemoType::ListView { "active" } else { "" },
                        on:click=|_| selected_demo.set(DemoType::ListView)
                    ) { "ListView Demo" }
                    button(
                        class=if *selected_demo.get() == DemoType::Container { "active" } else { "" },
                        on:click=|_| selected_demo.set(DemoType::Container)
                    ) { "Container Demo" }
                    button(
                        class=if *selected_demo.get() == DemoType::Text { "active" } else { "" },
                        on:click=|_| selected_demo.set(DemoType::Text)
                    ) { "Text Demo" }
                    button(
                        class=if *selected_demo.get() == DemoType::Modal { "active" } else { "" },
                        on:click=|_| selected_demo.set(DemoType::Modal)
                    ) { "Modal Demo" }
                }
            }

            div(class="demo-content") {
                (match *selected_demo.get() {
                    DemoType::ListView => template! {
                        Container(ContainerProps {
                            children: Children::new(|| template! {
                                h3 { "ListView Demo" }
                                p { "A ListView component that can display a scrollable list of items." }
                                ListView(ListViewProps {
                                    items: &list_items,
                                    class: "",
                                    on_item_click: Some(Box::new(handle_item_click)),
                                    height: "300px",
                                    width: "100%",
                                    item_gap: "10px",
                                })
                            }),
                            class: "demo-panel",
                            bg_color: Some("#f5f5f5"),
                            padding: "20px",
                            border_radius: "8px",
                            style: "border: 1px solid #ddd;"
                        })
                    },
                    DemoType::Container => template! {
                        div { "Container Demo Content (Coming Soon)" }
                    },
                    DemoType::Text => template! {
                        div { "Text Demo Content (Coming Soon)" }
                    },
                    DemoType::Modal => template! {
                        div { "Modal Demo Content (Coming Soon)" }
                    },
                })
            }
        }
    }
} 