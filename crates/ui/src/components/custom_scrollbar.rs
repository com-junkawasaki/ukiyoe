use std::collections::HashMap;

use crate::dsl::{
    Attribute, Element, Event,
};
use crate::{
    Color, FlexDirection, StyleProperties, Dimension, Container, Text
};
use crate::components::Component;
use crate::styling::Style;

/// カスタムスクロールバーの外観設定
#[derive(Debug, Clone)]
pub struct ScrollbarAppearance {
    /// スクロールバーの幅（ピクセル）
    pub width: f64,
    /// スクロールバーのトラック（背景）色
    pub track_color: Color,
    /// スクロールバーのつまみ（ハンドル）色
    pub thumb_color: Color,
    /// スクロールバーのホバー時のつまみ色
    pub thumb_hover_color: Color,
    /// スクロールバーのアクティブ時（ドラッグ中）のつまみ色
    pub thumb_active_color: Color,
    /// スクロールバーの角丸半径
    pub border_radius: f64,
    /// スクロールバーのパディング
    pub padding: f64,
    /// スクロールバーの表示遅延（ミリ秒）- 0より大きい場合はホバー時のみ表示
    pub show_delay: Option<u32>,
    /// スクロールバーの非表示遅延（ミリ秒）
    pub hide_delay: Option<u32>,
    /// スクロールバーの透明度アニメーション時間（ミリ秒）
    pub fade_duration: Option<u32>,
}

impl Default for ScrollbarAppearance {
    fn default() -> Self {
        Self {
            width: 8.0,
            track_color: Color::rgba(0.8, 0.8, 0.8, 0.2),
            thumb_color: Color::rgba(0.5, 0.5, 0.5, 0.6),
            thumb_hover_color: Color::rgba(0.5, 0.5, 0.5, 0.8),
            thumb_active_color: Color::rgba(0.4, 0.4, 0.4, 0.9),
            border_radius: 4.0,
            padding: 2.0,
            show_delay: Some(300),
            hide_delay: Some(500),
            fade_duration: Some(200),
        }
    }
}

/// カスタムスクロールバーコンポーネント
#[derive(Debug, Clone)]
pub struct CustomScrollbar {
    /// 子コンテンツ
    pub content: Element,
    /// スクロールエリアの幅
    pub width: Option<Dimension>,
    /// スクロールエリアの高さ
    pub height: Option<Dimension>,
    /// スクロールの方向 (縦方向、横方向、両方)
    pub orientation: ScrollOrientation,
    /// スクロールバーの外観設定
    pub appearance: ScrollbarAppearance,
    /// スクロールバーのスタイル（追加のカスタマイズ用）
    pub style: Option<StyleProperties>,
    /// スクロールイベント
    pub on_scroll: Option<Event>,
    /// スクロール位置変更イベント
    pub on_scroll_change: Option<Event>,
    /// 追加の属性
    pub attributes: Vec<Attribute>,
    /// スクロールの速度倍率
    pub scroll_speed: f64,
    /// スムーズスクロールを有効にするか
    pub smooth_scroll: bool,
    /// スナップスクロールを有効にするか
    pub snap_scroll: bool,
    /// スナップスクロールの位置（%単位、例: [0, 25, 50, 75, 100]）
    pub snap_points: Option<Vec<f64>>,
}

/// スクロール方向のオプション
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ScrollOrientation {
    /// 縦方向のスクロールのみ
    Vertical,
    /// 横方向のスクロールのみ
    Horizontal,
    /// 縦方向と横方向の両方のスクロール
    Both,
}

impl Default for CustomScrollbar {
    fn default() -> Self {
        Self {
            content: Element::default(),
            width: None,
            height: None,
            orientation: ScrollOrientation::Vertical,
            appearance: ScrollbarAppearance::default(),
            style: None,
            on_scroll: None,
            on_scroll_change: None,
            attributes: Vec::new(),
            scroll_speed: 1.0,
            smooth_scroll: true,
            snap_scroll: false,
            snap_points: None,
        }
    }
}

impl CustomScrollbar {
    /// 新しいカスタムスクロールバーを作成
    pub fn new(content: impl Into<Element>) -> Self {
        Self {
            content: content.into(),
            ..Default::default()
        }
    }

    /// スクロールエリアの幅を設定
    pub fn with_width(mut self, width: impl Into<Dimension>) -> Self {
        self.width = Some(width.into());
        self
    }

    /// スクロールエリアの高さを設定
    pub fn with_height(mut self, height: impl Into<Dimension>) -> Self {
        self.height = Some(height.into());
        self
    }

    /// スクロール方向を設定
    pub fn with_orientation(mut self, orientation: ScrollOrientation) -> Self {
        self.orientation = orientation;
        self
    }

    /// スクロールバーの外観を設定
    pub fn with_appearance(mut self, appearance: ScrollbarAppearance) -> Self {
        self.appearance = appearance;
        self
    }

    /// スクロールエリアのスタイルを設定
    pub fn with_style(mut self, style: impl Into<StyleProperties>) -> Self {
        self.style = Some(style.into());
        self
    }

