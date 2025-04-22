use std::collections::HashMap;

use crate::components::{Component, Container, Text};
use crate::dsl::Event;
use crate::dsl::{Attribute, Element};
use crate::styling::{Color, Dimension, Style, StyleProperties};

/// ブレークポイントの定義
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Breakpoint {
    /// 小さいモバイル端末 (320px未満)
    XSmall,
    /// モバイル端末 (320px-575px)
    Small,
    /// タブレット（縦向き） (576px-767px)
    Medium,
    /// タブレット（横向き） (768px-991px)
    Large,
    /// デスクトップ (992px-1199px)
    XLarge,
    /// 大きいデスクトップ (1200px以上)
    XXLarge,
    /// カスタムブレークポイント (ピクセル値指定)
    Custom(u32),
}

impl Breakpoint {
    /// ブレークポイントをピクセル値に変換
    pub fn to_pixels(&self) -> u32 {
        match self {
            Breakpoint::XSmall => 320,
            Breakpoint::Small => 576,
            Breakpoint::Medium => 768,
            Breakpoint::Large => 992,
            Breakpoint::XLarge => 1200,
            Breakpoint::XXLarge => 1400,
            Breakpoint::Custom(px) => *px,
        }
    }

    /// ブレークポイントをメディアクエリ文字列に変換
    pub fn to_media_query(&self, direction: MediaQueryDirection) -> String {
        let px = self.to_pixels();
        match direction {
            MediaQueryDirection::Min => format!("(min-width: {}px)", px),
            MediaQueryDirection::Max => format!("(max-width: {}px)", px),
            MediaQueryDirection::Exact => format!("(width: {}px)", px),
        }
    }
}

/// メディアクエリの方向
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MediaQueryDirection {
    /// 指定サイズ以上
    Min,
    /// 指定サイズ以下
    Max,
    /// 指定サイズちょうど
    Exact,
}

/// メディアクエリの条件
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MediaQuery {
    /// ブレークポイント
    pub breakpoint: Breakpoint,
    /// 方向
    pub direction: MediaQueryDirection,
    /// 追加条件 (orientation, theme, etc.)
    pub additional_conditions: Option<String>,
}

impl MediaQuery {
    /// 新しいメディアクエリを作成（指定サイズ以上）
    pub fn min(breakpoint: Breakpoint) -> Self {
        Self {
            breakpoint,
            direction: MediaQueryDirection::Min,
            additional_conditions: None,
        }
    }

    /// 新しいメディアクエリを作成（指定サイズ以下）
    pub fn max(breakpoint: Breakpoint) -> Self {
        Self {
            breakpoint,
            direction: MediaQueryDirection::Max,
            additional_conditions: None,
        }
    }

    /// 新しいメディアクエリを作成（指定サイズちょうど）
    pub fn exact(breakpoint: Breakpoint) -> Self {
        Self {
            breakpoint,
            direction: MediaQueryDirection::Exact,
            additional_conditions: None,
        }
    }

    /// 新しいメディアクエリを作成（モバイルサイズ）
    pub fn mobile() -> Self {
        Self::max(Breakpoint::Medium)
    }

    /// 新しいメディアクエリを作成（タブレットサイズ）
    pub fn tablet() -> Self {
        Self::min(Breakpoint::Medium).and_max(Breakpoint::Large)
    }

    /// 新しいメディアクエリを作成（デスクトップサイズ）
    pub fn desktop() -> Self {
        Self::min(Breakpoint::Large)
    }

    /// 追加条件を設定
    pub fn with_condition(mut self, condition: impl Into<String>) -> Self {
        self.additional_conditions = Some(condition.into());
        self
    }

    /// 縦向き条件を追加
    pub fn portrait(mut self) -> Self {
        let condition =
            self.additional_conditions.unwrap_or_default() + " and (orientation: portrait)";
        self.additional_conditions = Some(condition.trim().to_string());
        self
    }

