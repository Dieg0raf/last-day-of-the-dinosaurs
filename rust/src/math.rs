//! Small vector, quaternion and noise helpers.
use std::f32::consts::PI;
use std::ops::{Add, AddAssign, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3 { pub x: f32, pub y: f32, pub z: f32 }
pub const fn v3(x: f32, y: f32, z: f32) -> V3 { V3 { x, y, z } }
impl From<[f32; 3]> for V3 { fn from(a: [f32; 3]) -> V3 { v3(a[0], a[1], a[2]) } }
impl Add for V3 { type Output = V3; fn add(self, o: V3) -> V3 { v3(self.x + o.x, self.y + o.y, self.z + o.z) } }
impl Sub for V3 { type Output = V3; fn sub(self, o: V3) -> V3 { v3(self.x - o.x, self.y - o.y, self.z - o.z) } }
impl Mul<f32> for V3 { type Output = V3; fn mul(self, k: f32) -> V3 { v3(self.x * k, self.y * k, self.z * k) } }
impl Neg for V3 { type Output = V3; fn neg(self) -> V3 { v3(-self.x, -self.y, -self.z) } }
impl AddAssign for V3 { fn add_assign(&mut self, o: V3) { *self = *self + o; } }
impl V3 {
    pub fn dot(self, o: V3) -> f32 { self.x * o.x + self.y * o.y + self.z * o.z }
    pub fn cross(self, o: V3) -> V3 { v3(self.y * o.z - self.z * o.y, self.z * o.x - self.x * o.z, self.x * o.y - self.y * o.x) }
    pub fn len(self) -> f32 { self.dot(self).sqrt() }
    pub fn norm(self) -> V3 { let l = self.len(); if l > 1e-9 { self * (1.0 / l) } else { v3(0.0, 1.0, 0.0) } }
    pub fn mix(self, o: V3, t: f32) -> V3 { self + (o - self) * t }
    pub fn flat(self) -> f32 { (self.x * self.x + self.z * self.z).sqrt() }
}
pub const X: V3 = v3(1.0, 0.0, 0.0);
pub const Y: V3 = v3(0.0, 1.0, 0.0);
pub const Z: V3 = v3(0.0, 0.0, 1.0);

#[derive(Clone, Copy, Debug)]
pub struct Q { pub x: f32, pub y: f32, pub z: f32, pub w: f32 }
impl Default for Q { fn default() -> Q { Q { x: 0.0, y: 0.0, z: 0.0, w: 1.0 } } }
impl Mul for Q {
    type Output = Q;
    fn mul(self, b: Q) -> Q {
        let a = self;
        Q { x: a.x * b.w + a.w * b.x + a.y * b.z - a.z * b.y, y: a.y * b.w + a.w * b.y + a.z * b.x - a.x * b.z, z: a.z * b.w + a.w * b.z + a.x * b.y - a.y * b.x, w: a.w * b.w - a.x * b.x - a.y * b.y - a.z * b.z }
    }
}
impl Q {
    pub fn axis(a: V3, t: f32) -> Q { let (s, c) = (t * 0.5).sin_cos(); Q { x: a.x * s, y: a.y * s, z: a.z * s, w: c } }
    pub fn rot(self, v: V3) -> V3 { let u = v3(self.x, self.y, self.z); let t = u.cross(v) * 2.0; v + t * self.w + u.cross(t) }
    /// Rows of the rotation matrix.
    pub fn rows(self) -> [V3; 3] {
        let Q { x, y, z, w } = self;
        [v3(1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - w * z), 2.0 * (x * z + w * y)), v3(2.0 * (x * y + w * z), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - w * x)), v3(2.0 * (x * z - w * y), 2.0 * (y * z + w * x), 1.0 - 2.0 * (x * x + y * y))]
    }
    pub fn from_rows(m: [V3; 3]) -> Q {
        let (a, b, c) = (m[0], m[1], m[2]);
        let t = a.x + b.y + c.z;
        if t > 0.0 { let s = 0.5 / (t + 1.0).sqrt(); Q { w: 0.25 / s, x: (c.y - b.z) * s, y: (a.z - c.x) * s, z: (b.x - a.y) * s } }
        else if a.x > b.y && a.x > c.z { let s = 2.0 * (1.0 + a.x - b.y - c.z).max(1e-9).sqrt(); Q { w: (c.y - b.z) / s, x: 0.25 * s, y: (a.y + b.x) / s, z: (a.z + c.x) / s } }
        else if b.y > c.z { let s = 2.0 * (1.0 + b.y - a.x - c.z).max(1e-9).sqrt(); Q { w: (a.z - c.x) / s, x: (a.y + b.x) / s, y: 0.25 * s, z: (b.z + c.y) / s } }
        else { let s = 2.0 * (1.0 + c.z - a.x - b.y).max(1e-9).sqrt(); Q { w: (b.x - a.y) / s, x: (a.z + c.x) / s, y: (b.z + c.y) / s, z: 0.25 * s } }
    }
}
/// Yaw about the vertical, pitch (up is positive), roll.
pub fn ypr(yaw: f32, pitch: f32, roll: f32) -> Q { Q::axis(Y, yaw) * Q::axis(X, -pitch) * Q::axis(Z, roll) }
/// Rotation that takes direction `da` with side `na` onto `db` with side `nb`.
pub fn align(da: V3, na: V3, db: V3, nb: V3) -> Q {
    let (a1, a3) = (da, da.cross(na).norm()); let a2 = a3.cross(a1);
    let (b1, b3) = (db, db.cross(nb).norm()); let b2 = b3.cross(b1);
    let row = |b1: f32, b2: f32, b3: f32| a1 * b1 + a2 * b2 + a3 * b3;
    Q::from_rows([row(b1.x, b2.x, b3.x), row(b1.y, b2.y, b3.y), row(b1.z, b2.z, b3.z)])
}

