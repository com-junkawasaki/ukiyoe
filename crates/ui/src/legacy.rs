#[derive(Clone, Debug)]
pub enum ElementLegacy {
    Container {
        attributes: Vec<Attribute>,
        children: Vec<ElementLegacy>,
        events: Vec<Event>,
    },
    Text {
        attributes: Vec<Attribute>,
        text: String,
    },
    Button {
        attributes: Vec<Attribute>,
        events: Vec<Event>,
        text: String,
    },
    Input {
        attributes: Vec<Attribute>,
        events: Vec<Event>,
    },
    Image {
        attributes: Vec<Attribute>,
    },
    ListView {
        attributes: Vec<Attribute>,
        items: Vec<String>,
        item_builder: Box<dyn Fn(String) -> ElementLegacy>,
        events: Vec<Event>,
    },
    Modal {
        attributes: Vec<Attribute>,
        title: String,
        content: Vec<ElementLegacy>,
        is_open: bool,
        events: Vec<Event>,
    },
    Custom {
        name: String,
        attributes: Vec<Attribute>,
        children: Vec<ElementLegacy>,
        events: Vec<Event>,
    },
}

fn compile(&self) -> String {
    match self {
        ElementLegacy::Container { attributes, children, events } => {
            let mut html = String::from("<div");
            html.push_str(&format_attributes(attributes));
            html.push_str(&format_events(events));
            html.push_str(">");
            
            for child in children {
                html.push_str(&child.compile());
            }
            
            html.push_str("</div>");
            html
        },
        ElementLegacy::Text { attributes, text } => {
            let mut html = String::from("<span");
            html.push_str(&format_attributes(attributes));
            html.push_str(">");
            html.push_str(text);
            html.push_str("</span>");
            html
        },
        ElementLegacy::Button { attributes, events, text } => {
            let mut html = String::from("<button");
            html.push_str(&format_attributes(attributes));
            html.push_str(&format_events(events));
            html.push_str(">");
            html.push_str(text);
            html.push_str("</button>");
            html
        },
        ElementLegacy::Input { attributes, events } => {
            let mut html = String::from("<input");
            html.push_str(&format_attributes(attributes));
            html.push_str(&format_events(events));
            html.push_str(" />");
            html
        },
        ElementLegacy::Image { attributes } => {
            let mut html = String::from("<img");
            html.push_str(&format_attributes(attributes));
            html.push_str(" />");
            html
        },
        ElementLegacy::ListView { attributes, items, item_builder, events } => {
            let mut html = String::from("<ul");
            html.push_str(&format_attributes(attributes));
            html.push_str(&format_events(events));
            html.push_str(">");
            
            for item in items {
                html.push_str("<li>");
                let item_element = item_builder(item.clone());
                html.push_str(&item_element.compile());
                html.push_str("</li>");
            }
            
            html.push_str("</ul>");
            html
        },
        ElementLegacy::Modal { attributes, title, content, is_open, events } => {
            // If modal is not open, return an empty hidden container
            if !is_open {
                return String::from("<div hidden></div>");
            }
            
            // Modal overlay with attributes
            let mut html = String::from("<div class=\"modal-overlay\"");
            
            // Add other attributes (dimensions, colors, etc.)
            html.push_str(&format_attributes(attributes));
            
            // Add events
            html.push_str(&format_events(events));
            html.push_str(">");
            
            // Modal dialog 
            html.push_str("<div class=\"modal-dialog\">");
            
            // Modal header with title and close button
            html.push_str("<div class=\"modal-header\">");
            html.push_str(&format!("<span class=\"modal-title\">{}</span>", title));
            
            // Close button with first event from events (assuming it's the close handler)
            html.push_str("<button class=\"modal-close-button\"");
            if !events.is_empty() {
                html.push_str(&format_events(&[events[0].clone()]));
            }
            html.push_str(">×</button>");
            html.push_str("</div>");
            
            // Modal body with content
            html.push_str("<div class=\"modal-body\">");
            for child in content {
                html.push_str(&child.compile());
            }
            html.push_str("</div>");
            
            // Close dialog and overlay
            html.push_str("</div></div>");
            html
        },
        ElementLegacy::Custom { name, attributes, children, events } => {
            let mut html = format!("<{}", name);
            html.push_str(&format_attributes(attributes));
            html.push_str(&format_events(events));
            html.push_str(">");
            
            for child in children {
                html.push_str(&child.compile());
            }
            
            html.push_str(&format!("</{}>", name));
            html
        },
    }
} 