    /// 横向き条件を追加
    pub fn landscape(mut self) -> Self {
        let condition =
            self.additional_conditions.unwrap_or_default() + " and (orientation: landscape)";
        self.additional_conditions = Some(condition.trim().to_string());
        self
    }

    /// ダークモード条件を追加
    pub fn dark_mode(mut self) -> Self {
        let condition =
            self.additional_conditions.unwrap_or_default() + " and (prefers-color-scheme: dark)";
        self.additional_conditions = Some(condition.trim().to_string());
        self
    }

    /// ライトモード条件を追加
    pub fn light_mode(mut self) -> Self {
        let condition =
            self.additional_conditions.unwrap_or_default() + " and (prefers-color-scheme: light)";
        self.additional_conditions = Some(condition.trim().to_string());
        self
    }

    /// 最大値条件を追加
    pub fn and_max(mut self, breakpoint: Breakpoint) -> Self {
        let max_query = format!(" and (max-width: {}px)", breakpoint.to_pixels());
        let condition = self.additional_conditions.unwrap_or_default() + &max_query;
        self.additional_conditions = Some(condition.trim().to_string());
        self
    }

    /// メディアクエリ文字列を生成
    pub fn to_media_query_string(&self) -> String {
        let base_query = self.breakpoint.to_media_query(self.direction);
        if let Some(additional) = &self.additional_conditions {
            if additional.is_empty() {
                base_query
            } else {
                format!("{} and {}", base_query, additional)
            }
        } else {
            base_query
        }
    }
}

/// レスポンシブスタイルセット
#[derive(Debug, Clone)]
pub struct ResponsiveStyleSet {
    /// デフォルトスタイル
    pub default_style: StyleProperties,
    /// ブレークポイント別のスタイル
    pub breakpoint_styles: HashMap<MediaQuery, StyleProperties>,
}

impl ResponsiveStyleSet {
    /// 新しいレスポンシブスタイルセットを作成
    pub fn new(default_style: StyleProperties) -> Self {
        Self {
            default_style,
            breakpoint_styles: HashMap::new(),
        }
    }

    /// ブレークポイント別のスタイルを追加
    pub fn add_style(&mut self, query: MediaQuery, style: StyleProperties) {
        self.breakpoint_styles.insert(query, style);
    }

    /// ブレークポイント別のスタイルを追加（メソッドチェーン用）
    pub fn with_style(mut self, query: MediaQuery, style: StyleProperties) -> Self {
        self.add_style(query, style);
        self
    }

    /// ビルダーパターンでのメソッドチェーン用のスタイル追加
    pub fn with_mobile_style(self, style: StyleProperties) -> Self {
        self.with_style(MediaQuery::mobile(), style)
    }

    /// タブレット用スタイルを追加
    pub fn with_tablet_style(self, style: StyleProperties) -> Self {
        self.with_style(MediaQuery::tablet(), style)
    }

    /// デスクトップ用スタイルを追加
    pub fn with_desktop_style(self, style: StyleProperties) -> Self {
        self.with_style(MediaQuery::desktop(), style)
    }

    /// メディアクエリを含むスタイル属性に変換
    pub fn to_style_attribute(&self) -> Attribute {
        let mut style = self.default_style.clone();

        // メディアクエリを優先度順にソート
        let mut sorted_queries: Vec<&MediaQuery> = self.breakpoint_styles.keys().collect();
        sorted_queries.sort_by_key(|q| q.breakpoint.to_pixels());

        // メディアクエリ別のスタイルをデータ属性として追加
        for (i, query) in sorted_queries.iter().enumerate() {
            if let Some(query_style) = self.breakpoint_styles.get(*query) {
                let media_query = query.to_media_query_string();
                let style_str = query_style.to_inline_style();

                style = style.with_attr(
                    &format!("data-responsive-style-{}", i),
                    &format!(
                        "{{\"query\":\"{}\",\"style\":\"{}\"}}",
                        media_query, style_str
                    ),
                );
            }
        }

        // メディアクエリの数を示すデータ属性を追加
        style = style.with_attr(
            "data-responsive-styles-count",
            &sorted_queries.len().to_string(),
        );

        Attribute::Style(style.into(), "".to_string())
    }
}

