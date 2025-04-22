use crate::dsl::Attribute;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
/// Styling primitives for UI components
use std::fmt;

/// Color represented as RGBA
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Color {
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub a: f32,
}

impl Color {
    /// Create a new color with RGB values and alpha=1.0
    pub fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b, a: 1.0 }
    }

    /// Create a new color with RGBA values
    pub fn rgba(r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { r, g, b, a }
    }

    /// Create a new color from hex string
    pub fn from_hex(hex: &str) -> Option<Self> {
        let hex = hex.trim_start_matches('#');

        if hex.len() == 6 {
            // RGB
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;

            Some(Self::rgb(
                r as f32 / 255.0,
                g as f32 / 255.0,
                b as f32 / 255.0,
            ))
        } else if hex.len() == 8 {
            // RGBA
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            let a = u8::from_str_radix(&hex[6..8], 16).ok()?;

            Some(Self::rgba(
                r as f32 / 255.0,
                g as f32 / 255.0,
                b as f32 / 255.0,
                a as f32 / 255.0,
            ))
        } else {
            None
        }
    }

    /// Convert to array
    pub fn to_array(&self) -> [f32; 4] {
        [self.r, self.g, self.b, self.a]
    }

    /// Convert to CSS rgba() string
    pub fn to_css_string(&self) -> String {
        format!(
            "rgba({}, {}, {}, {})",
            (self.r * 255.0) as u8,
            (self.g * 255.0) as u8,
            (self.b * 255.0) as u8,
            self.a
        )
    }

    /// Convert to hex string with alpha
    pub fn to_hex_string(&self) -> String {
        format!(
            "#{:02x}{:02x}{:02x}{:02x}",
            (self.r * 255.0) as u8,
            (self.g * 255.0) as u8,
            (self.b * 255.0) as u8,
            (self.a * 255.0) as u8
        )
    }
}

/// Represents spacing for sides (e.g., padding, margin)
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Spacing {
    pub top: Dimension,
    pub right: Dimension,
    pub bottom: Dimension,
    pub left: Dimension,
}

impl Default for Spacing {
    fn default() -> Self {
        Self {
            top: Dimension::Pixels(0.0),
            right: Dimension::Pixels(0.0),
            bottom: Dimension::Pixels(0.0),
            left: Dimension::Pixels(0.0),
        }
    }
}

impl Spacing {
    /// Create a new spacing with all sides set to the same value
    pub fn All(value: f32) -> Self {
        Self {
            top: Dimension::Pixels(value),
            right: Dimension::Pixels(value),
            bottom: Dimension::Pixels(value),
            left: Dimension::Pixels(value),
        }
    }

    /// Convert to pixels for the Element implementation
    pub fn to_pixels(&self) -> f32 {
        // For simplicity, just return the average
        (self.top.to_pixels()
            + self.right.to_pixels()
            + self.bottom.to_pixels()
            + self.left.to_pixels())
            / 4.0
    }
}

// Basic From implementations for Attribute compatibility (may need refinement)
impl From<Spacing> for Attribute {
    fn from(spacing: Spacing) -> Self {
        // Placeholder: Convert to a string representation for now
        let value = format!(
            "{} {} {} {}",
            spacing.top, spacing.right, spacing.bottom, spacing.left
        );
        Attribute::String("spacing".to_string(), value, "".to_string())
    }
}

/// Dimension unit types for measurements
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Dimension {
    /// Pixels (absolute)
    Pixels(f32),
    /// Percentage of parent
    Percent(f32),
    /// Viewport width percentage
    Vw(f32),
    /// Viewport height percentage
    Vh(f32),
    /// Auto (determined by layout engine)
    Auto,
}

