/// Color represented as RGBA
#[derive(Debug, Clone, Copy)]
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
            
            Some(Self::rgb(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0))
        } else if hex.len() == 8 {
            // RGBA
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            let a = u8::from_str_radix(&hex[6..8], 16).ok()?;
            
            Some(Self::rgba(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, a as f32 / 255.0))
        } else {
            None
        }
    }
    
    /// Convert to array
    pub fn to_array(&self) -> [f32; 4] {
        [self.r, self.g, self.b, self.a]
    }
}

/// Dimension unit types for measurements
#[derive(Debug, Clone, Copy, PartialEq)]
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
    pub fn to_pixels(&self, parent_size: f32, viewport_size: f32) -> f32 {
        match self {
            Dimension::Pixels(px) => *px,
            Dimension::Percent(pct) => parent_size * (*pct / 100.0),
            Dimension::Vw(vw) => viewport_size * (*vw / 100.0),
            Dimension::Vh(vh) => viewport_size * (*vh / 100.0),
            Dimension::Auto => parent_size, // Default to parent size for Auto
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
}

/// Border style enum
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BorderStyle {
    None,
    Solid,
    Dashed,
    Dotted,
}

/// Style properties for UI components
#[derive(Debug, Clone)]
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
    /// Opacity (0.0 - 1.0)
    pub opacity: Option<f32>,
}

/// Text alignment enum
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
            opacity: None,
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
    
    /// Set font weight
    pub fn font_weight(mut self, weight: u32) -> Self {
        self.font_weight = Some(weight);
        self
    }
    
    /// Set text alignment
    pub fn text_align(mut self, align: TextAlign) -> Self {
        self.text_align = Some(align);
        self
    }
    
    /// Set opacity
    pub fn opacity(mut self, opacity: f32) -> Self {
        self.opacity = Some(opacity.clamp(0.0, 1.0));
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