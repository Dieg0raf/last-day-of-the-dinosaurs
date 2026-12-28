//! Everything that stands still until something knocks it over: trees, bushes, rocks, logs and ground cover.
use crate::math::*;
use crate::terrain::*;
use std::f32::consts::PI;

/// Model numbers shared with the renderer.
pub const TREES: usize = 6;
pub const MODELS: usize = 39;
/// Great rocks, the old tree, plants with long fronds, and dead trees. The renderer has the same order, see `NEW` in js/render.js.
pub const CLIFF: usize = 23; pub const STACK: usize = 25; pub const FACE: usize = 26; pub const HOOD: usize = 27; pub const ARCHM: usize = 29; pub const SPIREM: usize = 30; pub const DEN: usize = 31; pub const OLD: usize = 32; pub const TFERN: usize = 33; pub const CYCAD: usize = 34; pub const FBED: usize = 35; pub const REEDS: usize = 36; pub const SNAG: usize = 37;
/// Things no falling rock can remove, and things that can catch fire.
pub fn lasting(m: usize) -> bool { m == 8 || (CLIFF..=OLD).contains(&m) }
fn burns(m: u8) -> bool { m < 8 || m == 14 || m == 16 || m as usize > OLD }
pub struct Model { pub rad: f32, pub h: f32, pub trunk: f32, pub lod: [f32; 3] }
const fn m(rad: f32, h: f32, trunk: f32, a: f32, b: f32, c: f32) -> Model { Model { rad, h, trunk, lod: [a, b, c] } }
/// Bounding radius, height, trunk radius, and the distances at which each version hands over to the next.
pub static MODEL: [Model; MODELS] = [
    m(13.5, 19.3, 0.95, 34.0, 80.0, 150.0), m(6.5, 22.3, 0.30, 26.0, 66.0, 130.0), m(6.5, 18.9, 0.28, 26.0, 66.0, 130.0), m(7.0, 13.4, 0.80, 26.0, 62.0, 125.0), m(8.5, 9.8, 0.75, 26.0, 62.0, 125.0), m(8.0, 12.8, 0.32, 26.0, 62.0, 125.0),
    m(1.9, 3.6, 0.10, 14.0, 34.0, 132.0), m(1.4, 2.1, 0.0, 14.0, 34.0, 132.0),
    m(3.2, 3.5, 1.9, 40.0, 120.0, 700.0), m(1.9, 2.3, 1.1, 34.0, 100.0, 600.0), m(1.2, 0.95, 0.65, 24.0, 70.0, 320.0), m(1.8, 0.8, 1.1, 24.0, 70.0, 320.0), m(1.8, 1.0, 0.95, 24.0, 70.0, 320.0), m(1.8, 0.7, 1.0, 24.0, 70.0, 320.0),
    m(2.2, 0.7, 0.45, 24.0, 70.0, 220.0), m(1.0, 0.45, 0.45, 20.0, 60.0, 160.0), m(2.4, 1.5, 0.8, 26.0, 70.0, 240.0),
    m(1.0, 0.8, 0.0, 13.0, 0.0, 0.0), m(0.9, 0.6, 0.0, 13.0, 0.0, 0.0), m(0.8, 0.5, 0.0, 13.0, 0.0, 0.0), m(0.7, 0.6, 0.0, 13.0, 0.0, 0.0), m(0.6, 0.8, 0.0, 13.0, 0.0, 0.0), m(0.4, 0.7, 0.0, 13.0, 0.0, 0.0),
    m(10.5, 10.1, 0.0, 60.0, 190.0, 2600.0), m(10.5, 8.7, 0.0, 60.0, 190.0, 2600.0), m(10.8, 7.2, 0.0, 60.0, 190.0, 2600.0), m(6.6, 10.5, 0.0, 60.0, 190.0, 2600.0), m(7.6, 12.4, 0.0, 55.0, 160.0, 1800.0), m(7.6, 14.2, 0.0, 55.0, 160.0, 1800.0),
    m(60.0, 65.0, 0.0, 170.0, 460.0, 4000.0), m(36.0, 96.0, 0.0, 170.0, 460.0, 4000.0), m(10.0, 4.8, 0.0, 45.0, 130.0, 1100.0), m(31.0, 56.0, 3.0, 95.0, 260.0, 2600.0),
    m(3.1, 4.6, 0.16, 22.0, 70.0, 330.0), m(1.9, 1.9, 0.28, 18.0, 55.0, 260.0), m(1.7, 1.2, 0.0, 16.0, 45.0, 210.0), m(1.6, 1.9, 0.0, 16.0, 45.0, 230.0), m(11.0, 18.0, 0.55, 30.0, 90.0, 900.0), m(7.0, 12.0, 0.42, 30.0, 90.0, 900.0),
];
#[derive(Clone, Copy, Default)]
pub struct Item { pub x: f32, pub y: f32, pub z: f32, pub s: f32, pub yaw: f32, pub tilt: f32, pub dir: f32, pub burn: f32, pub tint: f32, pub vel: f32, pub model: u8, pub state: u8, pub heat: f32 }
#[derive(Clone, Copy)]
pub struct Solid { pub x: f32, pub z: f32, pub r: f32, pub top: f32, pub item: u32 }
/// Something overhead: an oval of rock you can pass under if you are low enough.
#[derive(Clone, Copy)]
pub struct Roof { pub x: f32, pub z: f32, pub rx: f32, pub rz: f32, pub yaw: f32, pub under: f32, pub top: f32 }

