use sycamore::prelude::*;

// Props for the Text component
#[derive(Props)]
pub struct TextProps<'a> {
    // Text content
    pub content: &'a str,
    // Optional class names
    #[prop(default)]
    pub class: &'a str,
    // Optional style
    #[prop(default)]
    pub style: &'a str,
    // Font size
    #[prop(default = "16px")]
    pub font_size: &'a str,
    // Font weight
    #[prop(default = "normal")]
    pub font_weight: &'a str,
    // Text color
    #[prop(default = "#000000")]
    pub color: &'a str,
    // Text alignment
    #[prop(default = "left")]
    pub text_align: &'a str,
}

// Text component implementation for Sycamore 0.8
#[component]
pub fn Text<'a, G: GenericNode>(props: TextProps<'a>) -> Template<G> {
    let style = format!(
        "{} font-size: {}; font-weight: {}; color: {}; text-align: {};",
        props.style, props.font_size, props.font_weight, props.color, props.text_align
    );

    template! {
        p(
            class=format!("hokusai-text {}", props.class),
            style=style
        ) {
            (props.content)
        }
    }
}
