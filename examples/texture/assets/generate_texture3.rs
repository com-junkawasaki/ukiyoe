use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

fn main() {
    // 画像の幅と高さを設定
    let width = 256;
    let height = 256;
    
    // RGBAピクセルデータを格納するバッファを作成
    let mut imgbuf = vec![0u8; width * height * 4];
    
    // 同心円パターンのテクスチャを生成
    let center_x = width as f32 / 2.0;
    let center_y = height as f32 / 2.0;
    
    for (i, pixel) in imgbuf.chunks_mut(4).enumerate() {
        let x = (i % width) as f32;
        let y = (i / width) as f32;
        
        // 中心からの距離を計算
        let dx = x - center_x;
        let dy = y - center_y;
        let distance = (dx * dx + dy * dy).sqrt();
        
        // 同心円パターン
        let ring_width = 10.0;
        let ring_value = ((distance / ring_width) % 2.0) * 255.0;
        
        // カラフルな同心円
        let angle = dy.atan2(dx);
        let hue = (angle + std::f32::consts::PI) / (2.0 * std::f32::consts::PI);
        
        // HSVからRGBに変換（簡易版）
        let (r, g, b) = hsv_to_rgb(hue, 1.0, ring_value / 255.0);
        
        pixel[0] = (r * 255.0) as u8;
        pixel[1] = (g * 255.0) as u8;
        pixel[2] = (b * 255.0) as u8;
        
        // アルファ (完全不透明)
        pixel[3] = 255;
    }
    
    // PNG画像として保存
    let path = Path::new("assets/circles_texture.png");
    let file = File::create(path).unwrap();
    let w = BufWriter::new(file);
    
    let mut encoder = png::Encoder::new(w, width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&imgbuf).unwrap();
    
    println!("同心円パターンのテクスチャが正常に生成されました: {:?}", path);
}

// HSVからRGBに変換する関数（簡易版）
fn hsv_to_rgb(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
    let h = h * 6.0;
    let i = h.floor();
    let f = h - i;
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    
    match i as i32 % 6 {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    }
} 