/// レスポンシブコンテナ
#[derive(Debug, Clone)]
pub struct ResponsiveContainer {
    /// ベースコンテナ
    pub base: Container,
    /// レスポンシブスタイルセット
    pub responsive_styles: ResponsiveStyleSet,
}

impl ResponsiveContainer {
    /// 新しいレスポンシブコンテナを作成
    pub fn new() -> Self {
        Self {
            base: Container::new(),
            responsive_styles: ResponsiveStyleSet::new(StyleProperties::new()),
        }
    }

    /// 子要素を追加
    pub fn with_child(mut self, child: impl Into<Element>) -> Self {
        self.base = self.base.with_child(child);
        self
    }

    /// 複数の子要素を追加
    pub fn with_children(mut self, children: Vec<impl Into<Element>>) -> Self {
        for child in children {
            self.base = self.base.with_child(child);
        }
        self
    }

    /// デフォルトスタイルを設定
    pub fn with_default_style(mut self, style: impl Into<StyleProperties>) -> Self {
        self.responsive_styles.default_style = style.into();
        self
    }

    /// 特定のブレークポイント用のスタイルを追加
    pub fn with_style_at(mut self, query: MediaQuery, style: impl Into<StyleProperties>) -> Self {
        self.responsive_styles.add_style(query, style.into());
        self
    }

    /// モバイル用スタイルを追加
    pub fn with_mobile_style(self, style: impl Into<StyleProperties>) -> Self {
        self.with_style_at(MediaQuery::mobile(), style)
    }

    /// タブレット用スタイルを追加
    pub fn with_tablet_style(self, style: impl Into<StyleProperties>) -> Self {
        self.with_style_at(MediaQuery::tablet(), style)
    }

    /// デスクトップ用スタイルを追加
    pub fn with_desktop_style(self, style: impl Into<StyleProperties>) -> Self {
        self.with_style_at(MediaQuery::desktop(), style)
    }
}

impl Component for ResponsiveContainer {
    fn build(self) -> Element {
        let style_attr = self.responsive_styles.to_style_attribute();

        // ベースのコンテナにレスポンシブスタイル属性を追加
        let mut base = self.base;
        base = match style_attr {
            Attribute::Style(style, _) => base.with_style(style),
            _ => base, // これは起こらないはず
        };

        // レスポンシブコンテナであることを示す属性を追加
        base = base.with_attribute(Attribute::String(
            "data-is-responsive".to_string(),
            "true".to_string(),
            "".to_string(),
        ));

        base.into()
    }
}

impl From<ResponsiveContainer> for Element {
    fn from(container: ResponsiveContainer) -> Self {
        container.build()
    }
}

/// レスポンシブグリッド行
#[derive(Debug, Clone)]
pub struct ResponsiveGridRow {
    /// コンテナ
    container: Container,
    /// 列数
    columns: usize,
    /// 行のギャップ
    gap: Option<f64>,
}

impl ResponsiveGridRow {
    /// 新しいレスポンシブグリッド行を作成
    pub fn new(columns: usize) -> Self {
        Self {
            container: Container::new().with_style(Style::new().display("flex").flex_wrap("wrap")),
            columns,
            gap: None,
        }
    }

    /// ギャップを設定
    pub fn with_gap(mut self, gap: f64) -> Self {
        self.gap = Some(gap);
        self.container = self.container.with_style(Style::new().gap(gap));
        self
    }