    /// スクロールイベントハンドラーを設定
    pub fn with_on_scroll(
        mut self,
        event_id: impl Into<String>,
        params: Option<Vec<(String, String)>>,
    ) -> Self {
        let event_id = event_id.into();
        let mut event_params = HashMap::new();

        if let Some(params) = params {
            for (key, value) in params {
                event_params.insert(key, value);
            }
        }

        self.on_scroll = Some(Event {
            name: "scroll".to_string(),
            event_id,
            params: event_params,
        });

        self
    }

    /// スクロール位置変更イベントハンドラーを設定
    pub fn with_on_scroll_change(
        mut self,
        event_id: impl Into<String>,
        params: Option<Vec<(String, String)>>,
    ) -> Self {
        let event_id = event_id.into();
        let mut event_params = HashMap::new();

        if let Some(params) = params {
            for (key, value) in params {
                event_params.insert(key, value);
            }
        }

        self.on_scroll_change = Some(Event {
            name: "scrollchange".to_string(),
            event_id,
            params: event_params,
        });

        self
    }

    /// 属性を追加
    pub fn with_attribute(mut self, attribute: Attribute) -> Self {
        self.attributes.push(attribute);
        self
    }

    /// スクロール速度を設定
    pub fn with_scroll_speed(mut self, speed: f64) -> Self {
        self.scroll_speed = speed;
        self
    }

    /// スムーズスクロールを設定
    pub fn with_smooth_scroll(mut self, enable: bool) -> Self {
        self.smooth_scroll = enable;
        self
    }

    /// スナップスクロールを設定
    pub fn with_snap_scroll(mut self, enable: bool, points: Option<Vec<f64>>) -> Self {
        self.snap_scroll = enable;
        self.snap_points = points;
        self
    }

    /// 縦方向スクロールに設定（便利メソッド）
    pub fn vertical(mut self) -> Self {
        self.orientation = ScrollOrientation::Vertical;
        self
    }

    /// 横方向スクロールに設定（便利メソッド）
    pub fn horizontal(mut self) -> Self {
        self.orientation = ScrollOrientation::Horizontal;
        self
    }

    /// 両方向スクロールに設定（便利メソッド）
    pub fn both(mut self) -> Self {
        self.orientation = ScrollOrientation::Both;
        self
    }
}

impl Component for CustomScrollbar {
    fn build(self) -> Element {
        self.into()
    }
}

