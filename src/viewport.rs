use std::io::Write;
use std::sync::Mutex;
use std::{fs, io};

use rand::prelude::*;
use rayon::prelude::*;

use crate::hittable::Hittable;
use crate::ray::Ray;
use crate::vector::{Clr3, DVec3, Pos3};

#[derive(Debug)]
pub struct Image {
    pub aspectRatio: f64,
    pub width: u32,
    pub height: u32,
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
    pub samplesPerPixel: u32,
    pub pixelCount: u32,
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
        let samplesPerPixel = 100;
        let pixelCount = image.width * image.height;
        Viewport {
            image,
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
            samplesPerPixel,
            pixelCount,
        }
    }

    pub fn render(&mut self, hittables: &Hittable) -> Result<(), io::Error> {
        // Map into Clr3 for each sample
        let contributions: Vec<(Clr3, u32, u32, u32)> = (0..self.pixelCount * self.samplesPerPixel)
            .into_par_iter()
            .map(|n| {
                let k = n / self.pixelCount; // Each sample
                let index = n % self.pixelCount; // Pixel within the sample
                let (i, j) = (index % self.image.width, index / self.image.width);
                (self.getRay(i, j).calcColor(&hittables), i, j, k)
            })
            .collect();

        // Sample contributions Clr3 into each pixel
        let pixels: Vec<Mutex<Clr3>> = (0..self.pixelCount)
            .map(|_| Mutex::new(Clr3::default()))
            .collect();
        contributions.into_par_iter().for_each(|(clr, i, j, k)| {
            let index: usize = (i + j * self.image.width) as usize;
            let mut pixel = pixels[index].lock().unwrap();
            *pixel += clr;
        });
        let pixels: Vec<Clr3> = pixels
            .into_par_iter()
            .map(|pixel| Clr3(pixel.lock().unwrap().0 / self.samplesPerPixel))
            .collect();

        let mut out = io::BufWriter::new(&self.image.file);
        write!(out, "P3\n{} {}\n255\n", self.image.width, self.image.height)?;
        pixels.iter().for_each(|pixel| {
            let _ = writeln!(out, "{}", pixel);
        });
        out.flush()?;

        Ok(())
    }

    fn getRay(&self, i: u32, j: u32) -> Ray {
        let offset = self.samplePoint();
        let pixelSample = self.upperLeftPixelLoc
            + ((i as f64 + offset.0.x) * self.horDelta)
            + ((j as f64 + offset.0.y) * self.verDelta);
        Ray::new(&self.cameraCenter, &(pixelSample - self.cameraCenter))
    }

    fn samplePoint(&self) -> Pos3 {
        Pos3(DVec3::new(
            rand::random::<f64>() - 0.5,
            rand::random::<f64>() - 0.5,
            0.0,
        ))
    }
}
