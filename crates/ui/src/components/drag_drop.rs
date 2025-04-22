use crate::components::basic::Component;
use crate::dsl::Container;
use crate::dsl::{Attribute, Component, Element, EventType};
use crate::layout::{FlexDirection, Layout};
use crate::styling::Style;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// ドラッグデータの種類
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DragDataType {
    /// テキスト
    Text,
    /// JSON
    Json,
    /// URLまたはファイルパス
    Url,
    /// カスタム型
    Custom(String),
}

impl DragDataType {
    /// MIMEタイプとして表現
    pub fn as_mime_type(&self) -> String {
        match self {
            DragDataType::Text => "text/plain".to_string(),
            DragDataType::Json => "application/json".to_string(),
            DragDataType::Url => "text/uri-list".to_string(),
            DragDataType::Custom(mime) => mime.clone(),
        }
    }
}

/// ドラッグ操作のタイプ
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragOperationType {
    /// 標準的なドラッグ操作
    Standard,
    /// 項目の移動・並べ替え操作
    Move,
    /// 項目のコピー操作
    Copy,
    /// リンク作成操作
    Link,
}

impl Default for DragOperationType {
    fn default() -> Self {
        Self::Standard
    }
}

impl DragOperationType {
    /// ドラッグ操作タイプの文字列表現を取得
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Standard => "move",
            Self::Move => "move",
            Self::Copy => "copy",
            Self::Link => "link",
        }
    }

    /// 文字列からドラッグ操作タイプを解析
    pub fn from_str(s: &str) -> Self {
        match s.to_lowercase().as_str() {
            "move" => Self::Move,
            "copy" => Self::Copy,
            "link" => Self::Link,
            _ => Self::Standard,
        }
    }
}

/// ドラッグ＆ドロップのグリッドスナップ設定
#[derive(Debug, Clone, PartialEq)]
pub struct GridSnapSettings {
    /// グリッドセルの幅
    pub cell_width: f32,
    /// グリッドセルの高さ
    pub cell_height: f32,
    /// スナップする閾値（ピクセル単位）
    pub threshold: f32,
    /// スナップを有効にするかどうか
    pub enabled: bool,
}

impl Default for GridSnapSettings {
    fn default() -> Self {
        Self {
            cell_width: 20.0,
            cell_height: 20.0,
            threshold: 3.0,
            enabled: false,
        }
    }
}

/// ドラッグ可能な要素の設定
#[derive(Debug, Clone, PartialEq)]
pub struct DraggableOptions {
    /// ドラッグ時に転送するデータ
    pub data: HashMap<DragDataType, String>,
    /// ドラッグ時に表示するプレビュー画像のURL
    pub drag_image: Option<String>,
    /// ドラッグ開始位置からのオフセット（X, Y）
    pub drag_image_offset: Option<(i32, i32)>,
    /// ドラッグ中にスタイルを変更するかどうか
    pub change_style_while_dragging: bool,
    /// ドラッグ中のスタイル
    pub drag_style: Option<Style>,
    /// ドラッグ開始時のイベントID
    pub on_drag_start: Option<String>,
    /// ドラッグ中のイベントID
    pub on_drag: Option<String>,
    /// ドラッグ終了時のイベントID
    pub on_drag_end: Option<String>,
    /// ドラッグ操作のタイプ
    pub operation_type: DragOperationType,
    /// グリッドスナップ設定
    pub grid_snap: GridSnapSettings,
    /// ドラッグしている要素が所属するリストのID
    pub list_id: Option<String>,
    /// 要素の順序インデックス（リスト内でのソート用）
    pub sort_index: Option<usize>,
    /// 複数選択の一部かどうか
    pub is_part_of_selection: bool,
    /// 選択グループのID
    pub selection_group_id: Option<String>,
}

impl Default for DraggableOptions {
    fn default() -> Self {
        Self {
            data: HashMap::new(),
            drag_image: None,
            drag_image_offset: None,
            change_style_while_dragging: true,
            drag_style: None,
            on_drag_start: None,
            on_drag: None,
            on_drag_end: None,
            operation_type: DragOperationType::default(),
            grid_snap: GridSnapSettings::default(),
            list_id: None,
            sort_index: None,
            is_part_of_selection: false,
            selection_group_id: None,
        }
    }
}

