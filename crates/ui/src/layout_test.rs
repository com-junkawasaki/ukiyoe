use super::*;
use crate::styling::Dimension;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::styling::Dimension;

    mod layout_tests {
        use super::*;
        use crate::layout::{AlignItems, FlexDirection, JustifyContent, Layout};
        use crate::styling::Dimension;

        #[test]
        /// 重要度: 5 - レイアウトの基本機能
        fn test_layout_creation() {
            // Test default layout
            let layout = Layout::new();

            // Direction is Row by default
            assert_eq!(layout.direction, Some(FlexDirection::Row));
            assert_eq!(layout.justify_content, Some(JustifyContent::FlexStart));
            assert_eq!(layout.align_items, Some(AlignItems::FlexStart));

            // Padding and margin are 0 by default
            assert_eq!(
                layout.padding,
                [
                    Some(Dimension::Pixels(0.0)),
                    Some(Dimension::Pixels(0.0)),
                    Some(Dimension::Pixels(0.0)),
                    Some(Dimension::Pixels(0.0))
                ]
            );
            assert_eq!(
                layout.margin,
                [
                    Some(Dimension::Pixels(0.0)),
                    Some(Dimension::Pixels(0.0)),
                    Some(Dimension::Pixels(0.0)),
                    Some(Dimension::Pixels(0.0))
                ]
            );

            // Gap, grow, and shrink defaults
            assert_eq!(layout.gap, Some(Dimension::Pixels(0.0)));
            assert_eq!(layout.grow, Some(0.0));
            assert_eq!(layout.shrink, Some(1.0));
        }

        #[test]
        /// 重要度: 5 - 方向設定
        fn test_layout_direction() {
            // Test column direction
            let layout = Layout::new().direction(FlexDirection::Column);
            assert_eq!(layout.direction, Some(FlexDirection::Column));

            // Test row reverse
            let layout = Layout::new().direction(FlexDirection::RowReverse);
            assert_eq!(layout.direction, Some(FlexDirection::RowReverse));

            // Test column reverse
            let layout = Layout::new().direction(FlexDirection::ColumnReverse);
            assert_eq!(layout.direction, Some(FlexDirection::ColumnReverse));
        }

        #[test]
        /// 重要度: 4 - 配置と整列
        fn test_layout_alignment() {
            // Test center alignment
            let layout = Layout::new()
                .justify_content(JustifyContent::Center)
                .align_items(AlignItems::Center);

            assert_eq!(layout.justify_content, Some(JustifyContent::Center));
            assert_eq!(layout.align_items, Some(AlignItems::Center));

            // Test space between/stretch
            let layout = Layout::new()
                .justify_content(JustifyContent::SpaceBetween)
                .align_items(AlignItems::Stretch);

            assert_eq!(layout.justify_content, Some(JustifyContent::SpaceBetween));
            assert_eq!(layout.align_items, Some(AlignItems::Stretch));
        }

        #[test]
        /// 重要度: 4 - マージンとパディング
        fn test_layout_margin_padding() {
            // Test uniform margin/padding
            let layout = Layout::new().margin(10.0).padding(5.0);

            assert_eq!(
                layout.margin,
                [
                    Some(Dimension::Pixels(10.0)),
                    Some(Dimension::Pixels(10.0)),
                    Some(Dimension::Pixels(10.0)),
                    Some(Dimension::Pixels(10.0))
                ]
            );
            assert_eq!(
                layout.padding,
                [
                    Some(Dimension::Pixels(5.0)),
                    Some(Dimension::Pixels(5.0)),
                    Some(Dimension::Pixels(5.0)),
                    Some(Dimension::Pixels(5.0))
                ]
            );

            // Test non-uniform margin/padding
            let layout = Layout::new()
                .margin_trbl(10.0, 20.0, 30.0, 40.0)
                .padding_trbl(5.0, 15.0, 25.0, 35.0);

            assert_eq!(
                layout.margin,
                [
                    Some(Dimension::Pixels(10.0)),
                    Some(Dimension::Pixels(20.0)),
                    Some(Dimension::Pixels(30.0)),
                    Some(Dimension::Pixels(40.0))
                ]
            );
            assert_eq!(
                layout.padding,
                [
                    Some(Dimension::Pixels(5.0)),
                    Some(Dimension::Pixels(15.0)),
                    Some(Dimension::Pixels(25.0)),
                    Some(Dimension::Pixels(35.0))
                ]
            );
        }

        #[test]
        /// 重要度: 3 - フレックス成長と縮小
        fn test_layout_grow_shrink() {
            // Test grow/shrink
            let layout = Layout::new().grow(1.0).shrink(0.5);

            assert_eq!(layout.grow, Some(1.0));
            assert_eq!(layout.shrink, Some(0.5));
        }

        #[test]
        /// 重要度: 4 - ギャップ設定
        fn test_layout_gap() {
            // Test gap
            let layout = Layout::new().gap(15.0);
            assert_eq!(layout.gap, Some(Dimension::Pixels(15.0)));
        }

        #[test]
        /// 重要度: 5 - チェーン呼び出し
        fn test_method_chaining() {
            let layout = Layout::new()
                .direction(FlexDirection::Column)
                .justify_content(JustifyContent::Center)
                .align_items(AlignItems::Center)
                .margin(10.0)
                .padding(5.0)
                .gap(8.0)
                .grow(1.0);

            assert_eq!(layout.direction, Some(FlexDirection::Column));
            assert_eq!(layout.justify_content, Some(JustifyContent::Center));
            assert_eq!(layout.align_items, Some(AlignItems::Center));
            assert_eq!(
                layout.margin,
                [
                    Some(Dimension::Pixels(10.0)),
                    Some(Dimension::Pixels(10.0)),
                    Some(Dimension::Pixels(10.0)),
                    Some(Dimension::Pixels(10.0))
                ]
            );
            assert_eq!(
                layout.padding,
                [
                    Some(Dimension::Pixels(5.0)),
                    Some(Dimension::Pixels(5.0)),
                    Some(Dimension::Pixels(5.0)),
                    Some(Dimension::Pixels(5.0))
                ]
            );
            assert_eq!(layout.gap, Some(Dimension::Pixels(8.0)));
            assert_eq!(layout.grow, Some(1.0));
        }

        #[test]
        /// 重要度: 5 - レイアウトのシリアライゼーション
        fn test_layout_serialization() {
            let layout = Layout::new()
                .direction(FlexDirection::Row)
                .padding(5.0)
                .gap(8.0)
                .grow(1.0);

            let serialized = serde_json::to_string(&layout).unwrap();
            let deserialized: Layout = serde_json::from_str(&serialized).unwrap();

            assert_eq!(deserialized.direction, Some(FlexDirection::Row));
            assert_eq!(deserialized.padding, [Some(Dimension::Pixels(5.0)); 4]);
            assert_eq!(deserialized.gap, Some(Dimension::Pixels(8.0)));
            assert_eq!(deserialized.grow, Some(1.0));
        }

        #[test]
        /// 重要度: 5 - デフォルトレイアウトの検証
        fn test_default_layout() {
            let layout = Layout::new();
            assert_eq!(layout.direction, None);
            assert_eq!(layout.justify_content, None);
            assert_eq!(layout.align_items, None);
            assert_eq!(layout.padding, [None::<Dimension>; 4]);
            assert_eq!(layout.margin, [None::<Dimension>; 4]);
            assert_eq!(layout.gap, None);
            assert_eq!(layout.grow, None);
            assert_eq!(layout.shrink, None);
            assert_eq!(layout.overflow, false);
        }

        #[test]
        /// 重要度: 5 - 方向の設定
        fn test_set_direction() {
            let layout = Layout::new().direction(FlexDirection::Column);
            assert_eq!(layout.direction, Some(FlexDirection::Column));

            let layout = Layout::new().direction(FlexDirection::RowReverse);
            assert_eq!(layout.direction, Some(FlexDirection::RowReverse));

            let layout = Layout::new().direction(FlexDirection::ColumnReverse);
            assert_eq!(layout.direction, Some(FlexDirection::ColumnReverse));
        }

        #[test]
        /// 重要度: 5 - 配置プロパティの設定
        fn test_set_alignment() {
            let layout = Layout::new()
                .justify_content(JustifyContent::Center)
                .align_items(AlignItems::Center);
            assert_eq!(layout.justify_content, Some(JustifyContent::Center));
            assert_eq!(layout.align_items, Some(AlignItems::Center));

            let layout = Layout::new()
                .justify_content(JustifyContent::SpaceBetween)
                .align_items(AlignItems::Stretch);
            assert_eq!(layout.justify_content, Some(JustifyContent::SpaceBetween));
            assert_eq!(layout.align_items, Some(AlignItems::Stretch));
        }

        #[test]
        /// 重要度: 5 - パディングとマージンの設定
        fn test_set_padding_margin() {
            let layout = Layout::new().padding(5.0).margin(10.0);
            assert_eq!(layout.margin, [Some(Dimension::Pixels(10.0)); 4]);
            assert_eq!(layout.padding, [Some(Dimension::Pixels(5.0)); 4]);

            let layout = Layout::new()
                .padding_trbl(5.0, 15.0, 25.0, 35.0)
                .margin_trbl(10.0, 20.0, 30.0, 40.0);
            assert_eq!(
                layout.margin,
                [
                    Some(Dimension::Pixels(10.0)),
                    Some(Dimension::Pixels(20.0)),
                    Some(Dimension::Pixels(30.0)),
                    Some(Dimension::Pixels(40.0))
                ]
            );
            assert_eq!(
                layout.padding,
                [
                    Some(Dimension::Pixels(5.0)),
                    Some(Dimension::Pixels(15.0)),
                    Some(Dimension::Pixels(25.0)),
                    Some(Dimension::Pixels(35.0))
                ]
            );
        }

        #[test]
        /// 重要度: 5 - 成長、縮小、ギャップの設定
        fn test_set_grow_shrink_gap() {
            let layout = Layout::new().grow(1.0).shrink(0.5);
            assert_eq!(layout.grow, Some(1.0));
            assert_eq!(layout.shrink, Some(0.5));

            let layout = Layout::new().gap(15.0);
            assert_eq!(layout.gap, Some(Dimension::Pixels(15.0)));

            let layout = Layout::new().gap_dim(Dimension::Percent(5.0));
            assert_eq!(layout.gap, Some(Dimension::Percent(5.0)));
        }

        #[test]
        /// 重要度: 5 - レイアウト全体の作成とアクセス
        fn test_layout_creation_and_access() {
            let layout = Layout::new()
                .direction(FlexDirection::Column)
                .justify_content(JustifyContent::Center)
                .align_items(AlignItems::Center)
                .margin(10.0)
                .padding(5.0)
                .gap(8.0)
                .grow(1.0);

            assert_eq!(layout.direction, Some(FlexDirection::Column));
            assert_eq!(layout.justify_content, Some(JustifyContent::Center));
            assert_eq!(layout.align_items, Some(AlignItems::Center));
            assert_eq!(layout.margin, [Some(Dimension::Pixels(10.0)); 4]);
            assert_eq!(layout.padding, [Some(Dimension::Pixels(5.0)); 4]);
            assert_eq!(layout.gap, Some(Dimension::Pixels(8.0)));
            assert_eq!(layout.grow, Some(1.0));
        }
    }
}

