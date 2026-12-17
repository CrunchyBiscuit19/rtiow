use std::ops;

use crate::vector::{Clr3, Pos3, DVec3};

pub struct Ray {
    origin: Pos3,
    dir: DVec3, 
}

impl Ray {
    pub fn new(origin : &Pos3, dir: &DVec3) -> Ray {
        Ray{origin: origin.clone(), dir: dir.clone()}
    }

    pub fn getOrigin<'a>(self: &'a Self) -> &'a Pos3 {
        &self.origin
    }

    pub fn getDir<'a>(self: &'a Self) -> &'a DVec3 {
        &self.dir
    }

    pub fn at(self, t: f64) -> Pos3 {
        self.origin + t * self.dir
    }

    pub fn calcColor(r: &Ray) -> Clr3 {
        let unitDirection = r.getDir().normalize();
        let a = 0.5 * (unitDirection.y + 1.0);
        (1.0 - a) * Clr3::new(255, 255, 255) + a * Clr3::new(127, 178, 255)
    }
}

impl ops::Add<DVec3> for Pos3 { 
    type Output = Pos3;

    fn add(self, rhs: DVec3) -> Pos3 {
        Pos3(self.0 + rhs)
    }
}

impl ops::Sub<DVec3> for Pos3 { 
    type Output = Pos3;

    fn sub(self, rhs: DVec3) -> Pos3 {
        Pos3(self.0 - rhs)
    }
}

impl ops::Sub<Pos3> for Pos3 { 
    type Output = DVec3;

    fn sub(self, rhs: Pos3) -> DVec3 {
        self.0 - rhs.0
    }
}