/// ドロップターゲットの設定
#[derive(Debug, Clone, PartialEq)]
pub struct DropTargetOptions {
    /// 受け入れるデータ型（空の場合はすべてのタイプを受け入れる）
    pub accept_types: Vec<DragDataType>,
    /// ドラッグ中に要素上に入った時のイベントID
    pub on_drag_enter: Option<String>,
    /// ドラッグ中に要素上に存在する時のイベントID
    pub on_drag_over: Option<String>,
    /// ドラッグ中に要素から出た時のイベントID
    pub on_drag_leave: Option<String>,
    /// ドロップされた時のイベントID
    pub on_drop: Option<String>,
    /// ドロップ可能時のスタイル
    pub drop_allowed_style: Option<Style>,
    /// ドロップ不可時のスタイル
    pub drop_denied_style: Option<Style>,
    /// リストのID（ソート可能なリスト用）
    pub list_id: Option<String>,
    /// ソート可能かどうか
    pub sortable: bool,
    /// 受け入れる操作タイプ（空の場合はすべてのタイプを受け入れる）
    pub accept_operations: Vec<DragOperationType>,
    /// 同じリストからの項目移動のみを許可するかどうか
    pub same_list_only: bool,
}

impl Default for DropTargetOptions {
    fn default() -> Self {
        Self {
            accept_types: Vec::new(),
            on_drag_enter: None,
            on_drag_over: None,
            on_drag_leave: None,
            on_drop: None,
            drop_allowed_style: None,
            drop_denied_style: None,
            list_id: None,
            sortable: false,
            accept_operations: Vec::new(),
            same_list_only: false,
        }
    }
}

/// ドラッグ可能な要素を作成するコンポーネント
#[derive(Debug, Clone, PartialEq)]
pub struct Draggable {
    /// コンテンツ要素
    pub content: Element,
    /// ドラッグオプション
    pub options: DraggableOptions,
}

impl Draggable {
    /// 新しいドラッグ可能な要素を作成
    pub fn new(content: Element) -> Self {
        Self {
            content,
            options: DraggableOptions::default(),
        }
    }

    /// 転送するデータを設定
    pub fn with_data(mut self, data_type: DragDataType, data: impl Into<String>) -> Self {
        self.options.data.insert(data_type, data.into());
        self
    }

    /// ドラッグ時の画像を設定
    pub fn with_drag_image(
        mut self,
        image_url: impl Into<String>,
        offset_x: i32,
        offset_y: i32,
    ) -> Self {
        self.options.drag_image = Some(image_url.into());
        self.options.drag_image_offset = Some((offset_x, offset_y));
        self
    }

    /// ドラッグ中のスタイルを設定
    pub fn with_drag_style(mut self, style: Style) -> Self {
        self.options.drag_style = Some(style);
        self
    }

    /// ドラッグ開始時のイベントを設定
    pub fn on_drag_start(mut self, event_id: impl Into<String>) -> Self {
        self.options.on_drag_start = Some(event_id.into());
        self
    }

    /// ドラッグ中のイベントを設定
    pub fn on_drag(mut self, event_id: impl Into<String>) -> Self {
        self.options.on_drag = Some(event_id.into());
        self
    }

    /// ドラッグ終了時のイベントを設定
    pub fn on_drag_end(mut self, event_id: impl Into<String>) -> Self {
        self.options.on_drag_end = Some(event_id.into());
        self
    }

    /// ドラッグ操作タイプを設定
    pub fn with_operation_type(mut self, operation_type: DragOperationType) -> Self {
        self.options.operation_type = operation_type;
        self
    }

    /// グリッドスナップ設定を追加
    pub fn with_grid_snap(mut self, settings: GridSnapSettings) -> Self {
        self.options.grid_snap = settings;
        self
    }

