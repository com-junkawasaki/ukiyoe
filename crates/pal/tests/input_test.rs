use gftd_pal::*;
use gftd_pal::input::{InputState, KeyCode, MouseButton, Modifiers, TouchInput, TouchPhase, KeyboardState, MouseState};
use std::collections::HashMap;

/// 重要度: 5 - 基本的な入力状態の操作と取得の検証
#[test]
fn test_input_state_basics() {
    let mut input_state = InputState::default();
    
    // キーボード入力の状態を検証
    input_state.update_key(KeyCode::A, true);
    assert!(input_state.is_key_pressed(KeyCode::A));
    assert!(!input_state.is_key_pressed(KeyCode::B));
    
    input_state.update_key(KeyCode::A, false);
    assert!(!input_state.is_key_pressed(KeyCode::A));
    
    // マウスボタンの状態を検証
    input_state.update_mouse_button(MouseButton::Left, true);
    assert!(input_state.is_mouse_button_pressed(MouseButton::Left));
    assert!(!input_state.is_mouse_button_pressed(MouseButton::Right));
    
    input_state.update_mouse_button(MouseButton::Left, false);
    assert!(!input_state.is_mouse_button_pressed(MouseButton::Left));
    
    // カーソル位置の更新と取得を検証
    input_state.update_cursor_position(100.0, 200.0);
    assert_eq!(input_state.cursor_position(), (100.0, 200.0));
}

/// 重要度: 4 - 修飾キーの操作と状態管理の検証
#[test]
fn test_modifiers() {
    let mut input_state = InputState::default();
    
    // デフォルトでは修飾キーはオフ
    let modifiers = input_state.modifiers();
    assert!(!modifiers.shift);
    assert!(!modifiers.ctrl);
    assert!(!modifiers.alt);
    assert!(!modifiers.meta);
    
    // 修飾キーを更新
    let modified = Modifiers {
        shift: true,
        ctrl: true,
        alt: false,
        meta: false,
    };
    
    input_state.update_modifiers(modified);
    
    // 更新後の修飾キー状態を検証
    let current = input_state.modifiers();
    assert!(current.shift);
    assert!(current.ctrl);
    assert!(!current.alt);
    assert!(!current.meta);
}

/// 重要度: 4 - タッチ入力の追加、更新、削除の検証
#[test]
fn test_touch_input() {
    let mut input_state = InputState::default();
    
    // 初期状態ではタッチポイントはない
    assert_eq!(input_state.touch_points().count(), 0);
    
    // タッチ開始
    let touch_start = TouchInput {
        id: 1,
        x: 50.0,
        y: 60.0,
        phase: TouchPhase::Started,
    };
    
    input_state.update_touch(touch_start);
    assert_eq!(input_state.touch_points().count(), 1);
    
    // 同じIDのタッチが移動
    let touch_moved = TouchInput {
        id: 1,
        x: 55.0,
        y: 65.0,
        phase: TouchPhase::Moved,
    };
    
    input_state.update_touch(touch_moved);
    assert_eq!(input_state.touch_points().count(), 1);
    
    let touch_point = input_state.touch_points().next().unwrap();
    assert_eq!(touch_point.x, 55.0);
    assert_eq!(touch_point.y, 65.0);
    
    // 別のタッチポイントを追加
    let touch2 = TouchInput {
        id: 2,
        x: 100.0,
        y: 100.0,
        phase: TouchPhase::Started,
    };
    
    input_state.update_touch(touch2);
    assert_eq!(input_state.touch_points().count(), 2);
    
    // タッチ終了時にタッチポイントが削除される
    let touch_end = TouchInput {
        id: 1,
        x: 60.0,
        y: 70.0,
        phase: TouchPhase::Ended,
    };
    
    input_state.update_touch(touch_end);
    assert_eq!(input_state.touch_points().count(), 1);
    
    // タッチキャンセル時にタッチポイントが削除される
    let touch_cancel = TouchInput {
        id: 2,
        x: 100.0,
        y: 100.0,
        phase: TouchPhase::Canceled,
    };
    
    input_state.update_touch(touch_cancel);
    assert_eq!(input_state.touch_points().count(), 0);
}

