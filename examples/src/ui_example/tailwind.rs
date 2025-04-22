use crate::ui_example::tsx_parser::Component;
/// A module that handles processing Tailwind classes
use std::collections::HashMap;

/// Represents a CSS property
#[derive(Debug, Clone)]
pub struct CssProperty {
    pub name: String,
    pub value: String,
}

/// Represents a compiled CSS rule
#[derive(Debug, Clone)]
pub struct CssRule {
    pub selector: String,
    pub properties: Vec<CssProperty>,
}

/// Represents processed styles for a component
#[derive(Debug)]
pub struct ProcessedStyles {
    pub rules: Vec<CssRule>,
    pub tailwind_classes: HashMap<String, Vec<CssProperty>>,
}

/// Processor for Tailwind CSS
pub struct TailwindProcessor;

impl TailwindProcessor {
    /// Create a new Tailwind processor
    pub fn new() -> Self {
        Self
    }

    /// Process Tailwind classes in a component
    ///
    /// This is a simplified implementation for demonstration purposes.
    /// A real processor would use a proper CSS processor library.
    pub fn process(&self, component: &Component, css_code: &str) -> ProcessedStyles {
        // Process custom CSS
        let custom_rules = self.process_custom_css(css_code);

        // Process Tailwind classes
        let tailwind_classes = self.process_tailwind_classes(&component.tailwind_classes);

        ProcessedStyles {
            rules: custom_rules,
            tailwind_classes,
        }
    }

    /// Process custom CSS code
    fn process_custom_css(&self, css_code: &str) -> Vec<CssRule> {
        let mut rules = Vec::new();

        // Simple CSS parser (in a real implementation, this would use a proper CSS parser)
        let mut current_selector = String::new();
        let mut current_properties = Vec::new();
        let mut in_rule = false;

        for line in css_code.lines() {
            let line = line.trim();

            if line.ends_with("{") {
                // Start of a rule
                current_selector = line[..line.len() - 1].trim().to_string();
                current_properties = Vec::new();
                in_rule = true;
            } else if line == "}" {
                // End of a rule
                if !current_selector.is_empty() {
                    rules.push(CssRule {
                        selector: current_selector.clone(),
                        properties: current_properties.clone(),
                    });
                }
                current_selector = String::new();
                current_properties = Vec::new();
                in_rule = false;
            } else if in_rule && line.ends_with(";") {
                // Property
                if let Some(idx) = line.find(':') {
                    let name = line[..idx].trim().to_string();
                    let value = line[idx + 1..line.len() - 1].trim().to_string();
                    current_properties.push(CssProperty { name, value });
                }
            }
        }

        rules
    }