    /// リストのソートインデックスを設定
    pub fn with_sort_index(mut self, list_id: impl Into<String>, index: usize) -> Self {
        self.options.list_id = Some(list_id.into());
        self.options.sort_index = Some(index);
        self
    }

    /// 複数選択の一部として設定
    pub fn as_part_of_selection(mut self, group_id: impl Into<String>) -> Self {
        self.options.is_part_of_selection = true;
        self.options.selection_group_id = Some(group_id.into());
        self
    }
}

impl Component for Draggable {
    fn build(self) -> Element {
        let mut attributes = Vec::new();

        // ドラッグ可能属性
        attributes.push(Attribute::String(
            "draggable".to_string(),
            "true".to_string(),
            "".to_string(),
        ));

        // データ属性
        for (data_type, data) in &self.options.data {
            attributes.push(Attribute::String(
                format!("data-drag-{}", data_type.as_mime_type().replace("/", "-")),
                data.clone(),
                "".to_string(),
            ));
        }

        // ドラッグ画像
        if let Some(image) = &self.options.drag_image {
            attributes.push(Attribute::String(
                "data-drag-image".to_string(),
                image.clone(),
                "".to_string(),
            ));

            if let Some((x, y)) = self.options.drag_image_offset {
                attributes.push(Attribute::String(
                    "data-drag-image-offset-x".to_string(),
                    x.to_string(),
                    "".to_string(),
                ));
                attributes.push(Attribute::String(
                    "data-drag-image-offset-y".to_string(),
                    y.to_string(),
                    "".to_string(),
                ));
            }
        }

        // イベント
        if let Some(event_id) = &self.options.on_drag_start {
            attributes.push(Attribute::Event(
                EventType::DragStart.as_str(),
                event_id.clone(),
                HashMap::new(),
            ));
        }

        if let Some(event_id) = &self.options.on_drag {
            attributes.push(Attribute::Event(
                EventType::Drag.as_str(),
                event_id.clone(),
                HashMap::new(),
            ));
        }

        if let Some(event_id) = &self.options.on_drag_end {
            attributes.push(Attribute::Event(
                EventType::DragEnd.as_str(),
                event_id.clone(),
                HashMap::new(),
            ));
        }

        // ドラッグスタイル
        if let Some(style) = &self.options.drag_style {
            attributes.push(Attribute::String(
                "data-drag-style".to_string(),
                style.to_string(),
                "".to_string(),
            ));
        }

        // コンテナ作成
        let container = Container::new().with_child(self.content);
        let mut element = container.build();

        // 属性を追加
        match element {
            Element::Container {
                attributes: ref mut container_attrs,
                children,
            } => {
                container_attrs.extend(attributes);
                Element::Container {
                    attributes: container_attrs.clone(),
                    children,
                }
            }
            _ => element,
        }
    }
}

/// ドロップターゲットを作成するコンポーネント
#[derive(Debug, Clone, PartialEq)]
pub struct DropTarget {
    /// コンテンツ要素
    pub content: Element,
    /// ドロップオプション
    pub options: DropTargetOptions,
}

impl DropTarget {
    /// 新しいドロップターゲットを作成
    pub fn new(content: Element) -> Self {
        Self {
            content,
            options: DropTargetOptions::default(),
        }
    }

    /// 受け入れるデータ型を設定
    pub fn accept(mut self, data_type: DragDataType) -> Self {
        self.options.accept_types.push(data_type);
        self
    }

    /// ドラッグが要素上に入った時のイベントを設定
    pub fn on_drag_enter(mut self, event_id: impl Into<String>) -> Self {
        self.options.on_drag_enter = Some(event_id.into());
        self
    }

    /// ドラッグが要素上にある時のイベントを設定
    pub fn on_drag_over(mut self, event_id: impl Into<String>) -> Self {
        self.options.on_drag_over = Some(event_id.into());
        self
    }

    /// ドラッグが要素から出た時のイベントを設定
    pub fn on_drag_leave(mut self, event_id: impl Into<String>) -> Self {
        self.options.on_drag_leave = Some(event_id.into());
        self
    }