    /// 列を追加
    pub fn with_column(
        mut self,
        content: impl Into<Element>,
        span: HashMap<Breakpoint, usize>,
    ) -> Self {
        let mut column = Container::new().with_child(content);

        // デフォルト列幅（12列グリッドを想定）
        let default_span = span.get(&Breakpoint::XLarge).unwrap_or(&1);
        let width_percent = 100.0 * (*default_span as f64) / (self.columns as f64);

        column = column.with_style(
            Style::new()
                .flex_basis(format!("{}%", width_percent))
                .max_width_dim(crate::styling::Dimension::Percent(width_percent as f32)),
        );

        // レスポンシブなスタイル（ブレークポイントごとに異なる列幅）
        for (breakpoint, span_value) in span {
            if breakpoint == Breakpoint::XLarge {
                continue; // デフォルト値はすでに設定済み
            }

            let width_percent = 100.0 * (span_value as f64) / (self.columns as f64);
            let media_query = match breakpoint {
                Breakpoint::XSmall => MediaQuery::max(Breakpoint::Small),
                Breakpoint::Small => MediaQuery::min(Breakpoint::Small).and_max(Breakpoint::Medium),
                Breakpoint::Medium => {
                    MediaQuery::min(Breakpoint::Medium).and_max(Breakpoint::Large)
                }
                Breakpoint::Large => MediaQuery::min(Breakpoint::Large).and_max(Breakpoint::XLarge),
                Breakpoint::XLarge => continue, // すでに処理済み
                Breakpoint::XXLarge => MediaQuery::min(Breakpoint::XXLarge),
                Breakpoint::Custom(px) => MediaQuery::min(Breakpoint::Custom(px)),
            };

            let query_str = media_query.to_media_query_string();
            column = column.with_attribute(Attribute::String(
                format!("data-responsive-width-{}", breakpoint.to_pixels()),
                format!(
                    "{{\"query\":\"{}\",\"width\":\"{}%\"}}",
                    query_str, width_percent
                ),
                "".to_string(),
            ));
        }

        self.container = self.container.with_child(column);
        self
    }
}

impl Component for ResponsiveGridRow {
    fn build(self) -> Element {
        self.container.into()
    }
}

impl From<ResponsiveGridRow> for Element {
    fn from(row: ResponsiveGridRow) -> Self {
        row.build()
    }
}

/// レスポンシブ表示/非表示コンテナ
#[derive(Debug, Clone)]
pub struct ResponsiveVisibility {
    /// ベースコンテナ
    container: Container,
    /// 表示条件
    visible_on: Vec<MediaQuery>,
    /// 非表示条件
    hidden_on: Vec<MediaQuery>,
}

impl ResponsiveVisibility {
    /// 新しいレスポンシブ表示/非表示コンテナを作成
    pub fn new(content: impl Into<Element>) -> Self {
        Self {
            container: Container::new().with_child(content),
            visible_on: Vec::new(),
            hidden_on: Vec::new(),
        }
    }

    /// 表示条件を追加
    pub fn visible_on(mut self, query: MediaQuery) -> Self {
        self.visible_on.push(query);
        self
    }

    /// 非表示条件を追加
    pub fn hidden_on(mut self, query: MediaQuery) -> Self {
        self.hidden_on.push(query);
        self
    }

    /// モバイルでのみ表示
    pub fn visible_on_mobile(self) -> Self {
        self.visible_on(MediaQuery::mobile())
    }

    /// タブレットでのみ表示
    pub fn visible_on_tablet(self) -> Self {
        self.visible_on(MediaQuery::tablet())
    }

    /// デスクトップでのみ表示
    pub fn visible_on_desktop(self) -> Self {
        self.visible_on(MediaQuery::desktop())
    }

    /// モバイルでは非表示
    pub fn hidden_on_mobile(self) -> Self {
        self.hidden_on(MediaQuery::mobile())
    }

    /// タブレットでは非表示
    pub fn hidden_on_tablet(self) -> Self {
        self.hidden_on(MediaQuery::tablet())
    }

    /// デスクトップでは非表示
    pub fn hidden_on_desktop(self) -> Self {
        self.hidden_on(MediaQuery::desktop())
    }

