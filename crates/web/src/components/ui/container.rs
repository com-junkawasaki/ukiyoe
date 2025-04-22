use sycamore::prelude::*;

// Props for the Container component
#[derive(Props)]
pub struct ContainerProps<'a, G: GenericNode> {
    // Child nodes
    pub children: Children<'a, G>,
    // Optional class names
    #[prop(default)]
    pub class: &'a str,
    // Optional style
    #[prop(default)]
    pub style: &'a str,
    // Optional background color
    #[prop(default)]
    pub bg_color: Option<&'a str>,
    // Optional padding
    #[prop(default = "0")]
    pub padding: &'a str,
    // Optional border radius
    #[prop(default = "0")]
    pub border_radius: &'a str,
}

// Container component implementation for Sycamore 0.8
#[component]
pub fn Container<'a, G: GenericNode>(props: ContainerProps<'a, G>) -> Template<G> {
    let bg_color = props.bg_color.unwrap_or("transparent");
    let style = format!(
        "{} background-color: {}; padding: {}; border-radius: {};",
        props.style, bg_color, props.padding, props.border_radius
    );

    template! {
        div(
            class=format!("hokusai-container {}", props.class),
            style=style
        ) {
            (props.children.call())
        }
    }
}
