use sycamore::prelude::*;

// Props for the ListView component
#[derive(Props)]
pub struct ListViewProps<'a, G: GenericNode> {
    // Items to display in the list
    pub items: &'a ReadSignal<Vec<String>>,
    // Optional class names
    #[prop(default)]
    pub class: &'a str,
    // Optional click handler
    #[prop(default)]
    pub on_item_click: Option<Box<dyn Fn(usize) -> ()>>,
    // Optional height
    #[prop(default = "300px")]
    pub height: &'a str,
    // Optional width
    #[prop(default = "100%")]
    pub width: &'a str,
    // Gap between items
    #[prop(default = "10px")]
    pub item_gap: &'a str,
}

// ListView component implementation for Sycamore 0.8
#[component]
pub fn ListView<'a, G: GenericNode>(props: ListViewProps<'a, G>) -> Template<G> {
    let item_clicked = move |index: usize| {
        if let Some(handler) = &props.on_item_click {
            handler(index);
        }
    };

    template! {
        div(
            class=format!("hokusai-list-view {}", props.class),
            style=format!("height: {}; width: {}; overflow-y: auto; overflow-x: hidden;", props.height, props.width)
        ) {
            div(style=format!("display: flex; flex-direction: column; gap: {}", props.item_gap)) {
                Indexed(
                    iterable=props.items,
                    view=move |cx, (index, item)| {
                        let index = index;
                        template! {
                            div(
                                class="hokusai-list-item",
                                on:click=move |_| item_clicked(index)
                            ) {
                                (item)
                            }
                        }
                    }
                )
            }
        }
    }
}
