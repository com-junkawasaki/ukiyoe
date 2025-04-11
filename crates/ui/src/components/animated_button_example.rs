use crate::components::animated_button::{AnimatedButton, AnimatedButtonOptions, AnimationPreset};
use crate::dsl::{Element, Attribute};
use crate::layout::{FlexDirection, JustifyContent, AlignItems};
use crate::styling::{Style, StyleProperties, Color};

/// アニメーションボタンのデモアプリを作成します
pub fn animated_button_demo_app() -> Element {
    // メインコンテナの作成
    let mut container = Element::Container {
        attributes: vec![
            Attribute::Style(Style {
                properties: vec![
                    StyleProperties::Width("100%".to_string()),
                    StyleProperties::Height("100%".to_string()),
                    StyleProperties::BackgroundColor(Color { r: 245, g: 245, b: 245, a: 1.0 }),
                    StyleProperties::Padding("20px".to_string()),
                ],
            }),
        ],
        children: Vec::new(),
    };
    
    // タイトルテキスト
    let title = Element::Text {
        attributes: vec![
            Attribute::Style(Style {
                properties: vec![
                    StyleProperties::FontSize("24px".to_string()),
                    StyleProperties::FontWeight("bold".to_string()),
                    StyleProperties::MarginBottom("20px".to_string()),
                    StyleProperties::Color(Color { r: 50, g: 50, b: 50, a: 1.0 }),
                ],
            }),
        ],
        text: "アニメーションボタンの例".to_string(),
    };
    
    // ボタンコンテナ
    let mut buttons_container = Element::Container {
        attributes: vec![
            Attribute::Style(Style {
                properties: vec![
                    StyleProperties::Display("flex".to_string()),
                    StyleProperties::FlexDirection(FlexDirection::Column),
                    StyleProperties::JustifyContent(JustifyContent::Center),
                    StyleProperties::AlignItems(AlignItems::Center),
                    StyleProperties::Gap("16px".to_string()),
                    StyleProperties::Padding("16px".to_string()),
                    StyleProperties::BackgroundColor(Color { r: 255, g: 255, b: 255, a: 1.0 }),
                    StyleProperties::BorderRadius("8px".to_string()),
                    StyleProperties::BoxShadow("0 2px 8px rgba(0, 0, 0, 0.1)".to_string()),
                ],
            }),
        ],
        children: Vec::new(),
    };
    
    // 1. カスタムオプションを持つアニメーションボタン
    let custom_button_options = AnimatedButtonOptions {
        label: "カスタムアニメーションボタン".to_string(),
        hover_scale: Some(1.1),
        click_scale: Some(0.9),
        animation_duration: Some(200),
        ..Default::default()
    };
    
    let custom_button = AnimatedButton::new(custom_button_options);
    
    // 2. サブタイトル - プリセットボタン
    let preset_subtitle = Element::Text {
        attributes: vec![
            Attribute::Style(Style {
                properties: vec![
                    StyleProperties::FontSize("18px".to_string()),
                    StyleProperties::FontWeight("bold".to_string()),
                    StyleProperties::MarginTop("16px".to_string()),
                    StyleProperties::Color(Color { r: 80, g: 80, b: 80, a: 1.0 }),
                ],
            }),
        ],
        text: "プリセットアニメーション".to_string(),
    };
    
    // 3. Subtle プリセットボタン
    let subtle_button = AnimatedButton::with_preset("Subtle アニメーション", AnimationPreset::Subtle);
    
    // 4. Bounce プリセットボタン
    let bounce_button = AnimatedButton::with_preset("Bounce アニメーション", AnimationPreset::Bounce);
    
    // 5. Elastic プリセットボタン
    let elastic_button = AnimatedButton::with_preset("Elastic アニメーション", AnimationPreset::Elastic);
    
    // 説明テキスト
    let description = Element::Text {
        attributes: vec![
            Attribute::Style(Style {
                properties: vec![
                    StyleProperties::FontSize("14px".to_string()),
                    StyleProperties::FontStyle("italic".to_string()),
                    StyleProperties::MarginTop("16px".to_string()),
                    StyleProperties::Color(Color { r: 120, g: 120, b: 120, a: 1.0 }),
                    StyleProperties::TextAlign("center".to_string()),
                ],
            }),
        ],
        text: "各ボタンにマウスを乗せたり、クリックしたりして異なるアニメーション効果を確認できます。".to_string(),
    };
    
    // 子要素を追加
    buttons_container.add_child(custom_button);
    buttons_container.add_child(preset_subtitle);
    buttons_container.add_child(subtle_button);
    buttons_container.add_child(bounce_button);
    buttons_container.add_child(elastic_button);
    buttons_container.add_child(description);
    
    // メインコンテナに要素を追加
    container.add_child(title);
    container.add_child(buttons_container);
    
    container
} 