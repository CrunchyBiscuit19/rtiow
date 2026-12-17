#![allow(non_snake_case)]

mod ray;
mod vectors;

use std::fs;
use std::io::{self, Write};

use vectors::{Clr3,Pos3};

fn main() -> Result<(), io::Error> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .open("output.ppm")?;

    let imageWidth = 256;
    let imageHeight = 256;
    let _ = write!(file, "P3\n{} {}\n255\n", imageWidth, imageHeight)?;

    (0..imageHeight).for_each(|j| {
        println!("Scanlines remaining: {}", imageHeight - j);
        (0..imageWidth).for_each(|i| {
            let r = i as f64 / (imageWidth - 1) as f64;
            let g = j as f64 / (imageHeight - 1) as f64;
            let b = 0.0;
            let r = (255.999 * r) as i32;
            let g = (255.999 * g) as i32;
            let b = (255.999 * b) as i32;
            let pixelColor = Clr3::new(r, g, b);
            let _ = write!(file, "{}\n", pixelColor);
        });
    });
    Ok(())
}