    /// ドロップされた時のイベントを設定
    pub fn on_drop(mut self, event_id: impl Into<String>) -> Self {
        self.options.on_drop = Some(event_id.into());
        self
    }

    /// ドロップ可能時のスタイルを設定
    pub fn with_drop_allowed_style(mut self, style: Style) -> Self {
        self.options.drop_allowed_style = Some(style);
        self
    }

    /// ドロップ不可時のスタイルを設定
    pub fn with_drop_denied_style(mut self, style: Style) -> Self {
        self.options.drop_denied_style = Some(style);
        self
    }

    /// ソート可能なリストとして設定
    pub fn as_sortable_list(mut self, list_id: impl Into<String>) -> Self {
        self.options.list_id = Some(list_id.into());
        self.options.sortable = true;
        self
    }

    /// 受け入れる操作タイプを追加
    pub fn accept_operation(mut self, operation: DragOperationType) -> Self {
        self.options.accept_operations.push(operation);
        self
    }

    /// 同じリストからの項目移動のみを許可
    pub fn same_list_only(mut self, value: bool) -> Self {
        self.options.same_list_only = value;
        self
    }
}

impl Component for DropTarget {
    fn build(self) -> Element {
        let mut attributes = Vec::new();

        // 受け入れるデータ型
        if !self.options.accept_types.is_empty() {
            let accept_types = self
                .options
                .accept_types
                .iter()
                .map(|t| t.as_mime_type())
                .collect::<Vec<_>>()
                .join(",");

            attributes.push(Attribute::String(
                "data-accept-types".to_string(),
                accept_types,
                "".to_string(),
            ));
        }

        // イベント
        if let Some(event_id) = &self.options.on_drag_enter {
            attributes.push(Attribute::Event(
                EventType::DragEnter.as_str(),
                event_id.clone(),
                HashMap::new(),
            ));
        }

        if let Some(event_id) = &self.options.on_drag_over {
            attributes.push(Attribute::Event(
                EventType::DragOver.as_str(),
                event_id.clone(),
                HashMap::new(),
            ));
        }

        if let Some(event_id) = &self.options.on_drag_leave {
            attributes.push(Attribute::Event(
                EventType::DragLeave.as_str(),
                event_id.clone(),
                HashMap::new(),
            ));
        }

        if let Some(event_id) = &self.options.on_drop {
            attributes.push(Attribute::Event(
                EventType::Drop.as_str(),
                event_id.clone(),
                HashMap::new(),
            ));
        }

        // スタイル
        if let Some(style) = &self.options.drop_allowed_style {
            attributes.push(Attribute::String(
                "data-drop-allowed-style".to_string(),
                style.to_string(),
                "".to_string(),
            ));
        }

        if let Some(style) = &self.options.drop_denied_style {
            attributes.push(Attribute::String(
                "data-drop-denied-style".to_string(),
                style.to_string(),
                "".to_string(),
            ));
        }

        // コンテナ作成
        let container = Container::new().with_child(self.content);
        let mut element = container.build();

        // 属性を追加
        match element {
            Element::Container {
                attributes: ref mut container_attrs,
                children,
            } => {
                container_attrs.extend(attributes);
                Element::Container {
                    attributes: container_attrs.clone(),
                    children,
                }
            }
            _ => element,
        }
    }
}

/// ドラッグ＆ドロップ相互作用マネージャー
/// UIイベントを処理し、ドラッグ＆ドロップ操作を管理するためのシステム
#[derive(Debug, Default)]
pub struct DragDropInteractionManager {
    /// 現在ドラッグ中のデータ
    current_drag_data: Option<HashMap<String, String>>,
    /// 現在ドラッグ中の要素ID
    current_drag_element_id: Option<String>,
    /// ドロップ可能なターゲットのセット
    drop_targets: HashMap<String, Vec<DragDataType>>,
    /// ドロップターゲットの追加オプション
    drop_target_options: HashMap<String, DropTargetOptions>,
    /// ドロップターゲットの位置情報
    drop_target_rects: HashMap<String, DropTargetRect>,
    /// 現在ドラッグ中のグループID
    current_drag_group_id: Option<String>,
    /// 現在ドラッグ中のグループデータ
    current_drag_group_data: Option<Vec<(String, HashMap<String, String>)>>,
    /// 現在ドラッグ中のリストID
    current_drag_list_id: Option<String>,
    /// 現在ドラッグ中の要素のソートインデックス
    current_drag_sort_index: Option<usize>,
    /// 現在のドラッグ操作タイプ
    current_operation_type: DragOperationType,
}

