//! The land: a river plain in western Belize 66 million years ago, about 475 km south of the impact.
//! x points east, z points south, y is up. Metres.
use crate::math::*;

pub const SIZE: f32 = 1536.0;
pub const N: usize = 2048;
pub const CELL: f32 = SIZE / N as f32;
pub const AN: usize = 1024;            // coarser map: shade under trees, burning, fresh earth, trails
pub const ACELL: f32 = SIZE / AN as f32;
pub const FAR_N: usize = 512;
pub const FAR_SIZE: f32 = 16384.0;
pub const WATER: f32 = 10.0;

pub const CAMP: (f32, f32) = (-30.0, 430.0);
pub const CELLS: [(f32, f32); 3] = [(48.0, 205.0), (-118.0, -205.0), (170.0, -312.0)];
pub const GATE: (f32, f32) = (10.0, -500.0);
pub const MAST: (f32, f32) = (-140.0, -503.0);
/// Rock walls on the terrace. Their north faces take the heat, their south sides are safe.
pub const SHELTERS: [(f32, f32, f32); 6] = [(12.0, -514.0, 2.5), (-24.0, -515.0, 2.0), (-55.0, -513.0, 2.1), (-86.0, -515.0, 1.9), (-114.0, -513.0, 2.1), (-142.0, -516.0, 2.3)];
const TRAIL: [(f32, f32); 17] = [(-30.0, 424.0), (-12.0, 372.0), (18.0, 300.0), (40.0, 222.0), (20.0, 130.0), (-18.0, 40.0), (-24.0, -20.0), (-40.0, -90.0), (-92.0, -150.0), (-104.0, -196.0), (-40.0, -262.0), (60.0, -300.0), (150.0, -300.0), (96.0, -388.0), (38.0, -424.0), (10.0, -452.0), (14.0, -488.0)];
/// The big things you steer by, and the places worth finding.
pub const OLD_TREE: (f32, f32) = (-105.0, 170.0);
pub const DROP: (f32, f32) = (-215.0, 70.0);
pub const DROP_TREE: (f32, f32) = (-208.0, 76.0);      // the thin tree that holds the parachute
pub const FALLS: f32 = -26.0;                   // z of the waterfall; it comes over the east cliff
pub const BONES: (f32, f32) = (78.0, -172.0);
pub const SPIRE: (f32, f32) = (252.0, -384.0);
pub const ARCH: (f32, f32) = (8.0, -446.0);
/// Paths trodden by animals: to water, to shade, from one feeding place to the next.
const PATHS: [&[(f32, f32)]; 9] = [
    &[(-105.0, 176.0), (-62.0, 204.0), (-4.0, 214.0), (44.0, 210.0)], &[(-112.0, 164.0), (-158.0, 128.0), (-206.0, 78.0)], &[(-212.0, 64.0), (-196.0, 20.0), (-172.0, -14.0)],
    &[(48.0, 200.0), (92.0, 152.0), (112.0, 84.0), (100.0, 34.0)], &[(-24.0, -24.0), (14.0, -84.0), (60.0, -140.0), (80.0, -176.0), (116.0, -244.0), (156.0, -300.0)], &[(-112.0, -212.0), (-122.0, -290.0), (-86.0, -388.0), (-60.0, -476.0)],
    &[(112.0, 84.0), (196.0, 66.0), (262.0, 34.0), (296.0, 6.0)], &[(-172.0, 8.0), (-96.0, 34.0), (-18.0, 48.0), (60.0, 52.0), (104.0, 44.0)], &[(150.0, 285.0), (92.0, 262.0), (44.0, 214.0)]];
/// Low swells on the plain: centre, half-widths, height. They hide what lies behind until you are over them.
const SWELLS: [(f32, f32, f32, f32, f32); 7] = [(-105.0, 170.0, 74.0, 60.0, 7.5), (158.0, 122.0, 130.0, 40.0, 7.5), (168.0, 296.0, 96.0, 58.0, 11.0), (-262.0, 214.0, 120.0, 84.0, 13.0), (-196.0, 318.0, 90.0, 60.0, 10.0), (-292.0, 40.0, 70.0, 110.0, 10.0), (30.0, 122.0, 60.0, 30.0, 3.5)];

