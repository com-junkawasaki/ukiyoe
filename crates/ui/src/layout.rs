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

/// Flexコンテナの折り返し設定
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FlexWrap {
    /// 折り返しなし（はみ出る）
    NoWrap,
    /// 折り返しあり
    Wrap,
    /// 逆順に折り返し
    WrapReverse,
}

impl fmt::Display for FlexWrap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            match self {
                FlexWrap::NoWrap => "nowrap",
                FlexWrap::Wrap => "wrap",
                FlexWrap::WrapReverse => "wrap-reverse",
            }
        )
    }
}

/// Flexアイテムの行の配置方法
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlignContent {
    /// 行の先頭に揃える
    FlexStart,
    /// 行の末尾に揃える
    FlexEnd,
    /// 行を中央に揃える
    Center,
    /// 行を等間隔に配置
    SpaceBetween,
    /// 行をコンテナ内で等間隔に配置し、両端にも間隔を取る
    SpaceAround,
    /// 行を引き延ばして埋める
    Stretch,
}

impl fmt::Display for AlignContent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            match self {
                AlignContent::FlexStart => "flex-start",
                AlignContent::FlexEnd => "flex-end",
                AlignContent::Center => "center",
                AlignContent::SpaceBetween => "space-between",
                AlignContent::SpaceAround => "space-around",
                AlignContent::Stretch => "stretch",
            }
        )
    }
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
    /// Flex wrap setting
    pub wrap: Option<FlexWrap>,
    /// Alignment of multiple lines of content
    pub align_content: Option<AlignContent>,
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
            wrap: None,
            align_content: None,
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

    /// Set flex wrap
    pub fn wrap(mut self, wrap: FlexWrap) -> Self {
        self.wrap = Some(wrap);
        self
    }

    /// Set align content
    pub fn align_content(mut self, align: AlignContent) -> Self {
        self.align_content = Some(align);
        self
    }
}

/// Grid template configuration
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GridTemplate {
    /// Grid columns definition
    pub columns: Vec<GridTrack>,
    /// Grid rows definition
    pub rows: Vec<GridTrack>,
    /// Grid areas definition
    pub areas: Option<Vec<Vec<String>>>,
}

impl Default for GridTemplate {
    fn default() -> Self {
        Self {
            columns: Vec::new(),
            rows: Vec::new(),
            areas: None,
        }
    }
}

/// Grid track size
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum GridTrack {
    /// Fixed size in pixels
    Fixed(f32),
    /// Flexible size (fr units)
    Fraction(f32),
    /// Auto size
    Auto,
    /// Min content size
    MinContent,
    /// Max content size
    MaxContent,
    /// Fit content size
    FitContent(Dimension),
    /// Minimum size (min function)
    Min(Box<GridTrack>, Box<GridTrack>),
    /// Maximum size (max function)
    Max(Box<GridTrack>, Box<GridTrack>),
}

impl fmt::Display for GridTrack {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Fixed(px) => write!(f, "{}px", px),
            Self::Fraction(fr) => write!(f, "{}fr", fr),
            Self::Auto => write!(f, "auto"),
            Self::MinContent => write!(f, "min-content"),
            Self::MaxContent => write!(f, "max-content"),
            Self::FitContent(dim) => write!(f, "fit-content({})", dim),
            Self::Min(a, b) => write!(f, "min({}, {})", a, b),
            Self::Max(a, b) => write!(f, "max({}, {})", a, b),
        }
    }
}

/// Media query types for responsive design
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MediaQueryFeature {
    /// Min-width condition
    MinWidth(Dimension),
    /// Max-width condition
    MaxWidth(Dimension),
    /// Min-height condition
    MinHeight(Dimension),
    /// Max-height condition
    MaxHeight(Dimension),
    /// Device orientation
    Orientation(Orientation),
    /// Dark mode
    PrefersDarkMode(bool),
    /// Prefers reduced motion
    PrefersReducedMotion(bool),
    /// Aspect ratio
    AspectRatio(f32, f32),
}