#[cfg(test)]
mod responsive_layout_tests {
    use super::*;
    use crate::layout::{
        AlignContent, Breakpoints, FlexDirection, FlexWrap, JustifyContent, Layout,
        MediaQueryCondition, MediaQueryExpression, MediaQueryFeature, MediaQueryOperator,
        Orientation, ResponsiveLayout,
    };
    use crate::styling::Dimension;

    #[test]
    fn test_responsive_layout_creation() {
        // 基本レイアウトを作成
        let base_layout = Layout::new().direction(FlexDirection::Column).padding(10.0);

        // レスポンシブレイアウトを作成
        let responsive_layout = ResponsiveLayout::new(base_layout.clone());

        // 基本レイアウトが正しく設定されていることを確認
        assert_eq!(responsive_layout.base, base_layout);
        assert!(responsive_layout.conditions.is_empty());
    }

    #[test]
    fn test_responsive_layout_with_conditions() {
        // 基本レイアウト
        let base_layout = Layout::new().direction(FlexDirection::Column).padding(10.0);

        // モバイル用レイアウト
        let mobile_layout = Layout::new()
            .direction(FlexDirection::Column)
            .padding(5.0)
            .gap(5.0);

        // タブレット用レイアウト
        let tablet_layout = Layout::new()
            .direction(FlexDirection::Row)
            .wrap(FlexWrap::Wrap)
            .padding(8.0)
            .gap(10.0);

        // レスポンシブレイアウトを作成
        let responsive_layout = ResponsiveLayout::new(base_layout)
            .with_mobile_layout(mobile_layout.clone())
            .with_tablet_layout(tablet_layout.clone());

        // 条件付きレイアウトが正しく追加されていることを確認
        assert_eq!(responsive_layout.conditions.len(), 2);

        // モバイル条件
        let (mobile_condition, actual_mobile_layout) = &responsive_layout.conditions[0];
        assert_eq!(actual_mobile_layout, &mobile_layout);

        // タブレット条件
        let (tablet_condition, actual_tablet_layout) = &responsive_layout.conditions[1];
        assert_eq!(actual_tablet_layout, &tablet_layout);
    }

