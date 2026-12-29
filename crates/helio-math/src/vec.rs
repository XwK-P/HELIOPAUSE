//! Three numbers along three axes at right angles.

use core::ops::{Add, AddAssign, Mul, Neg, Sub};

use crate::{max, sqrt};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DVec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl DVec3 {
    pub const ZERO: DVec3 = DVec3::new(0.0, 0.0, 0.0);

    pub const fn new(x: f64, y: f64, z: f64) -> DVec3 {
        DVec3 { x, y, z }
    }

    pub fn dot(self, o: DVec3) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    pub fn cross(self, o: DVec3) -> DVec3 {
        DVec3::new(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }

    pub fn length_squared(self) -> f64 {
        self.dot(self)
    }

    pub fn length(self) -> f64 {
        sqrt(self.length_squared())
    }

    /// The largest of the three, whatever their signs.
    pub fn largest(self) -> f64 {
        max(self.x.abs(), max(self.y.abs(), self.z.abs()))
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }

    pub const fn to_array(self) -> [f64; 3] {
        [self.x, self.y, self.z]
    }
}

impl From<[f64; 3]> for DVec3 {
    fn from([x, y, z]: [f64; 3]) -> DVec3 {
        DVec3::new(x, y, z)
    }
}

impl Add for DVec3 {
    type Output = DVec3;
    fn add(self, o: DVec3) -> DVec3 {
        DVec3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}

impl AddAssign for DVec3 {
    fn add_assign(&mut self, o: DVec3) {
        *self = *self + o;
    }
}

impl Sub for DVec3 {
    type Output = DVec3;
    fn sub(self, o: DVec3) -> DVec3 {
        DVec3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}

impl Neg for DVec3 {
    type Output = DVec3;
    fn neg(self) -> DVec3 {
        DVec3::new(-self.x, -self.y, -self.z)
    }
}

impl Mul<f64> for DVec3 {
    type Output = DVec3;
    fn mul(self, s: f64) -> DVec3 {
        DVec3::new(self.x * s, self.y * s, self.z * s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cross_product_is_right_handed() {
        let (x, y, z) = (DVec3::new(1.0, 0.0, 0.0), DVec3::new(0.0, 1.0, 0.0), DVec3::new(0.0, 0.0, 1.0));
        assert_eq!([x.cross(y), y.cross(z), z.cross(x)], [z, x, y]);
    }

    #[test]
    fn measures_lengths() {
        let v = DVec3::new(2.0, -3.0, 6.0);
        assert_eq!((v.length(), v.largest(), v.dot(-v)), (7.0, 6.0, -49.0));
    }
}
