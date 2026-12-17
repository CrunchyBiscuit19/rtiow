#![allow(non_snake_case)]

mod ray;
mod vector;
mod viewport;

use std::cmp;
use std::fs;
use std::io::{self, Write};

use ray::{Ray};
use vector::{Clr3,Pos3,DVec3};
use viewport::{Image, Viewport};

fn main() -> Result<(), io::Error> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .open("output.ppm")?;

    // Image and viewport
    let aspectRatio = 16.0 / 9.0;
    let imageWidth = 400; 
    let image = Image {
        aspectRatio,
        width: imageWidth,
        height: cmp::max((imageWidth as f64 / aspectRatio) as i32, 1),  
    };
    let viewport = Viewport::new(&image);

    let _ = write!(file, "P3\n{} {}\n255\n", image.width, image.height)?;

    (0..image.height).for_each(|j| {
        println!("Scanlines remaining: {}", image.height - j);
        (0..image.width).for_each(|i| {
            let pixelCenter = viewport.upperLeftPixelLoc + (i as f64 * viewport.horDelta) + (j as f64 * viewport.verDelta);
            let rayDir = pixelCenter - viewport.cameraCenter;
            let r = Ray::new(&viewport.cameraCenter, &rayDir);
            let pixelColor = Ray::calcColor(&r);
            let _ = write!(file, "{}\n", pixelColor);
        });
    });
    Ok(())
}
