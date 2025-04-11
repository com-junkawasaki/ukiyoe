use crate::components::drag_drop::{Draggable, DropTarget, DragDataType};
use crate::dsl::{Container, Element, Text, Style, Color, Layout, FlexDirection, JustifyContent, AlignItems};

/// ドラッグ＆ドロップの使用例
pub fn draggable_example() -> Element {
    // コンテナを作成
    let container = Container::new()
        .with_layout(
            Layout::new()
                .direction(FlexDirection::Column)
                .justify_content(JustifyContent::Center)
                .align_items(AlignItems::Center)
                .gap(20.0)
        )
        .with_style(
            Style::new()
                .width(500.0)
                .height(400.0)
                .padding(20.0)
                .background_color(Color::rgb(0.95, 0.95, 0.95))
                .border(1.0, Color::rgb(0.8, 0.8, 0.8))
                .border_radius(5.0)
        );

    // ドラッグ可能なアイテムを作成
    let draggable_item1 = Draggable::new(
        Container::new()
            .with_style(
                Style::new()
                    .width(150.0)
                    .height(50.0)
                    .padding(10.0)
                    .background_color(Color::rgb(0.2, 0.6, 1.0))
                    .color(Color::rgb(1.0, 1.0, 1.0))
                    .border_radius(5.0)
                    .text_align("center")
                    .cursor("grab")
            )
            .with_child(Text::new("ドラッグして移動").into())
            .into()
        )
        .with_data(DragDataType::Text, "テキストアイテム1")
        .with_drag_style(Style::new().opacity(0.5).cursor("grabbing"))
        .on_drag_start("DRAG_START")
        .on_drag_end("DRAG_END");

    // 2つ目のドラッグ可能なアイテム
    let draggable_item2 = Draggable::new(
        Container::new()
            .with_style(
                Style::new()
                    .width(150.0)
                    .height(50.0)
                    .padding(10.0)
                    .background_color(Color::rgb(0.8, 0.2, 0.6))
                    .color(Color::rgb(1.0, 1.0, 1.0))
                    .border_radius(5.0)
                    .text_align("center")
                    .cursor("grab")
            )
            .with_child(Text::new("JSONデータ").into())
            .into()
        )
        .with_data(DragDataType::Json, "{\"id\": 2, \"name\": \"JSONアイテム\"}")
        .with_drag_style(Style::new().opacity(0.5).cursor("grabbing"))
        .on_drag_start("DRAG_START")
        .on_drag_end("DRAG_END");

    // ドロップターゲットを作成
    let drop_target1 = DropTarget::new(
        Container::new()
            .with_style(
                Style::new()
                    .width(300.0)
                    .height(100.0)
                    .padding(10.0)
                    .background_color(Color::rgb(0.9, 0.9, 0.9))
                    .border(2.0, Color::rgb(0.7, 0.7, 0.7))
                    .border_radius(5.0)
                    .text_align("center")
            )
            .with_child(Text::new("ここにドロップ（テキストのみ）").into())
            .into()
        )
        .accept(DragDataType::Text)
        .with_drop_allowed_style(
            Style::new()
                .background_color(Color::rgb(0.8, 1.0, 0.8))
                .border(2.0, Color::rgb(0.0, 0.8, 0.0))
        )
        .with_drop_denied_style(
            Style::new()
                .background_color(Color::rgb(1.0, 0.8, 0.8))
                .border(2.0, Color::rgb(0.8, 0.0, 0.0))
        )
        .on_drag_over("DRAG_OVER")
        .on_drop("DROP_TEXT");

    // 2つ目のドロップターゲット
    let drop_target2 = DropTarget::new(
        Container::new()
            .with_style(
                Style::new()
                    .width(300.0)
                    .height(100.0)
                    .padding(10.0)
                    .background_color(Color::rgb(0.9, 0.9, 0.9))
                    .border(2.0, Color::rgb(0.7, 0.7, 0.7))
                    .border_radius(5.0)
                    .text_align("center")
            )
            .with_child(Text::new("ここにドロップ（JSON）").into())
            .into()
        )
        .accept(DragDataType::Json)
        .with_drop_allowed_style(
            Style::new()
                .background_color(Color::rgb(0.8, 1.0, 0.8))
                .border(2.0, Color::rgb(0.0, 0.8, 0.0))
        )
        .with_drop_denied_style(
            Style::new()
                .background_color(Color::rgb(1.0, 0.8, 0.8))
                .border(2.0, Color::rgb(0.8, 0.0, 0.0))
        )
        .on_drag_over("DRAG_OVER")
        .on_drop("DROP_JSON");

    // すべての要素をコンテナに追加
    container
        .with_child(Text::new("ドラッグ＆ドロップの例").with_style(Style::new().font_size(18.0).font_weight("bold")).into())
        .with_child(
            Container::new()
                .with_layout(Layout::new().direction(FlexDirection::Row).gap(20.0))
                .with_child(draggable_item1.into())
                .with_child(draggable_item2.into())
                .into()
        )
        .with_child(drop_target1.into())
        .with_child(drop_target2.into())
        .into()
}

/// ドラッグ＆ドロップの使用方法に関する説明
pub fn drag_drop_usage_info() -> String {
    r#"# ドラッグ＆ドロップの使用方法

## 基本的な使い方

### ドラッグ可能な要素の作成
```rust
let draggable = Draggable::new(content)
    .with_data(DragDataType::Text, "ドラッグデータ")
    .on_drag_start("DRAG_START_EVENT")
    .on_drag_end("DRAG_END_EVENT");
```

### ドロップターゲットの作成
```rust
let drop_target = DropTarget::new(content)
    .accept(DragDataType::Text)
    .on_drag_over("DRAG_OVER_EVENT")
    .on_drop("DROP_EVENT");
```

## 応用例

### カスタムドラッグスタイルの適用
```rust
let draggable = Draggable::new(content)
    .with_data(DragDataType::Text, "ドラッグデータ")
    .with_drag_style(Style::new().opacity(0.5).cursor("grabbing"));
```

### ドラッグ画像の設定
```rust
let draggable = Draggable::new(content)
    .with_data(DragDataType::Text, "ドラッグデータ")
    .with_drag_image("/path/to/image.png", 10, 10);
```

### 複数のデータ型を設定
```rust
let draggable = Draggable::new(content)
    .with_data(DragDataType::Text, "テキスト")
    .with_data(DragDataType::Json, "{\"id\": 1}");
```

### 条件付きのドロップターゲット
```rust
let drop_target = DropTarget::new(content)
    .accept(DragDataType::Text)
    .accept(DragDataType::Json)
    .with_drop_allowed_style(allowed_style)
    .with_drop_denied_style(denied_style);
```

## イベント処理

ドラッグ＆ドロップのイベント処理は、以下のイベントを通じて行います：

1. `DRAG_START_EVENT` - ドラッグ開始時
2. `DRAG_EVENT` - ドラッグ中
3. `DRAG_END_EVENT` - ドラッグ終了時
4. `DRAG_ENTER_EVENT` - ドラッグがターゲット上に入った時
5. `DRAG_OVER_EVENT` - ドラッグがターゲット上にある時
6. `DRAG_LEAVE_EVENT` - ドラッグがターゲットから出た時
7. `DROP_EVENT` - ドロップされた時

各イベントハンドラーでは、ドラッグデータの取得やターゲットの判定などが可能です。"#.to_string()
} 