use std::fmt;
use std::ops;

pub use glam::{f64::DVec3, UVec3};

macro_rules! impl_op {
    ($Trait:ident::$method:ident, |$a:ident: $Lhs:ty, $b:ident: $Rhs:ty| -> $Out:ty $body:block) => {
        impl ops::$Trait<$Rhs> for $Lhs {
            type Output = $Out;
            fn $method(self, $b: $Rhs) -> $Out {
                let $a = self;
                $body
            }
        }
    };
}

macro_rules! impl_op_commutative {
    ($Trait:ident::$method:ident, |$a:ident: $Lhs:ty, $b:ident: $Rhs:ty| -> $Out:ty $body:block) => {
        impl_op!($Trait::$method, |$a: $Lhs, $b: $Rhs| -> $Out $body);
        impl_op!($Trait::$method, |$b: $Rhs, $a: $Lhs| -> $Out $body);
    };
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Clr3(pub UVec3);
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Pos3(pub DVec3);

impl fmt::Display for Clr3 {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} {} {}", self.0.x, self.0.y, self.0.z)
    }
}

impl Clr3 {
    pub fn new(x: u32, y: u32, z: u32) -> Clr3 {
        Clr3(UVec3::new(x, y, z))
    }

    pub fn fromF64(x: f64, y: f64, z: f64) -> Clr3 {
        Clr3::fromDVec3(DVec3::new(x, y, z))
    }

    pub fn fromDVec3(v: DVec3) -> Clr3 {
        Clr3(
            (255.999 * v.clamp(DVec3::new(0.0, 0.0, 0.0), DVec3::new(1.0, 1.0, 1.0)))
                .floor()
                .as_uvec3(),
        )
    }
}

impl_op!(Add::add, |a: Clr3, b: Clr3| -> Clr3 { Clr3(a.0 + b.0) });

impl ops::AddAssign for Clr3 {
    fn add_assign(&mut self, rhs: Clr3) {
        self.0 += rhs.0;
    }
}

impl_op_commutative!(Mul::mul, |c: Clr3, s: f64| -> Clr3 {
    Clr3((c.0.as_dvec3() * s).floor().as_uvec3())
});

impl Pos3 {
    pub fn new(x: f64, y: f64, z: f64) -> Pos3 {
        Pos3(DVec3::new(x, y, z))
    }
}

impl_op!(Add::add, |p: Pos3, v: DVec3| -> Pos3 { Pos3(p.0 + v) });
impl_op!(Sub::sub, |p: Pos3, v: DVec3| -> Pos3 { Pos3(p.0 - v) });
impl_op!(Sub::sub, |a: Pos3, b: Pos3| -> DVec3 { a.0 - b.0 });
