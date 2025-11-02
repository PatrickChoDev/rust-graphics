use hsv_to_rgb::hsv_to_rgb;
use image::{ImageBuffer, Rgb};
use num_complex::Complex;
use rayon::prelude::*;
use std::time::Instant;

fn main() {
    let image_width: u32 = 1920;
    let image_height: u32 = 1080;
    let max_iterations: u32 = 1000;

    let mut imgbuf = ImageBuffer::new(image_width, image_height);

    let x_min: f64 = -2.5;
    let x_max: f64 = 1.0;
    let y_min: f64 = -1.0;
    let y_max: f64 = 1.0;

    let scale_x = (x_max - x_min) / image_width as f64;
    let scale_y = (y_max - y_min) / image_height as f64;

    let start = Instant::now();

    // Compute all pixels in parallel
    let pixels: Vec<(u32, u32, Rgb<u8>)> = (0..image_height)
        .into_par_iter()
        .flat_map_iter(|y| {
            (0..image_width).map(move |x| {
                let x0 = x_min + x as f64 * scale_x;
                let y0 = y_min + y as f64 * scale_y;
                let c = Complex::new(x0, y0);

                let mut z = Complex::new(0.0, 0.0);
                let mut iteration = 0;

                while iteration < max_iterations && z.norm_sqr() <= 4.0 {
                    z = z * z + c;
                    iteration += 1;
                }

                // Smooth coloring
                let color = if iteration == max_iterations {
                    [0, 0, 0]
                } else {
                    let smooth =
                        iteration as f64 - (z.norm_sqr().ln() / 2.0_f64.ln()).ln() / (2.0_f64.ln());
                    let hue = 360.0 * smooth / max_iterations as f64;

                    let rgb = hsv_to_rgb(hue as f32, 1.0, 1.0);
                    [rgb[0], rgb[1], rgb[2]]
                };

                (x, y, Rgb(color))
            })
        })
        .collect();

    // Write pixels to the image buffer
    for (x, y, pixel) in pixels {
        imgbuf.put_pixel(x, y, pixel);
    }

    let duration = start.elapsed();
    println!("Rendering time: {:?}", duration);

    std::fs::create_dir_all("./out").unwrap();
    imgbuf.save("./out/mandelbrot_multi.png").unwrap();
    println!("Image saved to ./out/mandelbrot_multi.png");
}
