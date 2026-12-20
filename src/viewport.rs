use std::io::Write;
use std::{fs, io};

use rayon::iter::{IntoParallelIterator, ParallelIterator};

use crate::hittable::Hittable;
use crate::ray::Ray;
use crate::vector::{Clr3, DVec3, Pos3};

#[derive(Debug)]
pub struct Image {
    pub aspectRatio: f64,
    pub width: i32,
    pub height: i32,
    pub file: fs::File,
}
pub struct Viewport {
    pub image: Image,
    pub focalLength: f64,
    pub width: f64,
    pub height: f64,
    pub cameraCenter: Pos3,
    pub horVec: DVec3,
    pub verVec: DVec3,
    pub horDelta: DVec3,
    pub verDelta: DVec3,
    pub upperLeft: Pos3,
    pub upperLeftPixelLoc: Pos3,
}

impl Viewport {
    pub fn new(image: Image) -> Viewport {
        // Camera
        let focalLength = 1.0;
        let height = 2.0;
        let width = height * image.width as f64 / image.height as f64;
        let cameraCenter = Pos3::new(0.0, 0.0, 0.0);
        // Calculate the vectors across the horizontal and down the vertical viewport edges.
        let horVec = DVec3::new(width, 0.0, 0.0);
        let verVec = DVec3::new(0.0, -height, 0.0);
        // Calculate the horizontal and vertical delta vectors from pixel to pixel.
        let horDelta = horVec / image.width as f64;
        let verDelta = verVec / image.height as f64;
        // Calculate the location of the upper left pixel.
        let upperLeft =
            cameraCenter - DVec3::new(0.0, 0.0, focalLength) - horVec / 2.0 - verVec / 2.0;
        let upperLeftPixelLoc = upperLeft + 0.5 * (horDelta + verDelta);
        Viewport {
            image: image,
            focalLength,
            height,
            width,
            cameraCenter,
            horVec,
            verVec,
            horDelta,
            verDelta,
            upperLeft,
            upperLeftPixelLoc,
        }
    }

    pub fn render(&mut self, hittables: &Hittable) -> Result<(), io::Error> {
        let pixels: Vec<Clr3> = (0..self.image.width * self.image.height)
            .into_par_iter()
            .map(|n| {
                let (i, j) = (n % self.image.width, n / self.image.width);
                let pixelCenter = self.upperLeftPixelLoc
                    + (i as f64 * self.horDelta)
                    + (j as f64 * self.verDelta);
                let rayDir = pixelCenter - self.cameraCenter;
                let r = Ray::new(&self.cameraCenter, &rayDir);
                Ray::calcColor(&r, &hittables)
            })
            .collect();

        let mut out = io::BufWriter::new(&self.image.file);
        write!(out, "P3\n{} {}\n255\n", self.image.width, self.image.height)?;
        pixels.iter().for_each(|pixel| {
            let _ = writeln!(out, "{}", pixel);
        });
        out.flush()?;

        Ok(())
    }
}
