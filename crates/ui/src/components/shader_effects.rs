use crate::dsl::{Element, Attribute};
use crate::styling::{Color, Dimension, StyleProperties};
use std::collections::HashMap;

/// シェーダーエフェクトの種類
#[derive(Debug, Clone, PartialEq)]
pub enum ShaderEffectType {
    /// グラデーション効果
    Gradient,
    /// ぼかし効果
    Blur,
    /// 影効果
    Shadow,
    /// 色調整効果
    ColorAdjust,
    /// カスタムシェーダー
    Custom(String),
}

/// グラデーションの種類
#[derive(Debug, Clone, PartialEq)]
pub enum GradientType {
    /// 線形グラデーション
    Linear,
    /// 放射状グラデーション
    Radial,
    /// 円錐状グラデーション
    Conic,
}

/// グラデーションの方向/角度
#[derive(Debug, Clone, PartialEq)]
pub enum GradientDirection {
    /// デフォルト方向 (上から下)
    Default,
    /// 上から下
    TopToBottom,
    /// 左から右
    LeftToRight,
    /// 右から左
    RightToLeft,
    /// 下から上
    BottomToTop,
    /// 特定の角度 (度数法、時計回り)
    Angle(f32),
}

/// グラデーション設定
#[derive(Debug, Clone)]
pub struct GradientOptions {
    /// グラデーションの種類
    pub gradient_type: GradientType,
    /// グラデーションの方向
    pub direction: GradientDirection,
    /// カラーストップ (位置, 色)
    pub color_stops: Vec<(f32, Color)>,
    /// 中心位置 (radialとconicで使用)
    pub center: Option<(f32, f32)>,
    /// 半径 (radialで使用)
    pub radius: Option<f32>,
}

impl Default for GradientOptions {
    fn default() -> Self {
        Self {
            gradient_type: GradientType::Linear,
            direction: GradientDirection::Default,
            color_stops: vec![
                (0.0, Color::rgba(0.0, 0.0, 0.0, 1.0)),
                (1.0, Color::rgba(1.0, 1.0, 1.0, 1.0)),
            ],
            center: None,
            radius: None,
        }
    }
}

/// ぼかし設定
#[derive(Debug, Clone)]
pub struct BlurOptions {
    /// ぼかしの強さ (ピクセル単位)
    pub strength: f32,
    /// ぼかしの種類 (ガウス、ボックス等)
    pub blur_type: BlurType,
    /// 方向のフラグ (X方向、Y方向、両方)
    pub direction: BlurDirection,
    /// 品質 (高いほど品質は良いが処理は重い)
    pub quality: u8,
}

/// ぼかしの種類
#[derive(Debug, Clone, PartialEq)]
pub enum BlurType {
    /// ガウシアンぼかし
    Gaussian,
    /// ボックスぼかし
    Box,
    /// モーションぼかし
    Motion(f32), // 角度
}

/// ぼかしの方向
#[derive(Debug, Clone, PartialEq)]
pub enum BlurDirection {
    /// X方向のみ
    Horizontal,
    /// Y方向のみ
    Vertical,
    /// 両方向
    Both,
}

impl Default for BlurOptions {
    fn default() -> Self {
        Self {
            strength: 5.0,
            blur_type: BlurType::Gaussian,
            direction: BlurDirection::Both,
            quality: 3,
        }
    }
}

/// 影設定
#[derive(Debug, Clone)]
pub struct ShadowOptions {
    /// X方向のオフセット
    pub offset_x: f32,
    /// Y方向のオフセット
    pub offset_y: f32,
    /// ぼかしの半径
    pub blur_radius: f32,
    /// 拡散量
    pub spread_radius: f32,
    /// 影の色
    pub color: Color,
    /// 影の不透明度
    pub opacity: f32,
    /// インセット (内側) 影かどうか
    pub inset: bool,
}

impl Default for ShadowOptions {
    fn default() -> Self {
        Self {
            offset_x: 0.0,
            offset_y: 4.0,
            blur_radius: 8.0,
            spread_radius: 0.0,
            color: Color::rgba(0.0, 0.0, 0.0, 1.0),
            opacity: 0.2,
            inset: false,
        }
    }
}

