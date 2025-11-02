// use hsv_to_rgb::hsv_to_rgb;
use image::{ImageBuffer, Rgb};
use num_complex::Complex;
use std::time::Instant;

/// HSV
fn hsv_to_rgb(h: f64, s: f64, v: f64) -> [u8; 3] {
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = v - c;

    let (r, g, b) = match (h as i32 % 360) / 60 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };

    [
        ((r + m) * 255.0) as u8,
        ((g + m) * 255.0) as u8,
        ((b + m) * 255.0) as u8,
    ]
}

fn main() {
    let image_width: u32 = 1920;
    let image_height: u32 = 1080;
    let max_iterations: u32 = 1000;

    let mut imgbuf = ImageBuffer::new(image_width, image_height);

    // Mandelbrot bounds
    let x_min: f64 = -2.5;
    let x_max: f64 = 1.0;
    let y_min: f64 = -1.0;
    let y_max: f64 = 1.0;

    // Precompute scaling factors
    let scale_x = (x_max - x_min) / image_width as f64;
    let scale_y = (y_max - y_min) / image_height as f64;

    let start = Instant::now();

    for (px, py, pixel) in imgbuf.enumerate_pixels_mut() {
        let x0 = x_min + px as f64 * scale_x;
        let y0 = y_min + py as f64 * scale_y;
        let c = Complex::new(x0, y0);

        let mut z = Complex::new(0.0, 0.0);
        let mut iteration = 0;

        while iteration < max_iterations && z.norm_sqr() <= 4.0 {
            z = z * z + c;
            iteration += 1;
        }

        let color = if iteration == max_iterations {
            // Inside set → black
            [0, 0, 0]
        } else {
            // Smooth color mapping
            let smooth =
                iteration as f64 - (z.norm_sqr().ln() / 2.0_f64.ln()).ln() / (2.0_f64.ln());
            let hue = 360.0 * smooth / max_iterations as f64;
            // [r as u8, g, b as u8]
            hsv_to_rgb(hue, 1.0, 1.0)
        };

        *pixel = Rgb(color);
    }

    let duration = start.elapsed();
    println!("Rendering time: {:?}", duration);

    std::fs::create_dir_all("./out").unwrap();
    imgbuf.save("./out/mandelbrot_single.png").unwrap();
    println!("Image saved to ./out/mandelbrot_single.png");
}
