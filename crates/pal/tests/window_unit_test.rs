#![cfg(test)]

// このテストはプラットフォーム固有の実装に依存せず、window モジュールの基本的な型のみをテスト
use hokusai_pal::window::{WindowBuilder, WindowEvent};

/// 重要度: 5 - WindowEventの基本機能
#[test]
fn test_window_event_basics() {
    // 各種WindowEventの生成と比較
    let close_event = WindowEvent::CloseRequested;
    let resize_event = WindowEvent::Resized {
        width: 800,
        height: 600,
    };
    let move_event = WindowEvent::Moved { x: 100, y: 200 };

    // 同じイベントの比較
    assert_eq!(close_event, WindowEvent::CloseRequested);
    assert_eq!(
        resize_event,
        WindowEvent::Resized {
            width: 800,
            height: 600
        }
    );

    // 異なるイベントの比較
    assert_ne!(close_event, resize_event);
    assert_ne!(resize_event, move_event);

    // WindowEventの文字列表現
    assert_eq!(close_event.to_string(), "WindowEvent::CloseRequested");
    assert_eq!(
        resize_event.to_string(),
        "WindowEvent::Resized { width: 800, height: 600 }"
    );
    assert_eq!(
        move_event.to_string(),
        "WindowEvent::Moved { x: 100, y: 200 }"
    );

    // WindowEventのクローン
    let resize_clone = resize_event.clone();
    assert_eq!(resize_event, resize_clone);
}

/// 重要度: 5 - WindowBuilderの基本機能
#[test]
fn test_window_builder_basics() {
    // デフォルト設定のWindowBuilder
    let builder = WindowBuilder::new("Test Window");

    // デフォルト値の確認
    assert_eq!(builder.get_title(), "Test Window");
    assert_eq!(builder.get_width(), 800);
    assert_eq!(builder.get_height(), 600);
    assert_eq!(builder.is_resizable(), true);
    assert_eq!(builder.is_maximized(), false);
    assert_eq!(builder.is_visible(), true);
    assert_eq!(builder.is_decorated(), true);
    assert_eq!(builder.is_transparent(), false);
    assert_eq!(builder.get_position_x(), None);
    assert_eq!(builder.get_position_y(), None);
}

/// 重要度: 4 - WindowBuilderのメソッドチェーン
#[test]
fn test_window_builder_methods() {
    // 各種設定メソッドのテスト
    let builder = WindowBuilder::new("Test Window")
        .with_dimensions(1024, 768)
        .with_resizable(false)
        .with_maximized(true)
        .with_visible(false)
        .with_decorated(false)
        .with_transparent(true)
        .with_position(50, 100);

    // 設定が正しく適用されていることを確認
    assert_eq!(builder.get_title(), "Test Window");
    assert_eq!(builder.get_width(), 1024);
    assert_eq!(builder.get_height(), 768);
    assert_eq!(builder.is_resizable(), false);
    assert_eq!(builder.is_maximized(), true);
    assert_eq!(builder.is_visible(), false);
    assert_eq!(builder.is_decorated(), false);
    assert_eq!(builder.is_transparent(), true);
    assert_eq!(builder.get_position_x(), Some(50));
    assert_eq!(builder.get_position_y(), Some(100));
}
