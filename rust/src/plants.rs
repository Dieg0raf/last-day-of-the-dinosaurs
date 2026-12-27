//! Everything that stands still until something knocks it over: trees, bushes, rocks, logs and ground cover.
use crate::math::*;
use crate::terrain::*;
use std::f32::consts::PI;

/// Model numbers shared with the renderer.
pub const TREES: usize = 6;
pub const MODELS: usize = 23;
pub struct Model { pub rad: f32, pub h: f32, pub trunk: f32, pub lod: [f32; 3] }
const fn m(rad: f32, h: f32, trunk: f32, a: f32, b: f32, c: f32) -> Model { Model { rad, h, trunk, lod: [a, b, c] } }
/// Bounding radius, height, trunk radius, and the distances at which each version hands over to the next.
pub static MODEL: [Model; MODELS] = [
    m(13.5, 19.3, 0.95, 34.0, 80.0, 150.0), m(6.5, 22.3, 0.30, 26.0, 66.0, 130.0), m(6.5, 18.9, 0.28, 26.0, 66.0, 130.0), m(7.0, 13.4, 0.80, 26.0, 62.0, 125.0), m(8.5, 9.8, 0.75, 26.0, 62.0, 125.0), m(8.0, 12.8, 0.32, 26.0, 62.0, 125.0),
    m(1.9, 3.6, 0.10, 14.0, 34.0, 170.0), m(1.4, 2.1, 0.0, 14.0, 34.0, 170.0),
    m(3.2, 3.5, 1.9, 40.0, 120.0, 700.0), m(1.9, 2.3, 1.1, 34.0, 100.0, 600.0), m(1.2, 0.95, 0.65, 24.0, 70.0, 320.0), m(1.8, 0.8, 1.1, 24.0, 70.0, 320.0), m(1.8, 1.0, 0.95, 24.0, 70.0, 320.0), m(1.8, 0.7, 1.0, 24.0, 70.0, 320.0),
    m(2.2, 0.7, 0.45, 24.0, 70.0, 220.0), m(1.0, 0.45, 0.45, 20.0, 60.0, 160.0), m(2.4, 1.5, 0.8, 26.0, 70.0, 240.0),
    m(1.0, 0.8, 0.0, 13.0, 0.0, 0.0), m(0.9, 0.6, 0.0, 13.0, 0.0, 0.0), m(0.8, 0.5, 0.0, 13.0, 0.0, 0.0), m(0.7, 0.6, 0.0, 13.0, 0.0, 0.0), m(0.6, 0.8, 0.0, 13.0, 0.0, 0.0), m(0.4, 0.7, 0.0, 13.0, 0.0, 0.0),
];
#[derive(Clone, Copy, Default)]
pub struct Item { pub x: f32, pub y: f32, pub z: f32, pub s: f32, pub yaw: f32, pub tilt: f32, pub dir: f32, pub burn: f32, pub tint: f32, pub vel: f32, pub model: u8, pub state: u8, pub heat: f32 }
#[derive(Clone, Copy)]
pub struct Solid { pub x: f32, pub z: f32, pub r: f32, pub top: f32, pub item: u32 }

const G: f32 = 32.0;                    // side of a sorting square
const GN: usize = 200;                  // squares each way, 6.4 km
pub struct Plants { pub items: Vec<Item>, start: Vec<u32>, pub solids: Vec<Solid>, sstart: Vec<u32>, pub falling: Vec<u32>, pub burning: Vec<u32> }
const SG: f32 = 12.0; const SN: usize = 128;
fn cell(x: f32, z: f32) -> usize { let f = |v: f32| ((v / G) + GN as f32 / 2.0).max(0.0).min(GN as f32 - 1.0) as usize; f(z) * GN + f(x) }
fn scell(x: f32, z: f32) -> usize { let f = |v: f32| ((v + SIZE / 2.0) / SG).max(0.0).min(SN as f32 - 1.0) as usize; f(z) * SN + f(x) }

