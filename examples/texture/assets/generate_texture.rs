use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

fn main() {
    // 画像の幅と高さを設定
    let width = 256;
    let height = 256;
    
    // RGBAピクセルデータを格納するバッファを作成
    let mut imgbuf = vec![0u8; width * height * 4];
    
    // グラデーションテクスチャを生成
    for (i, pixel) in imgbuf.chunks_mut(4).enumerate() {
        let x = (i % width) as f32 / width as f32;
        let y = (i / width) as f32 / height as f32;
        
        // 赤成分 (x方向のグラデーション)
        pixel[0] = (x * 255.0) as u8;
        // 緑成分 (y方向のグラデーション)
        pixel[1] = (y * 255.0) as u8;
        // 青成分 (xとyの組み合わせ)
        pixel[2] = ((1.0 - (x * y)) * 255.0) as u8;
        // アルファ (完全不透明)
        pixel[3] = 255;
    }
    
    // PNG画像として保存
    let path = Path::new("assets/sample_texture.png");
    let file = File::create(path).unwrap();
    let w = BufWriter::new(file);
    
    let mut encoder = png::Encoder::new(w, width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&imgbuf).unwrap();
    
    println!("テクスチャが正常に生成されました: {:?}", path);
} 