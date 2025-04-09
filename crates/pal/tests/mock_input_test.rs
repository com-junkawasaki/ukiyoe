mod mocks;

use gftd_pal::*;
use mocks::*;
use mockall::predicate::*;

/// 重要度: 5 - モックを使った入力変更の検証
#[test]
fn test_input_observer_mocks() {
    let mut tester = MockInputTester::new();
    
    // キー押下イベントの期待値を設定
    tester.mock.expect_on_key_changed()
        .with(eq(KeyCode::A), eq(true))
        .times(1)
        .return_const(());
    
    // キー押下イベントを発生させる
    tester.update_key(KeyCode::A, true);
    
    // マウスボタン押下イベントの期待値を設定
    tester.mock.expect_on_mouse_button_changed()
        .with(eq(MouseButton::Left), eq(true))
        .times(1)
        .return_const(());
    
    // マウスボタン押下イベントを発生させる
    tester.update_mouse_button(MouseButton::Left, true);
    
    // カーソル位置変更イベントの期待値を設定
    tester.mock.expect_on_cursor_position_changed()
        .with(eq(100.0), eq(200.0))
        .times(1)
        .return_const(());
    
    // カーソル位置変更イベントを発生させる
    tester.update_cursor_position(100.0, 200.0);
}

/// 重要度: 4 - モックを使ったタッチイベントの検証
#[test]
fn test_touch_events_with_mocks() {
    let mut tester = MockInputTester::new();
    
    // タッチ開始イベントのデータ
    let touch_start = TouchInput {
        id: 1,
        x: 50.0,
        y: 60.0,
        phase: TouchPhase::Started,
    };
    
    // タッチイベントの期待値を設定
    tester.mock.expect_on_touch_changed()
        .withf(|touch| {
            touch.id == 1 && 
            touch.x == 50.0 && 
            touch.y == 60.0 && 
            touch.phase == TouchPhase::Started
        })
        .times(1)
        .return_const(());
    
    // タッチイベントを発生させる
    tester.update_touch(touch_start);
    
    // タッチ移動イベントのデータ
    let touch_moved = TouchInput {
        id: 1,
        x: 55.0,
        y: 65.0,
        phase: TouchPhase::Moved,
    };
    
    // タッチ移動イベントの期待値を設定
    tester.mock.expect_on_touch_changed()
        .withf(|touch| {
            touch.id == 1 && 
            touch.x == 55.0 && 
            touch.y == 65.0 && 
            touch.phase == TouchPhase::Moved
        })
        .times(1)
        .return_const(());
    
    // タッチ移動イベントを発生させる
    tester.update_touch(touch_moved);
}

/// 重要度: 3 - 修飾キーの監視をモックでテスト
#[test]
fn test_modifiers_with_mocks() {
    let mut tester = MockInputTester::new();
    
    // 修飾キーの状態
    let modifiers = Modifiers {
        shift: true,
        ctrl: true,
        alt: false,
        meta: false,
    };
    
    // 修飾キー変更イベントの期待値を設定
    tester.mock.expect_on_modifiers_changed()
        .withf(|mods| {
            mods.shift && mods.ctrl && !mods.alt && !mods.meta
        })
        .times(1)
        .return_const(());
    
    // 修飾キー変更イベントを発生させる
    tester.update_modifiers(modifiers);
    
    // 入力状態が正しく更新されたことを検証
    assert!(tester.input_state.modifiers().shift);
    assert!(tester.input_state.modifiers().ctrl);
    assert!(!tester.input_state.modifiers().alt);
    assert!(!tester.input_state.modifiers().meta);
}

/// 重要度: 3 - イベントループのモックテスト
#[test]
fn test_event_loop_mock() {
    let mut event_loop_mock = EventLoopMock::new();
    
    // run_onceメソッドの期待値を設定
    event_loop_mock.expect_run_once()
        .times(1)
        .return_const(());
    
    // exitメソッドの期待値を設定
    event_loop_mock.expect_exit()
        .times(1)
        .return_const(());
    
    // モックイベントループの実行
    event_loop_mock.run_once(|_event| {
        // イベントハンドラの実装
        // 実際のイベントは渡されない（モックなので）
        
        // イベントループを終了
        event_loop_mock.exit();
    });
} 