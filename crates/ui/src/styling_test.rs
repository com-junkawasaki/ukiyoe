use super::*;

#[cfg(test)]
mod tests {
    use super::*;

    mod style_tests {
        use super::*;

        #[test]
        /// 重要度: 5 - 基本的なスタイル適用
        fn test_basic_style_application() {
            let mut style = Style::default();
            
            // Set basic properties
            style.set_width(100.0);
            style.set_height(50.0);
            style.set_background_color([0.2, 0.3, 0.4, 1.0]);
            
            // Verify properties
            assert_eq!(style.width(), 100.0);
            assert_eq!(style.height(), 50.0);
            assert_eq!(style.background_color(), [0.2, 0.3, 0.4, 1.0]);
        }

        #[test]
        /// 重要度: 5 - フォントスタイリング
        fn test_font_styling() {
            let mut style = Style::default();
            
            // Set font properties
            style.set_font_size(18.0);
            style.set_font_weight("bold");
            style.set_font_family("Arial");
            style.set_text_color([1.0, 0.0, 0.0, 1.0]);
            
            // Verify font properties
            assert_eq!(style.font_size(), 18.0);
            assert_eq!(style.font_weight(), "bold");
            assert_eq!(style.font_family(), "Arial");
            assert_eq!(style.text_color(), [1.0, 0.0, 0.0, 1.0]);
        }

        #[test]
        /// 重要度: 5 - レイアウトスタイリング
        fn test_layout_styling() {
            let mut style = Style::default();
            
            // Set layout properties
            style.set_margin(10.0);
            style.set_padding(5.0);
            style.set_border_width(2.0);
            style.set_border_color([0.0, 0.0, 0.0, 1.0]);
            
            // Verify layout properties
            assert_eq!(style.margin(), 10.0);
            assert_eq!(style.padding(), 5.0);
            assert_eq!(style.border_width(), 2.0);
            assert_eq!(style.border_color(), [0.0, 0.0, 0.0, 1.0]);
        }

        #[test]
        /// 重要度: 5 - スタイルの継承
        fn test_style_inheritance() {
            let mut parent_style = Style::default();
            parent_style.set_font_size(16.0);
            parent_style.set_font_family("Arial");
            parent_style.set_text_color([0.0, 0.0, 0.0, 1.0]);
            
            let mut child_style = Style::from(&parent_style);
            
            // Verify inherited properties
            assert_eq!(child_style.font_size(), 16.0);
            assert_eq!(child_style.font_family(), "Arial");
            assert_eq!(child_style.text_color(), [0.0, 0.0, 0.0, 1.0]);
            
            // Override inherited property
            child_style.set_font_size(20.0);
            assert_eq!(child_style.font_size(), 20.0);
            
            // Parent style should remain unchanged
            assert_eq!(parent_style.font_size(), 16.0);
        }

        #[test]
        /// 重要度: 5 - スタイルの結合
        fn test_style_merging() {
            let mut base_style = Style::default();
            base_style.set_font_size(16.0);
            base_style.set_text_color([0.0, 0.0, 0.0, 1.0]);
            
            let mut override_style = Style::default();
            override_style.set_font_size(20.0);
            override_style.set_font_weight("bold");
            
            let merged_style = base_style.merge(&override_style);
            
            // Verify merged properties
            assert_eq!(merged_style.font_size(), 20.0); // Overridden
            assert_eq!(merged_style.text_color(), [0.0, 0.0, 0.0, 1.0]); // From base
            assert_eq!(merged_style.font_weight(), "bold"); // From override
        }

        #[test]
        /// 重要度: 4 - 無効な値の処理
        fn test_invalid_value_handling() {
            let mut style = Style::default();
            
            // Test negative values
            style.set_width(-10.0);
            assert_eq!(style.width(), 0.0);
            
            style.set_height(-20.0);
            assert_eq!(style.height(), 0.0);
            
            // Test invalid color values
            style.set_background_color([1.5, -0.2, 2.0, 0.5]);
            let color = style.background_color();
            assert!(color.iter().all(|&v| v >= 0.0 && v <= 1.0));
        }
    }
} 