fn seg(px: f32, pz: f32, a: (f32, f32), b: (f32, f32)) -> f32 { let (dx, dz) = (b.0 - a.0, b.1 - a.1); let t = clamp(((px - a.0) * dx + (pz - a.1) * dz) / (dx * dx + dz * dz), 0.0, 1.0); hyp(px - a.0 - dx * t, pz - a.1 - dz * t) }
pub fn trail(x: f32, z: f32) -> f32 { TRAIL.windows(2).map(|w| seg(x, z, w[0], w[1])).fold(1e9, f32::min) }
/// Exact close to a path; far away it only says "far", which is all anyone asks.
pub fn paths(x: f32, z: f32) -> f32 { let mut m = 99.0f32; for p in PATHS { for w in p.windows(2) { let (a, b) = (w[0], w[1]); if x < a.0.min(b.0) - 9.0 || x > a.0.max(b.0) + 9.0 || z < a.1.min(b.1) - 9.0 || z > a.1.max(b.1) + 9.0 { continue; } m = m.min(seg(x, z, a, b)); } } m }
/// The foot of the east cliff at this z, and how much cliff there is. At both ends it turns away to the east, and only there dies away.
pub fn cliff(z: f32) -> (f32, f32) { let x = 334.0 + 22.0 * (z * 0.0135 + 0.9).sin() + 9.0 * (z * 0.043).sin() + (noise(z * 0.06, 7.0, 91) - 0.5) * 14.0 + 13.0 * (-((z - FALLS) / 17.0).powi(2)).exp() + 250.0 * smooth(225.0, 560.0, z).powf(1.25) + 170.0 * smooth(-190.0, -400.0, z).powf(1.25); (x, smooth(-440.0, -330.0, z) * smooth(620.0, 440.0, z)) }
/// Bare, trampled or dug-up ground, 0 to 1: camp, the sites, resting places, where herds come to drink.
pub fn worn(x: f32, z: f32) -> f32 {
    const W: [(f32, f32, f32, f32); 13] = [(56.0, 201.0, 13.0, 0.95), (-42.0, 437.0, 8.0, 0.95), (-30.0, 428.0, 20.0, 0.95), (48.0, 205.0, 13.0, 0.95), (-105.0, 170.0, 26.0, 0.62), (-215.0, 70.0, 15.0, 0.6), (-114.0, -202.0, 26.0, 0.85), (170.0, -312.0, 15.0, 0.9), (78.0, -172.0, 40.0, 0.9), (100.0, 34.0, 20.0, 0.8), (-24.0, 6.0, 26.0, 0.85), (-24.0, -52.0, 20.0, 0.75), (8.0, -480.0, 40.0, 0.8)];
    let n = (fbm(x * 0.09, z * 0.09, 3, 17) - 0.5) * 0.9; let mut w = 0.0f32; for (cx, cz, r, k) in W { let d = hyp(x - cx, z - cz) / r; if d < 1.6 { w = w.max(k * smooth(1.15, 0.45, d + n)); } } w
}
/// The river's middle (z) and half-width at x. It falls from the east cliff, widens into a pool and runs west.
pub fn river(x: f32) -> (f32, f32) { (-42.0 + 42.0 * (x * 0.0075 + 0.6).sin() + 14.0 * (x * 0.023).sin(), 8.5 + 38.0 * (-((x - 165.0) / 78.0).powi(2)).exp() + 3.0 * (x * 0.031).sin() + 9.0 * (-((x - 326.0) / 22.0).powi(2)).exp()) }
pub fn terrace(x: f32, z: f32) -> f32 { seg(x, z, (-150.0, -498.0), (40.0, -494.0)) }
fn dist(x: f32, z: f32, c: (f32, f32)) -> f32 { hyp(x - c.0, z - c.1) }