impl Dimension {
    /// Convert to raw pixel value given parent size and viewport size
    pub fn to_pixels_with_sizes(&self, parent_size: f32, viewport_size: f32) -> f32 {
        match self {
            Dimension::Pixels(px) => *px,
            Dimension::Percent(pct) => parent_size * (*pct / 100.0),
            Dimension::Vw(vw) => viewport_size * (*vw / 100.0),
            Dimension::Vh(vh) => viewport_size * (*vh / 100.0),
            Dimension::Auto => parent_size, // Default to parent size for Auto
        }
    }

    /// Convert to pixels using default values for parent and viewport
    pub fn to_pixels(&self) -> f32 {
        match self {
            Dimension::Pixels(px) => *px,
            Dimension::Percent(pct) => 100.0 * (*pct / 100.0), // Assume 100px parent
            Dimension::Vw(vw) => 1000.0 * (*vw / 100.0),       // Assume 1000px viewport width
            Dimension::Vh(vh) => 1000.0 * (*vh / 100.0),       // Assume 1000px viewport height
            Dimension::Auto => 100.0,                          // Default to 100px for Auto
        }
    }

    /// Create a new pixel dimension
    pub fn px(value: f32) -> Self {
        Dimension::Pixels(value)
    }

    /// Create a new percentage dimension
    pub fn percent(value: f32) -> Self {
        Dimension::Percent(value)
    }

    /// Create a new viewport width dimension
    pub fn vw(value: f32) -> Self {
        Dimension::Vw(value)
    }

    /// Create a new viewport height dimension
    pub fn vh(value: f32) -> Self {
        Dimension::Vh(value)
    }

    /// Create a new auto dimension
    pub fn auto() -> Self {
        Dimension::Auto
    }

    /// None dimension for certain properties
    pub fn none() -> Self {
        // We'll use a special value to represent "none"
        // This is a hack since we don't want to add a new enum variant
        Dimension::Pixels(-1.0)
    }

    /// Check if this is a None dimension
    pub fn is_none(&self) -> bool {
        match self {
            Dimension::Pixels(px) => *px == -1.0,
            _ => false,
        }
    }
}

impl fmt::Display for Dimension {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Pixels(val) => write!(f, "{}px", val),
            Self::Percent(val) => write!(f, "{}%", val),
            Self::Vw(val) => write!(f, "{}vw", val),
            Self::Vh(val) => write!(f, "{}vh", val),
            Self::Auto => write!(f, "auto"),
        }
    }
}

/// Border style enum
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BorderStyle {
    None,
    Solid,
    Dashed,
    Dotted,
}

/// Represents border properties
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Border {
    pub width: f32,
    pub color: Color,
    pub style: BorderStyle,
    pub radius: f32,
}

impl Default for Border {
    fn default() -> Self {
        Self {
            width: 0.0,
            color: Color::rgb(0.0, 0.0, 0.0),
            style: BorderStyle::None,
            radius: 0.0,
        }
    }
}

impl Border {
    /// Create a new border with specified width and color
    pub fn new(width: f32, color_str: String) -> Self {
        Self {
            width,
            color: Color::from_hex(&color_str).unwrap_or(Color::rgb(0.0, 0.0, 0.0)),
            style: BorderStyle::Solid,
            radius: 0.0,
        }
    }
}

// Basic From implementation for Attribute compatibility
impl From<Border> for Attribute {
    fn from(border: Border) -> Self {
        // Placeholder: Convert to a string or object attribute
        let value = format!(
            "{}px {} {:?}",
            border.width,
            border.color.to_string(),
            border.style
        );
        Attribute::String("border".to_string(), value, "".to_string())
    }
}

/// Style properties for UI components
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct StyleProperties(pub HashMap<String, Attribute>);

impl StyleProperties {
    pub fn new() -> Self {
        Self(HashMap::new())
    }

    pub fn with_attr(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.0.insert(
            key.into(),
            Attribute::String("value".to_string(), value.into(), "".to_string()),
        );
        self
    }

