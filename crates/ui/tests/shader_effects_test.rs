use hokusai_ui::{
    dsl::{Color, Element, Container, Text, Style, Attribute},
    components::shader_effects::{
        ShaderEffect, ShaderEffectType, GradientType, GradientDirection, 
        BlurType, BlurDirection, ShaderEffectExt
    },
};

#[test]
fn test_gradient_creation() {
    // 線形グラデーションの作成テスト
    let linear_gradient = ShaderEffect::linear_gradient(
        vec![
            (0.0, Color::rgba(0.0, 0.0, 0.0, 1.0)),
            (1.0, Color::rgba(1.0, 1.0, 1.0, 1.0)),
        ],
        GradientDirection::LeftToRight
    );
    
    assert_eq!(linear_gradient.effect_type, ShaderEffectType::Gradient);
    
    // linear_gradientのオプションが正しく設定されているか確認
    let gradient_options = linear_gradient.gradient_options.unwrap();
    assert_eq!(gradient_options.gradient_type, GradientType::Linear);
    assert_eq!(gradient_options.direction, GradientDirection::LeftToRight);
    assert_eq!(gradient_options.color_stops.len(), 2);
    
    // CSSスタイルへの変換テスト
    let css = linear_gradient.to_css_style();
    assert!(css.is_some());
    let css_str = css.unwrap();
    assert!(css_str.contains("linear-gradient"));
    assert!(css_str.contains("to right"));
}

#[test]
fn test_blur_effect() {
    // ぼかしエフェクトの作成テスト
    let blur = ShaderEffect::blur(5.0, BlurType::Gaussian);
    
    assert_eq!(blur.effect_type, ShaderEffectType::Blur);
    
    // blur_optionsが正しく設定されているか確認
    let blur_options = blur.blur_options.unwrap();
    assert_eq!(blur_options.strength, 5.0);
    assert_eq!(blur_options.blur_type, BlurType::Gaussian);
    assert_eq!(blur_options.direction, BlurDirection::Both);
    
    // CSSスタイルへの変換テスト
    let css = blur.to_css_style();
    assert!(css.is_some());
    let css_str = css.unwrap();
    assert!(css_str.contains("blur(5px)"));
}

#[test]
fn test_shadow_effect() {
    // 影エフェクトの作成テスト
    let shadow = ShaderEffect::shadow(
        4.0,
        4.0,
        8.0,
        Color::rgba(0.0, 0.0, 0.0, 0.3)
    );
    
    assert_eq!(shadow.effect_type, ShaderEffectType::Shadow);
    
    // shadow_optionsが正しく設定されているか確認
    let shadow_options = shadow.shadow_options.unwrap();
    assert_eq!(shadow_options.offset_x, 4.0);
    assert_eq!(shadow_options.offset_y, 4.0);
    assert_eq!(shadow_options.blur_radius, 8.0);
    assert!(!shadow_options.inset);
    
    // CSSスタイルへの変換テスト
    let css = shadow.to_css_style();
    assert!(css.is_some());
    let css_str = css.unwrap();
    assert!(css_str.contains("4.0px 4.0px 8.0px 0.0px"));
}

#[test]
fn test_shader_effect_extension() {
    // エレメントへのエフェクト適用テスト
    let container = Container::new()
        .with_child(Text::new("エフェクトテスト"))
        .with_shader_effect(
            ShaderEffect::linear_gradient(
                vec![
                    (0.0, Color::rgba(0.2, 0.6, 0.9, 1.0)),
                    (1.0, Color::rgba(0.7, 0.8, 1.0, 1.0)),
                ],
                GradientDirection::TopToBottom
            )
        )
        .build();
    
    // コンテナの属性を確認
    match container {
        Element::Container { attributes, .. } => {
            // スタイル属性の中にbackground-imageが含まれていることを確認
            let has_gradient = attributes.iter().any(|attr| {
                if let Attribute::Style(style) = attr {
                    style.properties.iter().any(|(key, value)| {
                        key == "background-image" && value.contains("linear-gradient")
                    })
                } else {
                    false
                }
            });
            
            assert!(has_gradient, "コンテナにグラデーションスタイルが適用されていません");
        },
        _ => panic!("コンテナ要素ではありません"),
    }
}

#[test]
fn test_multiple_effects() {
    // 複数のエフェクトを適用するテスト
    let container = Container::new()
        .with_child(Text::new("複数エフェクトテスト"))
        .with_shader_effects(vec![
            ShaderEffect::shadow(2.0, 2.0, 4.0, Color::rgba(0.0, 0.0, 0.0, 0.2))
                .with_priority(1),
            ShaderEffect::blur(2.0, BlurType::Gaussian)
                .with_priority(2),
        ])
        .build();
    
    // コンテナの属性を確認
    match container {
        Element::Container { attributes, .. } => {
            // スタイル属性の中に影とぼかしが含まれていることを確認
            let has_shadow = attributes.iter().any(|attr| {
                if let Attribute::Style(style) = attr {
                    style.properties.iter().any(|(key, value)| {
                        key == "box-shadow" && value.contains("2.0px 2.0px 4.0px")
                    })
                } else {
                    false
                }
            });
            
            let has_blur = attributes.iter().any(|attr| {
                if let Attribute::Style(style) = attr {
                    style.properties.iter().any(|(key, value)| {
                        key == "filter" && value.contains("blur(2px)")
                    })
                } else {
                    false
                }
            });
            
            assert!(has_shadow, "影エフェクトが適用されていません");
            assert!(has_blur, "ぼかしエフェクトが適用されていません");
        },
        _ => panic!("コンテナ要素ではありません"),
    }
}

#[test]
fn test_effect_strength() {
    // エフェクト強度のテスト
    let normal_blur = ShaderEffect::blur(5.0, BlurType::Gaussian);
    let weak_blur = ShaderEffect::blur(5.0, BlurType::Gaussian).with_strength(0.5);
    
    // 通常の強度と弱い強度のCSSを比較
    let normal_css = normal_blur.to_css_style().unwrap();
    
    // 強度の値がCSSではなくStylePropertiesに反映される
    let normal_style = normal_blur.to_style_properties();
    let weak_style = weak_blur.to_style_properties();
    
    // データ属性に強度の値が含まれているかを確認（カスタムシェーダーの場合）
    let custom_shader = ShaderEffect::custom(
        "test_shader", 
        std::collections::HashMap::new()
    ).with_strength(0.7);
    
    let custom_style = custom_shader.to_style_properties();
    let has_strength_data = custom_style.get_attr("data-shader")
        .map(|value| value.contains("\"strength\":0.7"))
        .unwrap_or(false);
    
    assert!(has_strength_data, "カスタムシェーダーに強度値が設定されていません");
} 