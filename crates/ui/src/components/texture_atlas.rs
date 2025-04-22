use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::dsl::{Dimension, Rect};
use crate::styling::Dimension as StylingDimension;

/// テクスチャ情報を表す構造体
#[derive(Debug, Clone)]
pub struct TextureInfo {
    /// テクスチャのID
    pub id: String,
    /// テクスチャの幅（ピクセル）
    pub width: u32,
    /// テクスチャの高さ（ピクセル）
    pub height: u32,
    /// テクスチャの生データ（RGBAバイト配列）
    pub data: Option<Vec<u8>>,
    /// テクスチャのUV座標（アトラス内の位置）
    pub uv_rect: Option<Rect>,
    /// メタデータ（任意の追加情報）
    pub metadata: HashMap<String, String>,
}

impl TextureInfo {
    /// 新しいテクスチャ情報を作成
    pub fn new(id: impl Into<String>, width: u32, height: u32) -> Self {
        Self {
            id: id.into(),
            width,
            height,
            data: None,
            uv_rect: None,
            metadata: HashMap::new(),
        }
    }

    /// テクスチャデータを設定
    pub fn with_data(mut self, data: Vec<u8>) -> Self {
        self.data = Some(data);
        self
    }

    /// メタデータを追加
    pub fn with_metadata(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.metadata.insert(key.into(), value.into());
        self
    }
}

/// テクスチャアトラスエントリ
#[derive(Debug, Clone)]
pub struct AtlasEntry {
    /// テクスチャ識別子
    pub id: String,
    /// アトラス内での矩形領域
    pub rect: Rect,
    /// オリジナルの幅
    pub original_width: u32,
    /// オリジナルの高さ
    pub original_height: u32,
    /// 回転（90度単位、0-3）
    pub rotation: u8,
}

/// パッキング戦略
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackingStrategy {
    /// 最初に合う場所に配置
    FirstFit,
    /// 最も面積効率の良い場所に配置
    BestFit,
    /// 最も幅が合う場所に配置
    WidthFit,
    /// 最も高さが合う場所に配置
    HeightFit,
}

/// テクスチャアトラス（スプライトシート）
#[derive(Debug)]
pub struct TextureAtlas {
    /// アトラスの幅
    pub width: u32,
    /// アトラスの高さ
    pub height: u32,
    /// パディング（テクスチャ間の余白）
    pub padding: u32,
    /// テクスチャエントリーのマップ
    entries: HashMap<String, AtlasEntry>,
    /// 空き領域のリスト（最適化のため）
    free_rects: Vec<Rect>,
    /// パッキング戦略
    strategy: PackingStrategy,
    /// アトラスのピクセルデータ
    pixel_data: Option<Vec<u8>>,
    /// 変更フラグ
    dirty: bool,
}

impl TextureAtlas {
    /// 新しいテクスチャアトラスを作成
    pub fn new(width: u32, height: u32) -> Self {
        let mut atlas = Self {
            width,
            height,
            padding: 1,
            entries: HashMap::new(),
            free_rects: Vec::new(),
            strategy: PackingStrategy::BestFit,
            pixel_data: None,
            dirty: true,
        };

        // 初期の空き領域を全体として設定
        atlas.reset();
        atlas
    }

    /// アトラスをリセット
    pub fn reset(&mut self) {
        self.entries.clear();
        self.free_rects.clear();
        self.free_rects.push(Rect {
            x: 0.0,
            y: 0.0,
            width: self.width as f32,
            height: self.height as f32,
        });
        self.dirty = true;
        self.pixel_data = None;
    }

    /// パディングを設定
    pub fn with_padding(mut self, padding: u32) -> Self {
        self.padding = padding;
        self
    }

    /// パッキング戦略を設定
    pub fn with_strategy(mut self, strategy: PackingStrategy) -> Self {
        self.strategy = strategy;
        self
    }

