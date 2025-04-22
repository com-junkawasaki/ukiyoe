use hokusai_ui::{
    components::texture_atlas::{
        AtlasEntry, PackingStrategy, TextureAtlas, TextureAtlasManager, TextureInfo,
    },
    dsl::Rect,
};

#[test]
fn test_texture_info_creation() {
    let info = TextureInfo::new("test_texture", 64, 64)
        .with_data(vec![0; 64 * 64 * 4])
        .with_metadata("category", "sprite");

    assert_eq!(info.id, "test_texture");
    assert_eq!(info.width, 64);
    assert_eq!(info.height, 64);
    assert_eq!(info.data.as_ref().unwrap().len(), 64 * 64 * 4);
    assert_eq!(info.metadata.get("category"), Some(&"sprite".to_string()));
}

#[test]
fn test_texture_atlas_creation() {
    let mut atlas = TextureAtlas::new(512, 512)
        .with_padding(2)
        .with_strategy(PackingStrategy::BestFit);

    // 空のアトラスに配置可能かを確認
    let texture1 = TextureInfo::new("texture1", 64, 64).with_data(vec![0; 64 * 64 * 4]);

    let result1 = atlas.add_texture(&texture1);
    assert!(
        result1.is_ok(),
        "テクスチャの追加に失敗しました: {:?}",
        result1.err()
    );

    // パックされたエントリを取得
    let entry1 = result1.unwrap();
    assert_eq!(entry1.id, "texture1");
    assert_eq!(entry1.original_width, 64);
    assert_eq!(entry1.original_height, 64);

    // アトラスからエントリを取得
    let retrieved_entry = atlas.get_entry("texture1");
    assert!(retrieved_entry.is_some(), "エントリが見つかりません");

    // 2つ目のテクスチャを追加
    let texture2 = TextureInfo::new("texture2", 128, 32).with_data(vec![0; 128 * 32 * 4]);

    let result2 = atlas.add_texture(&texture2);
    assert!(
        result2.is_ok(),
        "2つ目のテクスチャの追加に失敗しました: {:?}",
        result2.err()
    );

    // 大きすぎるテクスチャを追加
    let texture_large =
        TextureInfo::new("texture_large", 1024, 1024).with_data(vec![0; 1024 * 1024 * 4]);

    let result_large = atlas.add_texture(&texture_large);
    assert!(
        result_large.is_err(),
        "大きすぎるテクスチャが追加されるべきではありません"
    );
}

#[test]
fn test_atlas_uv_coordinates() {
    let mut atlas = TextureAtlas::new(256, 256);

    // テクスチャを追加
    let texture = TextureInfo::new("uv_test", 64, 64).with_data(vec![0; 64 * 64 * 4]);

    let result = atlas.add_texture(&texture);
    assert!(result.is_ok());

    // UVを取得
    let uv = atlas.get_texture_uv("uv_test");
    assert!(uv.is_some(), "UVが見つかりません");

    let uv_rect = uv.unwrap();
    // アトラスサイズが256x256で、テクスチャが64x64なので、UVは0〜0.25の範囲のはず
    assert!(uv_rect.x >= 0.0 && uv_rect.x <= 1.0);
    assert!(uv_rect.y >= 0.0 && uv_rect.y <= 1.0);
    assert!(uv_rect.width > 0.0 && uv_rect.width <= 0.25 + 0.01); // 浮動小数点誤差を考慮
    assert!(uv_rect.height > 0.0 && uv_rect.height <= 0.25 + 0.01); // 浮動小数点誤差を考慮
}

#[test]
fn test_atlas_manager() {
    let manager = TextureAtlasManager::new()
        .with_default_size(512, 512)
        .with_auto_create(true);

    // 複数のテクスチャを追加
    let texture1 = TextureInfo::new("managed1", 64, 64).with_data(vec![0; 64 * 64 * 4]);

    let texture2 = TextureInfo::new("managed2", 128, 128).with_data(vec![0; 128 * 128 * 4]);

    let texture3 = TextureInfo::new("managed3", 256, 256).with_data(vec![0; 256 * 256 * 4]);

    // 追加結果を確認
    let result1 = manager.add_texture(texture1);
    assert!(
        result1.is_ok(),
        "テクスチャ1の追加に失敗しました: {:?}",
        result1.err()
    );

    let result2 = manager.add_texture(texture2);
    assert!(
        result2.is_ok(),
        "テクスチャ2の追加に失敗しました: {:?}",
        result2.err()
    );

    let result3 = manager.add_texture(texture3);
    assert!(
        result3.is_ok(),
        "テクスチャ3の追加に失敗しました: {:?}",
        result3.err()
    );

    // テクスチャの検索
    let found1 = manager.find_texture("managed1");
    assert!(found1.is_some(), "テクスチャ1が見つかりません");

    let found2 = manager.find_texture("managed2");
    assert!(found2.is_some(), "テクスチャ2が見つかりません");

    let found3 = manager.find_texture("managed3");
    assert!(found3.is_some(), "テクスチャ3が見つかりません");

    // 存在しないテクスチャの検索
    let not_found = manager.find_texture("nonexistent");
    assert!(
        not_found.is_none(),
        "存在しないテクスチャが見つかってしまいました"
    );
}

#[test]
fn test_atlas_packing_efficiency() {
    // パッキング効率のテスト
    let mut atlas = TextureAtlas::new(512, 512);

    // 複数のテクスチャをパッキング
    let textures = vec![
        TextureInfo::new("eff1", 32, 32).with_data(vec![0; 32 * 32 * 4]),
        TextureInfo::new("eff2", 64, 32).with_data(vec![0; 64 * 32 * 4]),
        TextureInfo::new("eff3", 16, 128).with_data(vec![0; 16 * 128 * 4]),
        TextureInfo::new("eff4", 64, 64).with_data(vec![0; 64 * 64 * 4]),
        TextureInfo::new("eff5", 128, 64).with_data(vec![0; 128 * 64 * 4]),
        TextureInfo::new("eff6", 32, 32).with_data(vec![0; 32 * 32 * 4]),
        TextureInfo::new("eff7", 96, 32).with_data(vec![0; 96 * 32 * 4]),
        TextureInfo::new("eff8", 24, 48).with_data(vec![0; 24 * 48 * 4]),
    ];

    // すべてのテクスチャを追加
    let mut added_count = 0;
    for texture in textures {
        if atlas.add_texture(&texture).is_ok() {
            added_count += 1;
        }
    }

    // 少なくとも7つのテクスチャを追加できることを期待
    assert!(
        added_count >= 7,
        "パッキング効率が低すぎます。追加されたテクスチャ数: {}",
        added_count
    );
}