/// 色調整設定
#[derive(Debug, Clone)]
pub struct ColorAdjustOptions {
    /// 明るさ (-1.0 〜 1.0)
    pub brightness: f32,
    /// コントラスト (0.0 〜 2.0)
    pub contrast: f32,
    /// 彩度 (0.0 〜 2.0)
    pub saturation: f32,
    /// 色相回転 (0.0 〜 360.0)
    pub hue_rotate: f32,
    /// セピア効果 (0.0 〜 1.0)
    pub sepia: f32,
    /// グレースケール (0.0 〜 1.0)
    pub grayscale: f32,
    /// 反転 (0.0 〜 1.0)
    pub invert: f32,
    /// 透明度 (0.0 〜 1.0)
    pub opacity: f32,
}

impl Default for ColorAdjustOptions {
    fn default() -> Self {
        Self {
            brightness: 0.0,
            contrast: 1.0,
            saturation: 1.0,
            hue_rotate: 0.0,
            sepia: 0.0,
            grayscale: 0.0,
            invert: 0.0,
            opacity: 1.0,
        }
    }
}

/// カスタムシェーダー設定
#[derive(Debug, Clone)]
pub struct CustomShaderOptions {
    /// シェーダー名 (事前登録されたもの)
    pub shader_name: String,
    /// シェーダーパラメータ
    pub parameters: HashMap<String, ShaderParamValue>,
    /// GLSL コードスニペット (直接指定)
    pub glsl_code: Option<String>,
}

/// シェーダーパラメータ値
#[derive(Debug, Clone)]
pub enum ShaderParamValue {
    /// 浮動小数点値
    Float(f32),
    /// 整数値
    Int(i32),
    /// ブール値
    Bool(bool),
    /// 色
    Color(Color),
    /// ベクトル2つ
    Vec2(f32, f32),
    /// ベクトル3つ
    Vec3(f32, f32, f32),
    /// ベクトル4つ
    Vec4(f32, f32, f32, f32),
    /// テクスチャID
    Texture(String),
}

/// シェーダーエフェクト
#[derive(Debug, Clone)]
pub struct ShaderEffect {
    /// エフェクトタイプ
    pub effect_type: ShaderEffectType,
    /// グラデーション設定
    pub gradient_options: Option<GradientOptions>,
    /// ぼかし設定
    pub blur_options: Option<BlurOptions>,
    /// 影設定
    pub shadow_options: Option<ShadowOptions>,
    /// 色調整設定
    pub color_adjust_options: Option<ColorAdjustOptions>,
    /// カスタムシェーダー設定
    pub custom_options: Option<CustomShaderOptions>,
    /// 優先度 (複数のエフェクトが適用される場合)
    pub priority: i32,
    /// エフェクトの強度 (0.0〜1.0)
    pub strength: f32,
    /// エフェクトを適用する領域（要素全体、または一部）
    pub region: Option<EffectRegion>,
}

/// エフェクト適用領域
#[derive(Debug, Clone)]
pub struct EffectRegion {
    /// 左端からのオフセット
    pub left: Dimension,
    /// 上端からのオフセット
    pub top: Dimension,
    /// 右端からのオフセット
    pub right: Dimension,
    /// 下端からのオフセット
    pub bottom: Dimension,
}

impl Default for ShaderEffect {
    fn default() -> Self {
        Self {
            effect_type: ShaderEffectType::Blur,
            gradient_options: None,
            blur_options: Some(BlurOptions::default()),
            shadow_options: None,
            color_adjust_options: None,
            custom_options: None,
            priority: 0,
            strength: 1.0,
            region: None,
        }
    }
}

impl ShaderEffect {
    /// 線形グラデーションエフェクトを作成
    pub fn linear_gradient(stops: Vec<(f32, Color)>, direction: GradientDirection) -> Self {
        Self {
            effect_type: ShaderEffectType::Gradient,
            gradient_options: Some(GradientOptions {
                gradient_type: GradientType::Linear,
                direction,
                color_stops: stops,
                center: None,
                radius: None,
            }),
            blur_options: None,
            shadow_options: None,
            color_adjust_options: None,
            custom_options: None,
            priority: 0,
            strength: 1.0,
            region: None,
        }
    }