impl Plants {
    pub fn new(g: &mut Ground) -> Plants {
        let mut v: Vec<Item> = vec![]; let mut r = Rng(4242); let half = SIZE / 2.0 - 4.0;
        // trees
        let step = 6.6; let n = (2.0 * half / step) as i32;
        for j in 0..n { for i in 0..n {
            let x = -half + (i as f32 + r.f()) * step; let z = -half + (j as f32 + r.f()) * step; let f = forest(x, z); let u = r.f(); let (kd, sc, tint) = (r.f(), r.f(), r.f()); if u > f * 0.40 { continue; }
            let nr = g.normal(x, z); let y = g.h(x, z); if nr.y < 0.80 || y < WATER + 0.5 { continue; }
            let high = smooth(26.0, 60.0, y) * 0.5 + (fbm(x * 0.007, z * 0.007, 2, 51) - 0.5) * 1.4; let open = f < 0.16;
            let k = if open { if kd < 0.55 { 0 } else { 4 } } else if kd < 0.32 + high { if kd * 37.0 % 1.0 < 0.55 { 1 } else { 2 } } else { let q = (kd * 91.0) % 1.0; if q < 0.24 { 0 } else if q < 0.50 { 3 } else if q < 0.68 { 4 } else { 5 } };
            if k == 0 && v.iter().rev().take(220).any(|o| o.model == 0 && hyp(o.x - x, o.z - z) < 13.0) { continue; }
            v.push(Item { x, y: y - 0.12, z, s: lerp(0.72, 1.28, sc) * (if k == 0 { 0.95 } else { 1.0 }), yaw: r.f() * 2.0 * PI, tint, tilt: r.f() * 0.05, dir: r.f() * 6.28, model: k as u8, ..Default::default() });
        } }
        // a few grand trees that frame the first view
        for (x, z, k, s) in [(-62.0, 408.0, 0, 1.15), (14.0, 446.0, 3, 1.1), (-96.0, 300.0, 0, 1.0), (92.0, 262.0, 4, 1.25), (-150.0, 190.0, 0, 1.1), (30.0, 60.0, 0, 1.2), (150.0, 110.0, 4, 1.2), (-70.0, 60.0, 4, 1.1)] { v.push(Item { x, y: g.h(x, z) - 0.15, z, s, yaw: x, model: k, tint: 0.5, ..Default::default() }); }
        // understorey, rocks and dead wood
        let step = 4.4; let n = (2.0 * half / step) as i32;
        for j in 0..n { for i in 0..n {
            let x = -half + (i as f32 + r.f()) * step; let z = -half + (j as f32 + r.f()) * step; let (u, kd, sc) = (r.f(), r.f(), r.f()); let f = forest(x, z); let wood = f * 0.27 + 0.006 + 0.075 * smooth(0.52, 0.68, fbm(x * 0.021 + 4.0, z * 0.021, 2, 88)) * (1.0 - f); let ridge = smooth(60.0, 10.0, hyp((x - 222.0) * 0.35, z + 338.0)); let ter = terrace(x, z); let stony = 0.0035 + ridge * 0.10 + smooth(95.0, 60.0, ter) * smooth(34.0, 50.0, ter) * 0.10;
            if trail(x, z) < 2.4 || hyp(x - CAMP.0, z - CAMP.1) < 13.0 || ter < 32.0 || CELLS.iter().any(|c| hyp(x - c.0, z - c.1) < 10.0) { continue; }
            let y = g.h(x, z); if y < WATER + 0.15 { continue; } let nr = g.normal(x, z); let base = Item { x, y, z, yaw: r.f() * 6.283, tint: r.f(), dir: f32::atan2(nr.x, nr.z), ..Default::default() };
            if u < wood { if nr.y < 0.75 { continue; } let k = if kd < 0.50 { 6 } else if kd < 0.90 { 7 } else if kd < 0.94 { 14 } else if kd < 0.97 { 15 } else { 16 }; let big = if k > 13 { 1.25 } else { 1.0 }; v.push(Item { y: y - 0.05, s: lerp(0.65, 1.3, sc) * big, model: k, tilt: if k > 13 { nr.y.min(1.0).acos() } else { 0.0 }, ..base }); }
            else if u < wood + stony { let k = 10 + (kd * 4.0) as u8; let s = lerp(0.5, 1.7, sc * sc) * (1.0 + ridge * 1.6); v.push(Item { y: y - 0.22 * s, s, model: k, tilt: nr.y.min(1.0).acos() * 0.8, ..base }); }
        } }
        let mut rock = |x: f32, z: f32, s: f32, yaw: f32, model: u8, sink: f32, tilt: f32| v.push(Item { x, y: g.h(x, z) - sink * s, z, s, yaw, tilt, dir: yaw * 2.3, model, tint: (yaw * 0.37).fract().abs(), ..Default::default() });
        for (i, &(x, z, s)) in SHELTERS.iter().enumerate() { let a = i as f32 * 1.9; rock(x, z, s * 1.95, a, 10, 0.13, 0.06); rock(x - 2.3 * s, z - 0.5 * s, s * 1.35, a + 2.0, 10, 0.16, 0.1); rock(x + 2.2 * s, z + 0.1 * s, s * 1.2, a + 4.1, 12, 0.18, 0.05); rock(x + 0.8 * s, z - 1.4 * s, s * 1.1, a + 1.0, 11, 0.1, 0.12); }
        for (x, z, s, yaw) in [(196.0, -345.0, 5.0, 0.3), (228.0, -352.0, 6.2, 1.2), (150.0, -345.0, 4.4, 2.4), (262.0, -338.0, 5.4, 0.0), (120.0, -338.0, 3.6, 1.7), (206.0, -334.0, 3.2, 4.0), (182.0, -337.0, 3.4, 5.0)] { rock(x, z, s, yaw, 10, 0.22, 0.1); rock(x + s * 0.9, z + s * 0.4, s * 0.6, yaw + 2.0, 12, 0.15, 0.1); }
        // forest far beyond the map, only ever seen from a distance
        let step = 23.0; let n = (5600.0 / step) as i32;
        for j in 0..n { for i in 0..n { let x = -2800.0 + (i as f32 + r.f()) * step; let z = -2800.0 + (j as f32 + r.f()) * step; let (u, kd, sc) = (r.f(), r.f(), r.f()); if x.abs() < half + 6.0 && z.abs() < half + 6.0 { continue; } let d = hyp(x, z); if d > 2790.0 { continue; } let f = smooth(0.34, 0.52, fbm(x * 0.004, z * 0.004, 3, 77)); if u > f * lerp(0.95, 0.7, smooth(900.0, 2700.0, d)) { continue; } let y = land(x, z, false); if y < WATER + 0.6 { continue; } let k = (kd * 5.99) as u8; v.push(Item { x, y: y - 0.6, z, s: lerp(1.0, 1.9, sc) * (if k == 0 { 0.9 } else { 1.15 }), yaw: r.f() * 6.283, tint: r.f(), model: k, state: 9, ..Default::default() }); } }
        // sort into squares
        v.sort_by_key(|o| cell(o.x, o.z)); let mut start = vec![0u32; GN * GN + 1]; for o in &v { start[cell(o.x, o.z) + 1] += 1; } for i in 0..GN * GN { start[i + 1] += start[i]; }
        // things you can walk into
        let mut so: Vec<Solid> = vec![];
        for (i, o) in v.iter().enumerate() { if o.state == 9 { continue; } let t = MODEL[o.model as usize].trunk * o.s; let top = o.y + MODEL[o.model as usize].h * o.s; let item = i as u32; match o.model {
            7 => {}, 6 => {}, 8 => { let (s, c) = o.yaw.sin_cos(); for k in [-2.4f32, -0.9, 0.0] { let (lx, lz) = (0.3 * o.s, k * o.s); so.push(Solid { x: o.x + lx * c + lz * s, z: o.z - lx * s + lz * c, r: 1.75 * o.s, top, item }); } }
            14 => { let (s, c) = o.yaw.sin_cos(); for k in [-1.4f32, -0.5, 0.4, 1.3] { so.push(Solid { x: o.x + k * o.s * c, z: o.z - k * o.s * s, r: 0.42 * o.s, top, item }); } }
            _ => so.push(Solid { x: o.x, z: o.z, r: t, top, item }) } }
        so.sort_by_key(|o| scell(o.x, o.z)); let mut ss = vec![0u32; SN * SN + 1]; for o in &so { ss[scell(o.x, o.z) + 1] += 1; } for i in 0..SN * SN { ss[i + 1] += ss[i]; }
        for o in &v { if o.state == 9 { continue; } let k = o.model as usize; if k < TREES { g.brush(o.x, o.z, MODEL[k].rad * o.s * 1.05, 0, [0.62, 0.42, 0.46, 0.60, 0.5, 0.42][k], false); } else if k == 6 || k == 7 { g.brush(o.x, o.z, 1.8, 0, 0.22, false); } else if k == 8 { g.brush(o.x, o.z, 5.0 * o.s * 0.8, 0, 0.3, false); } }
        Plants { items: v, start, solids: so, sstart: ss, falling: vec![], burning: vec![] }
    }
    pub fn each_solid(&self, x: f32, z: f32, r: f32, mut f: impl FnMut(&Solid)) {
        let q = |v: f32| ((v + SIZE / 2.0) / SG).max(0.0).min(SN as f32 - 1.0) as usize;
        for j in q(z - r - 3.0)..=q(z + r + 3.0) { for i in q(x - r - 3.0)..=q(x + r + 3.0) { let c = j * SN + i; for s in &self.solids[self.sstart[c] as usize..self.sstart[c + 1] as usize] { if s.r > 0.0 && hyp(s.x - x, s.z - z) < r + s.r { f(s); } } } }
    }
    pub fn near(&self, x: f32, z: f32, r: f32, mut f: impl FnMut(usize, &Item)) {
        let q = |v: f32| ((v / G) + GN as f32 / 2.0).max(0.0).min(GN as f32 - 1.0) as usize;
        for j in q(z - r)..=q(z + r) { for i in q(x - r)..=q(x + r) { let c = j * GN + i; for k in self.start[c] as usize..self.start[c + 1] as usize { let o = &self.items[k]; if hyp(o.x - x, o.z - z) < r { f(k, o); } } } }
    }
    /// Push a tree over. `dir` is the way it falls, `kick` its starting spin.
    pub fn topple(&mut self, i: usize, dir: f32, kick: f32) { let o = &mut self.items[i]; if o.model as usize >= TREES || o.state != 0 { return; } o.state = 1; o.dir = dir; o.vel = kick; o.tilt = o.tilt.max(0.02); self.falling.push(i as u32); }
    pub fn ignite(&mut self, i: usize, heat: f32) -> bool { let o = &mut self.items[i]; if o.model > 7 && o.model != 14 && o.model != 16 { return false; } o.heat += heat; if o.heat > 1.0 && o.burn == 0.0 { o.burn = 0.004; self.burning.push(i as u32); return true; } false }
    /// Skip ahead: what the fires would have done between two moments, in seconds after the impact.
    pub fn elapse(&mut self, g: &Ground, from: f32, to: f32, c: (f32, f32)) {
        for i in 0..self.items.len() { let o = &mut self.items[i]; if o.state == 9 { continue; } if o.burn > 0.0 { o.burn = (o.burn + (to - from).max(0.0) * 0.016).min(1.0); continue; }
            if from > 30.0 || to < 12.0 || (o.model > 7 && o.model != 14 && o.model != 16) || hyp(o.x - c.0, o.z - c.1) > 420.0 { continue; }
            let (a, b) = (hash2(i as i32, 11, 5), hash2(i as i32, 12, 6)); if a < lerp(0.93, 0.10, g.shade(o.x, o.z - 14.0)) { o.burn = ((to - 6.0 - 26.0 * b) * 0.016).clamp(0.004, 1.0); o.heat = 2.0; self.burning.push(i as u32); } }
    }
    /// Falling and burning. Calls back when a trunk hits the ground.
    pub fn step(&mut self, g: &Ground, dt: f32, mut land: impl FnMut(V3, V3, f32)) {
        let mut k = 0; while k < self.falling.len() {
            let i = self.falling[k] as usize; let o = &mut self.items[i]; if o.s <= 0.0 { o.state = 9; self.falling.swap_remove(k); continue; } let h = MODEL[o.model as usize].h * o.s;
            o.vel += 1.5 * 9.81 / h * o.tilt.sin() * dt; o.vel *= 1.0 - 0.12 * dt; o.tilt += o.vel * dt;     // a slender rod tipping about its foot
            let tip = (o.x + o.dir.sin() * h * 0.8, o.z + o.dir.cos() * h * 0.8); let stop = PI / 2.0 - f32::atan2(g.h(tip.0, tip.1) + 0.5 - o.y, h * 0.8) - 0.04;
            if o.tilt >= stop { o.tilt = stop; let v = o.vel; o.vel = 0.0; o.state = 2; let a = v3(o.x, o.y, o.z); land(a, v3(tip.0, g.h(tip.0, tip.1), tip.1), v * h); let id = i as u32; for s in self.solids.iter_mut() { if s.item == id { s.top = s.top.min(o.y + 1.0); s.r *= 0.8; } } self.falling.swap_remove(k); } else { k += 1; }
        }
        for &i in &self.burning { let o = &mut self.items[i as usize]; if o.burn < 1.0 { o.burn = (o.burn + dt * 0.016).min(1.0); } }
    }
    /// Is there anything solid between a point and a far-off light? Used to decide whether rock shelters you.
    pub fn lit(&self, g: &Ground, p: V3, d: V3) -> bool {
        let mut t = 0.6; while t < 90.0 { let q = p + d * t; if g.h(q.x, q.z) > q.y { return false; } let mut hit = false; self.each_solid(q.x, q.z, 0.05, |s| if s.r > 0.8 && s.top > q.y { hit = true; }); if hit { return false; } t += 0.45 + t * 0.02; } true
    }