    pub fn with_attr_num(mut self, key: impl Into<String>, value: f64) -> Self {
        self.0.insert(
            key.into(),
            Attribute::Number("value".to_string(), value, "".to_string()),
        );
        self
    }

    pub fn with_attr_spacing(mut self, key: impl Into<String>, value: Spacing) -> Self {
        // Creating a string representation of the spacing
        let value_str = format!(
            "{} {} {} {}",
            value.top, value.right, value.bottom, value.left
        );
        self.0.insert(
            key.into(),
            Attribute::String("value".to_string(), value_str, "".to_string()),
        );
        self
    }

    pub fn with_attr_dim(mut self, key: impl Into<String>, value: Dimension) -> Self {
        self.0.insert(
            key.into(),
            Attribute::String("value".to_string(), value.to_string(), "".to_string()),
        );
        self
    }

    pub fn with_attr_color(mut self, key: impl Into<String>, value: Color) -> Self {
        self.0.insert(
            key.into(),
            Attribute::String("value".to_string(), value.to_string(), "".to_string()),
        );
        self
    }

    pub fn padding(mut self, value: f64) -> Self {
        self.0.insert(
            "padding".to_string(),
            Attribute::Number("padding".to_string(), value, "px".to_string()),
        );
        self
    }

    pub fn background_color(mut self, color: Color) -> Self {
        self.0.insert(
            "background-color".to_string(),
            Attribute::String(
                "background-color".to_string(),
                color.to_string(),
                "".to_string(),
            ),
        );
        self
    }

    pub fn border_radius(mut self, value: f64) -> Self {
        self.0.insert(
            "border-radius".to_string(),
            Attribute::Number("border-radius".to_string(), value, "px".to_string()),
        );
        self
    }

    pub fn max_width(mut self, dimension: Dimension) -> Self {
        match dimension {
            Dimension::Pixels(value) => {
                self.0.insert(
                    "max-width".to_string(),
                    Attribute::Number("max-width".to_string(), value.into(), "px".to_string()),
                );
            }
            Dimension::Percent(value) => {
                self.0.insert(
                    "max-width".to_string(),
                    Attribute::Number("max-width".to_string(), value.into(), "%".to_string()),
                );
            }
            _ => {
                self.0.insert(
                    "max-width".to_string(),
                    Attribute::String("max-width".to_string(), dimension.to_string(), "".to_string()),
                );
            }
        }
        self
    }

    pub fn width(mut self, dimension: Dimension) -> Self {
        match dimension {
            Dimension::Pixels(value) => {
                self.0.insert(
                    "width".to_string(),
                    Attribute::Number("width".to_string(), value.into(), "px".to_string()),
                );
            }
            Dimension::Percent(value) => {
                self.0.insert(
                    "width".to_string(),
                    Attribute::Number("width".to_string(), value.into(), "%".to_string()),
                );
            }
            _ => {
                self.0.insert(
                    "width".to_string(),
                    Attribute::String("width".to_string(), dimension.to_string(), "".to_string()),
                );
            }
        }
        self
    }

    pub fn margin_left(mut self, value: impl Into<String>) -> Self {
        let value = value.into();
        self.0.insert(
            "margin-left".to_string(),
            Attribute::String("margin-left".to_string(), value, "".to_string()),
        );
        self
    }

    pub fn to_inline_style(&self) -> String {
        let mut result = String::new();
        for (key, value) in self.0.iter() {
            match value {
                Attribute::String(_, val, _) => {
                    result.push_str(&format!("{}:{};", key, val));
                }
                Attribute::Number(_, val, unit) => {
                    result.push_str(&format!("{}:{}{};", key, val, unit));
                }
                _ => {} // Skip other attribute types
            }
        }
        result
    }
}

