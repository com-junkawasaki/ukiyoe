use crate::components::drag_drop::{
    DragDataType, DragOperationType, Draggable, DraggableOptions, DropTarget, DropTargetOptions,
    SortableList, SortableListDirection,
};
use crate::components::{Container, Text};
use crate::dsl::Element;
use crate::layout::{AlignItems, FlexDirection, JustifyContent, Layout};
use crate::styling::{Color, Style};

/// ドラッグ＆ドロップの使用例
pub fn draggable_example() -> Element {
    // コンテナを作成
    let container = Container::new()
        .with_layout(
            Layout::new()
                .direction(FlexDirection::Column)
                .justify_content(JustifyContent::Center)
                .align_items(AlignItems::Center)
                .gap(20.0),
        )
        .with_style(
            Style::new()
                .width(500.0)
                .height(400.0)
                .padding(20.0)
                .background_color(Color::rgb(0.95, 0.95, 0.95))
                .border(1.0, Color::rgb(0.8, 0.8, 0.8))
                .border_radius(5.0),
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
                    .cursor("grab"),
            )
            .with_child(Text::new("ドラッグして移動").into())
            .into(),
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
                    .cursor("grab"),
            )
            .with_child(Text::new("JSONデータ").into())
            .into(),
    )
    .with_data(
        DragDataType::Json,
        "{\"id\": 2, \"name\": \"JSONアイテム\"}",
    )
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
                    .text_align("center"),
            )
            .with_child(Text::new("ここにドロップ（テキストのみ）").into())
            .into(),
    )
    .accept(DragDataType::Text)
    .with_drop_allowed_style(
        Style::new()
            .background_color(Color::rgb(0.8, 1.0, 0.8))
            .border(2.0, Color::rgb(0.0, 0.8, 0.0)),
    )
    .with_drop_denied_style(
        Style::new()
            .background_color(Color::rgb(1.0, 0.8, 0.8))
            .border(2.0, Color::rgb(0.8, 0.0, 0.0)),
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
                    .text_align("center"),
            )
            .with_child(Text::new("ここにドロップ（JSON）").into())
            .into(),
    )
    .accept(DragDataType::Json)
    .with_drop_allowed_style(
        Style::new()
            .background_color(Color::rgb(0.8, 1.0, 0.8))
            .border(2.0, Color::rgb(0.0, 0.8, 0.0)),
    )
    .with_drop_denied_style(
        Style::new()
            .background_color(Color::rgb(1.0, 0.8, 0.8))
            .border(2.0, Color::rgb(0.8, 0.0, 0.0)),
    )
    .on_drag_over("DRAG_OVER")
    .on_drop("DROP_JSON");

    // すべての要素をコンテナに追加
    container
        .with_child(
            Text::new("ドラッグ＆ドロップの例")
                .with_style(Style::new().font_size(18.0).font_weight(700))
                .into(),
        )
        .with_child(
            Container::new()
                .with_layout(Layout::new().direction(FlexDirection::Row).gap(20.0))
                .with_child(draggable_item1.into())
                .with_child(draggable_item2.into())
                .into(),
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

各イベントハンドラーでは、ドラッグデータの取得やターゲットの判定などが可能です。"#
        .to_string()
}