/// Device orientation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Orientation {
    /// Portrait mode (height > width)
    Portrait,
    /// Landscape mode (width > height)
    Landscape,
}

impl fmt::Display for MediaQueryFeature {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MinWidth(dim) => write!(f, "(min-width: {})", dim),
            Self::MaxWidth(dim) => write!(f, "(max-width: {})", dim),
            Self::MinHeight(dim) => write!(f, "(min-height: {})", dim),
            Self::MaxHeight(dim) => write!(f, "(max-height: {})", dim),
            Self::Orientation(orient) => {
                write!(
                    f,
                    "(orientation: {})",
                    match orient {
                        Orientation::Portrait => "portrait",
                        Orientation::Landscape => "landscape",
                    }
                )
            }
            Self::PrefersDarkMode(enabled) => {
                write!(
                    f,
                    "(prefers-color-scheme: {})",
                    if *enabled { "dark" } else { "light" }
                )
            }
            Self::PrefersReducedMotion(enabled) => {
                write!(
                    f,
                    "(prefers-reduced-motion: {})",
                    if *enabled { "reduce" } else { "no-preference" }
                )
            }
            Self::AspectRatio(w, h) => write!(f, "(aspect-ratio: {}/{})", w, h),
        }
    }
}

/// Media query condition operator
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MediaQueryOperator {
    /// Logical AND
    And,
    /// Logical OR
    Or,
    /// Logical NOT
    Not,
}

impl fmt::Display for MediaQueryOperator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            match self {
                MediaQueryOperator::And => "and",
                MediaQueryOperator::Or => "or",
                MediaQueryOperator::Not => "not",
            }
        )
    }
}

/// Media query condition
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MediaQueryCondition {
    /// First feature or condition
    pub first: MediaQueryExpression,
    /// Operator
    pub operator: Option<MediaQueryOperator>,
    /// Second feature or condition
    pub second: Option<Box<MediaQueryExpression>>,
}

/// Media query expression
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MediaQueryExpression {
    /// Simple feature
    Feature(MediaQueryFeature),
    /// Complex condition
    Condition(Box<MediaQueryCondition>),
}

impl fmt::Display for MediaQueryExpression {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Feature(feature) => write!(f, "{}", feature),
            Self::Condition(condition) => write!(f, "({})", condition),
        }
    }
}

impl fmt::Display for MediaQueryCondition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.first)?;
        if let Some(operator) = &self.operator {
            write!(f, " {} ", operator)?;
            if let Some(second) = &self.second {
                write!(f, "{}", second)?;
            }
        }
        Ok(())
    }
}

/// Responsive layout definition
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ResponsiveLayout {
    /// Base layout (always applied)
    pub base: Layout,
    /// Conditional layouts based on media queries
    pub conditions: Vec<(MediaQueryCondition, Layout)>,
}

impl Default for ResponsiveLayout {
    fn default() -> Self {
        Self {
            base: Layout::default(),
            conditions: Vec::new(),
        }
    }
}

impl ResponsiveLayout {
    /// Create a new responsive layout
    pub fn new(base: Layout) -> Self {
        Self {
            base,
            conditions: Vec::new(),
        }
    }

    /// Add a conditional layout
    pub fn with_condition(mut self, condition: MediaQueryCondition, layout: Layout) -> Self {
        self.conditions.push((condition, layout));
        self
    }

    /// Add a layout for small screens (mobile)
    pub fn with_mobile_layout(self, layout: Layout) -> Self {
        self.with_condition(
            MediaQueryCondition {
                first: MediaQueryExpression::Feature(MediaQueryFeature::MaxWidth(
                    Dimension::Pixels(600.0),
                )),
                operator: None,
                second: None,
            },
            layout,
        )
    }