/// Individual Style properties (consider merging with StyleProperties or renaming)
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Style {
    /// Background color
    pub background_color: Option<Color>,
    /// Foreground color (text color)
    pub foreground_color: Option<Color>,
    /// Border color
    pub border_color: Option<Color>,
    /// Border width in pixels
    pub border_width: Option<f32>,
    /// Border style
    pub border_style: Option<BorderStyle>,
    /// Border radius in pixels
    pub border_radius: Option<f32>,
    /// Width dimension
    pub width: Option<Dimension>,
    /// Height dimension
    pub height: Option<Dimension>,
    /// Minimum width dimension
    pub min_width: Option<Dimension>,
    /// Minimum height dimension
    pub min_height: Option<Dimension>,
    /// Maximum width dimension
    pub max_width: Option<Dimension>,
    /// Maximum height dimension
    pub max_height: Option<Dimension>,
    /// Font size in pixels
    pub font_size: Option<f32>,
    /// Font weight
    pub font_weight: Option<u32>,
    /// Text alignment
    pub text_align: Option<TextAlign>,
    /// Line height multiplier
    pub line_height: Option<f32>,
    /// Opacity (0.0 - 1.0)
    pub opacity: Option<f32>,
    /// Additional properties
    pub additional_properties: Option<StyleProperties>,
}

/// Text alignment enum
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextAlign {
    Left,
    Center,
    Right,
    Justify,
}

impl Style {
    /// Create a new empty style
    pub fn new() -> Self {
        Self {
            background_color: None,
            foreground_color: None,
            border_color: None,
            border_width: None,
            border_style: None,
            border_radius: None,
            width: None,
            height: None,
            min_width: None,
            min_height: None,
            max_width: None,
            max_height: None,
            font_size: None,
            font_weight: None,
            text_align: None,
            line_height: None,
            opacity: None,
            additional_properties: None,
        }
    }

    /// Set background color
    pub fn background_color(mut self, color: Color) -> Self {
        self.background_color = Some(color);
        self
    }

    /// Set foreground color
    pub fn foreground_color(mut self, color: Color) -> Self {
        self.foreground_color = Some(color);
        self
    }

    /// Set border color
    pub fn border_color(mut self, color: Color) -> Self {
        self.border_color = Some(color);
        self
    }

    /// Set border width
    pub fn border_width(mut self, width: f32) -> Self {
        self.border_width = Some(width);
        self
    }

    /// Set border style
    pub fn border_style(mut self, style: BorderStyle) -> Self {
        self.border_style = Some(style);
        self
    }

    /// Set border radius
    pub fn border_radius(mut self, radius: f32) -> Self {
        self.border_radius = Some(radius);
        self
    }

    /// Set width with dimension
    pub fn width_dim(mut self, width: Dimension) -> Self {
        self.width = Some(width);
        self
    }