/// 重要度: 3 - 複合入力状態の検証
#[test]
fn test_complex_input_state() {
    let mut input_state = InputState::default();
    
    // 複数のキーを押す
    input_state.update_key(KeyCode::W, true);
    input_state.update_key(KeyCode::A, true);
    input_state.update_key(KeyCode::S, true);
    
    assert!(input_state.is_key_pressed(KeyCode::W));
    assert!(input_state.is_key_pressed(KeyCode::A));
    assert!(input_state.is_key_pressed(KeyCode::S));
    assert!(!input_state.is_key_pressed(KeyCode::D));
    
    // 修飾キーと通常キーの組み合わせ
    let modified = Modifiers {
        shift: true,
        ctrl: false,
        alt: false,
        meta: false,
    };
    
    input_state.update_modifiers(modified);
    assert!(input_state.modifiers().shift);
    
    // マウスとキーボードの組み合わせ
    input_state.update_mouse_button(MouseButton::Right, true);
    input_state.update_cursor_position(300.0, 400.0);
    
    assert!(input_state.is_mouse_button_pressed(MouseButton::Right));
    assert_eq!(input_state.cursor_position(), (300.0, 400.0));
    
    // 複数の入力状態をリセット
    input_state.update_key(KeyCode::W, false);
    input_state.update_key(KeyCode::A, false);
    
    assert!(!input_state.is_key_pressed(KeyCode::W));
    assert!(!input_state.is_key_pressed(KeyCode::A));
    assert!(input_state.is_key_pressed(KeyCode::S));
}

/// 重要度: 3 - キーボード状態のデフォルト実装の検証
#[test]
fn test_keyboard_state_default() {
    let keyboard = KeyboardState::default();
    
    assert!(keyboard.key_states.is_empty());
    assert!(!keyboard.modifiers.shift);
    assert!(!keyboard.modifiers.ctrl);
    assert!(!keyboard.modifiers.alt);
    assert!(!keyboard.modifiers.meta);
}

/// 重要度: 3 - マウス状態のデフォルト実装の検証
#[test]
fn test_mouse_state_default() {
    let mouse = MouseState::default();
    
    assert!(mouse.mouse_button_states.is_empty());
    assert_eq!(mouse.cursor_position, (0.0, 0.0));
}

/// 重要度: 2 - 特殊キーの検証
#[test]
fn test_special_keys() {
    let mut input_state = InputState::default();
    
    // 特殊キーの押下を検証
    input_state.update_key(KeyCode::Enter, true);
    input_state.update_key(KeyCode::Escape, true);
    input_state.update_key(KeyCode::Space, true);
    
    assert!(input_state.is_key_pressed(KeyCode::Enter));
    assert!(input_state.is_key_pressed(KeyCode::Escape));
    assert!(input_state.is_key_pressed(KeyCode::Space));
    
    // 未知のキーコードの検証
    input_state.update_key(KeyCode::Unknown(999), true);
    assert!(input_state.is_key_pressed(KeyCode::Unknown(999)));
    
    // 別の未知のキーコードは別のキーとして扱われる
    assert!(!input_state.is_key_pressed(KeyCode::Unknown(1000)));
}

/// 重要度: 2 - その他のマウスボタンの検証
#[test]
fn test_other_mouse_buttons() {
    let mut input_state = InputState::default();
    
    // その他のマウスボタンをテスト
    input_state.update_mouse_button(MouseButton::Other(1), true);
    assert!(input_state.is_mouse_button_pressed(MouseButton::Other(1)));
    assert!(!input_state.is_mouse_button_pressed(MouseButton::Other(2)));
    
    input_state.update_mouse_button(MouseButton::Middle, true);
    assert!(input_state.is_mouse_button_pressed(MouseButton::Middle));
}

#[test]
fn test_keyboard_state() {
    // 代わりにInputStateを使用する
    let mut input_state = InputState::default();
    
    // キーボード状態の更新テスト
    input_state.update_key(KeyCode::A, true);
    input_state.update_key(KeyCode::B, true);
    
    // キー状態の確認
    assert_eq!(input_state.is_key_pressed(KeyCode::A), true);
    assert_eq!(input_state.is_key_pressed(KeyCode::B), true);
    assert_eq!(input_state.is_key_pressed(KeyCode::C), false);
    
    // キー状態の更新と再確認
    input_state.update_key(KeyCode::A, false);
    assert_eq!(input_state.is_key_pressed(KeyCode::A), false);
    assert_eq!(input_state.is_key_pressed(KeyCode::B), true);
}

#[test]
fn test_mouse_state() {
    // 代わりにInputStateを使用する
    let mut input_state = InputState::default();
    
    // マウス状態の更新テスト
    input_state.update_mouse_button(MouseButton::Left, true);
    input_state.update_cursor_position(100.0, 200.0);
    
    // マウス状態の確認
    assert_eq!(input_state.is_mouse_button_pressed(MouseButton::Left), true);
    assert_eq!(input_state.is_mouse_button_pressed(MouseButton::Right), false);
    assert_eq!(input_state.cursor_position(), (100.0, 200.0));
    
    // マウス状態の更新と再確認
    input_state.update_mouse_button(MouseButton::Left, false);
    input_state.update_mouse_button(MouseButton::Right, true);
    input_state.update_cursor_position(300.0, 400.0);
    
    assert_eq!(input_state.is_mouse_button_pressed(MouseButton::Left), false);
    assert_eq!(input_state.is_mouse_button_pressed(MouseButton::Right), true);
    assert_eq!(input_state.cursor_position(), (300.0, 400.0));
} 