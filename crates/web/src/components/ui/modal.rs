use sycamore::prelude::*;

// Props for the Modal component
#[derive(Props)]
pub struct ModalProps<'a, G: GenericNode> {
    // Child nodes
    pub children: Children<'a, G>,
    // Is modal visible
    pub visible: &'a ReadSignal<bool>,
    // Function to close the modal
    pub on_close: Box<dyn Fn() -> ()>,
    // Optional title
    #[prop(default)]
    pub title: Option<&'a str>,
    // Optional class names
    #[prop(default)]
    pub class: &'a str,
    // Optional width
    #[prop(default = "400px")]
    pub width: &'a str,
}

// Modal component implementation for Sycamore 0.8
#[component]
pub fn Modal<'a, G: GenericNode>(props: ModalProps<'a, G>) -> Template<G> {
    let on_backdrop_click = |_| {
        (props.on_close)();
    };

    let stop_propagation = |e: web_sys::Event| {
        e.stop_propagation();
    };

    template! {
        (if *props.visible.get() {
            template! {
                div(
                    class="hokusai-modal-backdrop",
                    on:click=on_backdrop_click,
                    style="position: fixed; top: 0; left: 0; right: 0; bottom: 0; background-color: rgba(0,0,0,0.5); display: flex; justify-content: center; align-items: center; z-index: 1000;"
                ) {
                    div(
                        class=format!("hokusai-modal {}", props.class),
                        on:click=stop_propagation,
                        style=format!("background-color: white; border-radius: 8px; padding: 20px; width: {}; max-width: 90%; max-height: 90vh; overflow-y: auto;", props.width)
                    ) {
                        div(class="hokusai-modal-header", style="display: flex; justify-content: space-between; align-items: center; margin-bottom: 16px;") {
                            (if let Some(title) = props.title {
                                template! {
                                    h3(style="margin: 0;") { (title) }
                                }
                            } else {
                                template! { }
                            })
                            button(
                                class="hokusai-modal-close",
                                on:click=|_| (props.on_close)(),
                                style="background: none; border: none; font-size: 18px; cursor: pointer;"
                            ) { "×" }
                        }
                        div(class="hokusai-modal-content") {
                            (props.children.call())
                        }
                    }
                }
            }
        } else {
            template! { }
        })
    }
}