    /// スタイルを追加
    pub fn with_style(mut self, style: impl Into<StyleProperties>) -> Self {
        self.container = self.container.with_style(style);
        self
    }
}

impl Component for ResponsiveVisibility {
    fn build(self) -> Element {
        let mut container = self.container;

        // 表示条件の処理
        for (i, query) in self.visible_on.iter().enumerate() {
            let query_str = query.to_media_query_string();
            container = container.with_attribute(Attribute::String(
                format!("data-visible-on-{}", i),
                query_str,
                "".to_string(),
            ));
        }

        // 非表示条件の処理
        for (i, query) in self.hidden_on.iter().enumerate() {
            let query_str = query.to_media_query_string();
            container = container.with_attribute(Attribute::String(
                format!("data-hidden-on-{}", i),
                query_str,
                "".to_string(),
            ));
        }

        // 表示制御のためのデータ属性を追加
        if !self.visible_on.is_empty() || !self.hidden_on.is_empty() {
            container = container.with_attribute(Attribute::String(
                "data-responsive-visibility".to_string(),
                "true".to_string(),
                "".to_string(),
            ));

            // 条件カウントを追加
            container = container.with_attribute(Attribute::String(
                "data-visible-conditions".to_string(),
                self.visible_on.len().to_string(),
                "".to_string(),
            ));

            container = container.with_attribute(Attribute::String(
                "data-hidden-conditions".to_string(),
                self.hidden_on.len().to_string(),
                "".to_string(),
            ));
        }

        container.into()
    }
}

impl From<ResponsiveVisibility> for Element {
    fn from(visibility: ResponsiveVisibility) -> Self {
        visibility.build()
    }
}

