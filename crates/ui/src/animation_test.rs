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
    fn test_extended_easing_functions() {
        // 新しく追加された拡張イージング関数をテスト
        let extended_easing_functions = vec![
            // Sine family
            EasingFunction::SineEaseIn,
            EasingFunction::SineEaseOut,
            EasingFunction::SineEaseInOut,
            // Quad family
            EasingFunction::QuadEaseIn,
            EasingFunction::QuadEaseOut,
            EasingFunction::QuadEaseInOut,
            // Cubic family
            EasingFunction::CubicEaseIn,
            EasingFunction::CubicEaseOut,
            EasingFunction::CubicEaseInOut,
            // Quart family
            EasingFunction::QuartEaseIn,
            EasingFunction::QuartEaseOut,
            EasingFunction::QuartEaseInOut,
            // Quint family
            EasingFunction::QuintEaseIn,
            EasingFunction::QuintEaseOut,
            EasingFunction::QuintEaseInOut,
            // Back family
            EasingFunction::BackEaseIn,
            EasingFunction::BackEaseOut,
            EasingFunction::BackEaseInOut,
            // Elastic family
            EasingFunction::ElasticEaseIn,
            EasingFunction::ElasticEaseOut,
            EasingFunction::ElasticEaseInOut,
            // Bounce family
            EasingFunction::BounceEaseIn,
            EasingFunction::BounceEaseOut,
            EasingFunction::BounceEaseInOut,
        ];

        for easing in extended_easing_functions {
            // 開始点と終了点のテスト（すべてのイージングは0から1に進む）
            assert!(easing.apply(0.0).abs() < 0.001, 
                   "Easing {:?} should return 0.0 at t=0.0, got {}", easing, easing.apply(0.0));
            assert!((easing.apply(1.0) - 1.0).abs() < 0.001, 
                   "Easing {:?} should return 1.0 at t=1.0, got {}", easing, easing.apply(1.0));
            
            // 中間点のチェック（0.0〜1.0の範囲内）
            for i in 1..10 {
                let t = i as f32 / 10.0;
                let value = easing.apply(t);
                assert!(value >= -0.001 && value <= 1.001, 
                       "Easing {:?} at t={} returned out-of-bounds value: {}", easing, t, value);
            }
        }
        
        // 一部のイージング関数に対する特定の期待値をテスト
        
        // SineEaseIn は開始時にゆっくりと加速
        assert!(EasingFunction::SineEaseIn.apply(0.25) < 0.3);
        
        // BackEaseIn はオーバーシュートを持つ（値が負になることがある）
        assert!(EasingFunction::BackEaseIn.apply(0.1) < 0.1);
        
        // ElasticEaseOut はバウンスを持つ
        assert!(EasingFunction::ElasticEaseOut.apply(0.3) > 0.5);
        
        // BounceEaseOut はバウンス効果を持つ
        assert!(EasingFunction::BounceEaseOut.apply(0.5) != 0.5);
    }

    #[test]
    fn test_easing_sequence() {
        // イージング関数を連鎖させて特定のアニメーション効果を作成する例
        let animation = Animation::new()
            .with_property(AnimationProperty::Opacity(0.0, 1.0))
            .with_duration(1000)
            .with_easing(EasingFunction::ElasticEaseOut);
        
        let mut state = AnimationState::new(animation);
        state.start();
        
        // アニメーション進行状況を記録
        let mut opacity_values = Vec::new();
        let total_steps = 10;
        
        for i in 0..=total_steps {
            let time_ms = (i as u32) * (1000 / total_steps);
            state.current_time = time_ms;
            
            let opacity_property = AnimationProperty::Opacity(0.0, 1.0);
            let opacity_value = state.get_value(&opacity_property);
            opacity_values.push(opacity_value);
        }
        
        // Elastic イージングはオーバーシュートするため、単調増加ではないはず
        let mut increasing = true;
        for i in 1..opacity_values.len() {
            if opacity_values[i] < opacity_values[i-1] {
                increasing = false;
                break;
            }
        }
        
        assert!(!increasing, "ElasticEaseOut should not be monotonically increasing");
        
        // 最終値は1.0に近いはず
        assert!((opacity_values[total_steps] - 1.0).abs() < 0.001);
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

    #[test]
    fn test_animation_sequence() {
        // アニメーションシーケンスが正しく動作することを確認
        
        // 最初のアニメーション: 不透明度 0.0 -> 1.0, 500ms
        let animation1 = Animation::new()
            .with_property(AnimationProperty::Opacity(0.0, 1.0))
            .with_duration(500)
            .with_easing(EasingFunction::Linear);
        
        // 2番目のアニメーション: スケール 1.0 -> 2.0, 500ms
        let animation2 = Animation::new()
            .with_property(AnimationProperty::ScaleX(1.0, 2.0))
            .with_duration(500)
            .with_easing(EasingFunction::EaseOut);
        
        // 3番目のアニメーション: 回転 0.0 -> 90.0, 500ms
        let animation3 = Animation::new()
            .with_property(AnimationProperty::Rotation(0.0, 90.0))
            .with_duration(500)
            .with_easing(EasingFunction::EaseIn);
        
        // アニメーションシーケンスの作成
        let sequence = AnimationSequence::new()
            .add_animation(animation1)
            .add_animation(animation2)
            .add_animation(animation3);
        
        let mut sequence_state = AnimationSequenceState::new(sequence);
        
        // シーケンスの開始
        sequence_state.start();
        
        // 最初のアニメーションが実行中であることを確認
        assert_eq!(sequence_state.sequence.current_index, 0);
        assert!(!sequence_state.completed);
        
        // 最初のアニメーションを250ms進める (50%)
        let completed = sequence_state.update(250);
        assert!(!completed);
        assert_eq!(sequence_state.sequence.current_index, 0);
        
        // 不透明度プロパティが50%になっているか確認
        let opacity = sequence_state.get_value(&AnimationProperty::Opacity(0.0, 1.0));
        assert!((opacity - 0.5).abs() < 0.001);
        
        // 最初のアニメーションを完了
        let completed = sequence_state.update(250);
        assert!(!completed); // シーケンス全体はまだ完了していない
        assert_eq!(sequence_state.sequence.current_index, 1); // 2番目のアニメーションに進んでいる
        
        // 2番目のアニメーションを250ms進める (50%)
        let completed = sequence_state.update(250);
        assert!(!completed);
        
        // スケールプロパティを確認
        let scale = sequence_state.get_value(&AnimationProperty::ScaleX(1.0, 2.0));
        // EaseOutなので50%時点では50%以上進んでいるはず
        assert!(scale > 1.5);
        
        // 2番目のアニメーションを完了
        let completed = sequence_state.update(250);
        assert!(!completed);
        assert_eq!(sequence_state.sequence.current_index, 2); // 3番目のアニメーションに進んでいる
        
        // 3番目のアニメーションを完了
        let completed = sequence_state.update(500);
        assert!(completed); // シーケンス全体が完了
        assert!(sequence_state.completed);
    }
    
    #[test]
    fn test_looping_animation_sequence() {
        // ループするアニメーションシーケンスのテスト
        
        // 最初のアニメーション: 不透明度 0.0 -> 1.0, 100ms
        let animation1 = Animation::new()
            .with_property(AnimationProperty::Opacity(0.0, 1.0))
            .with_duration(100);
        
        // 2番目のアニメーション: 不透明度 1.0 -> 0.0, 100ms
        let animation2 = Animation::new()
            .with_property(AnimationProperty::Opacity(1.0, 0.0))
            .with_duration(100);
        
        // ループするアニメーションシーケンスの作成
        let sequence = AnimationSequence::new()
            .add_animation(animation1)
            .add_animation(animation2)
            .with_loop(true);
        
        let mut sequence_state = AnimationSequenceState::new(sequence);
        sequence_state.start();
        
        // 1回目のループを完了
        let _ = sequence_state.update(100); // 最初のアニメーション完了
        let _ = sequence_state.update(100); // 2番目のアニメーション完了
        
        // ループしているため、最初のアニメーションに戻っているはず
        assert_eq!(sequence_state.sequence.current_index, 0);
        assert!(!sequence_state.completed);
        
        // 再び最初のアニメーションを50%進める
        let _ = sequence_state.update(50);
        let opacity = sequence_state.get_value(&AnimationProperty::Opacity(0.0, 1.0));
        assert!((opacity - 0.5).abs() < 0.001);
    }
    
    #[test]
    fn test_sequence_animation_manager() {
        // シーケンスアニメーションマネージャーのテスト
        
        // サンプルアニメーション作成
        let fade_in = Animation::new()
            .with_property(AnimationProperty::Opacity(0.0, 1.0))
            .with_duration(100);
        
        let scale_up = Animation::new()
            .with_property(AnimationProperty::ScaleX(1.0, 2.0))
            .with_duration(100);
        
        // シーケンスの作成
        let sequence1 = AnimationSequence::new()
            .add_animation(fade_in.clone())
            .add_animation(scale_up.clone());
        
        let sequence2 = AnimationSequence::new()
            .add_animation(scale_up)
            .add_animation(fade_in);
        
        // マネージャー作成と登録
        let mut manager = SequenceAnimationManager::new();
        manager.add_sequence("fade-scale", sequence1);
        manager.add_sequence("scale-fade", sequence2);
        
        // シーケンス取得テスト
        assert!(manager.get_sequence("fade-scale").is_some());
        assert!(manager.get_sequence("scale-fade").is_some());
        assert!(manager.get_sequence("non-existent").is_none());
        
        // シーケンス開始テスト
        assert!(manager.start_sequence("fade-scale"));
        assert!(!manager.start_sequence("non-existent"));
        
        // アップデートテスト - 1つ目のシーケンスの1つ目のアニメーション完了
        let completed = manager.update(100);
        assert!(completed.is_empty()); // まだ完了していない
        
        // 2つ目のアニメーションも完了
        let completed = manager.update(100);
        assert_eq!(completed.len(), 1);
        assert_eq!(completed[0], "fade-scale");
        
        // クリーンアップテスト
        manager.cleanup();
        // 完了したシーケンスは削除されているはず
        assert!(manager.get_sequence("fade-scale").is_some()); // 定義は残っている
        
        // 2つ目のシーケンスを開始して一時停止
        assert!(manager.start_sequence("scale-fade"));
        assert!(manager.pause_sequence("scale-fade"));
        
        // 一時停止中はアップデートしても状態が変わらない
        let _ = manager.update(100);
        let _ = manager.update(100);
        let completed = manager.update(100);
        assert!(completed.is_empty()); // 一時停止中なので完了しない
        
        // 再開
        assert!(manager.resume_sequence("scale-fade"));
        
        // 完了までアップデート
        let _ = manager.update(100);
        let completed = manager.update(100);
        assert_eq!(completed.len(), 1);
        assert_eq!(completed[0], "scale-fade");
    }
    
    #[test]
    fn test_sequence_progress() {
        // シーケンスの進行度テスト
        
        // 3つのアニメーション（各100ms）でシーケンスを作成
        let animation1 = Animation::new()
            .with_property(AnimationProperty::Opacity(0.0, 1.0))
            .with_duration(100);
        
        let animation2 = Animation::new()
            .with_property(AnimationProperty::ScaleX(1.0, 2.0))
            .with_duration(100);
        
        let animation3 = Animation::new()
            .with_property(AnimationProperty::Rotation(0.0, 90.0))
            .with_duration(100);
        
        let sequence = AnimationSequence::new()
            .add_animation(animation1)
            .add_animation(animation2)
            .add_animation(animation3);
        
        let mut sequence_state = AnimationSequenceState::new(sequence);
        sequence_state.start();
        
        // 開始時の進行度は0
        assert!((sequence_state.get_progress() - 0.0).abs() < 0.001);
        
        // 最初のアニメーションを50%進める
        let _ = sequence_state.update(50);
        // 全体の進行度は約16.7% (0.5 / 3)
        assert!((sequence_state.get_progress() - (1.0/6.0)).abs() < 0.001);
        
        // 最初のアニメーションを完了
        let _ = sequence_state.update(50);
        // 全体の進行度は約33.3% (1 / 3)
        assert!((sequence_state.get_progress() - (1.0/3.0)).abs() < 0.001);
        
        // 2番目のアニメーションを完了
        let _ = sequence_state.update(100);
        // 全体の進行度は約66.7% (2 / 3)
        assert!((sequence_state.get_progress() - (2.0/3.0)).abs() < 0.001);
        
        // 3番目のアニメーションを50%進める
        let _ = sequence_state.update(50);
        // 全体の進行度は約83.3% (2.5 / 3)
        assert!((sequence_state.get_progress() - (2.5/3.0)).abs() < 0.001);
        
        // 3番目のアニメーションを完了
        let _ = sequence_state.update(50);
        // 全体の進行度は100%
        assert!((sequence_state.get_progress() - 1.0).abs() < 0.001);
    }

    #[test]
    fn test_animation_batch() {
        // アニメーションバッチ処理のテスト
        let mut batch = AnimationBatch::new().with_throttle(16); // 60FPS相当
        
        // 複数のアニメーションを追加
        let fade_in = Animation::new()
            .with_property(AnimationProperty::Opacity(0.0, 1.0))
            .with_duration(100);
        
        let scale_up = Animation::new()
            .with_property(AnimationProperty::ScaleX(1.0, 2.0))
            .with_duration(200);
        
        let move_right = Animation::new()
            .with_property(AnimationProperty::PositionX(0.0, 100.0))
            .with_duration(300);
        
        batch.add_animation("fade", fade_in);
        batch.add_animation("scale", scale_up);
        batch.add_animation("move", move_right);
        
        // グループにアニメーションを追加
        batch.add_to_group("intro", "fade");
        batch.add_to_group("intro", "scale");
        batch.add_to_group("movement", "move");
        
        // グループのアニメーションを開始
        assert!(batch.start_group("intro"));
        
        // 個別のアニメーションを開始
        assert!(batch.start_animation("move"));
        
        // 現在の実行中アニメーション数を確認
        let stats = batch.get_performance_stats();
        assert_eq!(stats.active_animations, 0); // まだ更新前
        
        // アニメーションの更新
        let current_time = 0;
        let completed = batch.update_all(current_time, 50);
        assert!(completed.is_empty()); // まだ完了していない
        
        // 更新後の統計を確認
        let stats = batch.get_performance_stats();
        assert_eq!(stats.active_animations, 3);
        
        // 全アニメーションが完了するまで更新
        let completed = batch.update_all(current_time + 100, 50);
        assert_eq!(completed.len(), 0); // まだ完了していない
        
        let completed = batch.update_all(current_time + 200, 50);
        assert_eq!(completed.len(), 1); // "fade" 完了
        
        let completed = batch.update_all(current_time + 300, 100);
        assert_eq!(completed.len(), 1); // "scale" 完了
        
        let completed = batch.update_all(current_time + 400, 100);
        assert_eq!(completed.len(), 1); // "move" 完了
        
        // すべてのアニメーションが完了したことを確認
        let stats = batch.get_performance_stats();
        assert_eq!(stats.active_animations, 0);
        
        // スロットリングのテスト
        batch.start_animation("fade");
        let _ = batch.update_all(current_time + 500, 10);
        
        // スロットリング間隔内の更新はスキップされるはず
        let completed = batch.update_all(current_time + 505, 10); // 5ms経過
        assert!(completed.is_empty());
        
        let stats = batch.get_performance_stats();
        assert_eq!(stats.skipped_updates, 1); // 更新がスキップされた
        
        // クリーンアップのテスト
        batch.cleanup_inactive();
        assert!(batch.get_state("fade").is_some()); // アクティブなアニメーションは残る
        
        // 完了させる
        let _ = batch.update_all(current_time + 600, 100);
        batch.cleanup_inactive();
        
        // 非アクティブなアニメーションは削除される
        assert!(batch.get_state("fade").is_none());
    }

    #[test]
    fn test_animation_priority() {
        // 優先度ベースのアニメーション更新をテスト
        
        // 異なる優先度のアニメーションを作成
        let low_priority = Animation::new()
            .with_property(AnimationProperty::Opacity(0.0, 1.0))
            .with_duration(100)
            .with_priority(AnimationPriority::Low);
            
        let normal_priority = Animation::new()
            .with_property(AnimationProperty::ScaleX(1.0, 2.0))
            .with_duration(100)
            .with_priority(AnimationPriority::Normal);
            
        let critical_priority = Animation::new()
            .with_property(AnimationProperty::PositionX(0.0, 100.0))
            .with_duration(100)
            .with_priority(AnimationPriority::Critical);
        
        // アニメーションバッチを作成
        let mut batch = AnimationBatch::new();
        
        // アニメーションを追加
        batch.add_animation("low", low_priority);
        batch.add_animation("normal", normal_priority);
        batch.add_animation("critical", critical_priority);
        
        // すべてのアニメーションを開始
        batch.start_animation("low");
        batch.start_animation("normal");
        batch.start_animation("critical");
        
        // 通常の負荷では全てのアニメーションが実行される
        batch.set_system_load(0.2);
        let completed = batch.update_with_priority(0, 50);
        assert!(completed.is_empty()); // まだ完了していない
        
        // 統計情報を確認
        let stats = batch.get_performance_stats();
        assert_eq!(stats.active_animations, 3);
        
        // 高負荷状態に設定（Normal以上の優先度のみ実行される）
        batch.set_system_load(0.6);
        let completed = batch.update_with_priority(100, 50);
        
        // normal および critical は更新されるはず
        let low_state = batch.get_state("low").unwrap();
        let normal_state = batch.get_state("normal").unwrap();
        let critical_state = batch.get_state("critical").unwrap();
        
        // Lowは優先度が低いためスキップされ、前の更新時間のままになっている
        assert_eq!(low_state.current_time, 50); // 前回の更新で50msまで進んでいる
        
        // Normal以上の優先度は更新される
        assert_eq!(normal_state.current_time, 100); // 完了
        assert_eq!(critical_state.current_time, 100); // 完了
        
        // 極めて高い負荷（Critical優先度のみ実行される）
        batch.set_system_load(0.95);
        
        // アニメーションをリセットして再開
        batch.reset_animation("low");
        batch.reset_animation("normal");
        batch.reset_animation("critical");
        batch.start_animation("low");
        batch.start_animation("normal");
        batch.start_animation("critical");
        
        let completed = batch.update_with_priority(200, 50);
        
        // Critical以外はスキップされる
        let low_state = batch.get_state("low").unwrap();
        let normal_state = batch.get_state("normal").unwrap();
        let critical_state = batch.get_state("critical").unwrap();
        
        assert_eq!(low_state.current_time, 0); // 更新されていない
        assert_eq!(normal_state.current_time, 0); // 更新されていない
        assert_eq!(critical_state.current_time, 50); // 更新されている
    }
    
    #[test]
    fn test_animation_value_pool() {
        // アニメーション値のキャッシュプールをテスト
        
        // テスト用のアニメーションを作成
        let animation = Animation::new()
            .with_property(AnimationProperty::Opacity(0.0, 1.0))
            .with_duration(100);
        
        // アニメーションバッチとプールを作成
        let mut batch = AnimationBatch::new();
        batch.add_animation("fade", animation);
        batch.start_animation("fade");
        
        // 最初の更新
        batch.update_all(0, 50);
        
        // キャッシュされた値を取得
        let property = AnimationProperty::Opacity(0.0, 1.0);
        let values1 = batch.compute_values_with_pool("fade", &property, 10);
        
        // 値が計算されているか確認
        assert!(values1.is_some());
        let values1 = values1.unwrap();
        assert_eq!(values1.len(), 10);
        
        // 同じパラメータで再度値を取得
        let values2 = batch.compute_values_with_pool("fade", &property, 10);
        
        // 同じインスタンスが返されるはず（キャッシュヒット）
        assert!(values2.is_some());
        let values2_ptr = values2.unwrap().as_ptr() as usize;
        let values1_ptr = values1.as_ptr() as usize;
        
        // ポインタが同じならば同じメモリを参照している
        assert_eq!(values1_ptr, values2_ptr, "キャッシュから同じメモリが返されるべき");
        
        // プールのクリーンアップをテスト
        batch.cleanup_pool(0); // 即座にクリーンアップ
        
        // クリーンアップ後は新しいメモリが割り当てられるはず
        let values3 = batch.compute_values_with_pool("fade", &property, 10);
        assert!(values3.is_some());
        let values3_ptr = values3.unwrap().as_ptr() as usize;
        
        // 新しいメモリが割り当てられているか確認
        assert_ne!(values1_ptr, values3_ptr, "クリーンアップ後は新しいメモリが割り当てられるべき");
    }
    
    #[test]
    fn test_interpolate_value() {
        // 値の内挿計算をテスト
        
        // テスト用のアニメーションとステートを作成
        let animation = Animation::new()
            .with_property(AnimationProperty::Opacity(0.0, 1.0))
            .with_duration(100);
        let mut state = AnimationState::new(animation);
        
        // 異なるプロパティで内挿値をテスト
        let opacity = AnimationProperty::Opacity(0.0, 1.0);
        let position = AnimationProperty::PositionX(10.0, 110.0);
        let scale = AnimationProperty::ScaleX(1.0, 2.0);
        let rotation = AnimationProperty::Rotation(0.0, 90.0);
        
        // 0%進行時の値
        assert!((state.interpolate_value(&opacity, 0.0) - 0.0).abs() < 0.001);
        assert!((state.interpolate_value(&position, 0.0) - 10.0).abs() < 0.001);
        assert!((state.interpolate_value(&scale, 0.0) - 1.0).abs() < 0.001);
        assert!((state.interpolate_value(&rotation, 0.0) - 0.0).abs() < 0.001);
        
        // 50%進行時の値
        assert!((state.interpolate_value(&opacity, 0.5) - 0.5).abs() < 0.001);
        assert!((state.interpolate_value(&position, 0.5) - 60.0).abs() < 0.001);
        assert!((state.interpolate_value(&scale, 0.5) - 1.5).abs() < 0.001);
        assert!((state.interpolate_value(&rotation, 0.5) - 45.0).abs() < 0.001);
        
        // 100%進行時の値
        assert!((state.interpolate_value(&opacity, 1.0) - 1.0).abs() < 0.001);
        assert!((state.interpolate_value(&position, 1.0) - 110.0).abs() < 0.001);
        assert!((state.interpolate_value(&scale, 1.0) - 2.0).abs() < 0.001);
        assert!((state.interpolate_value(&rotation, 1.0) - 90.0).abs() < 0.001);
    }
} 