    /// Process Tailwind classes
    fn process_tailwind_classes(
        &self,
        tailwind_classes: &[String],
    ) -> HashMap<String, Vec<CssProperty>> {
        let mut result = HashMap::new();

        // This is a simplified mapping of Tailwind classes to CSS properties
        // In a real implementation, this would use the complete Tailwind mapping
        for class in tailwind_classes {
            let properties = match class.as_str() {
                // Flexbox and layout
                "flex" => vec![CssProperty {
                    name: "display".to_string(),
                    value: "flex".to_string(),
                }],
                "flex-col" => vec![CssProperty {
                    name: "flex-direction".to_string(),
                    value: "column".to_string(),
                }],
                "items-center" => vec![CssProperty {
                    name: "align-items".to_string(),
                    value: "center".to_string(),
                }],
                "justify-center" => vec![CssProperty {
                    name: "justify-content".to_string(),
                    value: "center".to_string(),
                }],
                "flex-shrink-0" => vec![CssProperty {
                    name: "flex-shrink".to_string(),
                    value: "0".to_string(),
                }],
                "space-x-4" => vec![
                    CssProperty {
                        name: "margin-left".to_string(),
                        value: "1rem".to_string(),
                    },
                    CssProperty {
                        name: "margin-right".to_string(),
                        value: "1rem".to_string(),
                    },
                ],

                // Spacing
                "p-6" => vec![CssProperty {
                    name: "padding".to_string(),
                    value: "1.5rem".to_string(),
                }],
                "mt-4" => vec![CssProperty {
                    name: "margin-top".to_string(),
                    value: "1rem".to_string(),
                }],
                "px-4" => vec![
                    CssProperty {
                        name: "padding-left".to_string(),
                        value: "1rem".to_string(),
                    },
                    CssProperty {
                        name: "padding-right".to_string(),
                        value: "1rem".to_string(),
                    },
                ],
                "py-2" => vec![
                    CssProperty {
                        name: "padding-top".to_string(),
                        value: "0.5rem".to_string(),
                    },
                    CssProperty {
                        name: "padding-bottom".to_string(),
                        value: "0.5rem".to_string(),
                    },
                ],

                // Sizing
                "h-screen" => vec![CssProperty {
                    name: "height".to_string(),
                    value: "100vh".to_string(),
                }],
                "h-12" => vec![CssProperty {
                    name: "height".to_string(),
                    value: "3rem".to_string(),
                }],
                "w-12" => vec![CssProperty {
                    name: "width".to_string(),
                    value: "3rem".to_string(),
                }],
                "max-w-sm" => vec![CssProperty {
                    name: "max-width".to_string(),
                    value: "24rem".to_string(),
                }],

                // Positioning
                "mx-auto" => vec![
                    CssProperty {
                        name: "margin-left".to_string(),
                        value: "auto".to_string(),
                    },
                    CssProperty {
                        name: "margin-right".to_string(),
                        value: "auto".to_string(),
                    },
                ],

                // Typography
                "text-xl" => vec![CssProperty {
                    name: "font-size".to_string(),
                    value: "1.25rem".to_string(),
                }],
                "font-medium" => vec![CssProperty {
                    name: "font-weight".to_string(),
                    value: "500".to_string(),
                }],
                "text-black" => vec![CssProperty {
                    name: "color".to_string(),
                    value: "#000".to_string(),
                }],
                "text-white" => vec![CssProperty {
                    name: "color".to_string(),
                    value: "#fff".to_string(),
                }],
                "text-gray-500" => vec![CssProperty {
                    name: "color".to_string(),
                    value: "#6b7280".to_string(),
                }],

                // Backgrounds
                "bg-gray-100" => vec![CssProperty {
                    name: "background-color".to_string(),
                    value: "#f3f4f6".to_string(),
                }],
                "bg-white" => vec![CssProperty {
                    name: "background-color".to_string(),
                    value: "#fff".to_string(),
                }],
                "bg-blue-500" => vec![CssProperty {
                    name: "background-color".to_string(),
                    value: "#3b82f6".to_string(),
                }],

                // Effects
                "shadow-md" => vec![CssProperty {
                    name: "box-shadow".to_string(),
                    value: "0 4px 6px -1px rgba(0, 0, 0, 0.1), 0 2px 4px -1px rgba(0, 0, 0, 0.06)"
                        .to_string(),
                }],
                "rounded" => vec![CssProperty {
                    name: "border-radius".to_string(),
                    value: "0.25rem".to_string(),
                }],
                "rounded-xl" => vec![CssProperty {
                    name: "border-radius".to_string(),
                    value: "0.75rem".to_string(),
                }],

                // Transitions
                "transition-colors" => vec![CssProperty {
                    name: "transition-property".to_string(),
                    value: "color, background-color, border-color".to_string(),
                }],

                // Hover states
                "hover:bg-blue-700" => vec![
                    CssProperty {
                        name: "transition-duration".to_string(),
                        value: "200ms".to_string(),
                    },
                    CssProperty {
                        name: "transition-property".to_string(),
                        value: "background-color".to_string(),
                    },
                    CssProperty {
                        name: "transition-timing-function".to_string(),
                        value: "ease-in-out".to_string(),
                    },
                ],

                // Unknown class
                _ => vec![],
            };

            if !properties.is_empty() {
                result.insert(class.clone(), properties);
            }
        }

        result
    }
}
