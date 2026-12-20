#![allow(non_snake_case)]

mod ray;
mod vector;
mod viewport;
mod hittable;
mod interval;

use std::cmp;
use std::fs;
use std::io::{self, Write};
use std::sync::Arc;

use ray::{Ray};
use vector::Pos3;
use viewport::{Image, Viewport};
use hittable::{Hittable, Sphere};

use rayon::prelude::{*};

fn main() -> Result<(), io::Error> {
    // Image and viewport
    let aspectRatio = 16.0 / 9.0;
    let imageWidth = 400;
    let image = Image {
        aspectRatio,
        width: imageWidth,
        height: cmp::max((imageWidth as f64 / aspectRatio) as i32, 1),
        file: fs::OpenOptions::new()
        .write(true)
        .create(true)
        .open("output.ppm")?
    };
    let mut viewport = Viewport::new(image);

    // World
    let mut world = Hittable::new();
    world.push(Arc::new(Sphere::new(Pos3::new(0.0, 0.0, -1.0), 0.5)));
    world.push(Arc::new(Sphere::new(Pos3::new(0.0, -100.5, -1.0), 100.0)));

    // Render
    viewport.render(&world)
}