    #[test]
    fn test_layout_for_viewport() {
        // 基本レイアウト
        let base_layout = Layout::new().direction(FlexDirection::Column).padding(10.0);

        // モバイル用レイアウト
        let mobile_layout = Layout::new().direction(FlexDirection::Column).padding(5.0);

        // タブレット用レイアウト
        let tablet_layout = Layout::new().direction(FlexDirection::Row).padding(8.0);

        // デスクトップ用レイアウト
        let desktop_layout = Layout::new()
            .direction(FlexDirection::Row)
            .justify_content(JustifyContent::SpaceAround)
            .align_items(AlignItems::Center)
            .padding(15.0);

        // レスポンシブレイアウトを作成
        let responsive_layout = ResponsiveLayout::new(base_layout)
            .with_mobile_layout(mobile_layout)
            .with_tablet_layout(tablet_layout)
            .with_desktop_layout(desktop_layout);

        // モバイルビューポートの場合のレイアウト
        let mobile_result = responsive_layout.get_layout_for_viewport(400.0, 800.0);
        assert_eq!(mobile_result.direction, Some(FlexDirection::Column));
        assert_eq!(mobile_result.padding[0], Some(Dimension::Pixels(5.0)));

        // タブレットビューポートの場合のレイアウト
        let tablet_result = responsive_layout.get_layout_for_viewport(800.0, 1000.0);
        assert_eq!(tablet_result.direction, Some(FlexDirection::Row));
        assert_eq!(tablet_result.padding[0], Some(Dimension::Pixels(8.0)));

        // デスクトップビューポートの場合のレイアウト
        let desktop_result = responsive_layout.get_layout_for_viewport(1200.0, 900.0);
        assert_eq!(desktop_result.direction, Some(FlexDirection::Row));
        assert_eq!(
            desktop_result.justify_content,
            Some(JustifyContent::SpaceAround)
        );
        assert_eq!(desktop_result.align_items, Some(AlignItems::Center));
        assert_eq!(desktop_result.padding[0], Some(Dimension::Pixels(15.0)));
    }