    /// テクスチャをアトラスに追加
    pub fn add_texture(&mut self, texture: &TextureInfo) -> Result<AtlasEntry, String> {
        // すでに同じIDが存在する場合はエラー
        if self.entries.contains_key(&texture.id) {
            return Err(format!("テクスチャID '{}' はすでに存在します", texture.id));
        }

        // テクスチャサイズ + パディング
        let width = texture.width + self.padding * 2;
        let height = texture.height + self.padding * 2;

        // 適切な空き領域を見つける
        let (rect_index, rect) = match self.find_free_rect(width, height) {
            Some(result) => result,
            None => return Err("アトラスに十分な空きスペースがありません".to_string()),
        };

        // 使用された領域を削除し、残りのスペースを分割
        self.free_rects.remove(rect_index);
        self.split_free_rect(rect, width, height);

        // テクスチャ配置位置（パディングを考慮）
        let x = rect.x + self.padding as f32;
        let y = rect.y + self.padding as f32;

        // エントリを作成
        let entry = AtlasEntry {
            id: texture.id.clone(),
            rect: Rect {
                x,
                y,
                width: texture.width as f32,
                height: texture.height as f32,
            },
            original_width: texture.width,
            original_height: texture.height,
            rotation: 0,
        };

        // エントリを追加
        self.entries.insert(texture.id.clone(), entry.clone());
        self.dirty = true;

        // テクスチャデータがある場合はピクセルデータを更新
        if let Some(data) = &texture.data {
            self.update_pixel_data(&entry, data);
        }

        Ok(entry)
    }

    /// テクスチャ配置に適した空き領域を見つける
    fn find_free_rect(&self, width: u32, height: u32) -> Option<(usize, Rect)> {
        let width_f = width as f32;
        let height_f = height as f32;

        let mut best_index = None;
        let mut best_rect = None;
        let mut best_score = f32::MAX;

        for (i, rect) in self.free_rects.iter().enumerate() {
            // この領域が十分な大きさか確認
            if rect.width < width_f || rect.height < height_f {
                continue;
            }

            // 選択戦略に基づいてスコアを計算
            let score = match self.strategy {
                PackingStrategy::FirstFit => {
                    // 最初に見つかった適切な領域
                    best_index = Some(i);
                    best_rect = Some(*rect);
                    break;
                }
                PackingStrategy::BestFit => {
                    // 面積の差が最小
                    (rect.width * rect.height) - (width_f * height_f)
                }
                PackingStrategy::WidthFit => {
                    // 幅の差が最小
                    rect.width - width_f
                }
                PackingStrategy::HeightFit => {
                    // 高さの差が最小
                    rect.height - height_f
                }
            };

            if best_index.is_none() || score < best_score {
                best_score = score;
                best_index = Some(i);
                best_rect = Some(*rect);
            }
        }

        best_index.map(|index| (index, best_rect.unwrap()))
    }

    /// 使用後の空き領域を分割
    fn split_free_rect(&mut self, rect: Rect, width: u32, height: u32) {
        let width_f = width as f32;
        let height_f = height as f32;

        // 幅方向に分割（右側）
        if rect.width > width_f {
            self.free_rects.push(Rect {
                x: rect.x + width_f,
                y: rect.y,
                width: rect.width - width_f,
                height: rect.height,
            });
        }

        // 高さ方向に分割（下側）
        if rect.height > height_f {
            self.free_rects.push(Rect {
                x: rect.x,
                y: rect.y + height_f,
                width: rect.width,
                height: rect.height - height_f,
            });
        }

        // 空き領域の最適化（オプション）
        self.optimize_free_rects();
    }

    /// 重複する空き領域を最適化
    fn optimize_free_rects(&mut self) {
        // 重複する領域をマージしたり、含まれる領域を削除するなどの最適化
        // 実装は複雑になるため、簡略化しています
    }

    /// テクスチャ位置情報を取得
    pub fn get_entry(&self, id: &str) -> Option<&AtlasEntry> {
        self.entries.get(id)
    }

    /// ピクセルデータを更新
    fn update_pixel_data(&mut self, entry: &AtlasEntry, data: &[u8]) {
        // ピクセルデータの初期化（必要な場合）
        if self.pixel_data.is_none() {
            let size = (self.width * self.height * 4) as usize;
            self.pixel_data = Some(vec![0; size]);
        }

        let pixel_data = self.pixel_data.as_mut().unwrap();
        let dest_stride = self.width * 4;
        let src_stride = entry.original_width * 4;

        // テクスチャデータをコピー
        let x = entry.rect.x as u32;
        let y = entry.rect.y as u32;
        let width = entry.original_width;
        let height = entry.original_height;

        for row in 0..height {
            let src_offset = (row * src_stride) as usize;
            let dest_offset = ((y + row) * dest_stride + x * 4) as usize;
            let src_row = &data[src_offset..(src_offset + src_stride as usize)];
            let dest_row = &mut pixel_data[dest_offset..(dest_offset + src_stride as usize)];
            dest_row.copy_from_slice(src_row);
        }

        self.dirty = true;
    }

