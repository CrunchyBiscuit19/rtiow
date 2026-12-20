use crate::interval::Interval;
use crate::ray::Ray;
use crate::vector::{DVec3, Pos3};

use std::cmp::Ordering;
use std::sync::Arc;

use rayon::prelude::*;

pub trait HitBy {
    fn hitBy(&self, r: &Ray, interval: &Interval) -> Option<HitRecord>;
}

#[derive(Default, Debug)]
pub struct HitRecord {
    pub p: Pos3,
    pub normal: DVec3,
    pub t: f64,
    pub faceNormal: DVec3,
}

impl HitRecord {
    pub fn new(p: Pos3, normal: DVec3, t: f64, faceNormal: DVec3) -> Self {
        HitRecord {
            p,
            normal,
            t,
            faceNormal,
        }
    }

    pub fn calcFaceNormal(r: &Ray, outwardNormal: &DVec3) -> DVec3 {
        let frontFace = r.getDir().dot(outwardNormal.normalize()) < 0.0;
        if frontFace {
            outwardNormal.normalize()
        } else {
            -outwardNormal.normalize()
        }
    }
}

impl Ord for HitRecord {
    fn cmp(&self, other: &Self) -> Ordering {
        self.t.total_cmp(&other.t)
    }
}

impl PartialOrd for HitRecord {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for HitRecord {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for HitRecord {}

pub struct Sphere {
    pub center: Pos3,
    pub radius: f64,
}

impl Sphere {
    pub fn new(center: Pos3, radius: f64) -> Sphere {
        Sphere { center, radius }
    }
}

impl HitBy for Sphere {
    fn hitBy(&self, r: &Ray, interval: &Interval) -> Option<HitRecord> {
        let oc = self.center - *r.getOrigin();
        let a = r.getDir().length_squared();
        let h = r.getDir().dot(oc);
        let c = oc.length_squared() - self.radius * self.radius;
        let discriminant = h * h - a * c;
        if discriminant < 0.0 {
            return None;
        }

        let sqrtd = discriminant.sqrt();
        let mut root = (h - sqrtd) / a;
        if !interval.surroundsEx(root) {
            root = (h + sqrtd) / a;
            if !interval.surroundsEx(root) {
                return None;
            }
        }
        let root = root;

        let t = r.at(root);
        let normal = (t - self.center) / self.radius;
        let frontFace = HitRecord::calcFaceNormal(r, &normal);

        Some(HitRecord::new(t, normal, root, frontFace))
    }
}

pub struct Hittable {
    objects: Vec<Arc<dyn HitBy + Send + Sync>>,
}

impl Hittable {
    pub fn new() -> Self {
        Self {
            objects: Vec::new(),
        }
    }

    pub fn clear(&mut self) {
        self.objects.clear();
    }

    pub fn push(&mut self, object: Arc<dyn HitBy + Send + Sync>) {
        self.objects.push(object);
    }
}

impl HitBy for Hittable {
    fn hitBy(&self, r: &Ray, interval: &Interval) -> Option<HitRecord> {
        self.objects
            .par_iter()
            .filter_map(|o| o.hitBy(r, interval))
            .min()
    }
}