    #[test]
    fn test_media_query_evaluation() {
        // 基本レイアウトを作成
        let base_layout = Layout::new();
        let responsive_layout = ResponsiveLayout::new(base_layout);

        // 単純な条件
        let min_width_condition = MediaQueryCondition {
            first: MediaQueryExpression::Feature(MediaQueryFeature::MinWidth(Dimension::Pixels(
                800.0,
            ))),
            operator: None,
            second: None,
        };

        // AND条件
        let and_condition = MediaQueryCondition {
            first: MediaQueryExpression::Feature(MediaQueryFeature::MinWidth(Dimension::Pixels(
                600.0,
            ))),
            operator: Some(MediaQueryOperator::And),
            second: Some(Box::new(MediaQueryExpression::Feature(
                MediaQueryFeature::MaxWidth(Dimension::Pixels(1000.0)),
            ))),
        };

        // OR条件
        let or_condition = MediaQueryCondition {
            first: MediaQueryExpression::Feature(MediaQueryFeature::MaxWidth(Dimension::Pixels(
                600.0,
            ))),
            operator: Some(MediaQueryOperator::Or),
            second: Some(Box::new(MediaQueryExpression::Feature(
                MediaQueryFeature::MinWidth(Dimension::Pixels(1200.0)),
            ))),
        };

        // NOT条件
        let not_condition = MediaQueryCondition {
            first: MediaQueryExpression::Feature(MediaQueryFeature::MinWidth(Dimension::Pixels(
                800.0,
            ))),
            operator: Some(MediaQueryOperator::Not),
            second: None,
        };

        // 方向条件
        let orientation_condition = MediaQueryCondition {
            first: MediaQueryExpression::Feature(MediaQueryFeature::Orientation(
                Orientation::Portrait,
            )),
            operator: None,
            second: None,
        };

        // 条件の評価をテスト
        // 小さいビューポート (500x800)
        let small_viewport_result1 =
            responsive_layout.evaluate_condition(&min_width_condition, 500.0, 800.0);
        let small_viewport_result2 =
            responsive_layout.evaluate_condition(&and_condition, 500.0, 800.0);
        let small_viewport_result3 =
            responsive_layout.evaluate_condition(&or_condition, 500.0, 800.0);
        let small_viewport_result4 =
            responsive_layout.evaluate_condition(&not_condition, 500.0, 800.0);
        let small_viewport_result5 =
            responsive_layout.evaluate_condition(&orientation_condition, 500.0, 800.0);

        assert!(!small_viewport_result1); // 500 < 800なのでfalse
        assert!(!small_viewport_result2); // 500 < 600なのでfalse
        assert!(small_viewport_result3); // 500 < 600なのでtrue
        assert!(small_viewport_result4); // 500 < 800なのでtrueを返す
        assert!(small_viewport_result5); // height > widthなのでportrait = true

        // 中間のビューポート (800x600)
        let medium_viewport_result1 =
            responsive_layout.evaluate_condition(&min_width_condition, 800.0, 600.0);
        let medium_viewport_result2 =
            responsive_layout.evaluate_condition(&and_condition, 800.0, 600.0);
        let medium_viewport_result3 =
            responsive_layout.evaluate_condition(&or_condition, 800.0, 600.0);
        let medium_viewport_result4 =
            responsive_layout.evaluate_condition(&not_condition, 800.0, 600.0);
        let medium_viewport_result5 =
            responsive_layout.evaluate_condition(&orientation_condition, 800.0, 600.0);

        assert!(medium_viewport_result1); // 800 >= 800なのでtrue
        assert!(medium_viewport_result2); // 800 >= 600 && 800 <= 1000なのでtrue
        assert!(!medium_viewport_result3); // 800 > 600 && 800 < 1200なのでfalse
        assert!(!medium_viewport_result4); // 800 >= 800なのでfalse
        assert!(!medium_viewport_result5); // width > heightなのでportrait = false

        // 大きいビューポート (1500x900)
        let large_viewport_result1 =
            responsive_layout.evaluate_condition(&min_width_condition, 1500.0, 900.0);
        let large_viewport_result2 =
            responsive_layout.evaluate_condition(&and_condition, 1500.0, 900.0);
        let large_viewport_result3 =
            responsive_layout.evaluate_condition(&or_condition, 1500.0, 900.0);
        let large_viewport_result4 =
            responsive_layout.evaluate_condition(&not_condition, 1500.0, 900.0);

        assert!(large_viewport_result1); // 1500 > 800なのでtrue
        assert!(!large_viewport_result2); // 1500 > 1000なのでfalse
        assert!(large_viewport_result3); // 1500 > 1200なのでtrue
        assert!(!large_viewport_result4); // 1500 > 800なのでfalse
    }

