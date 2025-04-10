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
            let layout = Layout::new()
                .margin(10.0)
                .padding(5.0);
            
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
            let layout = Layout::new()
                .grow(1.0)
                .shrink(0.5);
            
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