    /// Set width in pixels
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(Dimension::Pixels(width));
        self
    }

    /// Set width as percentage of parent
    pub fn width_percent(mut self, percent: f32) -> Self {
        self.width = Some(Dimension::Percent(percent));
        self
    }

    /// Set height with dimension
    pub fn height_dim(mut self, height: Dimension) -> Self {
        self.height = Some(height);
        self
    }

    /// Set height in pixels
    pub fn height(mut self, height: f32) -> Self {
        self.height = Some(Dimension::Pixels(height));
        self
    }

    /// Set height as percentage of parent
    pub fn height_percent(mut self, percent: f32) -> Self {
        self.height = Some(Dimension::Percent(percent));
        self
    }

    /// Set minimum width with dimension
    pub fn min_width_dim(mut self, min_width: Dimension) -> Self {
        self.min_width = Some(min_width);
        self
    }

    /// Set minimum width in pixels
    pub fn min_width(mut self, min_width: f32) -> Self {
        self.min_width = Some(Dimension::Pixels(min_width));
        self
    }

    /// Set minimum height with dimension
    pub fn min_height_dim(mut self, min_height: Dimension) -> Self {
        self.min_height = Some(min_height);
        self
    }

    /// Set minimum height in pixels
    pub fn min_height(mut self, min_height: f32) -> Self {
        self.min_height = Some(Dimension::Pixels(min_height));
        self
    }

    /// Set maximum width with dimension
    pub fn max_width_dim(mut self, max_width: Dimension) -> Self {
        self.max_width = Some(max_width);
        self
    }

    /// Set maximum width in pixels
    pub fn max_width(mut self, max_width: f32) -> Self {
        self.max_width = Some(Dimension::Pixels(max_width));
        self
    }

    /// Set maximum height with dimension
    pub fn max_height_dim(mut self, max_height: Dimension) -> Self {
        self.max_height = Some(max_height);
        self
    }

    /// Set maximum height in pixels
    pub fn max_height(mut self, max_height: f32) -> Self {
        self.max_height = Some(Dimension::Pixels(max_height));
        self
    }

    /// Set font size
    pub fn font_size(mut self, size: f32) -> Self {
        self.font_size = Some(size);
        self
    }

    /// Set font weight (numeric value)
    pub fn font_weight(mut self, weight: u32) -> Self {
        self.font_weight = Some(weight);
        self
    }

    /// Set font weight by name
    pub fn font_weight_name(mut self, weight_name: &str) -> Self {
        let weight = match weight_name.to_lowercase().as_str() {
            "thin" | "hairline" => 100,
            "extra-light" | "ultra-light" => 200,
            "light" => 300,
            "normal" | "regular" => 400,
            "medium" => 500,
            "semi-bold" | "demi-bold" => 600,
            "bold" => 700,
            "extra-bold" | "ultra-bold" => 800,
            "black" | "heavy" => 900,
            _ => 400, // Default to regular
        };
        self.font_weight = Some(weight);
        self
    }

    /// Set text alignment
    pub fn text_align(mut self, align: TextAlign) -> Self {
        self.text_align = Some(align);
        self
    }

    /// Set line height as a multiplier of the font size
    pub fn line_height(mut self, line_height: f32) -> Self {
        self.line_height = Some(line_height);
        self
    }

    /// Set opacity
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = Some(opacity.clamp(0.0, 1.0));
        self
    }

    /// Set font style (italic, normal)
    pub fn font_style(mut self, style: &str) -> Self {
        self.additional_properties = Some(
            self.additional_properties
                .clone()
                .unwrap_or_else(StyleProperties::new)
                .with_attr("font-style", style),
        );
        self
    }

    /// Set position style
    pub fn position(mut self, position: impl Into<String>) -> Self {
        let position = position.into();
        let mut props = StyleProperties::new();
        props = props.with_attr("position", position);
        self.additional_properties = Some(props);
        self
    }

    /// Set overflow style (both x and y)
    pub fn overflow(mut self, value: impl Into<String>) -> Self {
        let value = value.into();
        let mut props = self
            .additional_properties
            .unwrap_or_else(StyleProperties::new);
        props = props.with_attr("overflow", value);
        self.additional_properties = Some(props);
        self
    }

    /// Set overflow-x style
    pub fn overflow_x(mut self, value: impl Into<String>) -> Self {
        let value = value.into();
        let mut props = self
            .additional_properties
            .unwrap_or_else(StyleProperties::new);
        props = props.with_attr("overflow-x", value);
        self.additional_properties = Some(props);
        self
    }

    /// Set overflow-y style
    pub fn overflow_y(mut self, value: impl Into<String>) -> Self {
        let value = value.into();
        let mut props = self
            .additional_properties
            .unwrap_or_else(StyleProperties::new);
        props = props.with_attr("overflow-y", value);
        self.additional_properties = Some(props);
        self
    }

    /// Set custom overflow style (with separate x and y values)
    pub fn overflow_custom(mut self, value: impl Into<String>) -> Self {
        let value = value.into();
        let mut props = self
            .additional_properties
            .unwrap_or_else(StyleProperties::new);
        props = props.with_attr("overflow", value);
        self.additional_properties = Some(props);
        self
    }

    /// Set display style
    pub fn display(mut self, value: &str) -> Self {
        self.additional_properties = Some(
            self.additional_properties
                .unwrap_or_else(StyleProperties::new)
                .with_attr("display", value),
        );
        self
    }

    /// Set transition style
    pub fn transition(mut self, value: impl Into<String>) -> Self {
        let value = value.into();
        let mut props = self
            .additional_properties
            .unwrap_or_else(StyleProperties::new);
        props = props.with_attr("transition", value);
        self.additional_properties = Some(props);
        self
    }

    /// Set cursor style
    pub fn cursor(mut self, value: impl Into<String>) -> Self {
        let value = value.into();
        let mut props = self
            .additional_properties
            .unwrap_or_else(StyleProperties::new);
        props = props.with_attr("cursor", value);
        self.additional_properties = Some(props);
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.additional_properties = Some(
            self.additional_properties
                .clone()
                .unwrap_or_else(StyleProperties::new)
                .with_attr("color", color.to_string())
        );
        self
    }

    pub fn padding(mut self, value: f64) -> Self {
        self.additional_properties = Some(
            self.additional_properties
                .unwrap_or_else(StyleProperties::new)
                .padding(value),
        );
        self
    }

    pub fn flex_wrap(mut self, value: &str) -> Self {
        self.additional_properties = Some(
            self.additional_properties
                .unwrap_or_else(StyleProperties::new)
                .with_attr("flex-wrap", value),
        );
        self
    }

    pub fn gap(mut self, value: f64) -> Self {
        self.additional_properties = Some(
            self.additional_properties
                .unwrap_or_else(StyleProperties::new)
                .with_attr("gap", &value.to_string()),
        );
        self
    }

    pub fn flex_basis(mut self, value: impl Into<String>) -> Self {
        self.additional_properties = Some(
            self.additional_properties
                .unwrap_or_else(StyleProperties::new)
                .with_attr("flex-basis", &value.into()),
        );
        self
    }

    /// Set flex direction style
    pub fn flex_direction(mut self, value: &str) -> Self {
        self.additional_properties = Some(
            self.additional_properties
                .clone()
                .unwrap_or_else(StyleProperties::new)
                .with_attr("flex-direction", value),
        );
        self
    }

    /// Set margin top
    pub fn margin_top(mut self, value: f32) -> Self {
        self.additional_properties = Some(
            self.additional_properties
                .clone()
                .unwrap_or_else(StyleProperties::new)
                .with_attr("margin-top", &format!("{}px", value)),
        );
        self
    }

    /// Set margin bottom
    pub fn margin_bottom(mut self, value: f32) -> Self {
        self.additional_properties = Some(
            self.additional_properties
                .clone()
                .unwrap_or_else(StyleProperties::new)
                .with_attr("margin-bottom", &format!("{}px", value)),
        );
        self
    }

    /// Set margin left
    pub fn margin_left(mut self, value: impl Into<String>) -> Self {
        self.additional_properties = Some(
            self.additional_properties
                .clone()
                .unwrap_or_else(StyleProperties::new)
                .with_attr("margin-left", value),
        );
        self
    }

    /// Set margin right
    pub fn margin_right(mut self, value: impl Into<String>) -> Self {
        self.additional_properties = Some(
            self.additional_properties
                .clone()
                .unwrap_or_else(StyleProperties::new)
                .with_attr("margin-right", value),
        );
        self
    }
}