    #[test]
    fn test_predefined_breakpoints() {
        // 基本レイアウト
        let base_layout = Layout::new().direction(FlexDirection::Column).padding(10.0);

        // レスポンシブレイアウトを作成
        let responsive_layout = ResponsiveLayout::new(base_layout)
            .with_condition(Breakpoints::mobile(), Layout::new().padding(5.0))
            .with_condition(Breakpoints::tablet(), Layout::new().padding(8.0))
            .with_condition(Breakpoints::desktop(), Layout::new().padding(15.0))
            .with_condition(
                Breakpoints::portrait(),
                Layout::new().direction(FlexDirection::Column),
            )
            .with_condition(
                Breakpoints::landscape(),
                Layout::new().direction(FlexDirection::Row),
            );

        // モバイルビューポートの場合のレイアウト
        let mobile_result = responsive_layout.get_layout_for_viewport(400.0, 800.0);
        assert_eq!(mobile_result.padding[0], Some(Dimension::Pixels(5.0)));
        assert_eq!(mobile_result.direction, Some(FlexDirection::Column));

        // タブレットビューポートの場合のレイアウト
        let tablet_result = responsive_layout.get_layout_for_viewport(800.0, 1000.0);
        assert_eq!(tablet_result.padding[0], Some(Dimension::Pixels(8.0)));
        assert_eq!(tablet_result.direction, Some(FlexDirection::Column));

        // デスクトップビューポートの場合のレイアウト
        let desktop_result = responsive_layout.get_layout_for_viewport(1200.0, 900.0);
        assert_eq!(desktop_result.padding[0], Some(Dimension::Pixels(15.0)));
        assert_eq!(desktop_result.direction, Some(FlexDirection::Row));
    }

