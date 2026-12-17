use std::ops;

use crate::vectors::{Clr3, Pos3, Vec3};

pub struct Ray {
    origin: Pos3,
    dir: Vec3, 
}

impl Ray {
    pub fn new(origin : &Pos3, dir: &Vec3) -> Ray {
        Ray{origin: origin.clone(), dir: dir.clone()}
    }

    pub fn getOrigin<'a>(self: &'a Self) -> &'a Pos3 {
        &self.origin
    }

    pub fn getDir<'a>(self: &'a Self) -> &'a Vec3 {
        &self.dir
    }

    pub fn at(self, t: f32) -> Pos3 {
        self.origin + t * self.dir
    }

    pub fn calcColor(r: &Ray) -> Clr3 {
        Clr3::new(0,0,0)
    }
}

impl ops::Add<Vec3> for Pos3 { 
    type Output = Pos3;

    fn add(self, rhs: Vec3) -> Pos3 {
        Pos3(self.0 + rhs)
    }
}