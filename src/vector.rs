use std::fmt;
use std::ops;

pub use glam::{IVec3, f64::DVec3};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Clr3(pub IVec3);
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pos3(pub DVec3);

impl fmt::Display for Clr3 {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} {} {}", self.0.x, self.0.y, self.0.z)
    }
}

impl Clr3 {
    pub fn new(x: i32, y: i32, z: i32) -> Clr3 {
        Clr3(IVec3::new(x, y, z))
    }
}

impl ops::Mul<f64> for Clr3 {
    type Output = Clr3;
    fn mul(self, scalar: f64) -> Clr3 {
        Clr3(IVec3::new(
            (scalar * self.0.x as f64).floor() as i32,
            (scalar * self.0.y as f64).floor() as i32,
            (scalar * self.0.z as f64).floor() as i32,
        ))
    }
}

impl ops::Mul<Clr3> for f64 {
    type Output = Clr3;
    fn mul(self, color: Clr3) -> Clr3 {
        Clr3(IVec3::new(
            (self * color.0.x as f64).floor() as i32,
            (self * color.0.y as f64).floor() as i32,
            (self * color.0.z as f64).floor() as i32,
        ))
    }
}

impl ops::Add<Clr3> for Clr3 {
    type Output = Clr3;
    fn add(self, color: Clr3) -> Clr3 {
        Clr3(self.0 + color.0)
    }
}

impl Pos3 {
    pub fn new(x: f64, y: f64, z: f64) -> Pos3 {
        Pos3(DVec3::new(x, y, z))
    }
}
