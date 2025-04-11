use crate::dsl::{Attribute, Component, Element, EventType, Style};
use crate::components::Container;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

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
    pub fn with_drag_image(mut self, image_url: impl Into<String>, offset_x: i32, offset_y: i32) -> Self {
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
}

impl Component for Draggable {
    fn build(self) -> Element {
        let mut attributes = Vec::new();
        
        // ドラッグ可能属性
        attributes.push(Attribute::String("draggable".to_string(), "true".to_string(), "".to_string()));
        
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
            attributes.push(Attribute::String("data-drag-image".to_string(), image.clone(), "".to_string()));
            
            if let Some((x, y)) = self.options.drag_image_offset {
                attributes.push(Attribute::String("data-drag-image-offset-x".to_string(), x.to_string(), "".to_string()));
                attributes.push(Attribute::String("data-drag-image-offset-y".to_string(), y.to_string(), "".to_string()));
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
            attributes.push(Attribute::String("data-drag-style".to_string(), style.to_string(), "".to_string()));
        }
        
        // コンテナ作成
        let container = Container::new().with_child(self.content);
        let mut element = container.build();
        
        // 属性を追加
        match element {
            Element::Container { ref mut attributes: container_attrs, children } => {
                container_attrs.extend(attributes);
                Element::Container { attributes: container_attrs.clone(), children }
            },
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
}

impl Component for DropTarget {
    fn build(self) -> Element {
        let mut attributes = Vec::new();
        
        // 受け入れるデータ型
        if !self.options.accept_types.is_empty() {
            let accept_types = self.options.accept_types.iter()
                .map(|t| t.as_mime_type())
                .collect::<Vec<_>>()
                .join(",");
            
            attributes.push(Attribute::String("data-accept-types".to_string(), accept_types, "".to_string()));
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
            attributes.push(Attribute::String("data-drop-allowed-style".to_string(), style.to_string(), "".to_string()));
        }
        
        if let Some(style) = &self.options.drop_denied_style {
            attributes.push(Attribute::String("data-drop-denied-style".to_string(), style.to_string(), "".to_string()));
        }
        
        // コンテナ作成
        let container = Container::new().with_child(self.content);
        let mut element = container.build();
        
        // 属性を追加
        match element {
            Element::Container { ref mut attributes: container_attrs, children } => {
                container_attrs.extend(attributes);
                Element::Container { attributes: container_attrs.clone(), children }
            },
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
        self.drop_targets.insert(element_id.to_string(), accept_types);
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dsl::{Element, Container, Text};
    use crate::styling::Style;
    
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
                        },
                        Attribute::Event(name, event_id, _) => {
                            if name == "dragstart" && event_id == "DRAG_START" {
                                has_drag_start = true;
                            }
                            if name == "dragend" && event_id == "DRAG_END" {
                                has_drag_end = true;
                            }
                        },
                        _ => {}
                    }
                }
                
                assert!(has_draggable, "ドラッグ可能属性がありません");
                assert!(has_data, "ドラッグデータ属性がありません");
                assert!(has_drag_start, "ドラッグ開始イベントがありません");
                assert!(has_drag_end, "ドラッグ終了イベントがありません");
            },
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
                        },
                        Attribute::Event(name, event_id, _) => {
                            if name == "dragover" && event_id == "DRAG_OVER" {
                                has_drag_over = true;
                            }
                            if name == "drop" && event_id == "DROP" {
                                has_drop = true;
                            }
                        },
                        _ => {}
                    }
                }
                
                assert!(has_accept_types, "受け入れ型属性がありません");
                assert!(has_drag_over, "ドラッグオーバーイベントがありません");
                assert!(has_drop, "ドロップイベントがありません");
            },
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
        assert!(manager.can_drop("target1"), "テキストデータはtarget1にドロップ可能であるべき");
        assert!(!manager.can_drop("target2"), "テキストデータはtarget2にドロップ不可であるべき");
        assert!(!manager.can_drop("target3"), "未登録のターゲットにはドロップ不可であるべき");
        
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