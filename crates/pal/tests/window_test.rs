use hokusai_pal::window::{WindowBuilder, WindowEvent};

/// 重要度: 5 - WindowBuilderの設定が正しく設定されていることを確認
#[test]
fn test_window_builder_configuration() {
    // Given: 特定の設定を持つWindowBuilder
    let title = "Test Window";
    let width = 1024;
    let height = 768;

    // When: 特定の設定でWindowBuilderを構築する
    let builder = WindowBuilder::new(title)
        .with_dimensions(width, height)
        .with_resizable(false)
        .with_decorated(true)
        .with_visible(true)
        .with_position(100, 100);

    // Then: Builderのプロパティが正しく設定されていることを確認
    assert_eq!(builder.get_title(), title);
    assert_eq!(builder.get_width(), width);
    assert_eq!(builder.get_height(), height);
    assert_eq!(builder.is_resizable(), false);
    assert_eq!(builder.is_decorated(), true);
    assert_eq!(builder.is_visible(), true);
    assert_eq!(builder.get_position_x(), Some(100));
    assert_eq!(builder.get_position_y(), Some(100));
}

/// 重要度: 4 - WindowEventの文字列表現が正しいかテスト
#[test]
fn test_window_event_display() {
    // WindowEventのDisplay実装が正しいことを確認

    // Given: 各種ウィンドウイベント
    let events = vec![
        (WindowEvent::CloseRequested, "WindowEvent::CloseRequested"),
        (
            WindowEvent::Resized {
                width: 800,
                height: 600,
            },
            "WindowEvent::Resized { width: 800, height: 600 }",
        ),
        (
            WindowEvent::Moved { x: 100, y: 200 },
            "WindowEvent::Moved { x: 100, y: 200 }",
        ),
        (WindowEvent::FocusGained, "WindowEvent::FocusGained"),
        (WindowEvent::FocusLost, "WindowEvent::FocusLost"),
        (WindowEvent::Minimized, "WindowEvent::Minimized"),
        (WindowEvent::Maximized, "WindowEvent::Maximized"),
        (WindowEvent::Restored, "WindowEvent::Restored"),
    ];

    // When & Then: 各イベントの文字列表現を検証
    for (event, expected) in events {
        assert_eq!(event.to_string(), expected);
    }
}

/// 重要度: 5 - WindowEventの等価性を確認
#[test]
fn test_window_event_equality() {
    // 同じパラメータを持つイベントは等しいことを確認
    assert_eq!(WindowEvent::CloseRequested, WindowEvent::CloseRequested);
    assert_eq!(
        WindowEvent::Resized {
            width: 800,
            height: 600
        },
        WindowEvent::Resized {
            width: 800,
            height: 600
        }
    );
    assert_eq!(
        WindowEvent::Moved { x: 100, y: 200 },
        WindowEvent::Moved { x: 100, y: 200 }
    );

    // 異なるパラメータを持つイベントは等しくないことを確認
    assert_ne!(
        WindowEvent::Resized {
            width: 800,
            height: 600
        },
        WindowEvent::Resized {
            width: 1024,
            height: 768
        }
    );
    assert_ne!(
        WindowEvent::Moved { x: 100, y: 200 },
        WindowEvent::Moved { x: 300, y: 400 }
    );

    // 異なる種類のイベントは等しくないことを確認
    assert_ne!(WindowEvent::CloseRequested, WindowEvent::FocusGained);
    assert_ne!(WindowEvent::Minimized, WindowEvent::Maximized);
}

/// 重要度: 4 - WindowEventのクローン機能を確認
#[test]
fn test_window_event_clone() {
    // イベントをクローンしても値が保持されることを確認
    let event1 = WindowEvent::Resized {
        width: 800,
        height: 600,
    };
    let event2 = event1.clone();

    assert_eq!(event1, event2);

    let event3 = WindowEvent::Moved { x: 100, y: 200 };
    let event4 = event3.clone();

    assert_eq!(event3, event4);
}