    /// 放射状グラデーションエフェクトを作成
    pub fn radial_gradient(stops: Vec<(f32, Color)>, center: (f32, f32), radius: f32) -> Self {
        Self {
            effect_type: ShaderEffectType::Gradient,
            gradient_options: Some(GradientOptions {
                gradient_type: GradientType::Radial,
                direction: GradientDirection::Default,
                color_stops: stops,
                center: Some(center),
                radius: Some(radius),
            }),
            blur_options: None,
            shadow_options: None,
            color_adjust_options: None,
            custom_options: None,
            priority: 0,
            strength: 1.0,
            region: None,
        }
    }

    /// 円錐状グラデーションエフェクトを作成
    pub fn conic_gradient(stops: Vec<(f32, Color)>, center: (f32, f32), angle: f32) -> Self {
        Self {
            effect_type: ShaderEffectType::Gradient,
            gradient_options: Some(GradientOptions {
                gradient_type: GradientType::Conic,
                direction: GradientDirection::Angle(angle),
                color_stops: stops,
                center: Some(center),
                radius: None,
            }),
            blur_options: None,
            shadow_options: None,
            color_adjust_options: None,
            custom_options: None,
            priority: 0,
            strength: 1.0,
            region: None,
        }
    }

    /// ぼかしエフェクトを作成
    pub fn blur(strength: f32, blur_type: BlurType) -> Self {
        Self {
            effect_type: ShaderEffectType::Blur,
            gradient_options: None,
            blur_options: Some(BlurOptions {
                strength,
                blur_type,
                direction: BlurDirection::Both,
                quality: 3,
            }),
            shadow_options: None,
            color_adjust_options: None,
            custom_options: None,
            priority: 0,
            strength: 1.0,
            region: None,
        }
    }

    /// 影エフェクトを作成
    pub fn shadow(offset_x: f32, offset_y: f32, blur_radius: f32, color: Color) -> Self {
        Self {
            effect_type: ShaderEffectType::Shadow,
            gradient_options: None,
            blur_options: None,
            shadow_options: Some(ShadowOptions {
                offset_x,
                offset_y,
                blur_radius,
                spread_radius: 0.0,
                color,
                opacity: 1.0,
                inset: false,
            }),
            color_adjust_options: None,
            custom_options: None,
            priority: 0,
            strength: 1.0,
            region: None,
        }
    }

    /// 内側の影エフェクトを作成
    pub fn inset_shadow(offset_x: f32, offset_y: f32, blur_radius: f32, color: Color) -> Self {
        Self {
            effect_type: ShaderEffectType::Shadow,
            gradient_options: None,
            blur_options: None,
            shadow_options: Some(ShadowOptions {
                offset_x,
                offset_y,
                blur_radius,
                spread_radius: 0.0,
                color,
                opacity: 1.0,
                inset: true,
            }),
            color_adjust_options: None,
            custom_options: None,
            priority: 0,
            strength: 1.0,
            region: None,
        }
    }

    /// 色調整エフェクトを作成
    pub fn color_adjust() -> Self {
        Self {
            effect_type: ShaderEffectType::ColorAdjust,
            gradient_options: None,
            blur_options: None,
            shadow_options: None,
            color_adjust_options: Some(ColorAdjustOptions::default()),
            custom_options: None,
            priority: 0,
            strength: 1.0,
            region: None,
        }
    }

    /// カスタムシェーダーエフェクトを作成
    pub fn custom(shader_name: impl Into<String>, params: HashMap<String, ShaderParamValue>) -> Self {
        Self {
            effect_type: ShaderEffectType::Custom(shader_name.into()),
            gradient_options: None,
            blur_options: None,
            shadow_options: None,
            color_adjust_options: None,
            custom_options: Some(CustomShaderOptions {
                shader_name: shader_name.into(),
                parameters: params,
                glsl_code: None,
            }),
            priority: 0,
            strength: 1.0,
            region: None,
        }
    }

    /// エフェクトの優先度を設定
    pub fn with_priority(mut self, priority: i32) -> Self {
        self.priority = priority;
        self
    }

    /// エフェクトの強度を設定
    pub fn with_strength(mut self, strength: f32) -> Self {
        self.strength = strength.max(0.0).min(1.0);
        self
    }

    /// エフェクトを適用する領域を設定
    pub fn with_region(mut self, region: EffectRegion) -> Self {
        self.region = Some(region);
        self
    }

