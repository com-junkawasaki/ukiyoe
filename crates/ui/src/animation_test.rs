use crate::animation::{Animation, AnimationProperty, AnimationState, EasingFunction, Transition, TransitionType, SlideDirection};
use std::time::{Duration, Instant};
use crate::dsl::Color;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animation::AnimationManager;

    #[test]
    fn test_easing_functions() {
        // イージング関数が期待通りの値を返すことを確認
        let easing_functions = vec![
            EasingFunction::Linear,
            EasingFunction::EaseIn,
            EasingFunction::EaseOut,
            EasingFunction::EaseInOut,
            EasingFunction::ExponentialEaseIn,
            EasingFunction::ExponentialEaseOut,
            EasingFunction::Bounce,
            EasingFunction::Elastic,
        ];

        for easing in easing_functions {
            // t = 0.0 のとき、値は 0.0 であるべき
            assert_eq!(easing.apply(0.0), 0.0);
            
            // t = 1.0 のとき、値は 1.0 であるべき
            assert_eq!(easing.apply(1.0), 1.0);
            
            // t = 0.5 のとき、値は 0.0 から 1.0 の間であるべき
            let mid_value = easing.apply(0.5);
            assert!(mid_value >= 0.0 && mid_value <= 1.0);
        }
        
        // 範囲外の値はクランプされることを確認
        assert_eq!(EasingFunction::Linear.apply(-0.5), 0.0);
        assert_eq!(EasingFunction::Linear.apply(1.5), 1.0);
    }

    #[test]
    fn test_animation_creation() {
        // アニメーションが正しく作成されることを確認
        let animation = Animation::new()
            .with_property(AnimationProperty::Opacity(0.0, 1.0))
            .with_duration(500)
            .with_easing(EasingFunction::EaseInOut)
            .with_repeat(true)
            .with_repeat_count(3)
            .with_alternate(true)
            .with_delay(100);

        assert_eq!(animation.properties.len(), 1);
        assert_eq!(animation.duration, 500);
        assert_eq!(animation.easing, EasingFunction::EaseInOut);
        assert!(animation.repeat);
        assert_eq!(animation.repeat_count, Some(3));
        assert!(animation.alternate);
        assert_eq!(animation.delay, 100);
    }

    #[test]
    fn test_animation_state_update() {
        // アニメーション状態が正しく更新されることを確認
        let animation = Animation::new()
            .with_property(AnimationProperty::Opacity(0.0, 1.0))
            .with_duration(1000)
            .with_easing(EasingFunction::Linear);

        let mut state = AnimationState::new(animation);
        state.start();

        // 50%進行時
        let _ = state.update(500);
        
        let opacity_property = AnimationProperty::Opacity(0.0, 1.0);
        let opacity_value = state.get_value(&opacity_property);
        
        // 線形補間なので、50%時点では値も50%
        assert!((opacity_value - 0.5).abs() < 0.001);
        
        // 完了時
        let completed = state.update(500);
        assert!(completed);
        assert!(!state.running);
    }

    #[test]
    fn test_animation_state_repeat() {
        // アニメーションの繰り返しが正しく動作することを確認
        let animation = Animation::new()
            .with_property(AnimationProperty::Opacity(0.0, 1.0))
            .with_duration(1000)
            .with_easing(EasingFunction::Linear)
            .with_repeat(true)
            .with_repeat_count(2);

        let mut state = AnimationState::new(animation);
        state.start();

        // 1回目の完了
        let completed = state.update(1000);
        assert!(!completed);
        assert!(state.running);
        assert_eq!(state.current_iteration, 1);

        // 2回目の完了
        let completed = state.update(1000);
        assert!(completed);
        assert!(!state.running);
        assert_eq!(state.current_iteration, 2);
    }

    #[test]
    fn test_animation_state_alternating() {
        // 交互（alternate）アニメーションが正しく動作することを確認
        let animation = Animation::new()
            .with_property(AnimationProperty::Opacity(0.0, 1.0))
            .with_duration(1000)
            .with_easing(EasingFunction::Linear)
            .with_repeat(true)
            .with_repeat_count(2)
            .with_alternate(true);

        let mut state = AnimationState::new(animation);
        state.start();

        // 1回目の完了
        let _ = state.update(1000);
        assert!(state.reverse);  // 方向が逆になっているはず

        // 2回目の完了
        let _ = state.update(1000);
        assert!(!state.reverse); // 方向が元に戻っているはず
    }

    #[test]
    fn test_color_animation() {
        // 色アニメーションが正しく動作することを確認
        let color_property = AnimationProperty::Color(
            [1.0, 0.0, 0.0, 1.0],  // 赤
            [0.0, 0.0, 1.0, 1.0]   // 青
        );

        let animation = Animation::new()
            .with_property(color_property.clone())
            .with_duration(1000)
            .with_easing(EasingFunction::Linear);

        let mut state = AnimationState::new(animation);
        state.start();

        // 50%時点では紫色（赤と青の中間）になるはず
        let _ = state.update(500);
        
        if let Some(color) = state.get_color_value(&color_property) {
            assert!((color[0] - 0.5).abs() < 0.001);  // R: 0.5
            assert!((color[1] - 0.0).abs() < 0.001);  // G: 0.0
            assert!((color[2] - 0.5).abs() < 0.001);  // B: 0.5
            assert!((color[3] - 1.0).abs() < 0.001);  // A: 1.0
        } else {
            panic!("Color value should be available");
        }
    }

    #[test]
    fn test_transition_to_animation() {
        // トランジションからアニメーションへの変換が正しく行われることを確認
        let transition = Transition::new(TransitionType::Slide(SlideDirection::FromLeft))
            .with_duration(500)
            .with_easing(EasingFunction::EaseOut);

        let animation = transition.to_animation();

        assert_eq!(animation.duration, 500);
        assert_eq!(animation.easing, EasingFunction::EaseOut);
        
        // スライドアニメーションの場合、X位置のプロパティが含まれているはず
        assert_eq!(animation.properties.len(), 1);
        match &animation.properties[0] {
            AnimationProperty::PositionX(from, to) => {
                assert_eq!(*from, -100.0);
                assert_eq!(*to, 0.0);
            },
            _ => panic!("Expected PositionX property"),
        }
    }
    
    #[test]
    fn test_animation_manager() {
        let mut manager = AnimationManager::new();
        
        // アニメーションの追加
        let fade_animation = Animation::new()
            .with_property(AnimationProperty::Opacity(0.0, 1.0))
            .with_duration(500)
            .with_easing(EasingFunction::Linear);
        
        let scale_animation = Animation::new()
            .with_property(AnimationProperty::ScaleX(1.0, 2.0))
            .with_duration(1000)
            .with_easing(EasingFunction::EaseOut);
        
        manager.add_animation("fade", fade_animation);
        manager.add_animation("scale", scale_animation);
        
        // アニメーションの取得確認
        assert!(manager.get_animation("fade").is_some());
        assert!(manager.get_animation("scale").is_some());
        assert!(manager.get_animation("non-existent").is_none());
        
        // アニメーションの開始
        assert!(manager.start_animation("fade"));
        assert!(!manager.start_animation("non-existent"));
        
        // アニメーションの更新
        let elapsed_ms = 100;
        let completed = manager.update(elapsed_ms);
        assert_eq!(completed.len(), 0); // まだ完了していない
        
        // 特定のアニメーションを停止
        assert!(manager.stop_animation("fade"));
        
        // アニメーションのクリーンアップ
        manager.cleanup();
        assert!(manager.get_animation("fade").is_none()); // 停止したアニメーションは削除される
    }

    #[test]
    fn test_keyframe_animation() {
        // キーフレームアニメーションが正しく動作することを確認
        let keyframe_animation = KeyframeAnimation::new()
            .with_keyframe(Keyframe::new(0.0).with_property("opacity", 0.0))
            .with_keyframe(Keyframe::new(0.5).with_property("opacity", 0.8).with_easing(EasingFunction::EaseOut))
            .with_keyframe(Keyframe::new(1.0).with_property("opacity", 1.0).with_easing(EasingFunction::Linear))
            .with_duration(1000)
            .with_default_easing(EasingFunction::Linear);
        
        let mut state = KeyframeAnimationState::new(keyframe_animation);
        state.start();
        
        // 25%時点 (0.0と0.5の間、25%地点)
        let _ = state.update(250);
        let opacity = state.get_property_value("opacity").unwrap();
        // linear interpolation between 0.0 and 0.8 at 50% = 0.4
        assert!((opacity - 0.4).abs() < 0.001);
        
        // 50%時点
        let _ = state.update(250);
        let opacity = state.get_property_value("opacity").unwrap();
        assert!((opacity - 0.8).abs() < 0.001);
        
        // 75%時点 (0.5と1.0の間、50%地点)
        let _ = state.update(250);
        let opacity = state.get_property_value("opacity").unwrap();
        // linear interpolation between 0.8 and 1.0 at 50% = 0.9
        assert!((opacity - 0.9).abs() < 0.001);
        
        // 完了
        let completed = state.update(250);
        assert!(completed);
        assert!(!state.running);
        
        let opacity = state.get_property_value("opacity").unwrap();
        assert!((opacity - 1.0).abs() < 0.001);
    }

    #[test]
    fn test_keyframe_color_animation() {
        // キーフレームカラーアニメーションが正しく動作することを確認
        let color1 = [1.0, 0.0, 0.0, 1.0]; // 赤
        let color2 = [0.0, 0.0, 1.0, 1.0]; // 青
        
        let keyframe_animation = KeyframeAnimation::new()
            .with_keyframe(Keyframe::new(0.0).with_color_property("background", color1))
            .with_keyframe(Keyframe::new(1.0).with_color_property("background", color2))
            .with_duration(1000)
            .with_default_easing(EasingFunction::Linear);
        
        let mut state = KeyframeAnimationState::new(keyframe_animation);
        state.start();
        
        // 50%時点
        let _ = state.update(500);
        let color = state.get_color_property_value("background").unwrap();
        
        // 線形補間なので、50%時点では値も50%
        assert!((color[0] - 0.5).abs() < 0.001);  // R: 0.5
        assert!((color[1] - 0.0).abs() < 0.001);  // G: 0.0
        assert!((color[2] - 0.5).abs() < 0.001);  // B: 0.5
        assert!((color[3] - 1.0).abs() < 0.001);  // A: 1.0
    }

    #[test]
    fn test_keyframe_animation_presets() {
        // アニメーションプリセットが正しく生成されることを確認
        let presets = vec![
            KeyframePreset::Bounce,
            KeyframePreset::Pulse,
            KeyframePreset::Shake,
            KeyframePreset::HeartBeat,
            KeyframePreset::FadeIn,
            KeyframePreset::FadeOut,
        ];
        
        for preset in presets {
            let animation = KeyframeAnimation::from_preset(preset);
            
            // 全てのプリセットは少なくとも2つのキーフレームを持つ
            assert!(animation.keyframes.len() >= 2);
            
            // 最初のキーフレームはoffset=0.0、最後のキーフレームはoffset=1.0であること
            assert_eq!(animation.keyframes.first().unwrap().offset, 0.0);
            assert_eq!(animation.keyframes.last().unwrap().offset, 1.0);
            
            // アニメーションの持続時間は正の値であること
            assert!(animation.duration > 0);
        }
    }

    #[test]
    fn test_enhanced_animation_manager() {
        let mut manager = EnhancedAnimationManager::new();
        
        // 標準アニメーションの追加
        let fade_animation = Animation::new()
            .with_property(AnimationProperty::Opacity(0.0, 1.0))
            .with_duration(500);
        
        // キーフレームアニメーションの追加
        let keyframe_animation = KeyframeAnimation::new()
            .with_keyframe(Keyframe::new(0.0).with_property("scale", 1.0))
            .with_keyframe(Keyframe::new(1.0).with_property("scale", 2.0))
            .with_duration(500);
        
        manager.add_animation("fade", fade_animation);
        manager.add_keyframe_animation("scale", keyframe_animation);
        
        // アニメーションの取得
        assert!(manager.get_animation("fade").is_some());
        assert!(manager.get_keyframe_animation("scale").is_some());
        
        // アニメーションの開始
        assert!(manager.start_animation("fade"));
        assert!(manager.start_keyframe_animation("scale"));
        
        // アニメーションの更新
        let (completed_standard, completed_keyframe) = manager.update(250);
        assert!(completed_standard.is_empty());
        assert!(completed_keyframe.is_empty());
        
        // アニメーションの完了
        let (completed_standard, completed_keyframe) = manager.update(300);
        assert_eq!(completed_standard.len(), 1);
        assert_eq!(completed_standard[0], "fade");
        assert_eq!(completed_keyframe.len(), 1);
        assert_eq!(completed_keyframe[0], "scale");
        
        // クリーンアップ
        manager.cleanup();
        assert!(manager.get_animation("fade").is_some()); // アニメーション定義は残る
        assert!(manager.get_keyframe_animation("scale").is_some()); // アニメーション定義は残る
    }
} 