use crate::animation::{Animation, AnimationProperty, EasingFunction, Transition, TransitionType};
use crate::components::Button;
use crate::dsl::{Attribute, Element, Event};
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// アニメーションボタンコンポーネントの設定オプション
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnimatedButtonOptions {
    /// ボタンのラベル
    pub label: String,
    /// ホバー時のスケール値 (デフォルト: 1.05)
    pub hover_scale: Option<f32>,
    /// クリック時のスケール値 (デフォルト: 0.95)
    pub click_scale: Option<f32>,
    /// アニメーション時間（ミリ秒）(デフォルト: 150)
    pub animation_duration: Option<u32>,
    /// ホバー時のアニメーションイージング (デフォルト: EaseOut)
    pub hover_easing: Option<EasingFunction>,
    /// クリック時のアニメーションイージング (デフォルト: Bounce)
    pub click_easing: Option<EasingFunction>,
}

impl Default for AnimatedButtonOptions {
    fn default() -> Self {
        Self {
            label: "Button".to_string(),
            hover_scale: Some(1.05),
            click_scale: Some(0.95),
            animation_duration: Some(150),
            hover_easing: Some(EasingFunction::EaseOut),
            click_easing: Some(EasingFunction::Bounce),
        }
    }
}

/// アニメーション付きボタンコンポーネント
pub struct AnimatedButton;

impl AnimatedButton {
    /// 新しいアニメーションボタンを作成
    pub fn new(options: AnimatedButtonOptions) -> Element {
        // デフォルト値を適用
        let hover_scale = options.hover_scale.unwrap_or(1.05);
        let click_scale = options.click_scale.unwrap_or(0.95);
        let animation_duration = options.animation_duration.unwrap_or(150);
        let hover_easing = options.hover_easing.unwrap_or(EasingFunction::EaseOut);
        let click_easing = options.click_easing.unwrap_or(EasingFunction::Bounce);

        // マウスオーバー時のアニメーション
        let hover_animation = Animation::new()
            .with_property(AnimationProperty::ScaleX(1.0, hover_scale))
            .with_property(AnimationProperty::ScaleY(1.0, hover_scale))
            .with_duration(animation_duration)
            .with_easing(hover_easing);

        // マウスクリック時のアニメーション
        let click_animation = Animation::new()
            .with_property(AnimationProperty::ScaleX(hover_scale, click_scale))
            .with_property(AnimationProperty::ScaleY(hover_scale, click_scale))
            .with_duration(animation_duration / 2)
            .with_easing(click_easing)
            .with_repeat(true)
            .with_repeat_count(1)
            .with_alternate(true);

        // 基本的なボタンを作成し、アニメーション属性を追加
        let mut attributes = vec![
            Attribute::String(
                "animation_hover".to_string(),
                serde_json::to_string(&hover_animation).unwrap(),
            ),
            Attribute::String(
                "animation_click".to_string(),
                serde_json::to_string(&click_animation).unwrap(),
            ),
        ];

        // 標準的なボタンの属性を追加
        attributes.push(Attribute::String("label".to_string(), options.label));

        // ホバーとクリックイベントを追加
        let events = vec![
            Event::MouseOver("startAnimation('hover')".to_string()),
            Event::MouseOut("resetAnimation('hover')".to_string()),
            Event::MouseDown("startAnimation('click')".to_string()),
            Event::MouseUp("resetAnimation('click')".to_string()),
        ];

        Element::Button {
            attributes,
            events,
            children: Vec::new(),
        }
    }

    /// プリセットアニメーションを持つボタンを作成する便利なメソッド
    pub fn with_preset(label: &str, preset: AnimationPreset) -> Element {
        match preset {
            AnimationPreset::Subtle => {
                let options = AnimatedButtonOptions {
                    label: label.to_string(),
                    hover_scale: Some(1.03),
                    click_scale: Some(0.97),
                    animation_duration: Some(120),
                    hover_easing: Some(EasingFunction::EaseOut),
                    click_easing: Some(EasingFunction::EaseOut),
                    ..Default::default()
                };
                Self::new(options)
            }
            AnimationPreset::Bounce => {
                let options = AnimatedButtonOptions {
                    label: label.to_string(),
                    hover_scale: Some(1.07),
                    click_scale: Some(0.93),
                    animation_duration: Some(200),
                    hover_easing: Some(EasingFunction::EaseInOut),
                    click_easing: Some(EasingFunction::Bounce),
                    ..Default::default()
                };
                Self::new(options)
            }
            AnimationPreset::Elastic => {
                let options = AnimatedButtonOptions {
                    label: label.to_string(),
                    hover_scale: Some(1.08),
                    click_scale: Some(0.9),
                    animation_duration: Some(300),
                    hover_easing: Some(EasingFunction::EaseOut),
                    click_easing: Some(EasingFunction::Elastic),
                    ..Default::default()
                };
                Self::new(options)
            }
        }
    }
}

/// アニメーションプリセット
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AnimationPreset {
    /// 微妙なアニメーション効果
    Subtle,
    /// バウンス効果
    Bounce,
    /// 弾性効果
    Elastic,
}