const G: f32 = 32.0;                    // side of a sorting square
const GN: usize = 200;                  // squares each way, 6.4 km
pub struct Plants { pub items: Vec<Item>, start: Vec<u32>, pub solids: Vec<Solid>, sstart: Vec<u32>, big: Vec<u32>, pub roofs: Vec<Roof>, pub drop_tree: usize, pub gear: Vec<Solid>, pub loose: Vec<Solid>, pub falling: Vec<u32>, pub burning: Vec<u32> }
const SG: f32 = 12.0; const SN: usize = 128;
fn cell(x: f32, z: f32) -> usize { let f = |v: f32| ((v / G) + GN as f32 / 2.0).max(0.0).min(GN as f32 - 1.0) as usize; f(z) * GN + f(x) }
fn scell(x: f32, z: f32) -> usize { let f = |v: f32| ((v + SIZE / 2.0) / SG).max(0.0).min(SN as f32 - 1.0) as usize; f(z) * SN + f(x) }

/// Nothing you can walk into is wider than this; bigger shapes are ringed with several.
const BIGGEST: f32 = 4.5;
/// The owner of a solid that is no plant or rock.
pub const NOBODY: u32 = u32::MAX;
fn disc(so: &mut Vec<Solid>, x: f32, z: f32, r: f32, top: f32, item: u32) { if r <= BIGGEST { so.push(Solid { x, z, r, top, item }); return; } let e = r - BIGGEST; let n = (e * 2.0 * PI / 5.4).ceil().max(3.0) as i32; for i in 0..n { let a = i as f32 / n as f32 * 2.0 * PI; so.push(Solid { x: x + a.sin() * e, z: z + a.cos() * e, r: BIGGEST, top, item }); } if e > BIGGEST { disc(so, x, z, e - BIGGEST * 0.5, top, item); } }
/// The solid parts of each great rock, in its own space: x, z, radius, top.
fn shape(m: usize) -> &'static [(f32, f32, f32, f32)] { match m {
    23 | 24 => &[(-6.6, -0.2, 2.9, 9.0), (-2.2, -0.2, 3.0, 9.0), (2.2, -0.2, 3.0, 9.0), (6.6, -0.2, 2.9, 9.0)], 25 => &[(-7.4, 0.0, 2.3, 5.0), (-3.6, 0.0, 2.7, 6.4), (0.4, 0.0, 2.7, 6.4), (4.4, 0.0, 2.7, 6.0), (7.8, 0.0, 2.0, 4.5)], 26 => &[(-2.8, -0.3, 2.1, 9.6), (0.6, -0.3, 2.2, 9.8), (3.2, -0.3, 1.9, 9.0)],
    27 => &[(-2.6, 0.4, 1.9, 11.0), (2.2, -0.9, 1.7, 8.0), (0.6, 2.9, 1.5, 5.0)], 28 => &[(0.0, 0.0, 2.4, 13.0), (4.1, 0.8, 1.6, 6.0)], 29 => &[(-45.0, 1.0, 13.5, 30.0), (43.0, 0.5, 10.0, 24.0), (-47.0, 0.0, 9.0, 40.0)], 30 => &[(0.0, 0.0, 22.0, 60.0), (-16.0, 8.0, 8.5, 40.0), (15.0, -10.0, 8.0, 50.0), (10.0, 15.0, 7.0, 26.0)],
    31 => &[(-3.2, 4.8, 2.45, 3.0), (3.3, 4.8, 2.45, 3.0), (0.1, 5.5, 2.6, 3.0), (-5.9, 3.9, 1.85, 2.6), (5.9, 3.9, 1.85, 2.6), (-3.2, -4.8, 2.45, 3.0), (3.3, -4.8, 2.45, 3.0), (0.1, -5.5, 2.6, 3.0), (-5.9, -3.9, 1.85, 2.6), (5.9, -3.9, 1.85, 2.6)], _ => &[] } }