/// StyleSheet for managing multiple styles
pub struct StyleSheet {
    styles: std::collections::HashMap<String, Style>,
}

impl StyleSheet {
    /// Create a new empty stylesheet
    pub fn new() -> Self {
        Self {
            styles: std::collections::HashMap::new(),
        }
    }

    /// Add a style with a name
    pub fn add_style(&mut self, name: impl Into<String>, style: Style) -> &mut Self {
        self.styles.insert(name.into(), style);
        self
    }

    /// Get a style by name
    pub fn get_style(&self, name: &str) -> Option<&Style> {
        self.styles.get(name)
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let r = (self.r * 255.0) as u8;
        let g = (self.g * 255.0) as u8;
        let b = (self.b * 255.0) as u8;
        let a = (self.a * 255.0) as u8;
        if self.a == 1.0 {
            write!(f, "#{:02x}{:02x}{:02x}", r, g, b)
        } else {
            write!(f, "#{:02x}{:02x}{:02x}{:02x}", r, g, b, a)
        }
    }
}

impl From<StyleProperties> for Style {
    fn from(props: StyleProperties) -> Self {
        let mut style = Style::new();

        // Process known properties
        for (key, value) in props.0.iter() {
            match key.as_str() {
                "background-color" => {
                    if let Attribute::Color(_, color, _) = value {
                        style.background_color = Some(*color);
                    }
                }
                "color" => {
                    if let Attribute::Color(_, color, _) = value {
                        style.foreground_color = Some(*color);
                    }
                }
                "border-color" => {
                    if let Attribute::Color(_, color, _) = value {
                        style.border_color = Some(*color);
                    }
                }
                "border-width" => {
                    if let Attribute::Number(_, width, _) = value {
                        style.border_width = Some(*width as f32);
                    }
                }
                "border-radius" => {
                    if let Attribute::Number(_, radius, _) = value {
                        style.border_radius = Some(*radius as f32);
                    }
                }
                "width" => match value {
                    Attribute::Number(_, width, unit) => {
                        if unit == "%" {
                            style.width = Some(Dimension::Percent(*width as f32));
                        } else {
                            style.width = Some(Dimension::Pixels(*width as f32));
                        }
                    }
                    Attribute::String(_, width_str, _) => {
                        if width_str == "auto" {
                            style.width = Some(Dimension::Auto);
                        }
                    }
                    _ => {}
                },
                "height" => match value {
                    Attribute::Number(_, height, unit) => {
                        if unit == "%" {
                            style.height = Some(Dimension::Percent(*height as f32));
                        } else {
                            style.height = Some(Dimension::Pixels(*height as f32));
                        }
                    }
                    Attribute::String(_, height_str, _) => {
                        if height_str == "auto" {
                            style.height = Some(Dimension::Auto);
                        }
                    }
                    _ => {}
                },
                "min-width" => match value {
                    Attribute::Number(_, width, unit) => {
                        if unit == "%" {
                            style.min_width = Some(Dimension::Percent(*width as f32));
                        } else {
                            style.min_width = Some(Dimension::Pixels(*width as f32));
                        }
                    }
                    _ => {}
                },
                "min-height" => match value {
                    Attribute::Number(_, height, unit) => {
                        if unit == "%" {
                            style.min_height = Some(Dimension::Percent(*height as f32));
                        } else {
                            style.min_height = Some(Dimension::Pixels(*height as f32));
                        }
                    }
                    _ => {}
                },
                "max-width" => match value {
                    Attribute::Number(_, width, unit) => {
                        if unit == "%" {
                            style.max_width = Some(Dimension::Percent(*width as f32));
                        } else {
                            style.max_width = Some(Dimension::Pixels(*width as f32));
                        }
                    }
                    Attribute::String(_, width_str, _) => {
                        if width_str == "none" {
                            style.max_width = Some(Dimension::none());
                        }
                    }
                    _ => {}
                },
                "max-height" => match value {
                    Attribute::Number(_, height, unit) => {
                        if unit == "%" {
                            style.max_height = Some(Dimension::Percent(*height as f32));
                        } else {
                            style.max_height = Some(Dimension::Pixels(*height as f32));
                        }
                    }
                    Attribute::String(_, height_str, _) => {
                        if height_str == "none" {
                            style.max_height = Some(Dimension::none());
                        }
                    }
                    _ => {}
                },
                "font-size" => {
                    if let Attribute::Number(_, size, _) = value {
                        style.font_size = Some(*size as f32);
                    }
                }
                "font-weight" => match value {
                    Attribute::Number(_, weight, _) => {
                        style.font_weight = Some(*weight as u32);
                    }
                    Attribute::String(_, weight_str, _) => match weight_str.as_str() {
                        "normal" => style.font_weight = Some(400),
                        "bold" => style.font_weight = Some(700),
                        _ => {}
                    },
                    _ => {}
                },
                "text-align" => {
                    if let Attribute::String(_, align, _) = value {
                        match align.as_str() {
                            "left" => style.text_align = Some(TextAlign::Left),
                            "center" => style.text_align = Some(TextAlign::Center),
                            "right" => style.text_align = Some(TextAlign::Right),
                            "justify" => style.text_align = Some(TextAlign::Justify),
                            _ => {}
                        }
                    }
                }
                "opacity" => {
                    if let Attribute::Number(_, opacity, _) = value {
                        style.opacity = Some(*opacity as f32);
                    }
                }
                _ => {
                    // Store all non-standard properties in additional_properties
                    let mut additional = style
                        .additional_properties
                        .unwrap_or_else(StyleProperties::new);
                    additional.0.insert(key.clone(), value.clone());
                    style.additional_properties = Some(additional);
                }
            }
        }

        style
    }
}

