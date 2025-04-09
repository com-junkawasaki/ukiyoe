use gftd_pal::*;
use std::collections::HashMap;

/// 重要度: 5 - 入力イベントの状態更新の検証
#[test]
fn test_input_event_state_updates() {
    let mut input_state = InputState::default();
    
    // キーボード入力イベントをシミュレート
    let key_event = KeyboardInput {
        key_code: KeyCode::W,
        pressed: true,
        modifiers: Modifiers {
            shift: true,
            ctrl: false,
            alt: false,
            meta: false,
        },
    };
    
    // マニュアルで状態を更新
    input_state.update_key(key_event.key_code, key_event.pressed);
    input_state.update_modifiers(key_event.modifiers);
    
    // 状態が正しく更新されたことを検証
    assert!(input_state.is_key_pressed(KeyCode::W));
    assert!(input_state.modifiers().shift);
    assert!(!input_state.modifiers().ctrl);
    
    // キーを離す操作をシミュレート
    let key_up_event = KeyboardInput {
        key_code: KeyCode::W,
        pressed: false,
        modifiers: key_event.modifiers,
    };
    
    input_state.update_key(key_up_event.key_code, key_up_event.pressed);
    assert!(!input_state.is_key_pressed(KeyCode::W));
    
    // マウス操作をシミュレート
    input_state.update_mouse_button(MouseButton::Left, true);
    input_state.update_cursor_position(50.0, 60.0);
    
    assert!(input_state.is_mouse_button_pressed(MouseButton::Left));
    assert_eq!(input_state.cursor_position(), (50.0, 60.0));
}

/// 重要度: 4 - 複数の入力タイプの同時処理
#[test]
fn test_mixed_input_types() {
    let mut input_state = InputState::default();
    
    // キーボードとマウスの同時入力
    input_state.update_key(KeyCode::Control, true);
    input_state.update_mouse_button(MouseButton::Left, true);
    
    // 修飾キーの更新
    let modifiers = Modifiers {
        shift: false,
        ctrl: true,
        alt: false,
        meta: false,
    };
    input_state.update_modifiers(modifiers);
    
    // 状態の検証
    assert!(input_state.is_key_pressed(KeyCode::Control));
    assert!(input_state.is_mouse_button_pressed(MouseButton::Left));
    assert!(input_state.modifiers().ctrl);
    
    // マウス位置の更新と同時に修飾キーの状態を維持
    input_state.update_cursor_position(200.0, 300.0);
    assert_eq!(input_state.cursor_position(), (200.0, 300.0));
    assert!(input_state.modifiers().ctrl);
    assert!(input_state.is_key_pressed(KeyCode::Control));
}

/// 重要度: 3 - 複数のキー、マウスボタン状態の同時追跡
#[test]
fn test_multiple_key_and_button_states() {
    let mut input_state = InputState::default();
    
    // 複数のキーを押す
    let keys_to_press = [KeyCode::W, KeyCode::A, KeyCode::S, KeyCode::D];
    for key in &keys_to_press {
        input_state.update_key(*key, true);
    }
    
    // 複数のマウスボタンを押す
    let buttons_to_press = [MouseButton::Left, MouseButton::Right, MouseButton::Middle];
    for button in &buttons_to_press {
        input_state.update_mouse_button(*button, true);
    }
    
    // すべてのキーとボタンの状態を検証
    for key in &keys_to_press {
        assert!(input_state.is_key_pressed(*key));
    }
    
    for button in &buttons_to_press {
        assert!(input_state.is_mouse_button_pressed(*button));
    }
    
    // 一部のキーとボタンを離す
    input_state.update_key(KeyCode::W, false);
    input_state.update_key(KeyCode::S, false);
    input_state.update_mouse_button(MouseButton::Left, false);
    
    // 状態を再検証
    assert!(!input_state.is_key_pressed(KeyCode::W));
    assert!(input_state.is_key_pressed(KeyCode::A));
    assert!(!input_state.is_key_pressed(KeyCode::S));
    assert!(input_state.is_key_pressed(KeyCode::D));
    
    assert!(!input_state.is_mouse_button_pressed(MouseButton::Left));
    assert!(input_state.is_mouse_button_pressed(MouseButton::Right));
    assert!(input_state.is_mouse_button_pressed(MouseButton::Middle));
}

/// 重要度: 3 - 入力状態のクローン機能検証
#[test]
fn test_input_state_clone() {
    let mut original = InputState::default();
    
    // オリジナルの状態を設定
    original.update_key(KeyCode::A, true);
    original.update_mouse_button(MouseButton::Left, true);
    original.update_cursor_position(100.0, 200.0);
    
    let modified = Modifiers {
        shift: true,
        ctrl: false,
        alt: false,
        meta: false,
    };
    original.update_modifiers(modified);
    
    // 状態をクローン
    let cloned = original.clone();
    
    // クローンした状態を検証
    assert!(cloned.is_key_pressed(KeyCode::A));
    assert!(cloned.is_mouse_button_pressed(MouseButton::Left));
    assert_eq!(cloned.cursor_position(), (100.0, 200.0));
    assert!(cloned.modifiers().shift);
    
    // オリジナルを変更してもクローンには影響しない
    original.update_key(KeyCode::A, false);
    original.update_mouse_button(MouseButton::Left, false);
    
    assert!(!original.is_key_pressed(KeyCode::A));
    assert!(!original.is_mouse_button_pressed(MouseButton::Left));
    
    // クローンは元の状態を保持している
    assert!(cloned.is_key_pressed(KeyCode::A));
    assert!(cloned.is_mouse_button_pressed(MouseButton::Left));
}

/// 重要度: 2 - 存在しないキーやボタンの状態検証
#[test]
fn test_nonexistent_keys_and_buttons() {
    let input_state = InputState::default();
    
    // 設定されていないキーは押されていないはず
    assert!(!input_state.is_key_pressed(KeyCode::A));
    assert!(!input_state.is_key_pressed(KeyCode::Space));
    assert!(!input_state.is_key_pressed(KeyCode::Unknown(999)));
    
    // 設定されていないマウスボタンは押されていないはず
    assert!(!input_state.is_mouse_button_pressed(MouseButton::Left));
    assert!(!input_state.is_mouse_button_pressed(MouseButton::Right));
    assert!(!input_state.is_mouse_button_pressed(MouseButton::Other(5)));
} 