impl DragDropInteractionManager {
    /// 新しいインタラクションマネージャーを作成
    pub fn new() -> Self {
        Self::default()
    }

    /// ドラッグ開始時の処理
    pub fn on_drag_start(&mut self, element_id: &str, data: HashMap<String, String>) {
        self.current_drag_data = Some(data);
        self.current_drag_element_id = Some(element_id.to_string());
    }

    /// ドラッグ終了時の処理
    pub fn on_drag_end(&mut self) {
        self.current_drag_data = None;
        self.current_drag_element_id = None;
    }

    /// ドロップターゲットを登録
    pub fn register_drop_target(&mut self, element_id: &str, accept_types: Vec<DragDataType>) {
        self.drop_targets
            .insert(element_id.to_string(), accept_types);
    }

    /// ドロップターゲットの登録を解除
    pub fn unregister_drop_target(&mut self, element_id: &str) {
        self.drop_targets.remove(element_id);
    }

    /// ドロップ可能かどうかを判定
    pub fn can_drop(&self, target_id: &str) -> bool {
        // ドラッグ中でなければドロップ不可
        let drag_data = match &self.current_drag_data {
            Some(data) => data,
            None => return false,
        };

        // ターゲットが登録されていなければドロップ不可
        let accept_types = match self.drop_targets.get(target_id) {
            Some(types) => types,
            None => return false,
        };

        // 受け入れるタイプが空なら全て受け入れる
        if accept_types.is_empty() {
            return true;
        }

        // 少なくとも1つのデータタイプが一致すればドロップ可能
        for accept_type in accept_types {
            let mime_type = accept_type.as_mime_type();
            if drag_data.contains_key(&mime_type) {
                return true;
            }
        }

        false
    }

    /// ドロップ処理
    pub fn process_drop(&self, target_id: &str) -> Option<HashMap<String, String>> {
        if self.can_drop(target_id) {
            self.current_drag_data.clone()
        } else {
            None
        }
    }

    /// 現在ドラッグ中のデータを取得
    pub fn get_current_drag_data(&self) -> Option<&HashMap<String, String>> {
        self.current_drag_data.as_ref()
    }

    /// 現在ドラッグ中の要素IDを取得
    pub fn get_current_drag_element_id(&self) -> Option<&str> {
        self.current_drag_element_id.as_deref()
    }

    /// 複数のドラッグアイテムを登録
    pub fn register_drag_group(
        &mut self,
        group_id: &str,
        data_items: Vec<(String, HashMap<String, String>)>,
    ) {
        self.current_drag_group_id = Some(group_id.to_string());
        self.current_drag_group_data = Some(data_items);
    }

    /// ドラッグ中のグループIDを取得
    pub fn get_current_drag_group_id(&self) -> Option<&str> {
        self.current_drag_group_id.as_deref()
    }

    /// 複数ドラッグアイテムのデータを取得
    pub fn get_current_drag_group_data(&self) -> Option<&Vec<(String, HashMap<String, String>)>> {
        self.current_drag_group_data.as_ref()
    }

    /// ドラッグ操作タイプに基づいてドロップ可能かどうかを判定
    pub fn can_drop_with_operation(&self, target_id: &str, operation: DragOperationType) -> bool {
        // 基本的なドロップ判定
        if !self.can_drop(target_id) {
            return false;
        }

        // ドロップターゲットの情報を取得
        let target_options = match self.drop_target_options.get(target_id) {
            Some(options) => options,
            None => return false,
        };

        // 操作タイプの確認
        if !target_options.accept_operations.is_empty()
            && !target_options.accept_operations.contains(&operation)
        {
            return false;
        }

        // 同じリストからの移動制限を確認
        if target_options.same_list_only {
            // ドラッグ元とドロップ先のリストIDを比較
            if let (Some(drag_list_id), Some(target_list_id)) =
                (&self.current_drag_list_id, &target_options.list_id)
            {
                if drag_list_id != target_list_id {
                    return false;
                }
            } else {
                // リストIDが存在しない場合は制限を満たせない
                return false;
            }
        }

        true
    }

