use crate::styling::Dimension;
use serde::{Deserialize, Serialize};
use std::fmt;

/// Flex direction enum
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FlexDirection {
    Row,
    Column,
    RowReverse,
    ColumnReverse,
}

impl fmt::Display for FlexDirection {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            match self {
                FlexDirection::Row => "row",
                FlexDirection::Column => "column",
                FlexDirection::RowReverse => "row-reverse",
                FlexDirection::ColumnReverse => "column-reverse",
            }
        )
    }
}

/// Justify content enum
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum JustifyContent {
    FlexStart,
    FlexEnd,
    Center,
    SpaceBetween,
    SpaceAround,
    SpaceEvenly,
}

impl fmt::Display for JustifyContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            match self {
                JustifyContent::FlexStart => "flex-start",
                JustifyContent::FlexEnd => "flex-end",
                JustifyContent::Center => "center",
                JustifyContent::SpaceBetween => "space-between",
                JustifyContent::SpaceAround => "space-around",
                JustifyContent::SpaceEvenly => "space-evenly",
            }
        )
    }
}

/// Align items enum
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlignItems {
    FlexStart,
    FlexEnd,
    Center,
    Stretch,
    Baseline,
}

impl fmt::Display for AlignItems {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            match self {
                AlignItems::FlexStart => "flex-start",
                AlignItems::FlexEnd => "flex-end",
                AlignItems::Center => "center",
                AlignItems::Stretch => "stretch",
                AlignItems::Baseline => "baseline",
            }
        )
    }
}

/// Align self property for flex items
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlignSelf {
    /// Inherit from parent
    Inherit,
    /// Align items to the start of the cross axis
    FlexStart,
    /// Align items to the end of the cross axis
    FlexEnd,
    /// Align items to the center of the cross axis
    Center,
    /// Stretch items to fill the container
    Stretch,
    /// Align items to the baseline of the container
    Baseline,
}

/// Layout struct for UI components
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Layout {
    /// Direction of the layout
    pub direction: Option<FlexDirection>,
    /// Justification of content within the layout
    pub justify_content: Option<JustifyContent>,
    /// Alignment of items within the layout
    pub align_items: Option<AlignItems>,
    /// Padding for all sides [top, right, bottom, left]
    pub padding: [Option<Dimension>; 4],
    /// Margin for all sides [top, right, bottom, left]
    pub margin: [Option<Dimension>; 4],
    /// Gap between items
    pub gap: Option<Dimension>,
    /// Whether the layout should grow to fill available space
    pub grow: Option<f32>,
    /// Whether the layout should shrink to fit available space
    pub shrink: Option<f32>,
    /// If true, content will overflow the container's boundaries
    pub overflow: bool,
}

impl Layout {
    /// Create a new default layout
    pub fn new() -> Self {
        Self {
            direction: None,
            justify_content: None,
            align_items: None,
            padding: [None, None, None, None],
            margin: [None, None, None, None],
            gap: None,
            grow: None,
            shrink: None,
            overflow: false,
        }
    }

    /// Set the flex direction
    pub fn direction(mut self, direction: FlexDirection) -> Self {
        self.direction = Some(direction);
        self
    }

    /// Set the justification
    pub fn justify_content(mut self, justify: JustifyContent) -> Self {
        self.justify_content = Some(justify);
        self
    }

    /// Set the alignment
    pub fn align_items(mut self, align: AlignItems) -> Self {
        self.align_items = Some(align);
        self
    }

    /// Set padding for all sides with dimension
    pub fn padding_dim(mut self, padding: Dimension) -> Self {
        self.padding = [Some(padding), Some(padding), Some(padding), Some(padding)];
        self
    }

    /// Set padding for all sides in pixels
    pub fn padding(mut self, padding: f32) -> Self {
        let dim = Dimension::Pixels(padding);
        self.padding = [Some(dim), Some(dim), Some(dim), Some(dim)];
        self
    }

    /// Set padding for specific sides (top, right, bottom, left) with dimensions
    pub fn padding_trbl_dim(
        mut self,
        top: Dimension,
        right: Dimension,
        bottom: Dimension,
        left: Dimension,
    ) -> Self {
        self.padding = [Some(top), Some(right), Some(bottom), Some(left)];
        self
    }

    /// Set padding for specific sides (top, right, bottom, left) in pixels
    pub fn padding_trbl(mut self, top: f32, right: f32, bottom: f32, left: f32) -> Self {
        self.padding = [
            Some(Dimension::Pixels(top)),
            Some(Dimension::Pixels(right)),
            Some(Dimension::Pixels(bottom)),
            Some(Dimension::Pixels(left)),
        ];
        self
    }

    /// Set margin for all sides with dimension
    pub fn margin_dim(mut self, margin: Dimension) -> Self {
        self.margin = [Some(margin), Some(margin), Some(margin), Some(margin)];
        self
    }

    /// Set margin for all sides in pixels
    pub fn margin(mut self, margin: f32) -> Self {
        let dim = Dimension::Pixels(margin);
        self.margin = [Some(dim), Some(dim), Some(dim), Some(dim)];
        self
    }

    /// Set margin for specific sides (top, right, bottom, left) with dimensions
    pub fn margin_trbl_dim(
        mut self,
        top: Dimension,
        right: Dimension,
        bottom: Dimension,
        left: Dimension,
    ) -> Self {
        self.margin = [Some(top), Some(right), Some(bottom), Some(left)];
        self
    }

    /// Set margin for specific sides (top, right, bottom, left) in pixels
    pub fn margin_trbl(mut self, top: f32, right: f32, bottom: f32, left: f32) -> Self {
        self.margin = [
            Some(Dimension::Pixels(top)),
            Some(Dimension::Pixels(right)),
            Some(Dimension::Pixels(bottom)),
            Some(Dimension::Pixels(left)),
        ];
        self
    }

    /// Set the gap between items with dimension
    pub fn gap_dim(mut self, gap: Dimension) -> Self {
        self.gap = Some(gap);
        self
    }

    /// Set the gap between items in pixels
    pub fn gap(mut self, gap: f32) -> Self {
        self.gap = Some(Dimension::Pixels(gap));
        self
    }

    /// Set the gap between items as percentage
    pub fn gap_percent(mut self, percent: f32) -> Self {
        self.gap = Some(Dimension::Percent(percent));
        self
    }

    /// Set the grow factor
    pub fn grow(mut self, grow: f32) -> Self {
        self.grow = Some(grow);
        self
    }

    /// Set the shrink factor
    pub fn shrink(mut self, shrink: f32) -> Self {
        self.shrink = Some(shrink);
        self
    }

    /// Set overflow
    pub fn overflow(mut self, overflow: bool) -> Self {
        self.overflow = overflow;
        self
    }
}
