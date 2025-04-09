#![cfg(target_arch = "wasm32")]

use gftd_pal::*;
use wasm_bindgen_test::*;

wasm_bindgen_test_configure!(run_in_browser);

/// 重要度: 5 - WebプラットフォームでのInputStateの基本的な機能テスト
#[wasm_bindgen_test]
fn test_web_input_state_basics() {
    // 入力状態を初期化
    let mut input_state = InputState::default();
    
    // キーボード入力をシミュレート
    input_state.update_key(KeyCode::A, true);
    assert!(input_state.is_key_pressed(KeyCode::A));
    
    // マウス入力をシミュレート
    input_state.update_mouse_button(MouseButton::Left, true);
    assert!(input_state.is_mouse_button_pressed(MouseButton::Left));
    
    // カーソル位置を更新
    input_state.update_cursor_position(100.0, 200.0);
    assert_eq!(input_state.cursor_position(), (100.0, 200.0));
}

/// 重要度: 4 - Web固有のイベントマッピングのシミュレーション
#[wasm_bindgen_test]
fn test_web_keyboard_mapping_simulation() {
    let mut input_state = InputState::default();
    
    // Webの一般的なキーコードをシミュレート
    // "KeyA" -> KeyCode::A のマッピングをシミュレート
    input_state.update_key(KeyCode::A, true);
    assert!(input_state.is_key_pressed(KeyCode::A));
    
    // "Space" -> KeyCode::Space のマッピングをシミュレート
    input_state.update_key(KeyCode::Space, true);
    assert!(input_state.is_key_pressed(KeyCode::Space));
    
    // 修飾キーのシミュレーション
    let modifiers = Modifiers {
        shift: true,
        ctrl: true,
        alt: false,
        meta: false,
    };
    
    input_state.update_modifiers(modifiers);
    let current_modifiers = input_state.modifiers();
    assert!(current_modifiers.shift);
    assert!(current_modifiers.ctrl);
    assert!(!current_modifiers.alt);
    assert!(!current_modifiers.meta);
}

/// 重要度: 4 - Webでのタッチイベントシミュレーション
#[wasm_bindgen_test]
fn test_web_touch_simulation() {
    let mut input_state = InputState::default();
    
    // タッチ開始イベントをシミュレート
    let touch_start = TouchInput {
        id: 0,
        x: 50.0,
        y: 60.0,
        phase: TouchPhase::Started,
    };
    
    input_state.update_touch(touch_start);
    assert_eq!(input_state.touch_points().count(), 1);
    
    // マルチタッチをシミュレート
    let touch2 = TouchInput {
        id: 1,
        x: 100.0,
        y: 120.0,
        phase: TouchPhase::Started,
    };
    
    input_state.update_touch(touch2);
    assert_eq!(input_state.touch_points().count(), 2);
    
    // タッチ終了イベントをシミュレート
    let touch_end = TouchInput {
        id: 0,
        x: 55.0,
        y: 65.0,
        phase: TouchPhase::Ended,
    };
    
    input_state.update_touch(touch_end);
    assert_eq!(input_state.touch_points().count(), 1);
}

/// 重要度: 3 - Webでの入力状態リセットの検証
#[wasm_bindgen_test]
fn test_web_input_reset() {
    let mut input_state = InputState::default();
    
    // いくつかの入力状態を設定
    input_state.update_key(KeyCode::A, true);
    input_state.update_key(KeyCode::B, true);
    input_state.update_mouse_button(MouseButton::Left, true);
    
    // 個別のキーをリセット
    input_state.update_key(KeyCode::A, false);
    assert!(!input_state.is_key_pressed(KeyCode::A));
    assert!(input_state.is_key_pressed(KeyCode::B));
    
    // マウスボタンをリセット
    input_state.update_mouse_button(MouseButton::Left, false);
    assert!(!input_state.is_mouse_button_pressed(MouseButton::Left));
} 