    /// リスト内でのドロップ位置インデックスを計算
    pub fn calculate_drop_index(
        &self,
        target_id: &str,
        mouse_x: f32,
        mouse_y: f32,
        items_count: usize,
        list_direction: SortableListDirection,
    ) -> usize {
        // ターゲットの位置情報が必要
        let target_rect = match self.drop_target_rects.get(target_id) {
            Some(rect) => rect,
            None => return 0, // 位置情報がなければデフォルト位置
        };

        // リスト方向に基づいて位置を計算
        match list_direction {
            SortableListDirection::Vertical => {
                // 垂直リストの場合、Y座標から位置を計算
                let relative_y = mouse_y - target_rect.y;
                let item_height = target_rect.height / items_count as f32;
                let index = (relative_y / item_height).floor() as usize;
                index.min(items_count)
            }
            SortableListDirection::Horizontal => {
                // 水平リストの場合、X座標から位置を計算
                let relative_x = mouse_x - target_rect.x;
                let item_width = target_rect.width / items_count as f32;
                let index = (relative_x / item_width).floor() as usize;
                index.min(items_count)
            }
        }
    }
}

// ドラッグ＆ドロップの位置情報を格納するための構造体
#[derive(Debug, Clone, Copy)]
pub struct DropTargetRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

/// ソート可能なリスト向けのドラッグ＆ドロップコンポーネント
#[derive(Debug, Clone, PartialEq)]
pub struct SortableList {
    /// リストID
    pub list_id: String,
    /// リストアイテム（要素と一意のキーのペア）
    pub items: Vec<(Element, String)>,
    /// リストのレイアウト方向
    pub direction: SortableListDirection,
    /// コンテナスタイル
    pub container_style: Option<Style>,
    /// ドラッグ中のアイテムスタイル
    pub drag_item_style: Option<Style>,
    /// アイテム間のギャップ
    pub gap: f32,
    /// 項目がドロップされたときのイベントID
    pub on_reorder: Option<String>,
}

/// ソート可能なリストの方向
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortableListDirection {
    /// 垂直方向
    Vertical,
    /// 水平方向
    Horizontal,
}

impl Default for SortableListDirection {
    fn default() -> Self {
        Self::Vertical
    }
}

impl SortableList {
    /// 新しいソート可能なリストを作成
    pub fn new(list_id: impl Into<String>) -> Self {
        Self {
            list_id: list_id.into(),
            items: Vec::new(),
            direction: SortableListDirection::default(),
            container_style: None,
            drag_item_style: None,
            gap: 10.0,
            on_reorder: None,
        }
    }

    /// アイテムを追加
    pub fn add_item(mut self, item: Element, key: impl Into<String>) -> Self {
        self.items.push((item, key.into()));
        self
    }

    /// 複数のアイテムを追加
    pub fn with_items(mut self, items: Vec<(Element, impl Into<String>)>) -> Self {
        self.items = items
            .into_iter()
            .map(|(item, key)| (item, key.into()))
            .collect();
        self
    }

    /// リストの方向を設定
    pub fn with_direction(mut self, direction: SortableListDirection) -> Self {
        self.direction = direction;
        self
    }

    /// コンテナスタイルを設定
    pub fn with_container_style(mut self, style: Style) -> Self {
        self.container_style = Some(style);
        self
    }

    /// ドラッグ中のアイテムスタイルを設定
    pub fn with_drag_item_style(mut self, style: Style) -> Self {
        self.drag_item_style = Some(style);
        self
    }

    /// アイテム間のギャップを設定
    pub fn with_gap(mut self, gap: f32) -> Self {
        self.gap = gap;
        self
    }