/// ソート可能なリストの使用例
pub fn sortable_list_example() -> Element {
    // メインコンテナを作成
    let container = Container::new()
        .with_layout(
            Layout::new()
                .direction(FlexDirection::Column)
                .justify_content(JustifyContent::Center)
                .align_items(AlignItems::Center)
                .gap(20.0),
        )
        .with_style(
            Style::new()
                .width(500.0)
                .height(600.0)
                .padding(20.0)
                .background_color(Color::rgb(0.95, 0.95, 0.95))
                .border(1.0, Color::rgb(0.8, 0.8, 0.8))
                .border_radius(5.0),
        );

    // ソート可能な垂直リストのアイテムを作成
    let vertical_items = vec![
        (
            Container::new()
                .with_style(
                    Style::new()
                        .width(300.0)
                        .padding(10.0)
                        .background_color(Color::rgb(0.2, 0.6, 1.0))
                        .color(Color::rgb(1.0, 1.0, 1.0))
                        .border_radius(5.0)
                        .text_align("center"),
                )
                .with_child(Text::new("アイテム 1").into())
                .into(),
            "item1",
        ),
        (
            Container::new()
                .with_style(
                    Style::new()
                        .width(300.0)
                        .padding(10.0)
                        .background_color(Color::rgb(0.3, 0.7, 0.9))
                        .color(Color::rgb(1.0, 1.0, 1.0))
                        .border_radius(5.0)
                        .text_align("center"),
                )
                .with_child(Text::new("アイテム 2").into())
                .into(),
            "item2",
        ),
        (
            Container::new()
                .with_style(
                    Style::new()
                        .width(300.0)
                        .padding(10.0)
                        .background_color(Color::rgb(0.4, 0.8, 0.8))
                        .color(Color::rgb(1.0, 1.0, 1.0))
                        .border_radius(5.0)
                        .text_align("center"),
                )
                .with_child(Text::new("アイテム 3").into())
                .into(),
            "item3",
        ),
        (
            Container::new()
                .with_style(
                    Style::new()
                        .width(300.0)
                        .padding(10.0)
                        .background_color(Color::rgb(0.5, 0.9, 0.7))
                        .color(Color::rgb(1.0, 1.0, 1.0))
                        .border_radius(5.0)
                        .text_align("center"),
                )
                .with_child(Text::new("アイテム 4").into())
                .into(),
            "item4",
        ),
    ];

    // ソート可能な水平リストのアイテムを作成
    let horizontal_items = vec![
        (
            Container::new()
                .with_style(
                    Style::new()
                        .width(80.0)
                        .height(80.0)
                        .padding(10.0)
                        .background_color(Color::rgb(0.8, 0.2, 0.6))
                        .color(Color::rgb(1.0, 1.0, 1.0))
                        .border_radius(5.0)
                        .text_align("center")
                        .display("flex")
                        .align_items("center")
                        .justify_content("center"),
                )
                .with_child(Text::new("A").into())
                .into(),
            "itemA",
        ),
        (
            Container::new()
                .with_style(
                    Style::new()
                        .width(80.0)
                        .height(80.0)
                        .padding(10.0)
                        .background_color(Color::rgb(0.9, 0.3, 0.5))
                        .color(Color::rgb(1.0, 1.0, 1.0))
                        .border_radius(5.0)
                        .text_align("center")
                        .display("flex")
                        .align_items("center")
                        .justify_content("center"),
                )
                .with_child(Text::new("B").into())
                .into(),
            "itemB",
        ),
        (
            Container::new()
                .with_style(
                    Style::new()
                        .width(80.0)
                        .height(80.0)
                        .padding(10.0)
                        .background_color(Color::rgb(1.0, 0.4, 0.4))
                        .color(Color::rgb(1.0, 1.0, 1.0))
                        .border_radius(5.0)
                        .text_align("center")
                        .display("flex")
                        .align_items("center")
                        .justify_content("center"),
                )
                .with_child(Text::new("C").into())
                .into(),
            "itemC",
        ),
        (
            Container::new()
                .with_style(
                    Style::new()
                        .width(80.0)
                        .height(80.0)
                        .padding(10.0)
                        .background_color(Color::rgb(1.0, 0.5, 0.3))
                        .color(Color::rgb(1.0, 1.0, 1.0))
                        .border_radius(5.0)
                        .text_align("center")
                        .display("flex")
                        .align_items("center")
                        .justify_content("center"),
                )
                .with_child(Text::new("D").into())
                .into(),
            "itemD",
        ),
    ];

    // ソート可能な垂直リストを作成
    let vertical_list = SortableList::new("vertical-list")
        .with_items(vertical_items)
        .with_direction(SortableListDirection::Vertical)
        .with_container_style(
            Style::new()
                .width(350.0)
                .padding(15.0)
                .background_color(Color::rgb(0.9, 0.9, 0.9))
                .border(1.0, Color::rgb(0.7, 0.7, 0.7))
                .border_radius(5.0),
        )
        .with_drag_item_style(
            Style::new()
                .opacity(0.6)
                .transform("scale(1.03)")
                .box_shadow("0 5px 15px rgba(0,0,0,0.2)"),
        )
        .with_gap(10.0)
        .on_reorder("LIST_REORDERED");

    // ソート可能な水平リストを作成
    let horizontal_list = SortableList::new("horizontal-list")
        .with_items(horizontal_items)
        .with_direction(SortableListDirection::Horizontal)
        .with_container_style(
            Style::new()
                .width(400.0)
                .padding(15.0)
                .background_color(Color::rgb(0.9, 0.9, 0.9))
                .border(1.0, Color::rgb(0.7, 0.7, 0.7))
                .border_radius(5.0),
        )
        .with_drag_item_style(
            Style::new()
                .opacity(0.6)
                .transform("scale(1.05)")
                .box_shadow("0 5px 15px rgba(0,0,0,0.2)"),
        )
        .with_gap(10.0)
        .on_reorder("LIST_REORDERED");

    // すべての要素をコンテナに追加
    container
        .with_child(
            Text::new("ソート可能なリストの例")
                .with_style(Style::new().font_size(18.0).font_weight(700))
                .into(),
        )
        .with_child(
            Container::new()
                .with_layout(Layout::new().direction(FlexDirection::Column).gap(5.0))
                .with_child(
                    Text::new("垂直リスト（ドラッグして並べ替え）")
                        .with_style(Style::new().font_size(14.0))
                        .into(),
                )
                .with_child(vertical_list.into())
                .into(),
        )
        .with_child(
            Container::new()
                .with_layout(
                    Layout::new()
                        .direction(FlexDirection::Column)
                        .gap(5.0)
                        .margin_top(20.0),
                )
                .with_child(
                    Text::new("水平リスト（ドラッグして並べ替え）")
                        .with_style(Style::new().font_size(14.0))
                        .into(),
                )
                .with_child(horizontal_list.into())
                .into(),
        )
        .into()
}

