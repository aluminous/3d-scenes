//! A small vector type.
use crate::maths::{cos, hypot, sin};
use std::ops::{Add, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct V3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

pub(crate) const UP: V3 = v3(0.0, 1.0, 0.0);

pub(crate) const fn v3(x: f64, y: f64, z: f64) -> V3 {
    V3 { x, y, z }
}

impl V3 {
    #[cfg(test)]
    pub fn from_f32([x, y, z]: [f32; 3]) -> V3 {
        v3(x.into(), y.into(), z.into())
    }

    pub fn to_f32(self) -> [f32; 3] {
        [self.x, self.y, self.z].map(|x| x as f32)
    }

    pub fn dot(self, o: V3) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    pub fn cross(self, o: V3) -> V3 {
        v3(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x)
    }

    pub fn length(self) -> f64 {
        hypot([self.x, self.y, self.z])
    }

    /// Same direction, length one. Nothing stays nothing.
    pub fn unit(self) -> V3 {
        let length = self.length();
        if length == 0.0 { self } else { self * (1.0 / length) }
    }

    /// Square of the length.
    pub fn length2(self) -> f64 {
        self.dot(self)
    }

    /// Square of the distance to another point.
    pub fn distance2(self, o: V3) -> f64 {
        (self - o).length2()
    }

    pub fn distance(self, o: V3) -> f64 {
        self.distance2(o).sqrt()
    }

    /// Its level part.
    pub fn flat(self) -> V3 {
        v3(self.x, 0.0, self.z)
    }

    pub fn stretched(self, x: f64, y: f64, z: f64) -> V3 {
        v3(self.x * x, self.y * y, self.z * z)
    }

    /// The point a share `t` of the way to `o`.
    pub fn towards(self, o: V3, t: f64) -> V3 {
        self + (o - self) * t
    }

    /// Turned about an axis of length one.
    pub fn turned(self, axis: V3, angle: f64) -> V3 {
        let (c, s) = (cos(angle), sin(angle));
        self * c + axis.cross(self) * s + axis * (axis.dot(self) * (1.0 - c))
    }
}

impl Add for V3 {
    type Output = V3;
    fn add(self, o: V3) -> V3 {
        v3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}

impl Sub for V3 {
    type Output = V3;
    fn sub(self, o: V3) -> V3 {
        v3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}

impl Mul<f64> for V3 {
    type Output = V3;
    fn mul(self, k: f64) -> V3 {
        v3(self.x * k, self.y * k, self.z * k)
    }
}

impl Neg for V3 {
    type Output = V3;
    fn neg(self) -> V3 {
        v3(-self.x, -self.y, -self.z)
    }
}