pub fn clamp(v: f32, a: f32, b: f32) -> f32 { v.max(a).min(b) }
pub fn lerp(a: f32, b: f32, t: f32) -> f32 { a + (b - a) * t }
pub fn smooth(a: f32, b: f32, v: f32) -> f32 { let t = clamp((v - a) / (b - a), 0.0, 1.0); t * t * (3.0 - 2.0 * t) }
pub fn damp(a: f32, b: f32, k: f32, dt: f32) -> f32 { a + (b - a) * (1.0 - (-k * dt).exp()) }
pub fn wrap(a: f32) -> f32 { let t = 2.0 * PI; let r = (a + PI) % t; if r < 0.0 { r + t - PI } else { r - PI } }
pub fn damp_a(a: f32, b: f32, k: f32, dt: f32) -> f32 { a + wrap(b - a) * (1.0 - (-k * dt).exp()) }
pub fn hyp(x: f32, z: f32) -> f32 { (x * x + z * z).sqrt() }

#[derive(Clone)]
pub struct Rng(pub u32);
impl Rng {
    pub fn u(&mut self) -> u32 { self.0 = self.0.wrapping_add(0x6D2B79F5); let mut t = self.0; t = (t ^ (t >> 15)).wrapping_mul(t | 1); t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61)); t ^ (t >> 14) }
    pub fn f(&mut self) -> f32 { (self.u() >> 8) as f32 / 16777216.0 }
    pub fn r(&mut self, a: f32, b: f32) -> f32 { a + (b - a) * self.f() }
}
pub fn hash2(x: i32, y: i32, s: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(0x9E3779B1) ^ (y as u32).wrapping_mul(0x85EBCA77) ^ s.wrapping_mul(0xC2B2AE3D);
    h = (h ^ (h >> 15)).wrapping_mul(0x2C1B3C6D); h = (h ^ (h >> 12)).wrapping_mul(0x297A2D39); h ^= h >> 15;
    (h >> 8) as f32 / 16777216.0
}
/// Smooth value noise, 0 to 1.
pub fn noise(x: f32, y: f32, s: u32) -> f32 {
    let (ix, iy) = (x.floor(), y.floor()); let (fx, fy) = (x - ix, y - iy); let (i, j) = (ix as i32, iy as i32);
    let u = fx * fx * fx * (fx * (fx * 6.0 - 15.0) + 10.0); let v = fy * fy * fy * (fy * (fy * 6.0 - 15.0) + 10.0);
    lerp(lerp(hash2(i, j, s), hash2(i + 1, j, s), u), lerp(hash2(i, j + 1, s), hash2(i + 1, j + 1, s), u), v)
}
pub fn fbm(x: f32, y: f32, oct: u32, s: u32) -> f32 {
    let (mut a, mut f, mut r, mut t) = (1.0, 1.0, 0.0, 0.0);
    for o in 0..oct { r += a * noise(x * f + o as f32 * 17.3, y * f - o as f32 * 9.1, s + o); t += a; a *= 0.5; f *= 2.03; }
    r / t
}