    /// エフェクトをCSSスタイルに変換
    pub fn to_css_style(&self) -> Option<String> {
        match self.effect_type {
            ShaderEffectType::Gradient => {
                self.gradient_options.as_ref().map(|opts| {
                    let gradient_func = match opts.gradient_type {
                        GradientType::Linear => "linear-gradient",
                        GradientType::Radial => "radial-gradient",
                        GradientType::Conic => "conic-gradient",
                    };

                    let direction = match &opts.direction {
                        GradientDirection::Default => String::new(),
                        GradientDirection::TopToBottom => "to bottom, ".to_string(),
                        GradientDirection::LeftToRight => "to right, ".to_string(),
                        GradientDirection::RightToLeft => "to left, ".to_string(),
                        GradientDirection::BottomToTop => "to top, ".to_string(),
                        GradientDirection::Angle(angle) => format!("{}deg, ", angle),
                    };

                    let color_stops = opts.color_stops.iter()
                        .map(|(pos, color)| format!("{} {:.1}%", color.to_css_string(), pos * 100.0))
                        .collect::<Vec<_>>()
                        .join(", ");

                    format!("{}({}{})", gradient_func, direction, color_stops)
                })
            },
            ShaderEffectType::Blur => {
                self.blur_options.as_ref().map(|opts| {
                    let blur_value = match opts.blur_type {
                        BlurType::Gaussian => format!("blur({}px)", opts.strength),
                        BlurType::Box => format!("blur({}px)", opts.strength),
                        BlurType::Motion(angle) => {
                            // CSS doesn't have direct motion blur, attempt to approximate 
                            // with a directional blur using SVG filters
                            format!("url(#motionBlur{})", angle)
                        }
                    };
                    blur_value
                })
            },
            ShaderEffectType::Shadow => {
                self.shadow_options.as_ref().map(|opts| {
                    let inset_str = if opts.inset { "inset " } else { "" };
                    format!("{}{:.1}px {:.1}px {:.1}px {:.1}px {}",
                        inset_str,
                        opts.offset_x,
                        opts.offset_y,
                        opts.blur_radius,
                        opts.spread_radius,
                        opts.color.with_alpha(opts.opacity).to_css_string()
                    )
                })
            },
            ShaderEffectType::ColorAdjust => {
                self.color_adjust_options.as_ref().map(|opts| {
                    let mut filters = Vec::new();
                    
                    if (opts.brightness - 1.0).abs() > 0.01 {
                        filters.push(format!("brightness({})", opts.brightness));
                    }
                    
                    if (opts.contrast - 1.0).abs() > 0.01 {
                        filters.push(format!("contrast({})", opts.contrast));
                    }
                    
                    if (opts.saturation - 1.0).abs() > 0.01 {
                        filters.push(format!("saturate({})", opts.saturation));
                    }
                    
                    if opts.hue_rotate.abs() > 0.01 {
                        filters.push(format!("hue-rotate({}deg)", opts.hue_rotate));
                    }
                    
                    if opts.sepia > 0.01 {
                        filters.push(format!("sepia({})", opts.sepia));
                    }
                    
                    if opts.grayscale > 0.01 {
                        filters.push(format!("grayscale({})", opts.grayscale));
                    }
                    
                    if opts.invert > 0.01 {
                        filters.push(format!("invert({})", opts.invert));
                    }
                    
                    if (opts.opacity - 1.0).abs() > 0.01 {
                        filters.push(format!("opacity({})", opts.opacity));
                    }
                    
                    filters.join(" ")
                })
            },
            ShaderEffectType::Custom(_) => {
                // Custom shaders might not be directly expressible in CSS
                None
            }
        }
    }

