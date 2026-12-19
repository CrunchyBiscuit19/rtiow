#![allow(non_snake_case)]

mod ray;
mod vector;
mod viewport;
mod hittable;

use std::cmp;
use std::fs;
use std::io::{self, Write};
use std::sync::Arc;

use ray::{Ray};
use viewport::{Image, Viewport};
use hittable::{Hittable, Sphere};

use crate::vector::Pos3;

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

    // World
    let mut world = Hittable::new();
    world.push(Arc::new(Sphere::new(Pos3::new(0.0, 0.0, -1.0), 0.5)));
    world.push(Arc::new(Sphere::new(Pos3::new(0.0, -100.5, -1.0), 100.0)));

    (0..image.height)
        .flat_map(|j| (0..image.width).map(move |i| (i, j)))
        .for_each(|(i, j)| {
            if i == 0 {
                println!("Scanlines remaining: {}", image.height - j);
            }
            let pixelCenter = viewport.upperLeftPixelLoc
                + (i as f64 * viewport.horDelta)
                + (j as f64 * viewport.verDelta);
            let rayDir = pixelCenter - viewport.cameraCenter;
            let r = Ray::new(&viewport.cameraCenter, &rayDir);
            let pixelColor = Ray::calcColor(&r, &world);
            let _ = write!(file, "{}\n", pixelColor);
        });
    Ok(())
}
