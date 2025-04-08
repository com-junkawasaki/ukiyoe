use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

fn main() {
    // 画像の幅と高さを設定
    let width = 256;
    let height = 256;
    
    // RGBAピクセルデータを格納するバッファを作成
    let mut imgbuf = vec![0u8; width * height * 4];
    
    // チェッカーパターンのテクスチャを生成
    for (i, pixel) in imgbuf.chunks_mut(4).enumerate() {
        let x = i % width;
        let y = i / width;
        
        // チェッカーパターン
        let checker_size = 32;
        let is_white = ((x / checker_size) + (y / checker_size)) % 2 == 0;
        
        if is_white {
            // 白いチェック
            pixel[0] = 240;
            pixel[1] = 240;
            pixel[2] = 240;
        } else {
            // 黒いチェック
            pixel[0] = 40;
            pixel[1] = 40;
            pixel[2] = 40;
        }
        
        // アルファ (完全不透明)
        pixel[3] = 255;
    }
    
    // PNG画像として保存
    let path = Path::new("assets/checkerboard_texture.png");
    let file = File::create(path).unwrap();
    let w = BufWriter::new(file);
    
    let mut encoder = png::Encoder::new(w, width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&imgbuf).unwrap();
    
    println!("チェッカーパターンのテクスチャが正常に生成されました: {:?}", path);
} 