    /// エフェクトを適用するためのスタイルプロパティを取得
    pub fn to_style_properties(&self) -> StyleProperties {
        let mut style = StyleProperties::new();
        
        match self.effect_type {
            ShaderEffectType::Gradient => {
                if let Some(css) = self.to_css_style() {
                    style = style.background_image(css);
                }
            },
            ShaderEffectType::Blur => {
                if let Some(css) = self.to_css_style() {
                    style = style.filter(css);
                }
            },
            ShaderEffectType::Shadow => {
                if let Some(css) = self.to_css_style() {
                    let shadow_options = self.shadow_options.as_ref().unwrap();
                    if shadow_options.inset {
                        style = style.box_shadow(css);
                    } else {
                        style = style.box_shadow(css);
                    }
                }
            },
            ShaderEffectType::ColorAdjust => {
                if let Some(css) = self.to_css_style() {
                    style = style.filter(css);
                }
            },
            ShaderEffectType::Custom(ref name) => {
                if let Some(options) = &self.custom_options {
                    // カスタムシェーダーの場合、data属性を使用してシェーダー情報を渡す
                    let shader_data = format!("{{\"name\":\"{}\",\"strength\":{}}}", name, self.strength);
                    style = style.with_attr("data-shader", &shader_data);
                    
                    // パラメータをシリアライズして渡す（実際のレンダリング時に使用）
                    for (param_name, param_value) in &options.parameters {
                        let value_str = match param_value {
                            ShaderParamValue::Float(v) => v.to_string(),
                            ShaderParamValue::Int(v) => v.to_string(),
                            ShaderParamValue::Bool(v) => v.to_string(),
                            ShaderParamValue::Color(v) => v.to_css_string(),
                            ShaderParamValue::Vec2(x, y) => format!("{},{}", x, y),
                            ShaderParamValue::Vec3(x, y, z) => format!("{},{},{}", x, y, z),
                            ShaderParamValue::Vec4(x, y, z, w) => format!("{},{},{},{}", x, y, z, w),
                            ShaderParamValue::Texture(id) => id.clone(),
                        };
                        style = style.with_attr(&format!("data-shader-param-{}", param_name), &value_str);
                    }
                }
            }
        }
        
        style
    }
}

/// 要素にシェーダーエフェクトを適用する拡張機能
pub trait ShaderEffectExt {
    /// シェーダーエフェクトを適用する
    fn with_shader_effect(self, effect: ShaderEffect) -> Self;
    
    /// 複数のシェーダーエフェクトを適用する
    fn with_shader_effects(self, effects: Vec<ShaderEffect>) -> Self;
    
    /// 線形グラデーションを適用する
    fn with_linear_gradient(self, stops: Vec<(f32, Color)>, direction: GradientDirection) -> Self;
    
    /// ぼかしエフェクトを適用する
    fn with_blur(self, strength: f32) -> Self;
    
    /// 影エフェクトを適用する
    fn with_shadow(self, offset_x: f32, offset_y: f32, blur_radius: f32, color: Color) -> Self;
}

impl ShaderEffectExt for Element {
    fn with_shader_effect(self, effect: ShaderEffect) -> Self {
        // エフェクトをスタイルプロパティに変換して適用
        let style_props = effect.to_style_properties();
        
        match self {
            Element::Container { mut attributes, children } => {
                // StylePropertiesをStyleに変換して追加
                let mut added = false;
                for attr in &mut attributes {
                    if let Attribute::Style(ref mut style) = attr {
                        style.properties.extend(style_props.into_properties());
                        added = true;
                        break;
                    }
                }
                
                if !added {
                    attributes.push(Attribute::Style(style_props.into()));
                }
                
                Element::Container { attributes, children }
            },
            // 他の要素タイプの場合も同様に処理
            _ => self
        }
    }
    
    fn with_shader_effects(self, effects: Vec<ShaderEffect>) -> Self {
        // 優先度でエフェクトをソートして順番に適用
        let mut sorted_effects = effects;
        sorted_effects.sort_by_key(|e| e.priority);
        
        sorted_effects.into_iter().fold(self, |elem, effect| {
            elem.with_shader_effect(effect)
        })
    }
    
    fn with_linear_gradient(self, stops: Vec<(f32, Color)>, direction: GradientDirection) -> Self {
        self.with_shader_effect(ShaderEffect::linear_gradient(stops, direction))
    }
    
    fn with_blur(self, strength: f32) -> Self {
        self.with_shader_effect(ShaderEffect::blur(strength, BlurType::Gaussian))
    }
    
    fn with_shadow(self, offset_x: f32, offset_y: f32, blur_radius: f32, color: Color) -> Self {
        self.with_shader_effect(ShaderEffect::shadow(offset_x, offset_y, blur_radius, color))
    }
}

