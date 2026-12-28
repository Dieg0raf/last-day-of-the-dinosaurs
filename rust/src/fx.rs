//! Smoke, dust, flame, sparks, leaves, and chunks of rock that bounce.
use crate::math::*;
use crate::terrain::Ground;

pub const DUST: u8 = 0; pub const SMOKE: u8 = 1; pub const FIRE: u8 = 2; pub const SPARK: u8 = 3; pub const LEAF: u8 = 4; pub const DROP: u8 = 5; pub const ASH: u8 = 6; pub const CLOD: u8 = 7; pub const BLOOD: u8 = 8; pub const CINDER: u8 = 9;
#[derive(Clone, Copy, Default)]
struct P { p: V3, v: V3, size: f32, grow: f32, age: f32, life: f32, a: f32, kind: u8, seed: f32 }
#[derive(Clone, Copy)]
struct Chunk { p: V3, v: V3, q: Q, spin: V3, size: f32, life: f32, hot: f32 }
pub struct Fx { ps: Vec<P>, chunks: Vec<Chunk>, rng: Rng, pub wind: V3, pub gust: V3, pub thick: f32, pub out: Vec<f32>, pub chunk_out: Vec<f32>, order: Vec<(f32, u32)>, pub cap: usize }
impl Fx {
    pub fn new() -> Fx { Fx { ps: Vec::with_capacity(6000), chunks: vec![], rng: Rng(99), wind: v3(1.4, 0.0, 0.6), gust: V3::default(), thick: 1.0, out: vec![], chunk_out: vec![], order: vec![], cap: 5200 } }
    fn add(&mut self, p: V3, v: V3, size: f32, grow: f32, life: f32, a: f32, kind: u8) { if self.ps.len() < self.cap { let seed = self.rng.f(); self.ps.push(P { p, v, size, grow, age: 0.0, life, a, kind, seed }); } }
    fn ball(&mut self) -> V3 { let r = &mut self.rng; loop { let v = v3(r.r(-1.0, 1.0), r.r(-1.0, 1.0), r.r(-1.0, 1.0)); if v.dot(v) < 1.0 { return v; } } }
    /// A foot landing.
    pub fn step(&mut self, p: V3, k: f32, wet: bool) { let n = (k * 5.0).min(12.0) as i32; for _ in 0..n { let b = self.ball(); if wet { self.add(p + b * (0.3 * k), v3(b.x * 1.6, 1.5 + b.y.abs() * 2.4 * k, b.z * 1.6), 0.05 + 0.04 * k, 0.05, 0.7, 0.7, DROP); } else { self.add(p + v3(b.x * 0.4 * k, 0.05, b.z * 0.4 * k), v3(b.x * 0.9, 0.25 + b.y.abs() * 0.5, b.z * 0.9), 0.25 * k + 0.12, 0.7 * k, 1.1 + 0.5 * k, 0.16, DUST); } } }
    pub fn leaves(&mut self, p: V3, r: f32, n: usize) { for _ in 0..n { let b = self.ball(); let l = self.rng.r(1.6, 4.2); self.add(p + b * r, b * 1.6 + v3(0.0, 0.6, 0.0), 0.07, 0.0, l, 1.0, LEAF); } }
    pub fn dust(&mut self, p: V3, r: f32, n: usize, up: f32) { for _ in 0..n { let b = self.ball(); let l = self.rng.r(2.5, 6.5); self.add(p + v3(b.x * r, b.y.abs() * r * 0.3, b.z * r), v3(b.x * 2.2, up * b.y.abs(), b.z * 2.2), r * 0.35 + 0.5, 1.1, l, 0.34, DUST); } }
    pub fn flame(&mut self, p: V3, s: f32) {
        for k in 0..3 { let b = self.ball(); let l = self.rng.r(0.45, 0.95); let z = s * self.rng.r(0.34, 0.72); self.add(p + v3(b.x * s * 0.75, b.y * s * 0.35 - 0.2 * k as f32, b.z * s * 0.75), v3(b.x * 0.4, 1.3 + z * 1.2, b.z * 0.4), z, z * 0.4, l, 1.0, FIRE); }
        if self.rng.f() < 0.30 { let b = self.ball(); self.add(p + b * s + Y * s, v3(b.x, 2.4, b.z), s * 0.9, 1.5, 4.8, 0.42, SMOKE); } if self.rng.f() < 0.22 { let b = self.ball(); self.add(p + b * s, v3(b.x * 2.0, 3.4 + b.y, b.z * 2.0), 0.035, 0.0, 2.2, 1.0, SPARK); }
    }
    pub fn plume(&mut self, p: V3, s: f32) { for k in 0..3 { let b = self.ball(); let l = self.rng.r(6.0, 13.0); let z = s * self.rng.r(0.55, 1.15); self.add(p + b * s * 0.8 + Y * (k as f32 * s * 0.5), v3(b.x * 0.7, 2.7 + b.y * 0.9, b.z * 0.7), z, 1.7, l, 0.17, SMOKE); } }
    /// Thin smoke off a fresh crater: small puffs that stay apart, so you can still see past them.
    pub fn wisp(&mut self, p: V3, s: f32) { let b = self.ball(); let l = self.rng.r(5.0, 9.0); self.add(p + b * s, v3(b.x * 0.5, 2.0 + b.y * 0.6, b.z * 0.5), s, 0.55 + s * 0.12, l, 0.30, SMOKE); }
    pub fn ash(&mut self, eye: V3, n: usize) { for _ in 0..n { let b = self.ball(); self.add(eye + v3(b.x * 16.0, b.y * 7.0 + 3.0, b.z * 16.0), v3(0.0, -0.5, 0.0), 0.018, 0.0, 5.0, 0.9, ASH); } }
    pub fn embers(&mut self, eye: V3, n: usize) { for _ in 0..n { let b = self.ball(); self.add(eye + v3(b.x * 14.0, b.y * 5.0 + 2.0, b.z * 14.0), v3(b.x, 0.6 + b.y, b.z), 0.02, 0.0, 2.4, 1.0, SPARK); } }
    /// A short kick of dust that clears before it hides anything.
    pub fn scuff(&mut self, p: V3, r: f32, n: usize) { for _ in 0..n { let b = self.ball(); let l = self.rng.r(0.7, 1.9); let s = self.rng.r(0.16, 0.42); self.add(p + v3(b.x * r, 0.12, b.z * r), v3(b.x * 2.4, 0.5 + b.y.abs(), b.z * 2.4), s, 0.75, l, 0.17, DUST); } }
    /// One particle, all by hand.
    pub fn one(&mut self, p: V3, v: V3, size: f32, grow: f32, life: f32, a: f32, kind: u8) { self.add(p, v, size, grow, life, a, kind); }
    /// Blood thrown from `p` along `v`.
    pub fn blood(&mut self, p: V3, v: V3, n: usize) { for _ in 0..n { let b = self.ball(); let l = self.rng.r(0.6, 1.5); let z = (0.005 + 0.019 * self.rng.f().powi(2)) * self.thick; let k = self.rng.r(0.3, 1.15); self.add(p + b * 0.12, v * k + b * (0.9 + 0.22 * v.len()), z, 0.02, l, 1.0, BLOOD); } let b = self.ball(); self.add(p + b * 0.1, v * 0.35 + b * 0.4, 0.16, 0.7, 0.42, 0.55, BLOOD); }
    /// Flakes of what burned, still glowing at the edge, carried off by the wind.
    pub fn cinders(&mut self, p: V3, v: V3, n: usize) { for _ in 0..n { let b = self.ball(); let l = self.rng.r(1.4, 4.2); let z = 0.007 + 0.034 * self.rng.f().powi(3); self.add(p + b * 0.10, v * (0.4 + 0.3 * (b.y + 1.0)) + b * 1.1, z, 0.0, l, 1.0, CINDER); } }
    /// A stone set rolling: `hot` above 0 glows for a while.
    pub fn stone(&mut self, p: V3, v: V3, size: f32, hot: f32) { if self.chunks.len() >= 420 { self.chunks.remove(0); } let spin = self.ball() * 7.0; self.chunks.push(Chunk { p, v, q: Q::axis(Y, p.x), spin, size, life: 60.0, hot }); }
    /// Something small and hard strikes close by: the soil it throws up. `r` is the radius of the hole.
    pub fn burst(&mut self, p: V3, r: f32, mud: bool) { self.soil(p, r, v3(0.0, -90.0, 0.0), r * 0.35, mud, false); }
    /// Soil and stones thrown out as a crater opens. `r` is its radius, `v` the speed of the rock, `d` its width. Nothing here glows: at
    /// these speeds a hit warms the ground by a few tens of degrees. Speeds go with the root of g times r, and little of the soil is fast.
    /// It leaves at 45 to 60 degrees, most of it bunched into a few fingers. The nearest hits also get a cloud in js/shaders-hits.js.
    pub fn soil(&mut self, p: V3, r: f32, v: V3, d: f32, wet: bool, whole: bool) {
        let u = (9.81 * r).sqrt(); let n = ((40.0 + r * 46.0).min(320.0) * if wet { 0.3 } else { 1.0 }) as usize; let along = v3(v.x, 0.0, v.z) * (0.5 / v.len().max(1.0)); let mut fingers = [(0.0f32, 1.0f32); 9]; for f in fingers.iter_mut() { *f = (self.rng.f() * 6.283, self.rng.r(0.55, 1.35)); }
        let aim = |q: &mut Rng, wide: f32| -> (V3, f32) { let f = fingers[(q.f() * 8.99) as usize]; let a = f.0 + (q.f() + q.f() - 1.0) * wide; let e = q.r(0.80, 1.15); (v3(a.cos() * e.cos(), e.sin(), a.sin() * e.cos()) + along, f.1) };
        for _ in 0..n { let (w, k) = aim(&mut self.rng, 0.30); let q = self.rng.f(); let sp = u * (0.8 + 4.4 * q * q * q * k); let z = (0.022 + 0.115 * self.rng.f().powi(5)) * (0.75 + 0.20 * r); let l = self.rng.r(2.0, 5.5); self.add(p + w * (r * 0.45), w * sp, z, 0.0, l, 1.0, CLOD); }
        for _ in 0..if wet { 0 } else { (8.0 + r * 5.0).min(44.0) as usize } { let (w, k) = aim(&mut self.rng, 0.22); let q = self.rng.f(); let sp = u * (0.9 + 3.0 * q * q * k); let l = self.rng.r(1.1, 2.4); let z = r * self.rng.r(0.10, 0.22) + 0.06; self.add(p + w * (r * 0.4), w * sp, z, r * 0.42, l, 1.0 + 0.62 * (1.0 - 0.5 * q), DUST); }    // above 1: heavy soil, see update()
        for _ in 0..if wet { 0 } else { (6.0 + r * 3.0).min(28.0) as usize } { let a = self.rng.f() * 6.283; let sp = u * self.rng.r(1.4, 3.0); let l = self.rng.r(2.4, 5.5); self.add(p + v3(a.cos() * r * 0.9, 0.25, a.sin() * r * 0.9), v3(a.cos() * sp, 0.35, a.sin() * sp), r * 0.16 + 0.10, r * 0.30 + 0.25, l, 0.17, DUST); }                       // the skirt that runs out along the ground
        if wet { for _ in 0..(90.0 + r * 60.0).min(340.0) as usize { let b = self.ball(); let q = self.rng.f(); let z = (0.014 + 0.05 * self.rng.f().powi(3)) * (0.8 + 0.25 * r); self.add(p + b * r * 0.5, v3(b.x * u * 0.9, u * (0.7 + 2.9 * q), b.z * u * 0.9), z, 0.03, 2.6, 1.0, DROP); } }
        for _ in 0..(5.0 + r * 5.0).min(40.0) as usize { let (w, k) = aim(&mut self.rng, 0.25); let q = self.rng.f(); let s = (0.05 + 0.16 * self.rng.f().powi(3)) * (0.7 + 0.16 * r); self.stone(p + w * (r * 0.4), w * (u * (0.8 + 2.3 * q * q * k)), s, 0.0); }
        if !whole { for _ in 0..(4.0 + d * 9.0).min(26.0) as usize { let (w, _) = aim(&mut self.rng, 1.2); let s = d * (0.05 + 0.22 * self.rng.f().powi(2)); let sp = u * self.rng.r(0.7, 2.6); let hot = if self.rng.f() < 0.3 { 1.0 } else { 0.0 }; self.stone(p + w * (r * 0.3), w * sp, s, hot); } }      // the rock itself, in pieces
    }
    pub fn update(&mut self, g: &Ground, eye: V3, fwd: V3, dt: f32) {
        let wind = self.wind; let mut i = 0;
        while i < self.ps.len() { let q = &mut self.ps[i]; q.age += dt; if q.age >= q.life { self.ps.swap_remove(i); continue; }
            match q.kind { DUST if q.a > 1.0 => { q.v.y -= 9.8 * dt; q.v = q.v * (-0.55 * dt).exp(); if q.p.y < g.h(q.p.x, q.p.z) - q.size * 0.3 { q.life = q.life.min(q.age + 0.35); q.v = q.v * (-6.0 * dt).exp(); } }
                CLOD => { q.v.y -= 9.8 * dt; q.v = q.v * (-(0.10 + 0.012 / q.size) * dt).exp(); if q.p.y < g.h(q.p.x, q.p.z) { q.age = q.life; } } DUST => { let k = (-1.35 * dt).exp(); q.v = (q.v - wind * 0.6) * k + wind * 0.6; q.v.y -= 0.55 * dt; let h = g.h(q.p.x, q.p.z) + q.size * 0.25; if q.p.y < h { q.p.y = h; q.v.y = q.v.y.max(0.0); } }
                SMOKE => { let k = (-0.8 * dt).exp(); q.v.x = (q.v.x - wind.x) * k + wind.x; q.v.z = (q.v.z - wind.z) * k + wind.z; q.v.y *= (-0.13 * dt).exp(); }
                FIRE => { q.v.y += 2.2 * dt; q.v.x += wind.x * 0.6 * dt; } SPARK => { q.v = q.v * (-0.7 * dt).exp(); q.v.y -= 1.6 * dt; q.v += v3((q.age * 9.0 + q.seed * 40.0).sin(), 0.0, (q.age * 7.0 + q.seed * 60.0).cos()) * (2.6 * dt); }
                LEAF => { let k = (-1.8 * dt).exp(); q.v = (q.v - wind) * k + wind; q.v.y = lerp(q.v.y, -1.1, 0.04); q.v += v3((q.age * 3.0 + q.seed * 30.0).sin(), 0.0, (q.age * 2.6 + q.seed * 20.0).cos()) * (2.0 * dt); }
                DROP => q.v.y -= 9.8 * dt, BLOOD => { q.v.y -= 9.8 * dt; q.v = q.v * (-(0.4 + 3.0 * q.size.min(0.4)) * dt).exp(); if q.p.y < g.h(q.p.x, q.p.z) { q.age = q.life; } }
                CINDER => { let k = (-1.5 * dt).exp(); let w = wind * 1.6 + self.gust; q.v = (q.v - w) * k + w; q.v += v3((q.age * 7.0 + q.seed * 50.0).sin(), 0.7 * (q.age * 5.0 + q.seed * 90.0).sin(), (q.age * 6.0 + q.seed * 70.0).cos()) * (5.0 * dt); let h = g.h(q.p.x, q.p.z) + 0.01; if q.p.y < h { q.p.y = h; q.v = V3::default(); } } ASH => { let k = (-1.0 * dt).exp(); q.v = (q.v - wind * 0.7) * k + wind * 0.7; q.v.y = -0.55; } _ => {} }
            q.p += q.v * dt; q.size += q.grow * dt * (1.0 - 0.6 * q.age / q.life); i += 1; }
        // far to near, so smoke layers correctly
        self.order.clear(); for (i, q) in self.ps.iter().enumerate() { let d = (q.p - eye).dot(fwd); if d > -q.size { self.order.push((d, i as u32)); } } self.order.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
        self.out.clear(); for &(_, i) in &self.order { let q = &self.ps[i as usize]; self.out.extend_from_slice(&[q.p.x, q.p.y, q.p.z, q.size, q.kind as f32 + q.seed * 0.999, q.age / q.life, q.a, if q.kind == SPARK { q.v.len() } else { q.age }]); }
        self.chunk_out.clear(); let mut i = 0; while i < self.chunks.len() { let c = &mut self.chunks[i]; c.life -= dt; if c.life < 0.0 { self.chunks.swap_remove(i); continue; }
            if c.v.dot(c.v) > 0.002 { c.v.y -= 9.81 * dt; c.p += c.v * dt; let w = c.spin.len(); if w > 0.01 { c.q = Q::axis(c.spin * (1.0 / w), w * dt) * c.q; let q = c.q; let l = 1.0 / (q.x * q.x + q.y * q.y + q.z * q.z + q.w * q.w).sqrt(); c.q = Q { x: q.x * l, y: q.y * l, z: q.z * l, w: q.w * l }; } let h = g.h(c.p.x, c.p.z) + c.size * 0.45; if c.p.y < h { c.p.y = h; let n = g.normal(c.p.x, c.p.z); let vn = c.v.dot(n); if vn < 0.0 { c.v = (c.v - n * (vn * 1.32)) * 0.62; c.spin = c.spin * 0.6; } if c.v.dot(c.v) < 0.5 { c.v = V3::default(); } } }
            self.chunk_out.extend_from_slice(&[c.p.x, c.p.y, c.p.z, c.size, c.q.x, c.q.y, c.q.z, c.q.w + if c.life > 52.0 { 4.0 * (c.hot * (c.life - 52.0) / 8.0).floor() } else { 0.0 }]); i += 1; }
    }
    pub fn clear(&mut self) { self.ps.clear(); self.chunks.clear(); }
}
