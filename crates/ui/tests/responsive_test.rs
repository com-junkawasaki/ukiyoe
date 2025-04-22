use hokusai_ui::{
    dsl::{Color, Component, Container, Element, Style, StyleProperties, Text},
    responsive::{
        Breakpoint, MediaQuery, MediaQueryDirection, ResponsiveContainer, ResponsiveGridRow,
        ResponsiveVisibility,
    },
};

#[test]
fn test_media_query_creation() {
    // 最小幅クエリのテスト
    let min_query = MediaQuery::min(Breakpoint::Medium);
    assert_eq!(min_query.to_media_query_string(), "(min-width: 768px)");

    // 最大幅クエリのテスト
    let max_query = MediaQuery::max(Breakpoint::Large);
    assert_eq!(max_query.to_media_query_string(), "(max-width: 992px)");

    // 追加条件付きクエリのテスト
    let conditional_query = MediaQuery::min(Breakpoint::Small).portrait().dark_mode();
    assert_eq!(
        conditional_query.to_media_query_string(),
        "(min-width: 576px) and (orientation: portrait) and (prefers-color-scheme: dark)"
    );

    // 範囲クエリのテスト
    let range_query = MediaQuery::min(Breakpoint::Medium).and_max(Breakpoint::Large);
    assert_eq!(
        range_query.to_media_query_string(),
        "(min-width: 768px) and (max-width: 992px)"
    );

    // ショートカットメソッドのテスト
    let mobile_query = MediaQuery::mobile();
    assert_eq!(mobile_query.to_media_query_string(), "(max-width: 768px)");

    let tablet_query = MediaQuery::tablet();
    assert_eq!(
        tablet_query.to_media_query_string(),
        "(min-width: 768px) and (max-width: 992px)"
    );

    let desktop_query = MediaQuery::desktop();
    assert_eq!(desktop_query.to_media_query_string(), "(min-width: 992px)");
}

#[test]
fn test_responsive_container_creation() {
    let container = ResponsiveContainer::new()
        .with_child(Text::new("テスト").build())
        .with_default_style(
            StyleProperties::new()
                .padding(20.0)
                .background_color(Color::rgba(0.9, 0.9, 0.9, 1.0)),
        )
        .with_mobile_style(
            StyleProperties::new()
                .padding(10.0)
                .background_color(Color::rgba(1.0, 0.8, 0.8, 1.0)),
        )
        .with_desktop_style(StyleProperties::new().max_width(1200.0))
        .build();

    // Elementに変換できることを確認
    match container {
        Element::Container {
            attributes,
            children,
        } => {
            // 子要素があることを確認
            assert_eq!(children.len(), 1);

            // レスポンシブ関連の属性があることを確認
            let has_responsive_attr = attributes.iter().any(|attr| {
                if let hokusai_ui::dsl::Attribute::String(name, value, _) = attr {
                    name == "data-is-responsive" && value == "true"
                } else {
                    false
                }
            });
            assert!(
                has_responsive_attr,
                "レスポンシブコンテナ属性が見つかりません"
            );

            // スタイル属性があることを確認
            let has_style_attr = attributes
                .iter()
                .any(|attr| matches!(attr, hokusai_ui::dsl::Attribute::Style(_)));
            assert!(has_style_attr, "スタイル属性が見つかりません");
        }
        _ => panic!("返された要素はContainerではありません"),
    }
}

#[test]
fn test_responsive_grid_creation() {
    use std::collections::HashMap;

    let mut spans = HashMap::new();
    spans.insert(Breakpoint::Small, 12);
    spans.insert(Breakpoint::Medium, 6);
    spans.insert(Breakpoint::Large, 4);

    let grid = ResponsiveGridRow::new(12)
        .with_gap(10.0)
        .with_column(Text::new("列1").build(), spans.clone())
        .with_column(Text::new("列2").build(), spans.clone())
        .build();

    // Elementに変換できることを確認
    match grid {
        Element::Container {
            attributes,
            children,
        } => {
            // flexレイアウトが設定されていることを確認
            let has_flex_style = attributes.iter().any(|attr| {
                if let hokusai_ui::dsl::Attribute::Style(style) = attr {
                    style
                        .properties
                        .iter()
                        .any(|(key, value)| key == "display" && value == "flex")
                } else {
                    false
                }
            });
            assert!(has_flex_style, "flexレイアウトスタイルが見つかりません");

            // ギャップが設定されていることを確認
            let has_gap_style = attributes.iter().any(|attr| {
                if let hokusai_ui::dsl::Attribute::Style(style) = attr {
                    style
                        .properties
                        .iter()
                        .any(|(key, value)| key == "gap" && value == "10px")
                } else {
                    false
                }
            });
            assert!(has_gap_style, "ギャップスタイルが見つかりません");

            // 子要素（列）があることを確認
            assert_eq!(children.len(), 2, "グリッドに2つの列があるべきです");

            // 列にレスポンシブ幅属性があることを確認
            if let Element::Container { attributes, .. } = &children[0] {
                let has_responsive_width_attr = attributes.iter().any(|attr| {
                    if let hokusai_ui::dsl::Attribute::String(name, _, _) = attr {
                        name.starts_with("data-responsive-width-")
                    } else {
                        false
                    }
                });
                assert!(
                    has_responsive_width_attr,
                    "レスポンシブ幅属性が見つかりません"
                );
            } else {
                panic!("列はContainerでないといけません");
            }
        }
        _ => panic!("返された要素はContainerではありません"),
    }
}

#[test]
fn test_responsive_visibility() {
    let visibility = ResponsiveVisibility::new(Text::new("表示/非表示テスト").build())
        .visible_on_mobile()
        .hidden_on_desktop()
        .build();

    // Elementに変換できることを確認
    match visibility {
        Element::Container {
            attributes,
            children,
        } => {
            // 子要素があることを確認
            assert_eq!(children.len(), 1);

            // 表示制御属性があることを確認
            let has_visibility_attr = attributes.iter().any(|attr| {
                if let hokusai_ui::dsl::Attribute::String(name, value, _) = attr {
                    name == "data-responsive-visibility" && value == "true"
                } else {
                    false
                }
            });
            assert!(
                has_visibility_attr,
                "レスポンシブ可視性属性が見つかりません"
            );

            // モバイル表示条件があることを確認
            let has_mobile_visible_attr = attributes.iter().any(|attr| {
                if let hokusai_ui::dsl::Attribute::String(name, value, _) = attr {
                    name == "data-visible-on-0" && value.contains("max-width: 768px")
                } else {
                    false
                }
            });
            assert!(has_mobile_visible_attr, "モバイル表示条件が見つかりません");

            // デスクトップ非表示条件があることを確認
            let has_desktop_hidden_attr = attributes.iter().any(|attr| {
                if let hokusai_ui::dsl::Attribute::String(name, value, _) = attr {
                    name == "data-hidden-on-0" && value.contains("min-width: 992px")
                } else {
                    false
                }
            });
            assert!(
                has_desktop_hidden_attr,
                "デスクトップ非表示条件が見つかりません"
            );
        }
        _ => panic!("返された要素はContainerではありません"),
    }
}