/// Implement From<Style> for StyleProperties
impl From<Style> for StyleProperties {
    fn from(style: Style) -> Self {
        let mut props = StyleProperties::new();

        if let Some(color) = style.background_color {
            props = props.with_attr_color("background-color", color);
        }

        if let Some(color) = style.foreground_color {
            props = props.with_attr_color("color", color);
        }

        if let Some(color) = style.border_color {
            props = props.with_attr_color("border-color", color);
        }

        if let Some(width) = style.border_width {
            props = props.with_attr_num("border-width", width as f64);
        }

        if let Some(style_) = style.border_style {
            let style_str = match style_ {
                BorderStyle::None => "none",
                BorderStyle::Solid => "solid",
                BorderStyle::Dashed => "dashed",
                BorderStyle::Dotted => "dotted",
            };
            props = props.with_attr("border-style", style_str);
        }

        if let Some(radius) = style.border_radius {
            props = props.with_attr_num("border-radius", radius as f64);
        }

        if let Some(dim) = style.width {
            props = props.with_attr_dim("width", dim);
        }

        if let Some(dim) = style.height {
            props = props.with_attr_dim("height", dim);
        }

        if let Some(dim) = style.min_width {
            props = props.with_attr_dim("min-width", dim);
        }

        if let Some(dim) = style.min_height {
            props = props.with_attr_dim("min-height", dim);
        }

        if let Some(dim) = style.max_width {
            props = props.with_attr_dim("max-width", dim);
        }

        if let Some(dim) = style.max_height {
            props = props.with_attr_dim("max-height", dim);
        }

        if let Some(size) = style.font_size {
            props = props.with_attr_num("font-size", size as f64);
        }

        if let Some(weight) = style.font_weight {
            props = props.with_attr_num("font-weight", weight as f64);
        }

        if let Some(align) = style.text_align {
            let align_str = match align {
                TextAlign::Left => "left",
                TextAlign::Center => "center",
                TextAlign::Right => "right",
                TextAlign::Justify => "justify",
            };
            props = props.with_attr("text-align", align_str);
        }

        if let Some(opacity) = style.opacity {
            props = props.with_attr_num("opacity", opacity as f64);
        }

        // Add additional properties
        if let Some(additional) = style.additional_properties {
            for (key, value) in additional.0.iter() {
                props.0.insert(key.clone(), value.clone());
            }
        }

        props
    }
}
