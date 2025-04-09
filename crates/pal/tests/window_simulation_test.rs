use gftd_pal::window::WindowBuilder;

/// 重要度: 4 - ウィンドウビルダーのチェーン設定のテスト
#[test]
fn test_window_builder_chain() {
    // Given: 基本的なウィンドウビルダー
    let base_builder = WindowBuilder::new("Test Window");
    
    // When: メソッドチェーンでビルダーを構成
    let builder = base_builder
        .with_dimensions(1920, 1080)
        .with_resizable(false)
        .with_maximized(true)
        .with_decorated(false)
        .with_transparent(true)
        .with_position(50, 50);
    
    // Then: 設定が正しく反映されていることを確認
    assert_eq!(builder.title, "Test Window");
    assert_eq!(builder.width, 1920);
    assert_eq!(builder.height, 1080);
    assert_eq!(builder.resizable, false);
    assert_eq!(builder.maximized, true);
    assert_eq!(builder.decorated, false);
    assert_eq!(builder.transparent, true);
    assert_eq!(builder.position_x, Some(50));
    assert_eq!(builder.position_y, Some(50));
}

/// 重要度: 3 - ウィンドウビルダーのデフォルト値が正しいことを確認
#[test]
fn test_window_builder_defaults() {
    // When: デフォルト設定のウィンドウビルダーを作成
    let builder = WindowBuilder::new("Default Window");
    
    // Then: デフォルト値が正しく設定されていることを確認
    assert_eq!(builder.title, "Default Window");
    assert_eq!(builder.width, 800); // デフォルト幅
    assert_eq!(builder.height, 600); // デフォルト高さ
    assert_eq!(builder.resizable, true); // デフォルトでリサイズ可能
    assert_eq!(builder.maximized, false); // デフォルトで最大化されていない
    assert_eq!(builder.visible, true); // デフォルトで可視
    assert_eq!(builder.decorated, true); // デフォルトで装飾あり
    assert_eq!(builder.transparent, false); // デフォルトで透過なし
    assert_eq!(builder.position_x, None); // デフォルトでポジションは指定なし
    assert_eq!(builder.position_y, None); // デフォルトでポジションは指定なし
} 