    /// 並び替えイベントを設定
    pub fn on_reorder(mut self, event_id: impl Into<String>) -> Self {
        self.on_reorder = Some(event_id.into());
        self
    }

    fn get_flex_direction(&self) -> FlexDirection {
        match self.direction {
            SortableListDirection::Vertical => FlexDirection::Column,
            SortableListDirection::Horizontal => FlexDirection::Row,
        }
    }

    pub fn build(&self) -> Element {
        // Get the flex direction based on list direction
        let layout = Layout::new()
            .direction(self.get_flex_direction())
            .spacing(self.gap);

        // コンテナスタイル
        let style = self.container_style.unwrap_or_else(|| Style::new());

        // ドロップターゲットとしてコンテナを設定
        let container = DropTarget::new(
            Container::new()
                .with_layout(layout)
                .with_style(style)
                .into(),
        )
        .as_sortable_list(&self.list_id)
        .accept(DragDataType::Text) // 並べ替え用のデータはテキストとして扱う
        .same_list_only(true)
        .accept_operation(DragOperationType::Move);

        // 各アイテムをドラッグ可能に設定
        let mut children = Vec::new();
        for (index, (item, key)) in self.items.into_iter().enumerate() {
            // アイテムをドラッグ可能にラップ
            let draggable_item = Draggable::new(item)
                .with_data(DragDataType::Text, key.clone())
                .with_sort_index(&self.list_id, index)
                .with_operation_type(DragOperationType::Move);

            // ドラッグスタイルを追加
            let draggable_item = if let Some(drag_style) = &self.drag_item_style {
                draggable_item.with_drag_style(drag_style.clone())
            } else {
                draggable_item
            };

            children.push(draggable_item.into());
        }

        // コンテナにアイテムを追加
        let container_element = container.build();

        match container_element {
            Element::Container {
                attributes,
                events,
                children: _,
            } => Element::Container {
                attributes,
                events,
                children,
            },
            _ => container_element, // 通常はここには来ない
        }
    }
}

/// 複数要素選択のドラッグ＆ドロップサポート
#[derive(Debug, Default)]
pub struct MultiSelectionManager {
    /// 選択されている要素のIDセット
    selected_elements: HashMap<String, HashSet<String>>,
}

impl MultiSelectionManager {
    /// 新しい選択マネージャーを作成
    pub fn new() -> Self {
        Self::default()
    }

    /// 要素を選択に追加
    pub fn select_element(&mut self, group_id: &str, element_id: &str) {
        self.selected_elements
            .entry(group_id.to_string())
            .or_insert_with(HashSet::new)
            .insert(element_id.to_string());
    }

    /// 要素の選択を解除
    pub fn deselect_element(&mut self, group_id: &str, element_id: &str) {
        if let Some(selected) = self.selected_elements.get_mut(group_id) {
            selected.remove(element_id);

            // 空のグループを削除
            if selected.is_empty() {
                self.selected_elements.remove(group_id);
            }
        }
    }

    /// グループの選択をすべて解除
    pub fn clear_selection(&mut self, group_id: &str) {
        self.selected_elements.remove(group_id);
    }

    /// 要素が選択されているかどうかを確認
    pub fn is_selected(&self, group_id: &str, element_id: &str) -> bool {
        self.selected_elements
            .get(group_id)
            .map(|selected| selected.contains(element_id))
            .unwrap_or(false)
    }

    /// グループの選択要素数を取得
    pub fn selection_count(&self, group_id: &str) -> usize {
        self.selected_elements
            .get(group_id)
            .map(|selected| selected.len())
            .unwrap_or(0)
    }