/// レスポンシブレイアウトの使用例
pub fn responsive_layout_examples() -> Vec<Element> {
    // 1. レスポンシブコンテナの例
    let responsive_container = ResponsiveContainer::new()
        .with_child(
            Text::new("レスポンシブコンテナのデモ")
                .with_style(Style::new().font_size(18.0).font_weight(700)),
        )
        .with_default_style(
            StyleProperties::new()
                .padding(20.0)
                .background_color(Color::rgba(0.9, 0.9, 0.9, 1.0))
                .border_radius(8.0)
                .width(Dimension::Percent(100.0)),
        )
        .with_mobile_style(
            StyleProperties::new()
                .background_color(Color::rgba(1.0, 0.8, 0.8, 1.0))
                .padding(10.0),
        )
        .with_tablet_style(
            StyleProperties::new()
                .background_color(Color::rgba(0.8, 1.0, 0.8, 1.0))
                .padding(15.0),
        )
        .with_desktop_style(
            StyleProperties::new()
                .background_color(Color::rgba(0.8, 0.8, 1.0, 1.0))
                .padding(25.0)
                .max_width(Dimension::Pixels(1200.0))
                .margin_left("auto")
                .margin_right("auto"),
        )
        .build();

    // 2. レスポンシブグリッドの例
    let mut column_spans = HashMap::new();
    column_spans.insert(Breakpoint::Small, 12); // モバイルでは全幅
    column_spans.insert(Breakpoint::Medium, 6); // タブレットでは半分
    column_spans.insert(Breakpoint::Large, 4); // デスクトップでは3分の1

    let responsive_grid = ResponsiveGridRow::new(12)
        .with_gap(10.0)
        .with_column(
            Container::new()
                .with_style(
                    Style::new()
                        .padding(20.0)
                        .background_color(Color::rgba(0.8, 0.2, 0.2, 1.0)),
                )
                .with_child(
                    Text::new("列1").with_style(Style::new().color(Color::rgb(1.0, 1.0, 1.0))),
                ),
            column_spans.clone(),
        )
        .with_column(
            Container::new()
                .with_style(
                    Style::new()
                        .padding(20.0)
                        .background_color(Color::rgba(0.2, 0.8, 0.2, 1.0)),
                )
                .with_child(
                    Text::new("列2").with_style(Style::new().color(Color::rgb(1.0, 1.0, 1.0))),
                ),
            column_spans.clone(),
        )
        .with_column(
            Container::new()
                .with_style(
                    Style::new()
                        .padding(20.0)
                        .background_color(Color::rgba(0.2, 0.2, 0.8, 1.0)),
                )
                .with_child(
                    Text::new("列3").with_style(Style::new().color(Color::rgb(1.0, 1.0, 1.0))),
                ),
            column_spans,
        )
        .build();

    // 3. レスポンシブ表示/非表示の例
    let mobile_only = ResponsiveVisibility::new(
        Container::new()
            .with_style(
                Style::new()
                    .padding(15.0)
                    .background_color(Color::rgba(1.0, 0.5, 0.5, 1.0)),
            )
            .with_child(
                Text::new("モバイルでのみ表示")
                    .with_style(Style::new().color(Color::rgb(1.0, 1.0, 1.0))),
            ),
    )
    .visible_on_mobile()
    .build();

    let tablet_only = ResponsiveVisibility::new(
        Container::new()
            .with_style(
                Style::new()
                    .padding(15.0)
                    .background_color(Color::rgba(0.5, 1.0, 0.5, 1.0)),
            )
            .with_child(
                Text::new("タブレットでのみ表示")
                    .with_style(Style::new().color(Color::rgb(1.0, 1.0, 1.0))),
            ),
    )
    .visible_on_tablet()
    .build();

    let desktop_only = ResponsiveVisibility::new(
        Container::new()
            .with_style(
                Style::new()
                    .padding(15.0)
                    .background_color(Color::rgba(0.5, 0.5, 1.0, 1.0)),
            )
            .with_child(
                Text::new("デスクトップでのみ表示")
                    .with_style(Style::new().color(Color::rgb(1.0, 1.0, 1.0))),
            ),
    )
    .visible_on_desktop()
    .build();

    // すべての例をまとめる
    let wrapper = Container::new()
        .with_style(
            Style::new()
                .padding(20.0)
                .gap(30.0)
                .display("flex")
                .flex_direction("column"),
        )
        .with_child(responsive_container)
        .with_child(responsive_grid)
        .with_child(mobile_only)
        .with_child(tablet_only)
        .with_child(desktop_only)
        .build();

    vec![wrapper]
}

/// Responsive container that adapts its view based on screen size.
pub struct DeviceResponsiveContainer {
    /// Child elements for mobile view (small screens)
    pub mobile_view: Option<Element>,
    /// Child elements for tablet view (medium screens)
    pub tablet_view: Option<Element>,
    /// Child elements for desktop view (large screens)
    pub desktop_view: Option<Element>,
    /// Default view if no size-specific view is available
    pub default_view: Option<Element>,
    /// Mobile view max width breakpoint
    pub mobile_max_width: f64,
    /// Tablet view max width breakpoint
    pub tablet_max_width: f64,
    /// Style for the container
    pub style: Option<Style>,
    /// Additional attributes
    pub attributes: Vec<Attribute>,
    /// Events
    pub events: Vec<Event>,
}

impl DeviceResponsiveContainer {
    pub fn new() -> Self {
        Self {
            mobile_view: None,
            tablet_view: None,
            desktop_view: None,
            default_view: None,
            mobile_max_width: 0.0,
            tablet_max_width: 0.0,
            style: None,
            attributes: Vec::new(),
            events: Vec::new(),
        }
    }

    pub fn with_style(mut self, style: Style) -> Self {
        self.style = Some(style);
        self
    }

    pub fn with_mobile_only(mut self, view: impl Into<Element>) -> Self {
        self.mobile_view = Some(view.into());
        self
    }
}

