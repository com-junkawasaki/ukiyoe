use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

fn main() {
    // Create a 256x256 image with a gradient background and a white border
    let width = 256;
    let height = 256;
    let border_width = 4;
    
    // Create a new image buffer
    let mut imgbuf = image::ImageBuffer::new(width, height);
    
    // Fill the image with a gradient pattern
    for (x, y, pixel) in imgbuf.enumerate_pixels_mut() {
        // Create a gradient based on x and y coordinates
        let r = (x as f32 / width as f32 * 255.0) as u8;
        let g = (y as f32 / height as f32 * 255.0) as u8;
        let b = 150u8;  // Fixed blue value for a nice color tone
        
        *pixel = image::Rgb([r, g, b]);
    }
    
    // Draw a white border
    for (x, y, pixel) in imgbuf.enumerate_pixels_mut() {
        if x < border_width || x >= width - border_width || 
           y < border_width || y >= height - border_width {
            *pixel = image::Rgb([255, 255, 255]);
        }
    }
    
    // Save the image
    let path = Path::new("examples/texture/assets/logo.png");
    let file = File::create(path).unwrap();
    let ref mut w = BufWriter::new(file);
    
    let encoder = image::png::PngEncoder::new(w);
    encoder.encode(
        &imgbuf,
        width,
        height,
        image::ColorType::Rgb8
    ).unwrap();
    
    println!("Texture generated and saved to: {:?}", path);
} 