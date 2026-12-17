use std::fmt;

pub use glam::{IVec3, Vec3};

#[derive(Debug, Clone, PartialEq)]
pub struct Clr3(pub IVec3);
#[derive(Debug, Clone, PartialEq)]
pub struct Pos3(pub Vec3);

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

impl Pos3 {
    pub fn new(x: f32, y: f32, z: f32) -> Pos3 {
        Pos3(Vec3::new(x, y, z))
    }
}