impl Plants {
    pub fn new(g: &mut Ground) -> Plants {
        let mut v: Vec<Item> = vec![]; let mut r = Rng(4242); let half = SIZE / 2.0 - 4.0;
        // trees, in groves: mostly young ones, some grown, a few giants. Each part of the forest has its own leading kinds.
        let step = 6.0; let n = (2.0 * half / step) as i32;
        for j in 0..n { for i in 0..n {
            let x = -half + (i as f32 + r.f()) * step; let z = -half + (j as f32 + r.f()) * step; let f = forest(x, z); let u = r.f(); let (kd, sc, tint) = (r.f(), r.f(), r.f()); if u > f * 0.33 * grove(x, z) { continue; }
            let nr = g.normal(x, z); let y = g.h(x, z); if nr.y < 0.80 || y < WATER + 0.5 { continue; }
            let part = fbm(x * 0.0078, z * 0.0078, 2, 51); let high = smooth(26.0, 60.0, y) * 0.45 + (part - 0.5) * 2.2; let open = f < 0.16;
            let k = if open { if kd < 0.5 { 0 } else { 4 } } else if kd < 0.30 + high { if part + (kd * 37.0 % 1.0 - 0.5) * 0.25 < 0.55 { 1 } else { 2 } } else { let q = (kd * 91.0) % 1.0; let lead = noise(x * 0.013, z * 0.013, 52); if q < 0.45 { if lead < 0.36 { 5 } else if lead < 0.6 { 3 } else { 0 } } else if q < 0.62 { 0 } else if q < 0.76 { 3 } else if q < 0.88 { 4 } else { 5 } };
            if k == 0 && v.iter().rev().take(260).any(|o| o.model == 0 && hyp(o.x - x, o.z - z) < 13.0) { continue; }
            let age = if sc < 0.45 { lerp(0.42, 0.85, sc / 0.45) } else if sc < 0.93 { lerp(0.85, 1.3, (sc - 0.45) / 0.48) } else { lerp(1.35, if k == 1 || k == 2 { 1.85 } else { 1.5 }, (sc - 0.93) / 0.07) };
            v.push(Item { x, y: y - 0.12, z, s: age, yaw: r.f() * 2.0 * PI, tint: clamp(tint * 0.6 + part * 0.9 - 0.25, 0.0, 1.0), tilt: r.f() * r.f() * 0.11, dir: r.f() * 6.28, model: k as u8, ..Default::default() });
        } }
        // a few grand trees that frame the first view, and dead ones where it is dry
        for (x, z, k, s) in [(-64.0, 408.0, 0, 1.15), (16.0, 448.0, 3, 1.1), (-118.0, 326.0, 0, 1.05), (112.0, 292.0, 4, 1.25), (-196.0, 196.0, 0, 1.1), (-52.0, 18.0, 0, 1.15), (212.0, 108.0, 4, 1.2), (-88.0, 46.0, 4, 1.1), (-262.0, 96.0, 0, 1.2), (DROP_TREE.0, DROP_TREE.1, 2, 0.90)] { v.push(Item { x, y: g.h(x, z) - 0.15, z, s, yaw: x, model: k, tint: 0.5, ..Default::default() }); }
        for (x, z, k, s, a) in [(44.0, -196.0, 0, 0.9, 1.0), (112.0, -152.0, 1, 1.1, 4.0), (30.0, -112.0, 1, 0.8, 2.0), (-134.0, -178.0, 0, 0.75, 5.0), (-92.0, -232.0, 1, 1.0, 0.5), (206.0, -300.0, 0, 0.8, 3.0), (146.0, -334.0, 1, 1.1, 2.6), (128.0, 66.0, 1, 0.95, 1.2), (244.0, 22.0, 0, 0.85, 0.2), (-66.0, -444.0, 1, 1.1, 4.4), (74.0, -520.0, 0, 0.8, 2.2), (-172.0, 100.0, 1, 0.9, 3.3)] { v.push(Item { x, y: g.h(x, z) - 0.2, z, s, yaw: a, model: (SNAG + k) as u8, tint: 0.4, ..Default::default() }); }
        // understorey in thickets, and dead wood where trees have come down
        let step = 3.7; let n = (2.0 * half / step) as i32;
        for j in 0..n { for i in 0..n {
            let x = -half + (i as f32 + r.f()) * step; let z = -half + (j as f32 + r.f()) * step; let (u, kd, sc) = (r.f(), r.f(), r.f()); if u > 0.62 { continue; } let f = forest(x, z); let ter = terrace(x, z);
            if trail(x, z) < 2.6 || paths(x, z) < 1.6 || hyp(x - CAMP.0, z - CAMP.1) < 21.0 || ter < 34.0 || worn(x, z) > 0.25 { continue; }
            let y = g.h(x, z); if y < WATER + 0.12 { continue; } let gv = grove(x + 40.0, z); let edge = smooth(0.0, 0.10, f) * smooth(0.55, 0.20, f); let rise = y - WATER; let bank = smooth(2.4, 0.5, rise); let thick = smooth(0.50, 0.66, fbm(x * 0.024 + 4.0, z * 0.024, 2, 88));
            let base = Item { x, y, z, yaw: r.f() * 6.283, tint: r.f(), ..Default::default() }; let nr = g.normal(x, z); if nr.y < 0.76 { continue; }
            if bank > 0.3 { if u < 0.20 * gv * bank { v.push(Item { y: y - 0.05, s: lerp(0.7, 1.35, sc), model: REEDS as u8, ..base }); } else if u > 0.592 && kd < 0.5 { v.push(Item { y: y - 0.05, s: lerp(0.7, 1.2, sc), model: CYCAD as u8, ..base }); } continue; }
            let p = gv * (f * 0.24 + edge * 0.16) + thick * (1.0 - f) * 0.15; if u > p { continue; }
            // open ground: low rosettes and fern beds. Forest: tree ferns in the hollows, saplings, shrubs.
            let k = if f < 0.12 { if kd < 0.34 { CYCAD } else if kd < 0.70 { FBED } else if kd < 0.93 { 7 } else { 6 } } else if kd < 0.20 { TFERN } else if kd < 0.44 { FBED } else if kd < 0.62 { 7 } else if kd < 0.80 { 6 } else if kd < 0.90 { CYCAD } else if kd < 0.945 { 14 } else if kd < 0.965 { 15 } else if kd < 0.985 { 16 } else { TFERN };
            let sz = match k { TFERN => lerp(0.55, 1.35, sc * sc), CYCAD => lerp(0.5, 1.5, sc * sc), 14 => lerp(0.8, 2.6, sc * sc), 15 | 16 => lerp(0.9, 1.9, sc), _ => lerp(0.6, 1.4, sc) };
            let lie = k == 14 || k == 16; v.push(Item { y: y - 0.05, s: sz, model: k as u8, tilt: if lie { nr.y.min(1.0).acos() } else { r.f() * 0.06 }, dir: if lie { f32::atan2(nr.x, nr.z) } else { base.yaw }, ..base });
        } }
        Plants::rocks(g, &mut v, &mut r);
        // sort into squares
        v.sort_by_key(|o| cell(o.x, o.z)); let mut start = vec![0u32; GN * GN + 1]; for o in &v { start[cell(o.x, o.z) + 1] += 1; } for i in 0..GN * GN { start[i + 1] += start[i]; }
        // things you can walk into
        let mut so: Vec<Solid> = vec![];
        for (i, o) in v.iter().enumerate() { if o.state == 9 { continue; } let t = MODEL[o.model as usize].trunk * o.s; let top = o.y + MODEL[o.model as usize].h * o.s; let item = i as u32; match o.model {
            7 => {}, 6 => {}, 8 => { let (s, c) = o.yaw.sin_cos(); for k in [-2.4f32, -0.9, 0.0] { let (lx, lz) = (0.3 * o.s, k * o.s); so.push(Solid { x: o.x + lx * c + lz * s, z: o.z - lx * s + lz * c, r: 1.75 * o.s, top, item }); } }
            14 => { let (s, c) = o.yaw.sin_cos(); for k in [-1.4f32, -0.5, 0.4, 1.3] { so.push(Solid { x: o.x + k * o.s * c, z: o.z - k * o.s * s, r: 0.42 * o.s, top: o.y + 0.8 * o.s, item }); } }
            k if (CLIFF as u8..=DEN as u8).contains(&k) => for (lx, lz, lr, lt) in shape(k as usize) { let (s, c) = o.yaw.sin_cos(); disc(&mut so, o.x + (lx * c + lz * s) * o.s, o.z + (lz * c - lx * s) * o.s, lr * o.s, o.y + lt * o.s, item); },
            32 => disc(&mut so, o.x, o.z, 4.6 * o.s, top, item),
            35 | 36 => {}
            _ => so.push(Solid { x: o.x, z: o.z, r: t, top, item }) } }
        so.sort_by_key(|o| scell(o.x, o.z)); let mut ss = vec![0u32; SN * SN + 1]; for o in &so { ss[scell(o.x, o.z) + 1] += 1; } for i in 0..SN * SN { ss[i + 1] += ss[i]; }
        for o in &v { if o.state == 9 { continue; } let k = o.model as usize; if k < TREES { g.brush(o.x, o.z, MODEL[k].rad * o.s * 1.05, 0, [0.62, 0.42, 0.46, 0.60, 0.5, 0.42][k], false); } else if k == 6 || k == 7 { g.brush(o.x, o.z, 1.8, 0, 0.22, false); } else if k == 8 { g.brush(o.x, o.z, 5.0 * o.s * 0.8, 0, 0.3, false); } }
        drop(Vec::<u8>::with_capacity(12 << 20));     // claim some room now: if the memory has to grow later, the page's views of it go stale in the middle of a frame
        let big = v.iter().enumerate().filter(|(_, o)| MODEL[o.model as usize].rad > 25.0).map(|(i, _)| i as u32).collect();
        let drop_tree = v.iter().position(|o| o.model == 2 && o.x == DROP_TREE.0 && o.z == DROP_TREE.1).unwrap_or(0);
        let roofs = v.iter().filter(|o| o.model as usize == DEN).map(|o| Roof { x: o.x, z: o.z, rx: 8.1 * o.s, rz: 6.3 * o.s, yaw: o.yaw, under: o.y + 1.80 * o.s, top: o.y + 4.0 * o.s }).collect();
        Plants { items: v, start, solids: so, sstart: ss, big, roofs, drop_tree, gear: vec![], loose: vec![], falling: vec![], burning: vec![] }
    }
    /// Make what people left lying about solid too: tents, crates, machines. Called once, after they have been put down.
    pub fn settle(&mut self) {
        self.solids.retain(|s| s.item != NOBODY); self.solids.extend_from_slice(&self.gear); self.solids.sort_by_key(|o| scell(o.x, o.z)); self.sstart = vec![0; SN * SN + 1]; for o in &self.solids { self.sstart[scell(o.x, o.z) + 1] += 1; } for i in 0..SN * SN { self.sstart[i + 1] += self.sstart[i]; }
    }
    /// Rock where the land is steep or broken: the cliff, outcrops built into slopes, towers of soft stone, and fallen blocks below them.
    fn rocks(g: &Ground, v: &mut Vec<Item>, r: &mut Rng) {
        let low = |x: f32, z: f32, q: f32| { let mut m = g.h(x, z); for i in 0..8 { let a = i as f32 * PI / 4.0; m = m.min(g.h(x + a.sin() * q, z + a.cos() * q)); } m };
        let mut one = |x: f32, y: f32, z: f32, s: f32, yaw: f32, tilt: f32, dir: f32, model: usize| v.push(Item { x, y, z, s, yaw, tilt, dir, model: model as u8, tint: (x * 0.37 + z * 0.61).fract().abs(), ..Default::default() });
        // the six rock walls that shade the gate terrace from the north
        for (i, &(x, z, s)) in SHELTERS.iter().enumerate() { let a = i as f32 * 1.9; let mut rock = |x: f32, z: f32, s: f32, yaw: f32, model: usize, sink: f32, tilt: f32| one(x, g.h(x, z) - sink * s, z, s, yaw, tilt, yaw * 2.3, model); rock(x, z, s * 1.95, a, 10, 0.13, 0.06); rock(x - 2.3 * s, z - 0.5 * s, s * 1.35, a + 2.0, 10, 0.16, 0.1); rock(x + 2.2 * s, z + 0.1 * s, s * 1.2, a + 4.1, 12, 0.18, 0.05); rock(x + 0.8 * s, z - 1.4 * s, s * 1.1, a + 1.0, 11, 0.1, 0.12); }
        // the cliff: scanned faces set into the two steps of the land, turned the way it runs
        for tier in 0..2 { let mut z = -350.0f32; let mut i = tier; while z < 500.0 {
            let (x, k) = cliff(z); let s = if tier == 0 { r.r(2.45, 3.0) } else { r.r(1.9, 2.4) } * (0.62 + 0.38 * k); let kind = [CLIFF, FACE, CLIFF + 1, CLIFF, STACK, CLIFF + 1, FACE][i % 7]; let wide = [18.4, 19.0, 20.0, 9.6][if kind == FACE { 3 } else { kind - CLIFF }] * s; let gap = (z - FALLS).abs();
            if k > 0.25 && gap > 6.0 + wide * 0.34 { let (x1, x2) = (cliff(z - 7.0).0, cliff(z + 7.0).0); let yaw = f32::atan2(-14.0, x2 - x1) + r.r(-0.10, 0.10); let run = hyp(14.0, x2 - x1); let (ux, uz) = (14.0 / run, (x1 - x2) / run); let (off, deep) = if tier == 0 { (0.0, 3.6 * s - 4.6) } else { (16.0, 3.0 * s) }; let foot = if tier == 0 { g.h(x - 1.5, z) } else { g.h(x + 14.0, z) }; let big = if kind == STACK { 1.25 } else { 1.0 }; one(x + off + ux * deep, foot - 1.6 * s, z + uz * deep, s * big, yaw, 0.0, 0.0, kind); }
            z += wide * 0.74 / hyp(1.0, (cliff(z + 7.0).0 - cliff(z - 7.0).0) / 14.0); i += 1; } }
        // both sides of the waterfall, turned towards it, and the wet blocks it lands among
        { let (x, _) = cliff(FALLS); for (dx, dz, s, yaw, k) in [(6.0, -15.5, 2.9, -1.05, FACE), (6.0, 15.5, 2.8, -2.1, CLIFF + 1), (23.0, -13.0, 2.0, -1.2, FACE), (23.0, 13.5, 2.1, -1.9, FACE)] { one(x + dx, if dx < 10.0 { 8.0 } else { g.h(x + 13.0, FALLS + dz) - 3.0 }, FALLS + dz, s, yaw, 0.0, 0.0, k); } for i in 0..13 { let a = i as f32 * 0.7; let (px, pz) = (x - 7.0 - 9.0 * (a * 1.7).sin().abs(), FALLS + (i as f32 - 6.0) * 2.5); one(px, WATER - 1.3, pz, r.r(0.9, 2.3), a * 3.0, 0.2, a, 10 + i % 4); } }
        // outcrops: half buried, facing down the slope
        for &(x, z, s, k) in &[(206.0, -352.0, 1.7, FACE), (236.0, -344.0, 1.5, STACK), (184.0, -350.0, 1.5, CLIFF), (268.0, -344.0, 1.6, CLIFF + 1), (222.0, -322.0, 0.9, STACK), (142.0, -340.0, 1.3, FACE), (120.0, -330.0, 1.0, STACK), (-372.0, 120.0, 1.8, CLIFF), (-388.0, 20.0, 1.7, FACE), (-360.0, 206.0, 1.5, STACK), (-346.0, -90.0, 1.5, CLIFF + 1), (-168.0, -262.0, 1.0, STACK), (-190.0, -330.0, 1.3, CLIFF), (-30.0, -330.0, 0.9, FACE), (44.0, -340.0, 1.1, STACK), (116.0, -210.0, 1.1, CLIFF + 1), (22.0, -168.0, 0.9, STACK), (-6.0, 398.0, 0.9, STACK), (-62.0, 396.0, 1.0, CLIFF + 1), (-26.0, 392.0, 0.8, FACE), (30.0, 402.0, 0.9, CLIFF)] {
            let n = g.normal(x, z); let yaw = f32::atan2(n.x, n.z); let (ux, uz) = (yaw.sin(), yaw.cos());
            if g.h(x - ux * 9.0 * s, z - uz * 9.0 * s) - g.h(x, z) > 5.0 * s { one(x - n.x * 1.5, low(x, z, 5.0 * s) - 1.0 * s, z - n.z * 1.5, s, yaw, 0.0, 0.0, k); }   // a scan is a sheet: only where a hill covers its back
            else { for (a, d, q, m, sink) in [(0.0f32, 0.0f32, 1.9f32, 10usize, 0.24f32), (1.7, 2.5, 1.45, 11, 0.10), (3.9, 2.7, 1.25, 10, 0.26), (5.2, 3.6, 0.9, 12, 0.2), (2.8, 4.6, 0.75, 10, 0.2)] { let (px, pz) = (x + (yaw + a).sin() * d * s, z + (yaw + a).cos() * d * s); one(px, g.h(px, pz) - sink * q * s, pz, q * s, a * 2.3 + x, 0.10, a, m); } } for i in 0..5 { let a = yaw + r.r(-0.9, 0.9); let d = s * r.r(5.0, 12.0); let (px, pz) = (x + a.sin() * d, z + a.cos() * d); let q = r.r(0.4, 1.5) * s.min(1.3); if g.h(px, pz) > WATER { one(px, g.h(px, pz) - 0.3 * q, pz, q, a * 5.0, 0.25, a, 10 + i % 4); } } }
        // soft stone towers along the dry wash, around the bones and at the foot of the spire
        for &(x, z, s, a, k) in &[(20.0, -122.0, 0.9, 0.4, 0), (56.0, -115.0, 0.8, 2.0, 1), (112.0, -188.0, 1.35, 1.1, 0), (104.0, -204.0, 1.1, 3.6, 1), (122.0, -168.0, 0.85, 5.0, 0), (42.0, -186.0, 1.0, 4.0, 1), (218.0, -398.0, 1.5, 0.9, 0), (232.0, -418.0, 1.3, 2.4, 1), (284.0, -398.0, 1.7, 4.2, 0), (214.0, -372.0, 1.1, 5.4, 1), (270.0, -356.0, 1.2, 0.1, 1), (296.0, -372.0, 1.2, 1.9, 0)] { one(x, low(x, z, 4.0 * s) - 0.2, z, s, a, 0.0, 0.0, HOOD + k); }
        one(ARCH.0, low(ARCH.0 - 44.0, ARCH.1, 9.0).min(low(ARCH.0 + 41.0, ARCH.1, 7.0)) - 0.6, ARCH.1, 1.0, 0.0, 0.0, 0.0, ARCHM); one(SPIRE.0, low(SPIRE.0, SPIRE.1, 20.0) - 0.5, SPIRE.1, 1.0, 0.6, 0.0, 0.0, SPIREM);
        one(CELLS[2].0, g.h(CELLS[2].0, CELLS[2].1) - 0.03, CELLS[2].1, 1.0, 0.3, 0.0, 0.0, DEN); one(OLD_TREE.0, g.h(OLD_TREE.0, OLD_TREE.1) - 0.5, OLD_TREE.1, 1.0, 0.7, 0.0, 0.0, OLD);
        // a log jam on the south side of the river, where the current drops what it carries
        for &(x, z, y, s, yaw, m) in &[(64.0, 21.0, -0.35, 2.5, 0.5, 14), (60.0, 15.5, -0.45, 2.7, 1.1, 14), (67.0, 11.5, -0.55, 2.4, 0.2, 14), (57.5, 20.0, 0.25, 2.2, 2.0, 14), (61.5, 9.0, -0.60, 2.6, 0.75, 14), (63.0, 17.0, 0.55, 2.1, -0.35, 14), (58.0, 11.5, 0.05, 2.0, 1.7, 14), (68.5, 23.5, 0.15, 2.3, 1.25, 14), (55.0, 24.5, 0.3, 1.9, 0.6, 14)] { one(x, WATER + y, z, s, yaw, 0.10, yaw * 3.0, m); }
        one(70.0, WATER - 0.5, 24.0, 0.62, 1.0, 1.36, -2.0, SNAG); one(52.0, WATER - 0.4, 26.0, 0.7, 2.0, 1.30, 2.35, SNAG + 1); one(66.0, WATER - 1.2, 14.0, 0.55, 3.0, 0.9, -1.2, SNAG + 1);
        // loose stones: under the cliff, on steep ground and on gravel, in trains, never evenly
        let half = SIZE / 2.0 - 4.0; let step = 4.6; let n = (2.0 * half / step) as i32; for j in 0..n { for i in 0..n {
            let x = -half + (i as f32 + r.f()) * step; let z = -half + (j as f32 + r.f()) * step; let (u, kd, sc) = (r.f(), r.f(), r.f()); if u > 0.42 { continue; } let (cx, ck) = cliff(z); let d = cx - x; let scree = ck * smooth(46.0, 8.0, d) * smooth(-2.0, 3.0, d); let ridge = smooth(60.0, 14.0, hyp((x - 222.0) * 0.4, z + 344.0)); let ter = terrace(x, z); let rim = smooth(95.0, 62.0, ter) * smooth(38.0, 52.0, ter); let train = smooth(0.60, 0.74, fbm(x * 0.05, z * 0.05, 2, 71));
            let p = scree * 0.42 + train * (ridge * 0.5 + rim * 0.4 + 0.035) + smooth(24.0, 5.0, wash(x, z)) * train * 0.35; if u > p || trail(x, z) < 2.6 || paths(x, z) < 1.8 || ter < 34.0 || hyp(x - CAMP.0, z - CAMP.1) < 20.0 || CELLS.iter().any(|c| hyp(x - c.0, z - c.1) < 13.0) || hyp(x - DROP.0, z - DROP.1) < 12.0 { continue; }
            let y = g.h(x, z); if y < WATER - 0.5 { continue; } let nr = g.normal(x, z); if nr.y < 0.6 { continue; } let s = lerp(0.35, 1.5, sc * sc * sc) * (1.0 + scree * 1.5 * sc + ridge * 0.7); one(x, y - 0.27 * s, z, s, kd * 40.0, nr.y.min(1.0).acos() * 0.8, f32::atan2(nr.x, nr.z), 10 + (kd * 3.999) as usize);
        } }
    }
    pub fn each_solid(&self, x: f32, z: f32, r: f32, mut f: impl FnMut(&Solid)) {
        let q = |v: f32| ((v + SIZE / 2.0) / SG).max(0.0).min(SN as f32 - 1.0) as usize;
        for j in q(z - r - BIGGEST)..=q(z + r + BIGGEST) { for i in q(x - r - BIGGEST)..=q(x + r + BIGGEST) { let c = j * SN + i; for s in &self.solids[self.sstart[c] as usize..self.sstart[c + 1] as usize] { if s.r > 0.0 && hyp(s.x - x, s.z - z) < r + s.r { f(s); } } } }
        for s in &self.loose { if hyp(s.x - x, s.z - z) < r + s.r { f(s); } }      // boulders that came down and stayed whole
    }
    pub fn near(&self, x: f32, z: f32, r: f32, mut f: impl FnMut(usize, &Item)) {
        let q = |v: f32| ((v / G) + GN as f32 / 2.0).max(0.0).min(GN as f32 - 1.0) as usize;
        for j in q(z - r)..=q(z + r) { for i in q(x - r)..=q(x + r) { let c = j * GN + i; for k in self.start[c] as usize..self.start[c + 1] as usize { let o = &self.items[k]; if hyp(o.x - x, o.z - z) < r { f(k, o); } } } }
    }
    /// Push a tree over. `dir` is the way it falls, `kick` its starting spin.
    pub fn topple(&mut self, i: usize, dir: f32, kick: f32) { let o = &mut self.items[i]; if o.model as usize >= TREES || o.state != 0 { return; } o.state = 1; o.dir = dir; o.vel = kick; o.tilt = o.tilt.max(0.02); self.falling.push(i as u32); }
    pub fn ignite(&mut self, i: usize, heat: f32) -> bool { let o = &mut self.items[i]; if !burns(o.model) || o.state == 9 { return false; } o.heat += heat; if o.heat > 1.0 && o.burn == 0.0 { o.burn = 0.004; self.burning.push(i as u32); return true; } false }
    /// Skip ahead: what the fires would have done between two moments, in seconds after the impact.
    pub fn elapse(&mut self, g: &Ground, from: f32, to: f32, c: (f32, f32)) {
        for i in 0..self.items.len() { let o = &mut self.items[i]; if o.state == 9 { continue; } if o.burn > 0.0 { o.burn = (o.burn + (to - from).max(0.0) * 0.016).min(1.0); continue; }
            if from > 30.0 || to < 12.0 || !burns(o.model) || hyp(o.x - c.0, o.z - c.1) > 420.0 { continue; }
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
    pub fn roof(&self, x: f32, z: f32) -> Option<&Roof> { self.roofs.iter().find(|r| { let (dx, dz) = (x - r.x, z - r.z); if dx.abs() > 14.0 || dz.abs() > 14.0 { return false; } let (s, c) = r.yaw.sin_cos(); let (a, b) = ((dx * c - dz * s) / r.rx, (dx * s + dz * c) / r.rz); a * a + b * b < 1.0 }) }
    pub fn lit(&self, g: &Ground, p: V3, d: V3) -> bool {
        let mut t = 0.6; while t < 90.0 { let q = p + d * t; if g.h(q.x, q.z) > q.y { return false; } if self.roof(q.x, q.z).map_or(false, |r| q.y > r.under && q.y < r.top) { return false; } let mut hit = false; self.each_solid(q.x, q.z, 0.05, |s| if s.r > 0.8 && s.top > q.y { hit = true; }); if hit { return false; } t += 0.45 + t * 0.02; } true
    }

    /// Sort what the camera can see into one list per model and level of detail.
    pub fn view(&self, eye: V3, planes: &[(V3, f32); 5], reach: f32, out: &mut Lists) {
        let q = |v: f32| ((v / G) + GN as f32 / 2.0).max(0.0).min(GN as f32 - 1.0) as usize; out.clear();
        for j in q(eye.z - reach)..=q(eye.z + reach) { for i in q(eye.x - reach)..=q(eye.x + reach) {
            let c = j * GN + i; let (a, b) = (self.start[c] as usize, self.start[c + 1] as usize); if a == b { continue; }
            let cx = (i as f32 + 0.5 - GN as f32 / 2.0) * G; let cz = (j as f32 + 0.5 - GN as f32 / 2.0) * G; let mid = v3(cx, self.items[a].y + 8.0, cz); let rr = G * 0.72 + 34.0; if planes.iter().any(|(n, d)| n.dot(mid) + d < -rr) { continue; }
            for o in &self.items[a..b] {
                let md = &MODEL[o.model as usize]; if md.rad > 25.0 { continue; } let p = v3(o.x, o.y + md.h * o.s * 0.45, o.z); let r = md.rad.max(md.h * 0.6) * o.s * 1.15; if planes.iter().any(|(n, d)| n.dot(p) + d < -r) { continue; }
                let dist = hyp(o.x - eye.x, o.z - eye.z); let far = o.state == 9; let l = &md.lod; let q = dist / out.detail;
                if (o.model as usize) < TREES { if far || q > l[2] * 0.90 { out.push(FAR, o, dist); } if !far { if q < l[0] { out.push(o.model as usize * 3, o, dist); } if q > l[0] * 0.90 && q < l[1] { out.push(o.model as usize * 3 + 1, o, dist); } if q > l[1] * 0.90 && q < l[2] { out.push(o.model as usize * 3 + 2, o, dist); } } }
                else { if (o.model == 6 || o.model == 7) && q > 120.0 && dist < 460.0 { out.push(FAR, o, dist); } let q = if o.model > 7 { q / (o.s * 0.5).max(1.0) } else { q }; if q < l[0] { out.push(o.model as usize * 3, o, dist); } if q > l[0] * 0.9 && q < l[1] { out.push(o.model as usize * 3 + 1, o, dist); } if q > l[1] * 0.9 && q < l[2] { out.push(o.model as usize * 3 + 2, o, dist); } }
            }
        } }
        // the few giants are tested one by one: their squares may be out of sight while they are not
        for &i in &self.big { let o = &self.items[i as usize]; let md = &MODEL[o.model as usize]; let p = v3(o.x, o.y + md.h * 0.45, o.z); let r = md.rad.max(md.h * 0.6) * 1.1; if planes.iter().any(|(n, d)| n.dot(p) + d < -r) { continue; } let dist = hyp(o.x - eye.x, o.z - eye.z); let q = dist / out.detail; let l = &md.lod; let m = o.model as usize * 3; if q < l[0] { out.push(m, o, dist); } if q > l[0] * 0.9 && q < l[1] { out.push(m + 1, o, dist); } if q > l[1] * 0.9 && q < l[2] { out.push(m + 2, o, dist); } }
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
pub fn cover(g: &Ground, bx: i32, bz: i32, out: &mut Vec<f32>) { scatter(g, bx, bz, COVER, COVER_N as i32, 900, out) }
/// The same for a wide square seen from further off: fewer and larger, so the undergrowth does not end at a line.
pub fn cover_wide(g: &Ground, bx: i32, bz: i32, out: &mut Vec<f32>) { scatter(g, bx, bz, COVER * 4.0, COVER_N as i32, 960, out) }
fn scatter(g: &Ground, bx: i32, bz: i32, side: f32, n: i32, salt: u32, out: &mut Vec<f32>) {
    out.clear(); let st = side / n as f32;
    for j in 0..n { for i in 0..n {
        let (gi, gj) = (bx * n + i, bz * n + j); let h = |s: u32| hash2(gi, gj, salt + s); let x = (bx as f32) * side + (i as f32 + h(0)) * st; let z = (bz as f32) * side + (j as f32 + h(1)) * st;
        if x.abs() > SIZE / 2.0 - 2.0 || z.abs() > SIZE / 2.0 - 2.0 { continue; } let y = g.h(x, z); if y < WATER - 0.25 { continue; }
        let f = forest(x, z); let t = trail(x, z); let camp = hyp(x - CAMP.0, z - CAMP.1); let ter = terrace(x, z); let wet = smooth(1.6, 0.2, y - WATER); let patch = fbm(x * 0.07, z * 0.07, 2, 61); let p2 = fbm(x * 0.033 + 9.0, z * 0.033, 2, 62);
        let mut d = lerp(lerp(0.50, 0.95, smooth(0.35, 0.6, patch)), lerp(0.30, 0.8, smooth(0.4, 0.62, patch)), f); d *= smooth(0.9, 2.6, t.min(paths(x, z) * 1.4) + (h(2) - 0.5) * 1.2) * lerp(1.0, 0.16, worn(x, z)) * smooth(9.0, 17.0, camp) * lerp(0.14, 1.0, smooth(28.0, 60.0, ter)) * smooth(0.72, 0.86, g.normal(x, z).y); for c in CELLS { d *= smooth(2.0, 6.0, hyp(x - c.0, z - c.1)); } if y < WATER + 0.05 { d *= 0.4; }
        if h(3) > d { continue; } let k = h(4);
        let kind = if wet > 0.45 { if k < 0.8 { 4 } else { 3 } } else if f > 0.3 { if k < 0.42 { 0 } else if k < 0.66 { 1 } else if k < 0.80 { 2 } else if k < 0.92 { 3 } else { 5 } } else { let fern = smooth(0.42, 0.62, p2); if k < 0.20 + 0.45 * fern { 1 } else if k < 0.26 + 0.52 * fern { 0 } else if k < 0.78 { 5 } else { 4 } };
        let s = lerp(0.55, 1.15, h(5)) * (if f > 0.3 { 1.0 } else { lerp(0.62, 0.95, patch) }) * smooth(0.3, 3.2, t).max(0.45); out.extend_from_slice(&[x, z, h(6) * 6.283, kind as f32 + s * 0.5]);
    } }
}