    /// Add a layout for medium screens (tablet)
    pub fn with_tablet_layout(self, layout: Layout) -> Self {
        self.with_condition(
            MediaQueryCondition {
                first: MediaQueryExpression::Feature(MediaQueryFeature::MinWidth(
                    Dimension::Pixels(601.0),
                )),
                operator: Some(MediaQueryOperator::And),
                second: Some(Box::new(MediaQueryExpression::Feature(
                    MediaQueryFeature::MaxWidth(Dimension::Pixels(1024.0)),
                ))),
            },
            layout,
        )
    }

    /// Add a layout for large screens (desktop)
    pub fn with_desktop_layout(self, layout: Layout) -> Self {
        self.with_condition(
            MediaQueryCondition {
                first: MediaQueryExpression::Feature(MediaQueryFeature::MinWidth(
                    Dimension::Pixels(1025.0),
                )),
                operator: None,
                second: None,
            },
            layout,
        )
    }

    /// Add a layout for dark mode
    pub fn with_dark_mode_layout(self, layout: Layout) -> Self {
        self.with_condition(
            MediaQueryCondition {
                first: MediaQueryExpression::Feature(MediaQueryFeature::PrefersDarkMode(true)),
                operator: None,
                second: None,
            },
            layout,
        )
    }

    /// Get the layout for the current viewport
    pub fn get_layout_for_viewport(&self, viewport_width: f32, viewport_height: f32) -> Layout {
        // Start with the base layout
        let mut result = self.base.clone();

        // Apply matching conditional layouts
        for (condition, layout) in &self.conditions {
            if self.evaluate_condition(condition, viewport_width, viewport_height) {
                // Merge the conditional layout into the result
                result = Self::merge_layouts(result, layout.clone());
            }
        }

        result
    }

    /// Evaluate a media query condition against the current viewport
    fn evaluate_condition(
        &self,
        condition: &MediaQueryCondition,
        viewport_width: f32,
        viewport_height: f32,
    ) -> bool {
        let first_result =
            self.evaluate_expression(&condition.first, viewport_width, viewport_height);

        if let Some(operator) = &condition.operator {
            if let Some(second) = &condition.second {
                let second_result =
                    self.evaluate_expression(second, viewport_width, viewport_height);

                match operator {
                    MediaQueryOperator::And => first_result && second_result,
                    MediaQueryOperator::Or => first_result || second_result,
                    MediaQueryOperator::Not => first_result && !second_result,
                }
            } else {
                match operator {
                    MediaQueryOperator::Not => !first_result,
                    _ => first_result,
                }
            }
        } else {
            first_result
        }
    }

    /// Evaluate a media query expression
    fn evaluate_expression(
        &self,
        expression: &MediaQueryExpression,
        viewport_width: f32,
        viewport_height: f32,
    ) -> bool {
        match expression {
            MediaQueryExpression::Feature(feature) => match feature {
                MediaQueryFeature::MinWidth(dim) => {
                    viewport_width >= dim.to_pixels_with_sizes(viewport_width, viewport_width)
                }
                MediaQueryFeature::MaxWidth(dim) => {
                    viewport_width <= dim.to_pixels_with_sizes(viewport_width, viewport_width)
                }
                MediaQueryFeature::MinHeight(dim) => {
                    viewport_height >= dim.to_pixels_with_sizes(viewport_height, viewport_height)
                }
                MediaQueryFeature::MaxHeight(dim) => {
                    viewport_height <= dim.to_pixels_with_sizes(viewport_height, viewport_height)
                }
                MediaQueryFeature::Orientation(orient) => match orient {
                    Orientation::Portrait => viewport_height > viewport_width,
                    Orientation::Landscape => viewport_width >= viewport_height,
                },
                // The following are environment-dependent and we can't evaluate them here
                // So we default to false (not matching)
                MediaQueryFeature::PrefersDarkMode(_) => false,
                MediaQueryFeature::PrefersReducedMotion(_) => false,
                MediaQueryFeature::AspectRatio(w, h) => {
                    let aspect = viewport_width / viewport_height;
                    let target = *w as f32 / *h as f32;
                    (aspect - target).abs() < 0.01
                }
            },
            MediaQueryExpression::Condition(condition) => {
                self.evaluate_condition(condition, viewport_width, viewport_height)
            }
        }
    }