    #[test]
    fn test_layout_merging() {
        // 基本レイアウト
        let base_layout = Layout::new()
            .direction(FlexDirection::Column)
            .padding(10.0)
            .gap(5.0);

        // オーバーレイレイアウト
        let overlay_layout = Layout::new()
            .justify_content(JustifyContent::Center)
            .padding_trbl(15.0, 15.0, 15.0, 15.0)
            .gap(8.0);

        // レスポンシブレイアウトを作成
        let responsive_layout = ResponsiveLayout::new(base_layout.clone()).with_condition(
            MediaQueryCondition {
                first: MediaQueryExpression::Feature(MediaQueryFeature::MinWidth(
                    Dimension::Pixels(800.0),
                )),
                operator: None,
                second: None,
            },
            overlay_layout.clone(),
        );

        // マージ結果を確認
        let result = responsive_layout.get_layout_for_viewport(1000.0, 800.0);

        // 方向はベースレイアウトから継承
        assert_eq!(result.direction, Some(FlexDirection::Column));

        // justify_contentはオーバーレイレイアウトから取得
        assert_eq!(result.justify_content, Some(JustifyContent::Center));

        // paddingはオーバーレイレイアウトのものが優先される
        assert_eq!(result.padding[0], Some(Dimension::Pixels(15.0)));

        // gapもオーバーレイレイアウトのものが優先される
        assert_eq!(result.gap, Some(Dimension::Pixels(8.0)));
    }
}