/// Height of the untouched land anywhere, near or far.
pub fn land(x: f32, z: f32, fine: bool) -> f32 {
    let rough = fbm(x * 0.0031 + 5.0, z * 0.0031, if fine { 5 } else { 3 }, 3); let ridge = 1.0 - (2.0 * fbm(x * 0.0019 - 3.0, z * 0.0019 + 8.0, if fine { 6 } else { 4 }, 21) - 1.0).abs() * 1.6;
    let north = smooth(-545.0, -640.0, z + (rough - 0.5) * 60.0);
    let south = smooth(505.0, 900.0, z + (rough - 0.5) * 160.0); let sides = smooth(360.0, 860.0, x.abs() + (rough - 0.5) * 220.0) * smooth(-640.0, -260.0, z);
    let mut h = 12.6 + (fbm(x * 0.011, z * 0.011, 3, 7) - 0.5) * 4.6;
    if fine { h += (fbm(x * 0.055, z * 0.055, 3, 11) - 0.5) * 0.9; }
    h += south.max(sides) * (22.0 + 75.0 * rough * ridge.max(0.1));
    h += smooth(-70.0, -400.0, z) * 24.0 + (rough - 0.5) * 26.0 * smooth(-60.0, -180.0, z);
    // the plain rolls a little, and a cliff in two steps closes it to the east
    for (cx, cz, rx, rz, up) in SWELLS { let (dx, dz) = ((x - cx) / rx, (z - cz) / rz); let d = dx * dx + dz * dz; if d < 1.0 { h += up * (1.0 - d) * (1.0 - d); } }
    let (cx, cy) = cliff(z); let s = x - cx; if s > -46.0 && cy > 0.0 { let j = (noise(x * 0.11, z * 0.11, 93) - 0.5) * 5.0; let wall = 11.0 * smooth(-46.0, 2.0, s).powf(1.5) + 27.0 * smooth(0.5, 6.0, s + j * 0.4) + 4.0 * smooth(6.0, 19.0, s) + 23.0 * smooth(17.0, 23.0, s + j) + 16.0 * smooth(24.0, 190.0, s); h += wall * cy * smooth(2300.0, 1100.0, x); }
    // far country: low and flat to the north, the old highlands to the south and west
    let r = hyp(x, z); let m = smooth(1100.0, 5200.0, z * 0.75 + x.abs() * 0.45) * smooth(900.0, 2400.0, r); h += m * (60.0 + 430.0 * ridge.max(0.0) * (0.5 + rough));
    h = lerp(h, 8.0 + 9.0 * fbm(x * 0.0021, z * 0.0021, 3, 31), north * (1.0 - m));
    // the camp stands on a bluff: flat on top, falling away to the north so the whole valley is in view
    { let (dx, dz) = (x - CAMP.0, z - CAMP.1); let edge = -9.0 + (noise(x * 0.09, 3.0, 5) - 0.5) * 6.0 + dx * dx * 0.0022; let s = edge - dz; let fall = if s <= 0.0 { 1.0 } else { clamp(1.0 - s / 118.0, 0.0, 1.0).powf(1.9) }; let round = smooth(175.0, 34.0, hyp(dx * 0.92, dz.max(0.0))); h = lerp(h, 38.0 + (fbm(x * 0.03, z * 0.03, 2, 5) - 0.5) * 1.2, fall * round); }
    // the raptor ridge, the feeding ground, the terrace
    let ex = (x - 222.0) / 130.0; let ez = (z + 338.0) / 46.0; let e = (ex * ex + ez * ez).sqrt(); h += smooth(1.0, 0.25, e) * (16.0 + 16.0 * ridge.max(0.0));
    h = lerp(h, h * 0.25 + 0.75 * 21.0, smooth(62.0, 24.0, dist(x, z, CELLS[1])));
    h = lerp(h, 38.6 + (fbm(x * 0.06, z * 0.06, 2, 19) - 0.5) * 0.9, smooth(38.0, 11.0, dist(x, z, CELLS[2])));    // a level shelf for the third station
    h = lerp(h, 45.0 + (fbm(x * 0.05, z * 0.05, 2, 9) - 0.5) * 1.2, smooth(92.0, 34.0, terrace(x, z)));
    // the river
    let (rz, rw) = river(x); let d = (z - rz).abs() / rw; let bank = 2.6 + (h - 12.0).max(0.0) * 0.10; let up = x - cx;     // above the falls the river runs in a notch, out of sight
    if up > -1.0 && cy > 0.5 { let k = smooth(1.35, 0.55, (z - rz).abs() / 9.0); h -= k * 7.0 * smooth(17.0, 23.0, up) * smooth(110.0, 60.0, up); if up < 3.0 { h = lerp(h, WATER - 1.6, k * smooth(3.0, -1.0, up)); } }
    else if d < bank { let ford = smooth(34.0, 12.0, (x + 24.0).abs()); let bed = WATER - 0.12 - lerp(1.7, 0.42, ford) * (1.0 - d * d).max(0.0); let shore = WATER + 0.35 * (d - 1.0).max(0.0); h = if d < 1.0 { bed } else { lerp(shore, h, smooth(1.0, bank, d)) }; }
    h
}
/// How thick the forest is, 0 to 1.
pub fn forest(x: f32, z: f32) -> f32 {
    let n = fbm(x * 0.0085 + 30.0, z * 0.0085, 3, 77); let (rz, rw) = river(x); let rd = if x > 470.0 { 99.0 } else { (z - rz).abs() - rw };
    let plain = { let ex = x / 345.0; let ez = (z - 165.0) / 225.0; smooth(1.18, 0.80, (ex * ex + ez * ez).sqrt() + (n - 0.5) * 0.5) };
    let mut f = smooth(0.36, 0.60, n) * 0.85; f = f.max(smooth(-70.0, -130.0, z) * (0.55 + 0.45 * smooth(0.3, 0.55, n))); f *= 1.0 - plain * 0.985; f = f.max(plain * 0.62 * smooth(0.625, 0.70, fbm(x * 0.021 + 200.0, z * 0.021, 2, 83)));   // small stands of trees out on the plain
    f *= smooth(1.0, 12.0, rd); f *= smooth(36.0, 78.0, dist(x, z, CAMP)); if z < CAMP.1 { let w = (x - CAMP.0).abs() / (CAMP.1 - z + 14.0); f *= smooth(0.55, 1.05, w).max(smooth(CAMP.1 - 150.0, CAMP.1 - 260.0, z)); }
    { let w = (x + 20.0).abs() / (-500.0 - z).max(1.0); f *= 1.0 - smooth(-490.0, -520.0, z) * smooth(-690.0, -600.0, z) * smooth(3.6, 2.2, w); }   // the terrace looks out to the north
    f *= smooth(26.0, 48.0, dist(x, z, CELLS[1])) * smooth(20.0, 38.0, dist(x, z, CELLS[2])) * smooth(38.0, 60.0, terrace(x, z));
    // clearings, a dry wash that leads the eye from the ford to the bones, and an open view of the falls
    f *= smooth(38.0, 58.0, dist(x, z, BONES)) * smooth(32.0, 60.0, dist(x, z, OLD_TREE)) * smooth(17.0, 36.0, dist(x, z, DROP)) * smooth(34.0, 52.0, dist(x, z, SPIRE)) * smooth(7.0, 24.0, wash(x, z)) * smooth(10.0, 30.0, seg(x, z, (170.0, 90.0), (322.0, -20.0))) * smooth(30.0, 44.0, seg(x, z, (-44.0, -446.0), (58.0, -446.0))) * smooth(5.0, 17.0, seg(x, z, (146.0, -308.0), (34.0, -430.0)))
        * smooth(8.0, 20.0, seg(x, z, (-60.0, 370.0), (-204.0, 84.0)));     // the parachute shows from camp
    { let c = fbm(x * 0.016 + 70.0, z * 0.016, 2, 78); f *= smooth(0.33, 0.45, c); }      // glades
    f * smooth(2.4, 6.0, trail(x, z)) * smooth(1.2, 4.0, paths(x, z))
}
pub fn wash(x: f32, z: f32) -> f32 { seg(x, z, (-16.0, -58.0), (22.0, -104.0)).min(seg(x, z, (22.0, -104.0), (70.0, -160.0))) }
/// Trees and bushes come in groves with gaps between, not one every few steps: about 0 to 2, around 1 on average.
pub fn grove(x: f32, z: f32) -> f32 { let a = fbm(x * 0.041 + 11.0, z * 0.041, 2, 79); let b = noise(x * 0.12, z * 0.12, 80); 2.1 * smooth(0.36, 0.66, a * 0.72 + b * 0.28) }

