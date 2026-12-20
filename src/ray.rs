use crate::vector::{Clr3, Pos3, DVec3};
use crate::hittable::{Hittable, HitBy};
use crate::interval::{Interval};

pub struct Ray {
    origin: Pos3,
    dir: DVec3, 
}

impl Ray {
    pub fn new(origin : &Pos3, dir: &DVec3) -> Ray {
        Ray{origin: origin.clone(), dir: dir.clone()}
    }

    pub fn getOrigin(&self) -> &Pos3 {
        &self.origin
    }

    pub fn getDir(&self) -> &DVec3 {
        &self.dir
    }

    pub fn at(&self, t: f64) -> Pos3 {
        self.origin + t * self.dir
    }

    pub fn calcColor(&self, hittables: &Hittable) -> Clr3 {
        if let Some(rec) = hittables.hitBy(self, &Interval { min: 0.0, max: f64::INFINITY}) {
            return Clr3::fromDVec3(0.5 * (rec.normal + 1.0));
        }

        // Sky
        let unitDirection = self.getDir().normalize();
        let a = 0.5 * (unitDirection.y + 1.0);
        (1.0 - a) * Clr3::fromF64(1.0, 1.0, 1.0) + a * Clr3::fromF64(0.5, 0.7, 1.0)
    }
}