impl From<CustomScrollbar> for Element {
    fn from(scrollbar: CustomScrollbar) -> Self {
        // スクロール方向に基づいてオーバーフロースタイルを決定
        let overflow = match scrollbar.orientation {
            ScrollOrientation::Vertical => "auto hidden",
            ScrollOrientation::Horizontal => "hidden auto",
            ScrollOrientation::Both => "auto",
        };

        // メインコンテナを作成
        let mut container = Container::new().with_style(
            Style::new()
                .position("relative")
                .width_dim(scrollbar.width.unwrap_or(Dimension::Percent(100.0)))
                .height_dim(scrollbar.height.unwrap_or(Dimension::Percent(100.0)))
                .overflow_custom(overflow),
        );

        // スクロールバーの外観スタイルを追加
        let appearance = &scrollbar.appearance;
        let scrollbar_styles = StyleProperties::new()
            // Webkitスクロールバースタイル
            .with_attr(
                "::-webkit-scrollbar",
                &format!(
                    "width: {}px; height: {}px;",
                    appearance.width, appearance.width
                ),
            )
            .with_attr(
                "::-webkit-scrollbar-track",
                &format!(
                    "background: {}; border-radius: {}px; margin: {}px;",
                    appearance.track_color.to_css_string(),
                    appearance.border_radius,
                    appearance.padding
                ),
            )
            .with_attr(
                "::-webkit-scrollbar-thumb",
                &format!(
                    "background: {}; border-radius: {}px;",
                    appearance.thumb_color.to_css_string(),
                    appearance.border_radius
                ),
            )
            .with_attr(
                "::-webkit-scrollbar-thumb:hover",
                &format!(
                    "background: {};",
                    appearance.thumb_hover_color.to_css_string()
                ),
            )
            .with_attr(
                "::-webkit-scrollbar-thumb:active",
                &format!(
                    "background: {};",
                    appearance.thumb_active_color.to_css_string()
                ),
            )
            .with_attr(
                "::-webkit-scrollbar-corner",
                &format!("background: {};", appearance.track_color.to_css_string()),
            );

        container = container.with_style(scrollbar_styles);

        // スクロールバーの表示/非表示とフェードアニメーション
        if appearance.show_delay.is_some() || appearance.hide_delay.is_some() {
            let mut hover_styles = StyleProperties::new();

            // 初期状態では透明度を下げる
            hover_styles = hover_styles
                .with_attr("::-webkit-scrollbar-thumb", "opacity: 0.3;")
                .with_attr("::-webkit-scrollbar-track", "opacity: 0.1;");

            // ホバー時はフルの透明度
            hover_styles = hover_styles
                .with_attr("&:hover ::-webkit-scrollbar-thumb", "opacity: 1;")
                .with_attr("&:hover ::-webkit-scrollbar-track", "opacity: 1;");

            // 遷移アニメーション
            if let Some(duration) = appearance.fade_duration {
                hover_styles = hover_styles
                    .with_attr(
                        "::-webkit-scrollbar-thumb",
                        &format!("transition: opacity {}ms ease-in-out;", duration),
                    )
                    .with_attr(
                        "::-webkit-scrollbar-track",
                        &format!("transition: opacity {}ms ease-in-out;", duration),
                    );
            }

            container = container.with_style(hover_styles);
        }

        // スムーズスクロール
        if scrollbar.smooth_scroll {
            container = container.with_style(StyleProperties::new().scroll_behavior("smooth"));
        }

        // スナップスクロール
        if scrollbar.snap_scroll {
            let mut snap_styles =
                StyleProperties::new().scroll_snap_type(match scrollbar.orientation {
                    ScrollOrientation::Vertical => "y mandatory",
                    ScrollOrientation::Horizontal => "x mandatory",
                    ScrollOrientation::Both => "both mandatory",
                });

            // コンテナにスナップスタイルを適用
            container = container.with_style(snap_styles);

            // コンテンツの各子要素にスナップ位置を設定する必要があることを示す属性
            container = container.with_attribute(Attribute::String(
                "data-snap-scroll".to_string(),
                "true".to_string(),
                "".to_string(),
            ));

            // スナップポイントが指定されている場合はデータ属性として追加
            if let Some(points) = &scrollbar.snap_points {
                let points_str = points
                    .iter()
                    .map(|p| p.to_string())
                    .collect::<Vec<_>>()
                    .join(",");

                container = container.with_attribute(Attribute::String(
                    "data-snap-points".to_string(),
                    points_str,
                    "".to_string(),
                ));
            }
        }

        // スクロール速度の設定
        if scrollbar.scroll_speed != 1.0 {
            container = container.with_attribute(Attribute::String(
                "data-scroll-speed".to_string(),
                scrollbar.scroll_speed.to_string(),
                "".to_string(),
            ));
        }

        // カスタムスタイルを追加
        if let Some(style) = scrollbar.style {
            container = container.with_style(style);
        }

        // 属性を追加
        for attr in scrollbar.attributes {
            container = container.with_attribute(attr);
        }

        // スクロールイベントを追加
        if let Some(event) = scrollbar.on_scroll {
            container = container.with_event(event);
        }

        // スクロール位置変更イベントを追加
        if let Some(event) = scrollbar.on_scroll_change {
            container = container.with_event(event);
        }

        // コンテンツを追加
        container = container.with_child(scrollbar.content);

        container.into()
    }
}

/// カスタムスクロールバーの使用例を作成する関数
pub fn create_custom_scrollbar_example() -> Element {
    let content = Container::new().with_style(
        Style::new()
            .padding(20.0)
            .min_height(Dimension::Pixels(500.0)),
    );

    // 複数の段落を追加してスクロール可能なコンテンツを作成
    let mut paragraphs = Vec::new();
    for i in 1..=10 {
        paragraphs.push(
            Text::new(format!("段落 {} - サンプルテキストがここに表示されます。これはスクロールをテストするための長いテキストです。スクロールバーの動作を確認するためには十分な量のコンテンツが必要です。", i))
                .with_style(
                    Style::new()
                        .margin_bottom(16.0)
                        .line_height(1.6)
                )
                .into()
        );
    }

    let content_with_paragraphs = Container::new().with_style(
        Style::new()
            .padding(20.0)
            .min_height(Dimension::Pixels(500.0)),
    );

    // 段落をコンテンツに追加
    let content_with_paragraphs = paragraphs
        .into_iter()
        .fold(content_with_paragraphs, |container, paragraph| {
            container.with_child(paragraph)
        });

    // カスタムスクロールバーを作成
    let scrollbar = CustomScrollbar::new(content_with_paragraphs)
        .with_height(Dimension::Pixels(300.0))
        .vertical()
        .with_appearance(ScrollbarAppearance {
            width: 10.0,
            track_color: Color::rgba(0.9, 0.9, 0.9, 0.2),
            thumb_color: Color::rgba(0.4, 0.4, 0.8, 0.6),
            thumb_hover_color: Color::rgba(0.4, 0.4, 0.8, 0.8),
            thumb_active_color: Color::rgba(0.3, 0.3, 0.7, 0.9),
            border_radius: 5.0,
            padding: 2.0,
            show_delay: Some(200),
            hide_delay: Some(500),
            fade_duration: Some(300),
        })
        .with_smooth_scroll(true)
        .with_scroll_speed(1.2)
        .with_on_scroll(
            "SCROLL_EVENT",
            Some(vec![(
                "scrollDirection".to_string(),
                "vertical".to_string(),
            )]),
        );

    scrollbar.into()
}