    /// Sort what the camera can see into one list per model and level of detail.
    pub fn view(&self, eye: V3, planes: &[(V3, f32); 5], reach: f32, out: &mut Lists) {
        let q = |v: f32| ((v / G) + GN as f32 / 2.0).max(0.0).min(GN as f32 - 1.0) as usize; out.clear();
        for j in q(eye.z - reach)..=q(eye.z + reach) { for i in q(eye.x - reach)..=q(eye.x + reach) {
            let c = j * GN + i; let (a, b) = (self.start[c] as usize, self.start[c + 1] as usize); if a == b { continue; }
            let cx = (i as f32 + 0.5 - GN as f32 / 2.0) * G; let cz = (j as f32 + 0.5 - GN as f32 / 2.0) * G; let mid = v3(cx, self.items[a].y + 8.0, cz); let rr = G * 0.72 + 34.0; if planes.iter().any(|(n, d)| n.dot(mid) + d < -rr) { continue; }
            for o in &self.items[a..b] {
                let md = &MODEL[o.model as usize]; let p = v3(o.x, o.y + md.h * o.s * 0.45, o.z); let r = md.rad.max(md.h * 0.6) * o.s * 1.15; if planes.iter().any(|(n, d)| n.dot(p) + d < -r) { continue; }
                let dist = hyp(o.x - eye.x, o.z - eye.z); let far = o.state == 9; let l = &md.lod; let q = dist / out.detail;
                if (o.model as usize) < TREES { if far || q > l[2] * 0.90 { out.push(FAR, o, dist); } if !far { if q < l[0] { out.push(o.model as usize * 3, o, dist); } if q > l[0] * 0.90 && q < l[1] { out.push(o.model as usize * 3 + 1, o, dist); } if q > l[1] * 0.90 && q < l[2] { out.push(o.model as usize * 3 + 2, o, dist); } } }
                else { let q = if o.model > 7 { q / (o.s * 0.5).max(1.0) } else { q }; if q < l[0] { out.push(o.model as usize * 3, o, dist); } if q > l[0] * 0.9 && q < l[1] { out.push(o.model as usize * 3 + 1, o, dist); } if q > l[1] * 0.9 && q < l[2] { out.push(o.model as usize * 3 + 2, o, dist); } }
            }
        } }
    }
}

