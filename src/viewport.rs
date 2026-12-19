use crate::vector::{Pos3, DVec3};

pub struct Image {
    pub aspectRatio : f64,
    pub width : i32,
    pub height : i32,
}
pub struct Viewport {
    pub focalLength : f64,
    pub width : f64,
    pub height : f64,
    pub cameraCenter : Pos3,
    pub horVec : DVec3,
    pub verVec : DVec3,
    pub horDelta : DVec3,
    pub verDelta : DVec3,
    pub upperLeft : Pos3,
    pub upperLeftPixelLoc: Pos3,
}

impl Viewport {
    pub fn new(image: &Image) -> Viewport {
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
        let upperLeft = cameraCenter - DVec3::new(0.0, 0.0, focalLength) - horVec / 2.0 - verVec / 2.0;
        let upperLeftPixelLoc = upperLeft + 0.5 * (horDelta + verDelta);
        Viewport {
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
}