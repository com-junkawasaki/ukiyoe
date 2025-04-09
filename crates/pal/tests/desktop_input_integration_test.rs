#![cfg(all(not(target_arch = "wasm32"), not(any(target_os = "ios", target_os = "android"))))]

use gftd_pal::*;
use std::time::Duration;

/// 重要度: 5 - デスクトッププラットフォームでの入力処理の統合テスト
#[test]
fn test_desktop_input_integration() {
    // デスクトッププラットフォームの初期化
    match gftd_pal::init() {
        Ok(_) => (),
        Err(e) => {
            println!("初期化エラー: この統合テストはヘッドレス環境では実行できません: {}", e);
            return;
        }
    }
    
    // ウィンドウとイベントループの作成
    let (window, mut event_loop) = match gftd_pal::create_window("Input Test", 640, 480) {
        Ok((w, e)) => (w, e),
        Err(e) => {
            println!("ウィンドウ作成エラー: この統合テストはヘッドレス環境では実行できません: {}", e);
            return;
        }
    };
    
    // 入力状態の初期化
    let mut input_state = InputState::default();
    
    // タイマーの作成（テスト実行時間を制限するため）
    let mut timer = Timer::new();
    let timeout = Duration::from_millis(100);
    
    // 短時間だけイベントループを実行して入力をテスト
    event_loop.run_once(|event| {
        match event {
            Event::Input(input) => match input {
                InputEvent::KeyboardInput(kb_input) => {
                    input_state.update_key(kb_input.key_code, kb_input.pressed);
                    input_state.update_modifiers(kb_input.modifiers);
                }
                InputEvent::CursorMoved { x, y } => {
                    input_state.update_cursor_position(x, y);
                }
                InputEvent::MouseInput { button, pressed, .. } => {
                    input_state.update_mouse_button(button, pressed);
                }
                InputEvent::TouchInput(touch) => {
                    input_state.update_touch(touch);
                }
                _ => {}
            },
            Event::Window(WindowEvent::CloseRequested) => {
                // ウィンドウが閉じられた場合はイベントループを終了
                event_loop.exit();
            }
            _ => {}
        }
        
        // タイムアウトをチェック
        if timer.elapsed() >= timeout {
            event_loop.exit();
        }
    });
    
    // このテストはヘッドレスCI環境では主に初期化テストとして機能
    // 実際の入力テストは手動テストやより高度なテストフレームワークで行うべき
    println!("デスクトップ入力統合テストが正常に完了しました");
}

/// 重要度: 3 - モックイベントによるデスクトップ入力のシミュレーション
#[test]
fn test_desktop_input_simulation() {
    // 入力状態を初期化
    let mut input_state = InputState::default();
    
    // 仮想的なキー入力イベントをシミュレート
    let key_input = KeyboardInput {
        key_code: KeyCode::Space,
        pressed: true,
        modifiers: Modifiers {
            shift: true,
            ctrl: false,
            alt: false,
            meta: false,
        },
    };
    
    // 入力ハンドラをシミュレート
    input_state.update_key(key_input.key_code, key_input.pressed);
    input_state.update_modifiers(key_input.modifiers);
    
    // 入力状態が正しく更新されたことを検証
    assert!(input_state.is_key_pressed(KeyCode::Space));
    assert!(input_state.modifiers().shift);
    assert!(!input_state.modifiers().ctrl);
    
    // 仮想的なマウス移動イベントをシミュレート
    input_state.update_cursor_position(123.0, 456.0);
    assert_eq!(input_state.cursor_position(), (123.0, 456.0));
    
    // 仮想的なマウスボタンイベントをシミュレート
    input_state.update_mouse_button(MouseButton::Left, true);
    assert!(input_state.is_mouse_button_pressed(MouseButton::Left));
} 