/// シェーダーエフェクトの使用例を作成する関数
pub fn create_shader_effect_examples() -> Vec<Element> {
    use crate::dsl::{Container, Text, Style};
    
    let mut examples = Vec::new();
    
    // 1. 線形グラデーションの例
    let linear_gradient_example = Container::new()
        .with_style(
            Style::new()
                .width(200.0)
                .height(100.0)
                .margin(10.0)
                .border_radius(8.0)
        )
        .with_shader_effect(ShaderEffect::linear_gradient(
            vec![
                (0.0, Color::rgba(0.2, 0.4, 0.8, 1.0)),
                (0.5, Color::rgba(0.4, 0.8, 0.9, 1.0)),
                (1.0, Color::rgba(0.1, 0.6, 0.9, 1.0)),
            ],
            GradientDirection::LeftToRight
        ))
        .with_child(
            Text::new("線形グラデーション")
                .with_style(
                    Style::new()
                        .color(Color::rgb(1.0, 1.0, 1.0))
                        .font_size(16.0)
                        .padding(10.0)
                )
        )
        .into();
    
    examples.push(linear_gradient_example);
    
    // 2. 放射状グラデーションの例
    let radial_gradient_example = Container::new()
        .with_style(
            Style::new()
                .width(200.0)
                .height(100.0)
                .margin(10.0)
                .border_radius(8.0)
        )
        .with_shader_effect(ShaderEffect::radial_gradient(
            vec![
                (0.0, Color::rgba(1.0, 0.8, 0.2, 1.0)),
                (0.7, Color::rgba(1.0, 0.4, 0.1, 1.0)),
                (1.0, Color::rgba(0.8, 0.2, 0.1, 1.0)),
            ],
            (0.5, 0.5), // 中心
            0.5 // 半径
        ))
        .with_child(
            Text::new("放射状グラデーション")
                .with_style(
                    Style::new()
                        .color(Color::rgb(1.0, 1.0, 1.0))
                        .font_size(16.0)
                        .padding(10.0)
                )
        )
        .into();
    
    examples.push(radial_gradient_example);
    
    // 3. ぼかしエフェクトの例
    let blur_example = Container::new()
        .with_style(
            Style::new()
                .width(200.0)
                .height(100.0)
                .margin(10.0)
                .border_radius(8.0)
                .background_color(Color::rgba(0.9, 0.9, 0.9, 1.0))
        )
        .with_child(
            Text::new("ぼかしエフェクト")
                .with_style(
                    Style::new()
                        .color(Color::rgb(0.2, 0.2, 0.2))
                        .font_size(16.0)
                        .padding(10.0)
                )
                .with_shader_effect(ShaderEffect::blur(3.0, BlurType::Gaussian))
        )
        .into();
    
    examples.push(blur_example);
    
    // 4. 影エフェクトの例
    let shadow_example = Container::new()
        .with_style(
            Style::new()
                .width(200.0)
                .height(100.0)
                .margin(20.0)
                .border_radius(8.0)
                .background_color(Color::rgba(1.0, 1.0, 1.0, 1.0))
        )
        .with_shader_effect(ShaderEffect::shadow(
            4.0, // X オフセット
            4.0, // Y オフセット
            10.0, // ぼかし半径
            Color::rgba(0.0, 0.0, 0.0, 0.3) // 影の色
        ))
        .with_child(
            Text::new("影エフェクト")
                .with_style(
                    Style::new()
                        .color(Color::rgb(0.2, 0.2, 0.2))
                        .font_size(16.0)
                        .padding(10.0)
                )
        )
        .into();
    
    examples.push(shadow_example);
    
    // 5. 色調整エフェクトの例
    let mut color_adjust = ColorAdjustOptions::default();
    color_adjust.saturation = 0.2; // 彩度を下げる
    color_adjust.brightness = 1.2; // 明るさを上げる
    
    let color_adjust_example = Container::new()
        .with_style(
            Style::new()
                .width(200.0)
                .height(100.0)
                .margin(10.0)
                .border_radius(8.0)
                .background_color(Color::rgba(0.8, 0.6, 0.2, 1.0))
        )
        .with_shader_effect(ShaderEffect {
            effect_type: ShaderEffectType::ColorAdjust,
            color_adjust_options: Some(color_adjust),
            ..Default::default()
        })
        .with_child(
            Text::new("色調整エフェクト")
                .with_style(
                    Style::new()
                        .color(Color::rgb(1.0, 1.0, 1.0))
                        .font_size(16.0)
                        .padding(10.0)
                )
        )
        .into();
    
    examples.push(color_adjust_example);
    
    examples
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsl::{Container, Text};
    use crate::styling::Style;

    // ... existing test code
} 