    /// 選択されている要素のIDを取得
    pub fn get_selected_elements(&self, group_id: &str) -> Vec<String> {
        self.selected_elements
            .get(group_id)
            .map(|selected| selected.iter().cloned().collect())
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsl::{Container, Element, Text};

    #[test]
    fn test_draggable_component() {
        // ドラッグ可能なテキスト要素を作成
        let draggable = Draggable::new(Text::new("ドラッグしてください").into())
            .with_data(DragDataType::Text, "ドラッグデータ")
            .with_drag_style(Style::new().opacity(0.5))
            .on_drag_start("DRAG_START")
            .on_drag_end("DRAG_END");

        let element = draggable.build();

        // 属性の検証
        match element {
            Element::Container { attributes, .. } => {
                let mut has_draggable = false;
                let mut has_data = false;
                let mut has_drag_start = false;
                let mut has_drag_end = false;

                for attr in attributes {
                    match attr {
                        Attribute::String(key, value, _) => {
                            if key == "draggable" && value == "true" {
                                has_draggable = true;
                            }
                            if key == "data-drag-text-plain" && value == "ドラッグデータ" {
                                has_data = true;
                            }
                        }
                        Attribute::Event(name, event_id, _) => {
                            if name == "dragstart" && event_id == "DRAG_START" {
                                has_drag_start = true;
                            }
                            if name == "dragend" && event_id == "DRAG_END" {
                                has_drag_end = true;
                            }
                        }
                        _ => {}
                    }
                }

                assert!(has_draggable, "ドラッグ可能属性がありません");
                assert!(has_data, "ドラッグデータ属性がありません");
                assert!(has_drag_start, "ドラッグ開始イベントがありません");
                assert!(has_drag_end, "ドラッグ終了イベントがありません");
            }
            _ => panic!("ドラッグ可能要素はコンテナであるべきです"),
        }
    }

    #[test]
    fn test_drop_target_component() {
        // ドロップターゲットを作成
        let drop_target = DropTarget::new(Text::new("ここにドロップ").into())
            .accept(DragDataType::Text)
            .on_drag_over("DRAG_OVER")
            .on_drop("DROP");

        let element = drop_target.build();

        // 属性の検証
        match element {
            Element::Container { attributes, .. } => {
                let mut has_accept_types = false;
                let mut has_drag_over = false;
                let mut has_drop = false;

                for attr in attributes {
                    match attr {
                        Attribute::String(key, value, _) => {
                            if key == "data-accept-types" && value == "text/plain" {
                                has_accept_types = true;
                            }
                        }
                        Attribute::Event(name, event_id, _) => {
                            if name == "dragover" && event_id == "DRAG_OVER" {
                                has_drag_over = true;
                            }
                            if name == "drop" && event_id == "DROP" {
                                has_drop = true;
                            }
                        }
                        _ => {}
                    }
                }

                assert!(has_accept_types, "受け入れ型属性がありません");
                assert!(has_drag_over, "ドラッグオーバーイベントがありません");
                assert!(has_drop, "ドロップイベントがありません");
            }
            _ => panic!("ドロップターゲットはコンテナであるべきです"),
        }
    }

    #[test]
    fn test_drag_drop_interaction_manager() {
        let mut manager = DragDropInteractionManager::new();

        // ドロップターゲットを登録
        manager.register_drop_target("target1", vec![DragDataType::Text]);
        manager.register_drop_target("target2", vec![DragDataType::Json]);

        // ドラッグデータを設定
        let mut drag_data = HashMap::new();
        drag_data.insert("text/plain".to_string(), "テストデータ".to_string());

        manager.on_drag_start("source1", drag_data);

        // ドロップ可能性のテスト
        assert!(
            manager.can_drop("target1"),
            "テキストデータはtarget1にドロップ可能であるべき"
        );
        assert!(
            !manager.can_drop("target2"),
            "テキストデータはtarget2にドロップ不可であるべき"
        );
        assert!(
            !manager.can_drop("target3"),
            "未登録のターゲットにはドロップ不可であるべき"
        );

        // ドロップ処理のテスト
        let drop_result = manager.process_drop("target1");
        assert!(drop_result.is_some(), "ドロップ処理は成功すべき");

        if let Some(data) = drop_result {
            assert_eq!(data.get("text/plain"), Some(&"テストデータ".to_string()));
        }

        // ドラッグ終了
        manager.on_drag_end();
        assert!(manager.get_current_drag_data().is_none());
        assert!(manager.get_current_drag_element_id().is_none());
    }
}