// Example code using the responsive container
pub fn responsive_demo() -> Element {
    Container::new()
        .with_child(
            Text::new("レスポンシブコンテナのデモ").with_style(Style::new().font_size(24.0)),
        )
        .with_child(
            DeviceResponsiveContainer::new()
                .with_style(
                    Style::new()
                        .padding(10.0)
                        .background_color(Color::rgba(0.9, 0.9, 0.9, 1.0)),
                )
                .with_mobile_view(
                    Container::new()
                        .with_style(
                            Style::new()
                                .padding(10.0)
                                .background_color(Color::rgba(1.0, 0.8, 0.8, 1.0)),
                        )
                        .with_child(Text::new("モバイルビュー (480px以下)")),
                )
                .with_tablet_view(
                    Container::new()
                        .with_style(
                            Style::new()
                                .padding(10.0)
                                .background_color(Color::rgba(0.8, 1.0, 0.8, 1.0)),
                        )
                        .with_child(Text::new("タブレットビュー (481px - 1024px)")),
                )
                .with_desktop_view(
                    Container::new()
                        .with_style(
                            Style::new()
                                .padding(10.0)
                                .background_color(Color::rgba(0.8, 0.8, 1.0, 1.0)),
                        )
                        .with_child(Text::new("デスクトップビュー (1025px以上)")),
                )
                .build(),
        )
        .with_child(
            DeviceResponsiveContainer::new()
                .with_mobile_only(
                    Container::new()
                        .with_style(
                            Style::new()
                                .padding(20.0)
                                .background_color(Color::rgba(0.8, 0.2, 0.2, 1.0)),
                        )
                        .with_child(
                            Text::new("列1")
                                .with_style(Style::new().color(Color::rgb(1.0, 1.0, 1.0))),
                        ),
                )
                .with_tablet_only(
                    Container::new()
                        .with_style(
                            Style::new()
                                .padding(20.0)
                                .background_color(Color::rgba(0.2, 0.8, 0.2, 1.0)),
                        )
                        .with_child(
                            Text::new("列2")
                                .with_style(Style::new().color(Color::rgb(1.0, 1.0, 1.0))),
                        ),
                )
                .with_desktop_only(
                    Container::new()
                        .with_style(
                            Style::new()
                                .padding(20.0)
                                .background_color(Color::rgba(0.2, 0.2, 0.8, 1.0)),
                        )
                        .with_child(
                            Text::new("列3")
                                .with_style(Style::new().color(Color::rgb(1.0, 1.0, 1.0))),
                        ),
                )
                .build(),
        )
        .with_child(
            Container::new()
                .with_style(
                    Style::new()
                        .padding(15.0)
                        .background_color(Color::rgba(1.0, 0.5, 0.5, 1.0)),
                )
                .with_child(
                    Text::new("モバイルでのみ表示")
                        .with_style(Style::new().color(Color::rgb(1.0, 1.0, 1.0))),
                )
                .with_attribute(Attribute::String(
                    "data-device".to_string(),
                    "mobile-only".to_string(),
                    "".to_string(),
                )),
        )
        .with_child(
            Container::new()
                .with_style(
                    Style::new()
                        .padding(15.0)
                        .background_color(Color::rgba(0.5, 1.0, 0.5, 1.0)),
                )
                .with_child(
                    Text::new("タブレットでのみ表示")
                        .with_style(Style::new().color(Color::rgb(1.0, 1.0, 1.0))),
                )
                .with_attribute(Attribute::String(
                    "data-device".to_string(),
                    "tablet-only".to_string(),
                    "".to_string(),
                )),
        )
        .with_child(
            Container::new()
                .with_style(
                    Style::new()
                        .padding(15.0)
                        .background_color(Color::rgba(0.5, 0.5, 1.0, 1.0)),
                )
                .with_child(
                    Text::new("デスクトップでのみ表示")
                        .with_style(Style::new().color(Color::rgb(1.0, 1.0, 1.0))),
                )
                .with_attribute(Attribute::String(
                    "data-device".to_string(),
                    "desktop-only".to_string(),
                    "".to_string(),
                )),
        )
        .build()
}
