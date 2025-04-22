/// A module that handles rendering TSX components with Tailwind CSS
use crate::ui_example::tailwind::ProcessedStyles;
use crate::ui_example::tsx_parser::{Component, Node, Element, TextNode};
use hokusai_core::Engine;
use std::collections::HashMap;

/// Represents the type of rendering operation
#[derive(Debug)]
enum RenderOperation {
    StartElement(String, HashMap<String, String>),
    EndElement,
    Text(String),
}

/// Renderer for UI components
pub struct UIRenderer;

impl UIRenderer {
    /// Create a new UI renderer
    pub fn new() -> Self {
        Self
    }
    
    /// Render a component with the given styles
    pub fn render(&self, engine: &mut Engine, component: &Component, styles: &ProcessedStyles) {
        // In a real implementation, this would use the engine's drawing API
        // to render the component. For this example, we'll just log the operations.
        println!("\n--- RENDERING UI COMPONENT ---");
        
        // Convert the component to a sequence of render operations
        let operations = self.component_to_operations(component);
        
        // Apply styles and render
        for operation in operations {
            match operation {
                RenderOperation::StartElement(tag, props) => {
                    println!("START <{}>", tag);
                    
                    // Get classes from props
                    if let Some(class_names) = props.get("className") {
                        println!("  Classes: {}", class_names);
                        
                        // Apply Tailwind styles
                        let classes = class_names.split_whitespace().collect::<Vec<_>>();
                        let mut applied_styles = Vec::new();
                        
                        for class in classes {
                            if let Some(properties) = styles.tailwind_classes.get(class) {
                                for property in properties {
                                    applied_styles.push(format!("{}: {}", property.name, property.value));
                                }
                            }
                        }
                        
                        // Log computed styles
                        println!("  Computed styles:");
                        for style in applied_styles {
                            println!("    {}", style);
                        }
                    }
                    
                    // Print other props
                    for (key, value) in props.iter() {
                        if key != "className" {
                            println!("  {} = \"{}\"", key, value);
                        }
                    }
                }
                RenderOperation::EndElement => {
                    println!("END");
                }
                RenderOperation::Text(text) => {
                    println!("TEXT: \"{}\"", text);
                }
            }
        }
        
        println!("--- END RENDERING ---\n");
        
        // In a real implementation, we would use the engine to draw the elements
        // based on the processed styles. For now, we'll just log a message.
        println!("In a real implementation, engine.draw_ui() would be called here.");
        println!("Custom CSS rules would also be applied from the processed styles.");
    }
    
    /// Convert a component to a sequence of render operations
    fn component_to_operations(&self, component: &Component) -> Vec<RenderOperation> {
        let mut operations = Vec::new();
        self.process_node(&mut operations, &component.root);
        operations
    }
    
    /// Process a node and add operations
    fn process_node(&self, operations: &mut Vec<RenderOperation>, node: &Node) {
        match node {
            Node::Element(element) => {
                self.process_element(operations, element);
            }
            Node::Text(text) => {
                operations.push(RenderOperation::Text(text.content.clone()));
            }
        }
    }
    
    /// Process an element and add operations
    fn process_element(&self, operations: &mut Vec<RenderOperation>, element: &Element) {
        // Start the element
        operations.push(RenderOperation::StartElement(
            element.tag.clone(),
            element.props.clone(),
        ));
        
        // Process children
        for child in &element.children {
            self.process_node(operations, child);
        }
        
        // End the element
        operations.push(RenderOperation::EndElement);
    }
} 