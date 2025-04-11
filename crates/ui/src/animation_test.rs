use crate::animation::{Animation, AnimationProperty, AnimationState, EasingFunction, Transition, TransitionType, SlideDirection};
use std::time::Instant;
use crate::dsl::Color;

#[cfg(test)]
mod animation_tests {
    use super::*;

    #[test]
    fn test_easing_functions() {
        // イージング関数が期待通りの値を返すことを確認
        let easing_functions = vec![
            EasingFunction::Linear,
            EasingFunction::EaseIn,
            EasingFunction::EaseOut,
            EasingFunction::EaseInOut,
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
            .with_easing(EasingFunction::EaseOut)
            .with_delay(100);

        let animation = transition.to_animation();

        assert_eq!(animation.duration, 500);
        assert_eq!(animation.easing, EasingFunction::EaseOut);
        assert_eq!(animation.delay, 100);
        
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
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};
    use crate::animation::{
        Animation, AnimationProperty, AnimationValue, 
        EasingFunction, AnimationManager, TransitionType, 
        Transition, SlideDirection
    };
    use crate::dsl::Color;

    #[test]
    fn test_easing_functions() {
        // Linear イージング関数は入力値をそのまま返す
        assert_eq!(EasingFunction::Linear.apply(0.5), 0.5);
        
        // EaseInは加速する（前半が遅い）
        let ease_in_value = EasingFunction::EaseIn.apply(0.5);
        assert!(ease_in_value < 0.5);
        
        // EaseOutは減速する（後半が遅い）
        let ease_out_value = EasingFunction::EaseOut.apply(0.5);
        assert!(ease_out_value > 0.5);
        
        // 境界値のテスト
        assert_eq!(EasingFunction::Linear.apply(0.0), 0.0);
        assert_eq!(EasingFunction::Linear.apply(1.0), 1.0);
        
        // 範囲外の値はクランプされることを確認
        assert_eq!(EasingFunction::Linear.apply(-0.5), 0.0);
        assert_eq!(EasingFunction::Linear.apply(1.5), 1.0);
    }
    
    #[test]
    fn test_animation_property_calculation() {
        // 不透明度の変化をテスト
        let opacity_prop = AnimationProperty::Opacity(0.0, 1.0);
        match opacity_prop.calculate(0.5) {
            AnimationValue::Opacity(value) => assert_eq!(value, 0.5),
            _ => panic!("Expected Opacity animation value"),
        }
        
        // 位置の変化をテスト
        let position_prop = AnimationProperty::Position(0.0, 0.0, 100.0, 200.0);
        match position_prop.calculate(0.5) {
            AnimationValue::Position(x, y) => {
                assert_eq!(x, 50.0);
                assert_eq!(y, 100.0);
            },
            _ => panic!("Expected Position animation value"),
        }
        
        // 色の変化をテスト
        let start_color = Color { r: 0, g: 0, b: 0, a: 0.0 };
        let end_color = Color { r: 255, g: 255, b: 255, a: 1.0 };
        let color_prop = AnimationProperty::Color(start_color, end_color);
        
        match color_prop.calculate(0.5) {
            AnimationValue::Color(color) => {
                assert_eq!(color.r, 127);
                assert_eq!(color.g, 127);
                assert_eq!(color.b, 127);
                assert_eq!(color.a, 0.5);
            },
            _ => panic!("Expected Color animation value"),
        }
    }
    
    #[test]
    fn test_animation_lifecycle() {
        let property = AnimationProperty::Opacity(0.0, 1.0);
        let duration = Duration::from_millis(1000);
        
        let mut animation = Animation::new(
            "test-animation", 
            property, 
            duration,
            EasingFunction::Linear
        );
        
        // 初期状態のチェック
        assert!(!animation.state.is_running);
        assert!(!animation.state.is_finished);
        assert_eq!(animation.state.progress, 0.0);
        
        // アニメーション開始
        animation.start();
        assert!(animation.state.is_running);
        assert!(!animation.state.is_finished);
        
        let start = Instant::now();
        
        // アニメーション更新（0%）
        if let Some(AnimationValue::Opacity(value)) = animation.update(start) {
            assert_eq!(value, 0.0);
        } else {
            panic!("Expected opacity animation value");
        }
        
        // アニメーション更新（50%）
        let half_time = start + Duration::from_millis(500);
        if let Some(AnimationValue::Opacity(value)) = animation.update(half_time) {
            assert!((value - 0.5).abs() < 0.01); // 誤差を許容
        } else {
            panic!("Expected opacity animation value");
        }
        
        // アニメーション更新（100%）
        let end_time = start + Duration::from_millis(1000);
        if let Some(AnimationValue::Opacity(value)) = animation.update(end_time) {
            assert_eq!(value, 1.0);
        } else {
            panic!("Expected opacity animation value");
        }
        
        // アニメーション終了確認
        assert!(animation.state.is_finished);
        assert!(!animation.state.is_running);
        
        // アニメーション停止後は値を返さない
        let after_end = start + Duration::from_millis(1500);
        assert!(animation.update(after_end).is_none());
    }
    
    #[test]
    fn test_animation_with_repeat() {
        let property = AnimationProperty::Scale(1.0, 2.0);
        let duration = Duration::from_millis(1000);
        
        let mut animation = Animation::new(
            "repeat-animation", 
            property, 
            duration,
            EasingFunction::Linear
        ).with_repeat(Some(2)); // 2回繰り返し
        
        animation.start();
        let start = Instant::now();
        
        // 1回目の終了直前
        let near_end_first = start + Duration::from_millis(999);
        if let Some(AnimationValue::Scale(value)) = animation.update(near_end_first) {
            assert!(value < 2.0 && value > 1.9);
            assert_eq!(animation.state.iteration, 0);
        }
        
        // 1回目の終了
        let end_first = start + Duration::from_millis(1000);
        if let Some(AnimationValue::Scale(value)) = animation.update(end_first) {
            assert_eq!(value, 2.0);
            assert_eq!(animation.state.iteration, 1);
        }
        
        // 2回目の途中
        let mid_second = start + Duration::from_millis(1500);
        if let Some(AnimationValue::Scale(value)) = animation.update(mid_second) {
            assert_eq!(value, 1.5);
            assert_eq!(animation.state.iteration, 1);
        }
        
        // 2回目の終了
        let end_second = start + Duration::from_millis(2000);
        if let Some(AnimationValue::Scale(value)) = animation.update(end_second) {
            assert_eq!(value, 2.0);
        }
        
        // 2回の繰り返し後は終了している
        assert!(animation.state.is_finished);
        assert!(!animation.state.is_running);
    }
    
    #[test]
    fn test_animation_with_delay() {
        let property = AnimationProperty::Rotation(0.0, 360.0);
        let duration = Duration::from_millis(1000);
        let delay = Duration::from_millis(500);
        
        let mut animation = Animation::new(
            "delayed-animation", 
            property, 
            duration,
            EasingFunction::Linear
        ).with_delay(delay);
        
        animation.start();
        let start = Instant::now();
        
        // 遅延時間中は値を返さない
        let during_delay = start + Duration::from_millis(250);
        assert!(animation.update(during_delay).is_none());
        
        // 遅延終了後の開始時点
        let after_delay = start + Duration::from_millis(500);
        if let Some(AnimationValue::Rotation(value)) = animation.update(after_delay) {
            assert_eq!(value, 0.0);
        }
        
        // 遅延+半分の時間経過
        let half_time = start + Duration::from_millis(1000);
        if let Some(AnimationValue::Rotation(value)) = animation.update(half_time) {
            assert!(value > 179.0 && value < 181.0); // 約180度
        }
        
        // 遅延+全時間経過
        let end_time = start + Duration::from_millis(1500);
        if let Some(AnimationValue::Rotation(value)) = animation.update(end_time) {
            assert_eq!(value, 360.0);
        }
    }
    
    #[test]
    fn test_animation_alternate() {
        let property = AnimationProperty::Position(0.0, 0.0, 100.0, 100.0);
        let duration = Duration::from_millis(1000);
        
        let mut animation = Animation::new(
            "alternate-animation", 
            property, 
            duration,
            EasingFunction::Linear
        )
        .with_repeat(Some(2))
        .with_alternate(true);
        
        animation.start();
        let start = Instant::now();
        
        // 1回目の終了（正方向）
        let end_first = start + Duration::from_millis(1000);
        if let Some(AnimationValue::Position(x, y)) = animation.update(end_first) {
            assert_eq!(x, 100.0);
            assert_eq!(y, 100.0);
            assert!(animation.state.direction_forward);
        }
        
        // 2回目の途中（逆方向）
        let mid_second = start + Duration::from_millis(1500);
        if let Some(AnimationValue::Position(x, y)) = animation.update(mid_second) {
            assert_eq!(x, 50.0);
            assert_eq!(y, 50.0);
            assert!(!animation.state.direction_forward);
        }
        
        // 2回目の終了（逆方向）
        let end_second = start + Duration::from_millis(2000);
        if let Some(AnimationValue::Position(x, y)) = animation.update(end_second) {
            assert_eq!(x, 0.0);
            assert_eq!(y, 0.0);
        }
    }
    
    #[test]
    fn test_transition() {
        // フェードトランジション
        let fade_transition = Transition::new(
            TransitionType::Fade, 
            Duration::from_millis(500),
            EasingFunction::EaseInOut
        );
        
        let fade_animation = fade_transition.to_animation("fade", 0.0, 1.0);
        assert_eq!(fade_animation.duration, Duration::from_millis(500));
        
        // スライドトランジション
        let slide_transition = Transition::new(
            TransitionType::Slide(SlideDirection::FromLeft), 
            Duration::from_millis(300),
            EasingFunction::EaseOut
        );
        
        let slide_animation = slide_transition.to_animation("slide", 0.0, 0.0);
        assert_eq!(slide_animation.duration, Duration::from_millis(300));
    }
    
    #[test]
    fn test_animation_manager() {
        let mut manager = AnimationManager::new();
        
        // アニメーションの追加
        let fade_animation = Animation::new(
            "fade",
            AnimationProperty::Opacity(0.0, 1.0),
            Duration::from_millis(500),
            EasingFunction::Linear
        );
        
        let scale_animation = Animation::new(
            "scale",
            AnimationProperty::Scale(1.0, 2.0),
            Duration::from_millis(1000),
            EasingFunction::EaseOut
        );
        
        manager.add_animation(fade_animation);
        manager.add_animation(scale_animation);
        
        // アニメーションの取得確認
        assert!(manager.get_animation("fade").is_some());
        assert!(manager.get_animation("scale").is_some());
        assert!(manager.get_animation("non-existent").is_none());
        
        // アニメーションの開始
        assert!(manager.start_animation("fade"));
        assert!(!manager.start_animation("non-existent"));
        
        // アニメーションの更新
        let now = Instant::now();
        let results = manager.update_animations(now);
        assert_eq!(results.len(), 1); // faseのみ実行中
        
        // 全てのアニメーションを開始
        assert!(manager.start_animation("scale"));
        let results = manager.update_animations(now);
        assert_eq!(results.len(), 2); // fade, scale共に実行中
        
        // 特定のアニメーションを停止
        assert!(manager.stop_animation("fade"));
        let results = manager.update_animations(now);
        assert_eq!(results.len(), 1); // scaleのみ実行中
        
        // 全てのアニメーションを停止
        manager.stop_all_animations();
        let results = manager.update_animations(now);
        assert_eq!(results.len(), 0); // 全て停止
        
        // アニメーションのクリア
        manager.clear_animations();
        assert!(manager.get_animation("scale").is_none());
    }
} 