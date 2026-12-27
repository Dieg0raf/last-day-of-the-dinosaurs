//! Smoke, dust, flame, sparks, leaves, and chunks of rock that bounce.
use crate::math::*;
use crate::terrain::Ground;

pub const DUST: u8 = 0; pub const SMOKE: u8 = 1; pub const FIRE: u8 = 2; pub const SPARK: u8 = 3; pub const LEAF: u8 = 4; pub const DROP: u8 = 5; pub const ASH: u8 = 6; pub const FLASH: u8 = 7;
#[derive(Clone, Copy, Default)]
struct P { p: V3, v: V3, size: f32, grow: f32, age: f32, life: f32, a: f32, kind: u8, seed: f32 }
#[derive(Clone, Copy)]
struct Chunk { p: V3, v: V3, q: Q, spin: V3, size: f32, life: f32, hot: f32 }
pub struct Fx { ps: Vec<P>, chunks: Vec<Chunk>, rng: Rng, pub wind: V3, pub out: Vec<f32>, pub chunk_out: Vec<f32>, order: Vec<(f32, u32)>, pub cap: usize }
impl Fx {
    pub fn new() -> Fx { Fx { ps: Vec::with_capacity(6000), chunks: vec![], rng: Rng(99), wind: v3(1.4, 0.0, 0.6), out: vec![], chunk_out: vec![], order: vec![], cap: 5200 } }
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
    pub fn plume(&mut self, p: V3, s: f32) { let b = self.ball(); let l = self.rng.r(7.0, 13.0); self.add(p + b * s, v3(b.x * 0.6, 2.6 + b.y * 0.5, b.z * 0.6), s, 2.0, l, 0.38, SMOKE); }
    /// Thin smoke off a fresh crater: small puffs that stay apart, so you can still see past them.
    pub fn wisp(&mut self, p: V3, s: f32) { let b = self.ball(); let l = self.rng.r(5.0, 9.0); self.add(p + b * s, v3(b.x * 0.5, 2.0 + b.y * 0.6, b.z * 0.5), s, 0.55 + s * 0.12, l, 0.30, SMOKE); }
    pub fn ash(&mut self, eye: V3, n: usize) { for _ in 0..n { let b = self.ball(); self.add(eye + v3(b.x * 16.0, b.y * 7.0 + 3.0, b.z * 16.0), v3(0.0, -0.5, 0.0), 0.018, 0.0, 5.0, 0.9, ASH); } }
    pub fn embers(&mut self, eye: V3, n: usize) { for _ in 0..n { let b = self.ball(); self.add(eye + v3(b.x * 14.0, b.y * 5.0 + 2.0, b.z * 14.0), v3(b.x, 0.6 + b.y, b.z), 0.02, 0.0, 2.4, 1.0, SPARK); } }
    /// Soil and rock thrown out as a crater opens. `r` is its radius in metres.
    pub fn burst(&mut self, p: V3, r: f32, mud: bool) {
        let k = r.sqrt(); let n = (26.0 + r * 13.0) as usize; self.add(p + Y * r * 0.4, Y * 0.0, r * 2.6, r * 9.0, 0.22, 1.0, FLASH);
        for _ in 0..n { let b = self.ball(); let a = self.rng.f() * 6.283; let e = self.rng.r(0.75, 1.35); let v = self.rng.r(0.35, 1.0) * k * 8.5; let d = v3(a.cos() * e.cos(), e.sin(), a.sin() * e.cos()); let l = self.rng.r(2.2, 6.0); self.add(p + d * (r * 0.5) + b * r * 0.2, d * v, r * 0.34, r * 0.34, l, 0.75, DUST); }
        for _ in 0..n / 2 { let a = self.rng.f() * 6.283; let v = self.rng.r(0.7, 1.0) * k * 7.0; let l = self.rng.r(3.5, 8.0); self.add(p + v3(a.cos() * r, 0.6, a.sin() * r), v3(a.cos() * v, 0.7, a.sin() * v), r * 0.45, r * 0.42, l, 0.42, DUST); }
        for _ in 0..n / 4 { let b = self.ball(); let l = self.rng.r(5.0, 11.0); self.add(p + v3(b.x * r * 0.5, r * 0.6 + b.y, b.z * r * 0.5), v3(b.x * 1.4, 3.2 + b.y * 1.6, b.z * 1.4), r * 0.5, r * 0.13, l, 0.46, SMOKE); }
        for _ in 0..(n / 2).min(60) { let b = self.ball(); let l = self.rng.r(0.8, 2.6); self.add(p + b * r * 0.4, v3(b.x * 14.0, 6.0 + b.y.abs() * 16.0, b.z * 14.0) * (k * 0.42), 0.05, 0.0, l, 1.0, SPARK); }
        if mud { for _ in 0..40 { let b = self.ball(); self.add(p + b * r * 0.5, v3(b.x * 7.0, 7.0 + b.y.abs() * 9.0, b.z * 7.0), 0.22, 0.2, 1.8, 0.8, DROP); } }
        let m = (8.0 + r * 5.0).min(48.0) as usize; for _ in 0..m { if self.chunks.len() >= 420 { self.chunks.remove(0); } let a = self.rng.f() * 6.283; let e = self.rng.r(0.7, 1.4); let v = self.rng.r(0.4, 1.0) * k * 7.5; let s = self.rng.r(0.08, 0.32) * (0.6 + 0.12 * r) * self.rng.r(0.4, 1.3); let spin = self.ball() * 9.0; let d = v3(a.cos() * e.cos(), e.sin(), a.sin() * e.cos()); self.chunks.push(Chunk { p: p + d * r * 0.4, v: d * v, q: Q::axis(d, a), spin, size: s, life: 60.0, hot: self.rng.f() }); }
    }
    pub fn update(&mut self, g: &Ground, eye: V3, fwd: V3, dt: f32) {
        let wind = self.wind; let mut i = 0;
        while i < self.ps.len() { let q = &mut self.ps[i]; q.age += dt; if q.age >= q.life { self.ps.swap_remove(i); continue; }
            match q.kind { DUST => { let k = (-1.35 * dt).exp(); q.v = (q.v - wind * 0.6) * k + wind * 0.6; q.v.y -= 0.55 * dt; let h = g.h(q.p.x, q.p.z) + q.size * 0.25; if q.p.y < h { q.p.y = h; q.v.y = q.v.y.max(0.0); } }
                SMOKE => { let k = (-0.8 * dt).exp(); q.v.x = (q.v.x - wind.x) * k + wind.x; q.v.z = (q.v.z - wind.z) * k + wind.z; q.v.y *= (-0.13 * dt).exp(); }
                FIRE => { q.v.y += 2.2 * dt; q.v.x += wind.x * 0.6 * dt; } SPARK => { q.v = q.v * (-0.7 * dt).exp(); q.v.y -= 1.6 * dt; q.v += v3((q.age * 9.0 + q.seed * 40.0).sin(), 0.0, (q.age * 7.0 + q.seed * 60.0).cos()) * (2.6 * dt); }
                LEAF => { let k = (-1.8 * dt).exp(); q.v = (q.v - wind) * k + wind; q.v.y = lerp(q.v.y, -1.1, 0.04); q.v += v3((q.age * 3.0 + q.seed * 30.0).sin(), 0.0, (q.age * 2.6 + q.seed * 20.0).cos()) * (2.0 * dt); }
                DROP => q.v.y -= 9.8 * dt, ASH => { let k = (-1.0 * dt).exp(); q.v = (q.v - wind * 0.7) * k + wind * 0.7; q.v.y = -0.55; } _ => {} }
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