    /// Merge two layouts, with the second layout taking precedence
    fn merge_layouts(base: Layout, overlay: Layout) -> Layout {
        Layout {
            direction: overlay.direction.or(base.direction),
            justify_content: overlay.justify_content.or(base.justify_content),
            align_items: overlay.align_items.or(base.align_items),
            padding: [
                overlay.padding[0].or(base.padding[0]),
                overlay.padding[1].or(base.padding[1]),
                overlay.padding[2].or(base.padding[2]),
                overlay.padding[3].or(base.padding[3]),
            ],
            margin: [
                overlay.margin[0].or(base.margin[0]),
                overlay.margin[1].or(base.margin[1]),
                overlay.margin[2].or(base.margin[2]),
                overlay.margin[3].or(base.margin[3]),
            ],
            gap: overlay.gap.or(base.gap),
            grow: overlay.grow.or(base.grow),
            shrink: overlay.shrink.or(base.shrink),
            overflow: overlay.overflow || base.overflow,
            wrap: overlay.wrap.or(base.wrap),
            align_content: overlay.align_content.or(base.align_content),
        }
    }
}

/// Predefined breakpoints for responsive design
pub struct Breakpoints;

impl Breakpoints {
    /// Mobile breakpoint (max-width: 600px)
    pub fn mobile() -> MediaQueryCondition {
        MediaQueryCondition {
            first: MediaQueryExpression::Feature(MediaQueryFeature::MaxWidth(Dimension::Pixels(
                600.0,
            ))),
            operator: None,
            second: None,
        }
    }

    /// Tablet breakpoint (min-width: 601px and max-width: 1024px)
    pub fn tablet() -> MediaQueryCondition {
        MediaQueryCondition {
            first: MediaQueryExpression::Feature(MediaQueryFeature::MinWidth(Dimension::Pixels(
                601.0,
            ))),
            operator: Some(MediaQueryOperator::And),
            second: Some(Box::new(MediaQueryExpression::Feature(
                MediaQueryFeature::MaxWidth(Dimension::Pixels(1024.0)),
            ))),
        }
    }

    /// Desktop breakpoint (min-width: 1025px)
    pub fn desktop() -> MediaQueryCondition {
        MediaQueryCondition {
            first: MediaQueryExpression::Feature(MediaQueryFeature::MinWidth(Dimension::Pixels(
                1025.0,
            ))),
            operator: None,
            second: None,
        }
    }

    /// Portrait orientation
    pub fn portrait() -> MediaQueryCondition {
        MediaQueryCondition {
            first: MediaQueryExpression::Feature(MediaQueryFeature::Orientation(
                Orientation::Portrait,
            )),
            operator: None,
            second: None,
        }
    }

    /// Landscape orientation
    pub fn landscape() -> MediaQueryCondition {
        MediaQueryCondition {
            first: MediaQueryExpression::Feature(MediaQueryFeature::Orientation(
                Orientation::Landscape,
            )),
            operator: None,
            second: None,
        }
    }

    /// Dark mode preference
    pub fn dark_mode() -> MediaQueryCondition {
        MediaQueryCondition {
            first: MediaQueryExpression::Feature(MediaQueryFeature::PrefersDarkMode(true)),
            operator: None,
            second: None,
        }
    }

    /// Reduced motion preference
    pub fn reduced_motion() -> MediaQueryCondition {
        MediaQueryCondition {
            first: MediaQueryExpression::Feature(MediaQueryFeature::PrefersReducedMotion(true)),
            operator: None,
            second: None,
        }
    }
}
