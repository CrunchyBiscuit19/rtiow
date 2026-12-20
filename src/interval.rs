
pub struct Interval {
    pub min: f64,
    pub max: f64,
}

impl Interval {
    pub fn size(&self) -> f64 {
        self.max - self.min
    }

    pub fn surroundsIn(&self, x : f64) -> bool {
        self.min <= x && x <= self.max
    }

    pub fn surroundsEx(&self, x : f64) -> bool {
        self.min < x && x < self.max
    }
}