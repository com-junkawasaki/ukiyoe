# テスト構成

このディレクトリには、GFTD Platform Abstraction Layer (PAL) のテストが含まれています。

## テストファイル

- `input_test.rs` - 入力処理モジュールのユニットテスト
- `input_event_test.rs` - 入力イベント処理のテスト
- `desktop_input_integration_test.rs` - デスクトッププラットフォーム固有の入力処理の統合テスト
- `web_input_integration_test.rs` - Webプラットフォーム固有の入力処理の統合テスト
- `mock_input_test.rs` - モックを使った入力処理のテスト
- `mocks.rs` - テスト用のモックオブジェクト
- `window_test.rs` - ウィンドウモジュールの基本機能テスト（現在未対応）
- `window_simulation_test.rs` - モックを使ったウィンドウイベントのシミュレーションテスト（現在未対応）
- `window_unit_test.rs` - ウィンドウモジュールの基本データ構造のみのテスト（現在未対応）

## テスト実行方法

基本的なテスト実行:

```
cargo test --package hokusai-pal
```

特定のテストファイルのみ実行:

```
cargo test --package hokusai-pal --test input_test
```

出力を表示するテスト実行:

```
cargo test --package hokusai-pal --test input_test -- --show-output
```

## 既知の問題

### ウィンドウテストの実行について

**現在の状況**: winit 0.29との互換性問題により、ウィンドウテストが実行できません。プラットフォーム固有の実装（desktop.rs, web.rs, mobile/mod.rsなど）に複数のエラーがあります：

1. `Key::Character("")`では文字列リテラルではなく`SmolStr`が必要
2. `Key::Named(WinitKeyCode::*)`では`KeyCode`ではなく`NamedKey`が必要
3. モバイル実装に`Touch`イベントと`winit_loop`フィールドの問題
4. `MouseButton`の`Back`と`Forward`の対応が必要

**解決方法**:
1. winit 0.29の最新APIに合わせて、デスクトップとWebの入力処理コードを更新する
2. テストファイルを分離し、プラットフォーム非依存部分のみをテストする

## 注意事項

1. プラットフォーム固有のテストは、対応するプラットフォームでのみコンパイルされます。
   - `desktop_input_integration_test.rs` - デスクトップのみ
   - `web_input_integration_test.rs` - WebAssemblyのみ

2. 統合テストの一部は実際のウィンドウを開いて入力テストを行うため、ヘッドレス環境（CIなど）では失敗する可能性があります。これらのテストは短時間で自動的に終了するよう設計されています。

3. モックテストは実際のプラットフォーム実装に依存しないため、すべての環境で実行可能です。

4. テスト内の「重要度」コメントは、テストの重要性を1〜5のスケールで示しています（5が最も重要）。

## 今後の拡張予定

1. プラットフォーム固有のコードを修正してウィンドウテストを有効化
2. イベント処理の網羅的なテスト追加
3. パフォーマンステストの追加
4. モバイルプラットフォーム（iOS/Android）向けのテスト追加

## ウィンドウテスト実装TODO

Winit 0.29との互換性問題が解決した後に実装すべきテスト：

1. `WindowBuilder`関連テスト
   - デフォルト値の確認
   - メソッドチェーンによる設定
   - プラットフォーム間での動作の一貫性

2. `Window`関連テスト
   - 基本的なプロパティ設定・取得
   - リサイズ処理
   - クローズリクエスト

3. `WindowEvent`関連テスト
   - イベントの等価性
   - イベント処理のシミュレーション
   - モック使用によるイベントハンドリングのテスト

4. プラットフォーム固有の動作テスト
   - デスクトップ環境でのウィンドウ操作
   - Web環境でのウィンドウ操作（キャンバスサイズなど） 