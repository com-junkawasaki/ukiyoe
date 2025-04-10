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
        fn test_layout_creation_with_defaults() {
            let layout = Layout::new();

            // Verify default properties
            assert_eq!(layout.direction, FlexDirection::Row);
            assert_eq!(layout.justify_content, JustifyContent::FlexStart);
            assert_eq!(layout.align_items, AlignItems::FlexStart);
            assert_eq!(layout.padding, [0.0, 0.0, 0.0, 0.0]);
            assert_eq!(layout.margin, [0.0, 0.0, 0.0, 0.0]);
            assert_eq!(layout.gap, 0.0);
            assert_eq!(layout.grow, 0.0);
            assert_eq!(layout.shrink, 1.0);
        }

        #[test]
        /// 重要度: 5 - 方向設定
        fn test_direction_setting() {
            let layout = Layout::new().direction(FlexDirection::Column);
            assert_eq!(layout.direction, FlexDirection::Column);

            let layout = Layout::new().direction(FlexDirection::RowReverse);
            assert_eq!(layout.direction, FlexDirection::RowReverse);

            let layout = Layout::new().direction(FlexDirection::ColumnReverse);
            assert_eq!(layout.direction, FlexDirection::ColumnReverse);
        }

        #[test]
        /// 重要度: 4 - 配置と整列
        fn test_justify_and_align() {
            let layout = Layout::new()
                .justify_content(JustifyContent::Center)
                .align_items(AlignItems::Center);

            assert_eq!(layout.justify_content, JustifyContent::Center);
            assert_eq!(layout.align_items, AlignItems::Center);

            let layout = Layout::new()
                .justify_content(JustifyContent::SpaceBetween)
                .align_items(AlignItems::Stretch);

            assert_eq!(layout.justify_content, JustifyContent::SpaceBetween);
            assert_eq!(layout.align_items, AlignItems::Stretch);
        }

        #[test]
        /// 重要度: 4 - マージンとパディング
        fn test_margins_and_padding() {
            // Test uniform values
            let layout = Layout::new().margin(10.0).padding(5.0);

            assert_eq!(layout.margin, [10.0, 10.0, 10.0, 10.0]);
            assert_eq!(layout.padding, [5.0, 5.0, 5.0, 5.0]);

            // Test individual sides
            let layout = Layout::new()
                .margin_trbl(10.0, 20.0, 30.0, 40.0)
                .padding_trbl(5.0, 15.0, 25.0, 35.0);

            assert_eq!(layout.margin, [10.0, 20.0, 30.0, 40.0]);
            assert_eq!(layout.padding, [5.0, 15.0, 25.0, 35.0]);
        }

        #[test]
        /// 重要度: 3 - フレックス成長と縮小
        fn test_grow_and_shrink() {
            let layout = Layout::new().grow(1.0).shrink(0.5);

            assert_eq!(layout.grow, 1.0);
            assert_eq!(layout.shrink, 0.5);
        }

        #[test]
        /// 重要度: 4 - ギャップ設定
        fn test_gap_setting() {
            let layout = Layout::new().gap(15.0);
            assert_eq!(layout.gap, 15.0);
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