pub struct Rect { pub x0: usize, pub y0: usize, pub x1: usize, pub y1: usize }
pub struct Ground { pub height: Vec<f32>, pub ctrl: Vec<u8>, pub aux: Vec<u8>, pub far: Vec<f32>, pub dirty: Vec<Rect> }
impl Ground {
    pub fn new() -> Ground {
        let mut height = vec![0.0f32; N * N];
        for j in 0..N { for i in 0..N { height[j * N + i] = land((i as f32 + 0.5) * CELL - SIZE / 2.0, (j as f32 + 0.5) * CELL - SIZE / 2.0, true); } }
        let mut far = vec![0.0; FAR_N * FAR_N]; let fc = FAR_SIZE / FAR_N as f32;
        for j in 0..FAR_N { for i in 0..FAR_N { far[j * FAR_N + i] = land((i as f32 + 0.5) * fc - FAR_SIZE / 2.0, (j as f32 + 0.5) * fc - FAR_SIZE / 2.0, false); } }
        let mut g = Ground { height, ctrl: vec![0; N * N * 4], aux: vec![0; AN * AN * 4], far, dirty: vec![] };
        g.control(0, 0, N, N);
        for j in 0..AN { for i in 0..AN { let (x, z) = ((i as f32 + 0.5) * ACELL - SIZE / 2.0, (j as f32 + 0.5) * ACELL - SIZE / 2.0); let n = fbm(x * 0.13, z * 0.13, 2, 15) - 0.5; let t = smooth(2.6, 0.7, trail(x, z) + n * 2.6); let p = 0.8 * smooth(1.9, 0.3, paths(x, z) + n * 1.9); g.aux[(j * AN + i) * 4 + 3] = (t.max(p).max(worn(x, z)) * 255.0) as u8; } }
        g
    }
    /// Normal, forest soil and wet mud for a patch of the map.
    pub fn control(&mut self, x0: usize, y0: usize, x1: usize, y1: usize) {
        for j in y0..y1 { for i in x0..x1 {
            let h = |a: usize, b: usize| self.height[b.min(N - 1) * N + a.min(N - 1)];
            let dx = (h(i + 1, j) - h(i.saturating_sub(1), j)) / (2.0 * CELL); let dz = (h(i, j + 1) - h(i, j.saturating_sub(1))) / (2.0 * CELL); let l = 1.0 / (1.0 + dx * dx + dz * dz).sqrt();
            let o = (j * N + i) * 4; self.ctrl[o] = ((-dx * l * 0.5 + 0.5) * 255.0) as u8; self.ctrl[o + 1] = ((-dz * l * 0.5 + 0.5) * 255.0) as u8;
        } }
        if x0 == 0 && x1 == N { // only once: these never change
            const K: usize = 4; let m = N / K; let mut f = vec![0.0f32; (m + 1) * (m + 1)];
            for j in 0..=m { for i in 0..=m { f[j * (m + 1) + i] = forest((i * K) as f32 * CELL - SIZE / 2.0, (j * K) as f32 * CELL - SIZE / 2.0); } }
            for j in 0..N { for i in 0..N {
                let (a, b) = (i / K, j / K); let (u, v) = ((i % K) as f32 / K as f32, (j % K) as f32 / K as f32); let q = |a: usize, b: usize| f[b * (m + 1) + a]; let w = lerp(lerp(q(a, b), q(a + 1, b), u), lerp(q(a, b + 1), q(a + 1, b + 1), u), v);
                let (x, z) = (i as f32 * CELL - SIZE / 2.0, j as f32 * CELL - SIZE / 2.0); let o = (j * N + i) * 4; self.ctrl[o + 2] = (clamp(w * 1.15, 0.0, 1.0) * 255.0) as u8; let hy = self.height[j * N + i]; self.ctrl[o + 3] = (smooth(1.7, 0.1, hy - WATER + (noise(x * 0.2, z * 0.2, 40) - 0.5) * 1.2) * 255.0) as u8;
            } }
        }
    }
    pub fn h(&self, x: f32, z: f32) -> f32 {
        let u = (x + SIZE / 2.0) / CELL - 0.5; let v = (z + SIZE / 2.0) / CELL - 0.5;
        if u < 0.0 || v < 0.0 || u >= (N - 1) as f32 || v >= (N - 1) as f32 { return land(x, z, true); }
        let (i, j) = (u as usize, v as usize); let (a, b) = (u - i as f32, v - j as f32); let k = j * N + i;
        lerp(lerp(self.height[k], self.height[k + 1], a), lerp(self.height[k + N], self.height[k + N + 1], a), b)
    }
    pub fn normal(&self, x: f32, z: f32) -> V3 { let e = 0.8; v3(self.h(x - e, z) - self.h(x + e, z), 2.0 * e, self.h(x, z - e) - self.h(x, z + e)).norm() }
    fn aux_at(&self, x: f32, z: f32, c: usize) -> f32 { let i = ((x + SIZE / 2.0) / ACELL) as i32; let j = ((z + SIZE / 2.0) / ACELL) as i32; if i < 0 || j < 0 || i >= AN as i32 || j >= AN as i32 { 0.0 } else { self.aux[(j as usize * AN + i as usize) * 4 + c] as f32 / 255.0 } }
    pub fn shade(&self, x: f32, z: f32) -> f32 { self.aux_at(x, z, 0) }
    /// Add to a channel of the coarse map with a soft round brush: 0 shade, 1 scorch, 2 fresh earth, 3 trail.
    pub fn brush(&mut self, x: f32, z: f32, r: f32, c: usize, amt: f32, mark: bool) {
        let m = |v: f32| ((v + SIZE / 2.0) / ACELL).max(0.0).min(AN as f32 - 1.0) as usize; let (x0, x1, y0, y1) = (m(x - r), m(x + r), m(z - r), m(z + r));
        for j in y0..=y1 { for i in x0..=x1 { let (px, pz) = ((i as f32 + 0.5) * ACELL - SIZE / 2.0, (j as f32 + 0.5) * ACELL - SIZE / 2.0); let d = hyp(px - x, pz - z) / r; if d < 1.0 { let o = (j * AN + i) * 4 + c; let k = (1.0 - d * d) * amt; let v = self.aux[o] as f32 / 255.0; self.aux[o] = ((1.0 - (1.0 - v) * (1.0 - k.min(1.0))) * 255.0) as u8; } } }
        if mark { self.dirty.push(Rect { x0: x0 * 2, y0: y0 * 2, x1: (x1 + 1) * 2, y1: (y1 + 1) * 2 }); }
    }
    /// Dig a crater: a parabolic bowl a fifth as deep as it is wide, with a raised rim and thrown soil.
    pub fn crater(&mut self, x: f32, z: f32, r: f32) {
        let out = r * 2.6; let m = |v: f32| ((v + SIZE / 2.0) / CELL).max(1.0).min(N as f32 - 2.0) as usize; let (x0, x1, y0, y1) = (m(x - out), m(x + out), m(z - out), m(z + out)); let base = self.h(x, z); let depth = r * 0.44; let rim = r * 0.17;
        for j in y0..=y1 { for i in x0..=x1 {
            let (px, pz) = ((i as f32 + 0.5) * CELL - SIZE / 2.0, (j as f32 + 0.5) * CELL - SIZE / 2.0); let a = f32::atan2(pz - z, px - x); let d = hyp(px - x, pz - z) / (r * (1.0 + 0.10 * (a * 3.0 + x).sin() + 0.06 * (a * 7.0 + z).sin()));
            let o = j * N + i; let v = self.height[o]; let n = (noise(px * 0.9, pz * 0.9, 60) - 0.5) * 0.10 * r;
            self.height[o] = if d < 1.0 { let bowl = lerp(base, v, 0.4 + 0.6 * d) - depth * (1.0 - d * d); bowl + rim * d.powi(6) + n * d } else { v + rim * d.powi(-3) + n * d.powi(-2) };
        } }
        self.control(x0, y0, x1 + 1, y1 + 1); self.brush(x, z, r * 3.2, 2, 1.15, false); self.brush(x, z, r * 4.6, 1, 0.55, false);
        let k = r * 4.7; let a = |v: f32| ((v + SIZE / 2.0) / CELL).max(0.0).min(N as f32) as usize; self.dirty.push(Rect { x0: a(x - k) / 2 * 2, y0: a(z - k) / 2 * 2, x1: (a(x + k) + 2).min(N) / 2 * 2, y1: (a(z + k) + 2).min(N) / 2 * 2 });
    }
}
