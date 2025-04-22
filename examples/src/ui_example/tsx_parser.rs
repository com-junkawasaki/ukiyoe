/// A module that handles parsing TSX components
use std::collections::HashMap;

/// Represents an element in a TSX component
#[derive(Debug, Clone)]
pub struct Element {
    pub tag: String,
    pub props: HashMap<String, String>,
    pub children: Vec<Node>,
}

/// Represents a text node in a TSX component
#[derive(Debug, Clone)]
pub struct TextNode {
    pub content: String,
}

/// Represents a node in a TSX component (either an element or text)
#[derive(Debug, Clone)]
pub enum Node {
    Element(Element),
    Text(TextNode),
}

/// Represents a parsed TSX component
#[derive(Debug, Clone)]
pub struct Component {
    pub root: Node,
    pub tailwind_classes: Vec<String>,
}

/// Parser for TSX components
pub struct TsxParser;

impl TsxParser {
    /// Create a new TSX parser
    pub fn new() -> Self {
        Self
    }
    
    /// Parse a TSX component
    /// 
    /// This is a simplified implementation for demonstration purposes.
    /// A real parser would use a proper parser library like swc or similar.
    pub fn parse(&self, tsx_code: &str) -> Component {
        // For demonstration, we'll create a mock component that represents
        // what a real parser would produce from the TSX code
        
        // Extract Tailwind classes
        let tailwind_classes = self.extract_tailwind_classes(tsx_code);
        
        // Create a mock component structure (in a real parser, this would be parsed from the TSX)
        let root = self.create_mock_component();
        
        Component {
            root,
            tailwind_classes,
        }
    }
    
    /// Extract Tailwind classes from TSX code
    fn extract_tailwind_classes(&self, tsx_code: &str) -> Vec<String> {
        let mut classes = Vec::new();
        
        // Simple regex-like extraction (in a real implementation, this would be more robust)
        for line in tsx_code.lines() {
            if let Some(idx) = line.find("className=") {
                let class_str = &line[idx + 10..]; // Skip "className="
                let end_idx = class_str.find('"').unwrap_or(class_str.len());
                let class_names = &class_str[..end_idx];
                
                // Split by space and add to list
                for class in class_names.split_whitespace() {
                    classes.push(class.to_string());
                }
            }
        }
        
        classes
    }
    
    /// Create a mock component structure
    fn create_mock_component(&self) -> Node {
        // Create a simplified component structure
        // In a real parser, this would be built by traversing the AST
        
        let button = Element {
            tag: "button".to_string(),
            props: {
                let mut props = HashMap::new();
                props.insert("className".to_string(), "mt-4 px-4 py-2 bg-blue-500 text-white rounded hover:bg-blue-700 transition-colors".to_string());
                props
            },
            children: vec![Node::Text(TextNode {
                content: "Click me".to_string(),
            })],
        };
        
        let inner_div_1 = Element {
            tag: "div".to_string(),
            props: {
                let mut props = HashMap::new();
                props.insert("className".to_string(), "flex-shrink-0".to_string());
                props
            },
            children: vec![Node::Element(Element {
                tag: "img".to_string(),
                props: {
                    let mut props = HashMap::new();
                    props.insert("className".to_string(), "h-12 w-12".to_string());
                    props.insert("src".to_string(), "logo.svg".to_string());
                    props.insert("alt".to_string(), "Hokusai Logo".to_string());
                    props
                },
                children: vec![],
            })],
        };
        
        let inner_div_2 = Element {
            tag: "div".to_string(),
            props: HashMap::new(),
            children: vec![
                Node::Element(Element {
                    tag: "div".to_string(),
                    props: {
                        let mut props = HashMap::new();
                        props.insert("className".to_string(), "text-xl font-medium text-black".to_string());
                        props
                    },
                    children: vec![Node::Text(TextNode {
                        content: "Hokusai Renderer".to_string(),
                    })],
                }),
                Node::Element(Element {
                    tag: "p".to_string(),
                    props: {
                        let mut props = HashMap::new();
                        props.insert("className".to_string(), "text-gray-500".to_string());
                        props
                    },
                    children: vec![Node::Text(TextNode {
                        content: "A TSX + Tailwind Example".to_string(),
                    })],
                }),
            ],
        };
        
        let card_div = Element {
            tag: "div".to_string(),
            props: {
                let mut props = HashMap::new();
                props.insert("className".to_string(), "p-6 max-w-sm mx-auto bg-white rounded-xl shadow-md flex items-center space-x-4".to_string());
                props
            },
            children: vec![
                Node::Element(inner_div_1),
                Node::Element(inner_div_2),
            ],
        };
        
        let root_div = Element {
            tag: "div".to_string(),
            props: {
                let mut props = HashMap::new();
                props.insert("className".to_string(), "flex flex-col items-center justify-center h-screen bg-gray-100".to_string());
                props
            },
            children: vec![
                Node::Element(card_div),
                Node::Element(button),
            ],
        };
        
        Node::Element(root_div)
    }
} 