/// 複数選択ドラッグ＆ドロップの使用例
pub fn multi_selection_drag_example() -> Element {
    // メインコンテナを作成
    let container = Container::new()
        .with_layout(
            Layout::new()
                .direction(FlexDirection::Column)
                .justify_content(JustifyContent::Center)
                .align_items(AlignItems::Center)
                .gap(20.0),
        )
        .with_style(
            Style::new()
                .width(600.0)
                .height(500.0)
                .padding(20.0)
                .background_color(Color::rgb(0.95, 0.95, 0.95))
                .border_width(1.0)
                .border_color(Color::rgb(0.8, 0.8, 0.8))
                .border_radius(5.0),
        );

    // 複数選択可能なアイテムを作成（通常は状態管理と連携）
    let items = [
        ("アイテム 1", "item1", Color::rgb(0.2, 0.6, 1.0), false),
        ("アイテム 2", "item2", Color::rgb(0.3, 0.7, 0.9), true),
        ("アイテム 3", "item3", Color::rgb(0.4, 0.8, 0.8), true),
        ("アイテム 4", "item4", Color::rgb(0.5, 0.9, 0.7), false),
        ("アイテム 5", "item5", Color::rgb(0.6, 1.0, 0.6), false),
    ];

    // 選択可能なアイテムを生成
    let selectable_items = Container::new()
        .with_layout(
            Layout::new()
                .direction(FlexDirection::Row)
                .wrap("wrap")
                .gap(10.0),
        )
        .with_style(Style::new().padding(10.0).width(550.0));

    // 各アイテムを追加
    let selectable_items = items.iter().fold(
        selectable_items,
        |container, &(label, id, color, selected)| {
            let item_style = if selected {
                // 選択状態のスタイル
                Style::new()
                    .width(100.0)
                    .height(100.0)
                    .padding(10.0)
                    .background_color(color)
                    .color(Color::rgb(1.0, 1.0, 1.0))
                    .border_radius(5.0)
                    .text_align("center")
                    .display("flex")
                    .flex_direction("column")
                    .justify_content("center")
                    .align_items("center")
                    .box_shadow("0 0 0 3px rgba(255,255,255,0.8), 0 0 0 5px rgba(0,120,255,0.5)")
                    .cursor("pointer")
            } else {
                // 非選択状態のスタイル
                Style::new()
                    .width(100.0)
                    .height(100.0)
                    .padding(10.0)
                    .background_color(color)
                    .color(Color::rgb(1.0, 1.0, 1.0))
                    .border_radius(5.0)
                    .text_align("center")
                    .display("flex")
                    .flex_direction("column")
                    .justify_content("center")
                    .align_items("center")
                    .cursor("pointer")
            };

            // アイテムの作成
            let item = Container::new()
                .with_style(item_style)
                .with_child(Text::new(label).into());

            // 選択済みアイテムはグループの一部としてドラッグ可能に
            let item_element = if selected {
                Draggable::new(item.into())
                    .with_data(DragDataType::Text, id)
                    .with_drag_style(Style::new().opacity(0.7))
                    .as_part_of_selection("main-selection")
                    .on_drag_start("GROUP_DRAG_START")
                    .on_drag_end("GROUP_DRAG_END")
                    .into()
            } else {
                // 非選択アイテムは単独でドラッグ可能
                Draggable::new(item.into())
                    .with_data(DragDataType::Text, id)
                    .with_drag_style(Style::new().opacity(0.7))
                    .on_drag_start("ITEM_DRAG_START")
                    .on_drag_end("ITEM_DRAG_END")
                    .into()
            };

            container.with_child(item_element)
        },
    );

    // ドロップターゲットを作成
    let drop_target = DropTarget::new(
        Container::new()
            .with_style(
                Style::new()
                    .width(300.0)
                    .height(150.0)
                    .padding(15.0)
                    .background_color(Color::rgb(0.9, 0.9, 0.9))
                    .border(2.0, Color::rgb(0.7, 0.7, 0.7))
                    .border_radius(5.0)
                    .text_align("center")
                    .display("flex")
                    .justify_content("center")
                    .align_items("center"),
            )
            .with_child(Text::new("ここに選択アイテムをドロップ").into())
            .into(),
    )
    .accept(DragDataType::Text)
    .with_drop_allowed_style(
        Style::new()
            .background_color(Color::rgb(0.8, 1.0, 0.8))
            .border_width(2.0)
            .border_color(Color::rgb(0.0, 0.8, 0.0)),
    )
    .with_drop_denied_style(
        Style::new()
            .background_color(Color::rgb(1.0, 0.8, 0.8))
            .border_width(2.0)
            .border_color(Color::rgb(0.8, 0.0, 0.0)),
    )
    .on_drop("DROP_SELECTION");

    // すべての要素をコンテナに追加
    container
        .with_child(
            Text::new("複数選択ドラッグ＆ドロップの例")
                .with_style(Style::new().font_size(18.0).font_weight(700))
                .into(),
        )
        .with_child(
            Text::new("（選択済みアイテムは青い枠で囲まれています）")
                .with_style(
                    Style::new()
                        .font_size(12.0)
                        .color(Color::rgb(0.5, 0.5, 0.5)),
                )
                .into(),
        )
        .with_child(selectable_items.into())
        .with_child(drop_target.into())
        .into()
}