pub const FAR: usize = MODELS * 3;      // the pictures used for distant trees
/// Instance lists, eight numbers each: position, size, turn, tilt, tilt direction, and burn + tint + model.
pub struct Lists { pub v: Vec<Vec<f32>>, pub detail: f32 }
impl Lists {
    pub fn new() -> Lists { Lists { v: (0..=FAR).map(|_| vec![]).collect(), detail: 1.0 } }
    pub fn clear(&mut self) { for l in &mut self.v { l.clear(); } }
    pub fn push(&mut self, k: usize, o: &Item, _d: f32) { let pack = (o.tint * 15.0).floor() + (o.burn * 255.0).floor() * 16.0 + o.model as f32 * 4096.0; self.v[k].extend_from_slice(&[o.x, o.y, o.z, o.s, o.yaw, o.tilt, o.dir, pack]); }
}

pub const COVER: f32 = 16.0;            // side of a square of ground cover
pub const COVER_N: usize = 30;
/// Low plants for one square. Each is x, z, turn, and kind + size.
pub fn cover(g: &Ground, bx: i32, bz: i32, out: &mut Vec<f32>) {
    out.clear(); let st = COVER / COVER_N as f32;
    for j in 0..COVER_N as i32 { for i in 0..COVER_N as i32 {
        let (gi, gj) = (bx * COVER_N as i32 + i, bz * COVER_N as i32 + j); let h = |s: u32| hash2(gi, gj, 900 + s); let x = (bx as f32) * COVER + (i as f32 + h(0)) * st; let z = (bz as f32) * COVER + (j as f32 + h(1)) * st;
        if x.abs() > SIZE / 2.0 - 2.0 || z.abs() > SIZE / 2.0 - 2.0 { continue; } let y = g.h(x, z); if y < WATER - 0.25 { continue; }
        let f = forest(x, z); let t = trail(x, z); let camp = hyp(x - CAMP.0, z - CAMP.1); let ter = terrace(x, z); let wet = smooth(1.6, 0.2, y - WATER); let patch = fbm(x * 0.07, z * 0.07, 2, 61); let p2 = fbm(x * 0.033 + 9.0, z * 0.033, 2, 62);
        let mut d = lerp(lerp(0.50, 0.95, smooth(0.35, 0.6, patch)), lerp(0.30, 0.8, smooth(0.4, 0.62, patch)), f); d *= smooth(0.9, 2.6, t + (h(2) - 0.5) * 1.2) * smooth(3.5, 9.0, camp) * lerp(0.14, 1.0, smooth(28.0, 60.0, ter)) * smooth(0.72, 0.86, g.normal(x, z).y); for c in CELLS { d *= smooth(2.0, 6.0, hyp(x - c.0, z - c.1)); } if y < WATER + 0.05 { d *= 0.4; }
        if h(3) > d { continue; } let k = h(4);
        let kind = if wet > 0.45 { if k < 0.8 { 4 } else { 3 } } else if f > 0.3 { if k < 0.42 { 0 } else if k < 0.66 { 1 } else if k < 0.80 { 2 } else if k < 0.92 { 3 } else { 5 } } else { let fern = smooth(0.42, 0.62, p2); if k < 0.20 + 0.45 * fern { 1 } else if k < 0.26 + 0.52 * fern { 0 } else if k < 0.78 { 5 } else { 4 } };
        let s = lerp(0.55, 1.15, h(5)) * (if f > 0.3 { 1.0 } else { lerp(0.62, 0.95, patch) }) * smooth(0.3, 3.2, t).max(0.45); out.extend_from_slice(&[x, z, h(6) * 6.283, kind as f32 + s * 0.5]);
    } }
}