    /// ピクセルデータを取得
    pub fn get_pixel_data(&self) -> Option<&[u8]> {
        self.pixel_data.as_ref().map(|data| data.as_slice())
    }

    /// テクスチャUV座標を取得（0.0-1.0の範囲の正規化された座標）
    pub fn get_texture_uv(&self, id: &str) -> Option<Rect> {
        self.entries.get(id).map(|entry| Rect {
            x: entry.rect.x / self.width as f32,
            y: entry.rect.y / self.height as f32,
            width: entry.rect.width / self.width as f32,
            height: entry.rect.height / self.height as f32,
        })
    }

    /// アトラスの状態をダンプ（デバッグ用）
    pub fn dump_state(&self) -> String {
        let mut result = format!("テクスチャアトラス {}x{}\n", self.width, self.height);
        result.push_str("登録テクスチャ:\n");

        for (id, entry) in &self.entries {
            result.push_str(&format!(
                "  {} - 位置: ({:.1}, {:.1}) サイズ: {:.1}x{:.1}\n",
                id, entry.rect.x, entry.rect.y, entry.rect.width, entry.rect.height
            ));
        }

        result.push_str("空き領域:\n");
        for (i, rect) in self.free_rects.iter().enumerate() {
            result.push_str(&format!(
                "  #{} - 位置: ({:.1}, {:.1}) サイズ: {:.1}x{:.1}\n",
                i, rect.x, rect.y, rect.width, rect.height
            ));
        }

        result
    }
}

/// テクスチャアトラスマネージャー（複数のアトラスを管理）
#[derive(Debug, Clone)]
pub struct TextureAtlasManager {
    /// アトラス一覧
    atlases: Arc<Mutex<Vec<TextureAtlas>>>,
    /// テクスチャ情報のマップ
    textures: Arc<Mutex<HashMap<String, TextureInfo>>>,
    /// デフォルトのアトラスサイズ
    default_size: (u32, u32),
    /// 自動でアトラスを追加するかどうか
    auto_create: bool,
}

impl TextureAtlasManager {
    /// 新しいテクスチャアトラスマネージャーを作成
    pub fn new() -> Self {
        Self {
            atlases: Arc::new(Mutex::new(Vec::new())),
            textures: Arc::new(Mutex::new(HashMap::new())),
            default_size: (1024, 1024),
            auto_create: true,
        }
    }

    /// デフォルトのアトラスサイズを設定
    pub fn with_default_size(mut self, width: u32, height: u32) -> Self {
        self.default_size = (width, height);
        self
    }

    /// 自動アトラス作成設定
    pub fn with_auto_create(mut self, auto_create: bool) -> Self {
        self.auto_create = auto_create;
        self
    }

    /// 新しいアトラスを追加
    pub fn add_atlas(&self, width: u32, height: u32) -> usize {
        let mut atlases = self.atlases.lock().unwrap();
        let index = atlases.len();
        atlases.push(TextureAtlas::new(width, height));
        index
    }

    /// テクスチャをアトラスに追加
    pub fn add_texture(&self, texture: TextureInfo) -> Result<(usize, AtlasEntry), String> {
        // テクスチャ情報を保存
        {
            let mut textures = self.textures.lock().unwrap();
            textures.insert(texture.id.clone(), texture.clone());
        }

        let mut atlases = self.atlases.lock().unwrap();

        // アトラスが一つもなければ作成
        if atlases.is_empty() && self.auto_create {
            atlases.push(TextureAtlas::new(self.default_size.0, self.default_size.1));
        }

        // 各アトラスに追加を試みる
        for (index, atlas) in atlases.iter_mut().enumerate() {
            match atlas.add_texture(&texture) {
                Ok(entry) => return Ok((index, entry)),
                Err(_) => continue, // このアトラスでは配置できなかった
            }
        }

        // すべてのアトラスに追加できなかった場合
        if self.auto_create {
            // 新しいアトラスを作成して追加
            let index = atlases.len();
            let mut new_atlas = TextureAtlas::new(self.default_size.0, self.default_size.1);
            match new_atlas.add_texture(&texture) {
                Ok(entry) => {
                    atlases.push(new_atlas);
                    Ok((index, entry))
                }
                Err(e) => Err(format!("新しいアトラスにも追加できませんでした: {}", e)),
            }
        } else {
            Err("すべてのアトラスが満杯で、自動作成が無効です".to_string())
        }
    }

