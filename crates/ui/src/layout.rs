/// Flex direction enum
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlexDirection {
    Row,
    Column,
    RowReverse,
    ColumnReverse,
}

/// Justify content enum
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JustifyContent {
    FlexStart,
    FlexEnd,
    Center,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

/// Align items enum
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlignItems {
    FlexStart,
    FlexEnd,
    Center,
    Stretch,
    Baseline,
}

/// Layout struct for UI components
#[derive(Debug, Clone)]
pub struct Layout {
    /// Direction of the layout
    pub direction: FlexDirection,
    /// Justification of content within the layout
    pub justify_content: JustifyContent,
    /// Alignment of items within the layout
    pub align_items: AlignItems,
    /// Padding for all sides [top, right, bottom, left]
    pub padding: [f32; 4],
    /// Margin for all sides [top, right, bottom, left]
    pub margin: [f32; 4],
    /// Gap between items
    pub gap: f32,
    /// Whether the layout should grow to fill available space
    pub grow: f32,
    /// Whether the layout should shrink to fit available space
    pub shrink: f32,
}

impl Layout {
    /// Create a new default layout
    pub fn new() -> Self {
        Self {
            direction: FlexDirection::Row,
            justify_content: JustifyContent::FlexStart,
            align_items: AlignItems::FlexStart,
            padding: [0.0, 0.0, 0.0, 0.0],
            margin: [0.0, 0.0, 0.0, 0.0],
            gap: 0.0,
            grow: 0.0,
            shrink: 1.0,
        }
    }
    
    /// Set the flex direction
    pub fn direction(mut self, direction: FlexDirection) -> Self {
        self.direction = direction;
        self
    }
    
    /// Set the justification
    pub fn justify_content(mut self, justify: JustifyContent) -> Self {
        self.justify_content = justify;
        self
    }
    
    /// Set the alignment
    pub fn align_items(mut self, align: AlignItems) -> Self {
        self.align_items = align;
        self
    }
    
    /// Set padding for all sides
    pub fn padding(mut self, padding: f32) -> Self {
        self.padding = [padding, padding, padding, padding];
        self
    }
    
    /// Set padding for individual sides [top, right, bottom, left]
    pub fn padding_trbl(mut self, top: f32, right: f32, bottom: f32, left: f32) -> Self {
        self.padding = [top, right, bottom, left];
        self
    }
    
    /// Set margin for all sides
    pub fn margin(mut self, margin: f32) -> Self {
        self.margin = [margin, margin, margin, margin];
        self
    }
    
    /// Set margin for individual sides [top, right, bottom, left]
    pub fn margin_trbl(mut self, top: f32, right: f32, bottom: f32, left: f32) -> Self {
        self.margin = [top, right, bottom, left];
        self
    }
    
    /// Set the gap between items
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }
    
    /// Set the grow factor
    pub fn grow(mut self, grow: f32) -> Self {
        self.grow = grow;
        self
    }
    
    /// Set the shrink factor
    pub fn shrink(mut self, shrink: f32) -> Self {
        self.shrink = shrink;
        self
    }
} 