    /// テクスチャ情報を取得
    pub fn get_texture_info(&self, id: &str) -> Option<TextureInfo> {
        let textures = self.textures.lock().unwrap();
        textures.get(id).cloned()
    }

    /// テクスチャの配置情報を取得
    pub fn find_texture(&self, id: &str) -> Option<(usize, AtlasEntry)> {
        let atlases = self.atlases.lock().unwrap();
        for (index, atlas) in atlases.iter().enumerate() {
            if let Some(entry) = atlas.get_entry(id) {
                return Some((index, entry.clone()));
            }
        }
        None
    }

    /// アトラスを取得
    pub fn get_atlas(&self, index: usize) -> Option<TextureAtlas> {
        let atlases = self.atlases.lock().unwrap();
        atlases.get(index).cloned()
    }

    /// すべてのアトラスを再構築
    pub fn rebuild_all(&self) -> Result<(), String> {
        let textures = self.textures.lock().unwrap();
        let texture_list: Vec<TextureInfo> = textures.values().cloned().collect();
        drop(textures);

        let mut atlases = self.atlases.lock().unwrap();
        // 全アトラスをリセット
        for atlas in atlases.iter_mut() {
            atlas.reset();
        }

        // テクスチャを再配置
        for texture in texture_list {
            let mut placed = false;
            for atlas in atlases.iter_mut() {
                if let Ok(_) = atlas.add_texture(&texture) {
                    placed = true;
                    break;
                }
            }

            if !placed && self.auto_create {
                // 新しいアトラスを作成
                let mut new_atlas = TextureAtlas::new(self.default_size.0, self.default_size.1);
                if let Ok(_) = new_atlas.add_texture(&texture) {
                    atlases.push(new_atlas);
                } else {
                    return Err(format!(
                        "テクスチャ '{}' をアトラスに配置できません",
                        texture.id
                    ));
                }
            } else if !placed {
                return Err(format!(
                    "テクスチャ '{}' をアトラスに配置できません",
                    texture.id
                ));
            }
        }

        Ok(())
    }
}

/// テクスチャアトラスの使用例
pub fn texture_atlas_example() {
    // テクスチャアトラスマネージャーを作成
    let manager = TextureAtlasManager::new()
        .with_default_size(512, 512)
        .with_auto_create(true);

    // アトラスを追加
    let atlas_index = manager.add_atlas(512, 512);
    println!("アトラス #{} を作成しました", atlas_index);

    // テクスチャを追加
    let texture1 = TextureInfo::new("texture1", 64, 64).with_metadata("type", "sprite");

    match manager.add_texture(texture1) {
        Ok((atlas_idx, entry)) => {
            println!(
                "テクスチャを追加しました: アトラス #{}, 位置: ({}, {})",
                atlas_idx, entry.rect.x, entry.rect.y
            );
        }
        Err(e) => {
            println!("テクスチャの追加に失敗しました: {}", e);
        }
    }

    // 複数のテクスチャを追加してみる
    for i in 2..=20 {
        let size = 16 + (i % 5) * 16; // いろいろなサイズ
        let texture = TextureInfo::new(format!("texture{}", i), size, size);

        if let Ok((atlas_idx, _)) = manager.add_texture(texture) {
            println!("テクスチャ {} をアトラス #{} に追加しました", i, atlas_idx);
        }
    }

    // テクスチャ情報を取得
    if let Some(info) = manager.get_texture_info("texture1") {
        println!("テクスチャ1の情報: {}x{}", info.width, info.height);
    }

    // テクスチャの配置情報を取得
    if let Some((atlas_idx, entry)) = manager.find_texture("texture5") {
        println!(
            "テクスチャ5の配置: アトラス #{}, UV: ({:.2}, {:.2}, {:.2}, {:.2})",
            atlas_idx, entry.rect.x, entry.rect.y, entry.rect.width, entry.rect.height
        );
    }

    // アトラスの状態をダンプ
    if let Some(atlas) = manager.get_atlas(0) {
        println!("\nアトラスの状態:\n{}", atlas.dump_state());
    }
}

// Define a simple Rect struct since it's not available in the dsl module
#[derive(Debug, Clone, Copy)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}
