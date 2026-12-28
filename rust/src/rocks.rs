//! Rocks falling on the valley: how the air slows them, where the storm sends them, what a hit throws up, and what it
//! does to you. Rock thrown out of the crater climbs above the air and falls back in. Small pieces lose all that speed
//! and come almost straight down; big ones keep some of it and still come in on a slant from the north.
use crate::*;
use std::collections::VecDeque;

// ---------- the fall, worked out once when the game starts
pub const AIR: f64 = 1.225;            // kg/m3 at the ground
pub const COLUMN: f64 = 10330.0;       // kg of air over each square metre
pub const DRAG: f64 = 1.0;             // drag coefficient of a rough lump, about 1
pub const STONE: f64 = 2600.0;         // kg/m3
const TOP: f64 = 80e3; const DT: f64 = 0.02; const TICK: f32 = 0.1; const TICKS: usize = 131;
/// Where a rock is a moment before it lands: metres still to go along the ground and down, and its two speeds.
#[derive(Clone, Copy, Default, Debug)]
pub struct Way { pub back: f32, pub up: f32, pub vh: f32, pub vy: f32 }
struct Fall { d: f32, way: Vec<Way>, skin: f32 }
/// m dv/dt = -1/2 rho Cd A v|v| + m g, from the edge of the air down. It gets there at the speed it left the crater with, less
/// what the climb to 80 km cost. The skin: 3 mm of rock heated by the air in front of it, cooling by its own glow.
fn drop_from_space(d: f64) -> Fall {
    let v0 = ejecta(RANGE as f64 * 1e3).0; let vh = v0 * 0.5f64.sqrt(); let mut s = [0.0, TOP, vh, -(vh * vh - 2.0 * GRAV * TOP).sqrt()]; let h0 = COLUMN / AIR; let k = 0.75 * DRAG / (STONE * d); let mut skin = 250.0f64; let mut last: VecDeque<[f64; 4]> = VecDeque::new();
    let slope = |s: &[f64; 4]| { let v = s[2].hypot(s[3]); let q = k * AIR * (-s[1] / h0).exp() * v; [s[2], s[3], -q * s[2], -q * s[3] - GRAV] };
    while s[1] > 0.0 { if last.len() > 680 { last.pop_front(); } last.push_back(s); let a = slope(&s); let mut m = s; for i in 0..4 { m[i] += a[i] * DT * 0.5; } let b = slope(&m); for i in 0..4 { s[i] += b[i] * DT; }
        let v = s[2].hypot(s[3]); let rho = AIR * (-s[1] / h0).exp(); let into = 0.003 * rho * v * 1005.0 * (260.0 + 0.9 * v * v / 2010.0 - skin); skin += (into - 0.9 * 5.67e-8 * (skin.powi(4) - 260f64.powi(4))) / (STONE * 800.0 * 0.003) * DT; }
    let over = -s[1] / s[3].abs().max(0.1); let end = [s[0] - s[2] * over, 0.0, s[2], s[3]]; last.push_back([s[0], s[1], s[2], s[3]]); let n = last.len();
    let way = (0..TICKS).map(|i| { let back = (i as f64 * TICK as f64 + over) / DT; let j = back.floor() as usize; let f = back - j as f64; let get = |j: usize| last[n - 1 - j.min(n - 1)]; let (a, b) = (get(j), get(j + 1)); let m = |c: usize| a[c] + (b[c] - a[c]) * f; Way { back: (end[0] - m(0)) as f32, up: if i == 0 { 0.0 } else { m(1) as f32 }, vh: m(2) as f32, vy: -m(3) as f32 } }).collect(); Fall { d: d as f32, way, skin: skin as f32 }
}
static FALLS: OnceLock<Vec<Fall>> = OnceLock::new();
fn falls() -> &'static Vec<Fall> { FALLS.get_or_init(|| [0.015, 0.05, 0.12, 0.2, 0.3, 0.45, 0.7, 1.0, 1.4, 2.0, 2.8, 3.5, 4.2, 5.0, 6.0, 8.0].iter().map(|d| drop_from_space(*d)).collect()) }
fn between(d: f32) -> (&'static Fall, &'static Fall, f32) { let f = falls(); let i = f.iter().rposition(|q| q.d <= d).unwrap_or(0).min(f.len() - 2); (&f[i], &f[i + 1], clamp((d / f[i].d).ln() / (f[i + 1].d / f[i].d).ln(), 0.0, 1.0)) }
/// A rock `d` metres across, `left` seconds before it lands.
pub fn way(d: f32, left: f32) -> Way { let (a, b, k) = between(d); let t = clamp(left / TICK, 0.0, TICKS as f32 - 1.001); let (i, f) = (t as usize, t.fract()); let get = |q: &Fall| { let (m, n) = (q.way[i], q.way[i + 1]); [lerp(m.back, n.back, f), lerp(m.up, n.up, f), lerp(m.vh, n.vh, f), lerp(m.vy, n.vy, f)] }; let (m, n) = (get(a), get(b)); let l = |i: usize| lerp(m[i], n[i], k); Way { back: l(0), up: l(1), vh: l(2), vy: l(3) } }
/// How fast it lands, and how hot its skin still is (kelvin).
pub fn landing(d: f32) -> (f32, f32) { let w = way(d, 0.0); let (a, b, k) = between(d); (hyp(w.vh, w.vy), lerp(a.skin, b.skin, k)) }
/// Energy of the landing, J, and the part of it that goes into the air as a blast. Only something faster than sound pushes a shock in front of it.
pub fn blow(d: f32) -> (f32, f32) { let v = landing(d).0; let e = 0.5 * 0.5236 * d * d * d * STONE as f32 * v * v; (e, e * smooth(340.0, 1000.0, v)) }

// ---------- the storm. Every number that sets how hard the ending is stands here. how_hard_is_the_ending() in tests.rs measures it.
/// Seconds a rock is on the screen before it lands.
pub const LEAD: f32 = 7.0;
/// Seconds before landing at which someone who looks can make it out against the sky: it is then about 3 dots wide on the screen. Never under two.
pub fn seen(d: f32) -> f32 { (0..70).rev().map(|i| i as f32 * 0.1).find(|t| { let w = way(d, *t); hyp(w.back, w.up) < 650.0 * d }).unwrap_or(0.0).clamp(2.2, 4.5) }
/// Each stretch: from and to (seconds before the gate opens), volleys a second, the most rocks in one volley, the share of volleys centred on
/// where you will be if you go on as you are, and the smallest and largest rock (metres). In the gaps you can breathe.
const WAVES: [(f32, f32, f32, i32, f32, f32, f32); 4] = [(64.0, 50.0, 0.16, 3, 0.40, 0.50, 0.95), (43.0, 27.0, 0.14, 5, 0.40, 0.55, 1.10), (17.0, 0.0, 0.37, 9, 0.25, 0.70, 1.20), (-5.0, -900.0, 0.25, 5, 0.30, 0.60, 1.10)];
/// Before anyone knows when the gate will open: a thin rain, the same columns without the times.
const DRIZZLE: (f32, i32, f32, f32, f32) = (0.20, 1, 0.30, 0.35, 0.90);
/// The rest of a volley lands this far from its middle: nearest and farthest, metres.
const SPREAD: (f32, f32) = (4.0, 15.0);
/// How many of sixteen ways to run must stay open, whatever is already falling.
const WAYS: usize = 2;
/// The two huge ones: when they land (seconds before the gate opens) and how wide they are.
const HUGE: [(f32, f32); 2] = [(46.5, 4.4), (20.5, 5.6)];
/// Seconds the dark trail behind a rock can still be seen.
pub const TRAIL: f32 = 4.2;
/// How far an aimed volley may miss, metres (one standard deviation): standing still, and what each m/s of your own speed adds.
const MISS: (f32, f32) = (1.2, 1.1);
/// Nothing wider than this is sent at you. A wider one outruns so much of its own sound that you would hear it less than two seconds ahead.
pub const NEAR_MAX: f32 = 1.2;
/// Soil and clods: harm at `x` crater radii. Energy on each square metre falls with the square of the distance, as thrown soil does.
pub fn clods(x: f32) -> f32 { (HARM / (x * x).max(0.05) - HARM * 0.05).max(0.0) }
const HARM: f32 = 140.0;
/// Out to here it hurts enough to matter, in crater radii: the warning circle, and what the test player keeps away from.
pub const KEEP_OFF: f32 = 2.2;

#[derive(Clone, Copy, Default)]
pub struct Rock { pub x: f32, pub y: f32, pub z: f32, pub at: f32, pub d: f32, pub from: f32, pub r: f32, pub v: f32, pub hot: f32, pub seed: f32, pub whole: bool, pub down: f32 }
impl Rock {
    /// `from`: the compass direction it comes from, 0 is north.
    pub fn new(x: f32, y: f32, z: f32, at: f32, d: f32, from: f32, seed: f32) -> Rock { let (v, skin) = landing(d); let w = way(d, 0.0); Rock { x, y, z, at, d, from, r: crater_radius(d, w.vy), v, hot: smooth(760.0, 1250.0, skin), seed, whole: v < 155.0 && seed < 0.7, down: 0.0 } }
    pub fn place(&self, left: f32) -> (V3, V3) { let w = way(self.d, left); let (s, c) = self.from.sin_cos(); (v3(self.x + s * w.back, self.y + w.up, self.z - c * w.back), v3(-s * w.vh, -w.vy, c * w.vh)) }
}
/// A hit that is still in the air: soil thrown up, then dust. The light pass draws it, see js/shaders-hits.js.
#[derive(Clone, Copy, Default)] pub struct Hit { pub p: V3, pub r: f32, pub t: f32, pub seed: f32, pub lean: (f32, f32), pub wet: f32, pub blast: f32 }
/// A boulder that did not break: it hops, rolls, and stays.
#[derive(Clone, Copy)] pub struct Body { p: V3, v: V3, q: Q, spin: V3, d: f32, hot: f32, still: bool, sunk: f32 }
/// What is on its way to you from a hit: soil first, then, from the big ones, the blast.
#[derive(Clone, Copy)] struct Blow { p: V3, r: f32, e: f32, t: f32, soil: bool, air: bool }
#[derive(Default)]
pub struct Storm { pub rocks: Vec<Rock>, gone: Vec<Rock>, pub hits: Vec<Hit>, pub bodies: Vec<Body>, blows: Vec<Blow>, next: f32, far: f32, big: u32, pace: f32, turn: f32, was: f32, grit: f32, pub open: f32, pub out: Vec<f32>, pub air: Vec<f32>, pub trail: Vec<f32>, pub heard: Vec<f32>, pub calm: bool }
impl Storm {
    /// The clock jumped: forget what was still in the air. What has landed stays.
    pub fn empty_sky(&mut self) { self.rocks.clear(); self.gone.clear(); self.next = 0.0; self.far = 0.0; self.big = 0; }
    pub fn clear(&mut self) { *self = Storm { calm: self.calm, ..Default::default() }; } }

impl World {
    /// Where you will be in `t` seconds if you go on as you are, bends and all.
    fn ahead(&self, t: f32) -> V3 { let q = &self.storm; let (p, v) = (self.me.pos, self.me.vel); if q.pace < 0.6 { return p; } let a = f32::atan2(v.x, v.z); let w = clamp(q.turn, -1.2, 1.2); let (dx, dz) = if w.abs() < 0.02 { (a.sin() * t, a.cos() * t) } else { ((a.cos() - (a + w * t).cos()) / w, ((a + w * t).sin() - a.sin()) / w) }; v3(p.x + dx * q.pace, p.y, p.z + dz * q.pace) }
    /// Can you still get clear? Sixteen ways to run from where you would be, starting half a second after you could have seen it. Every rock due about then counts.
    fn ways_out(&self, new: &Rock) -> usize { let t0 = new.at - seen(new.d); let p = self.ahead((t0 - self.t).max(0.0)); (0..16).filter(|i| { let a = *i as f32 * 0.3927; self.storm.rocks.iter().chain([new]).all(|r| { if (r.at - new.at).abs() > 3.0 { return true; } let l = 5.0 * (r.at - t0 - 0.5).max(0.0); hyp(p.x + a.sin() * l - r.x, p.z + a.cos() * l - r.z) > r.r * 1.1 + 0.6 }) }).count() }
    /// The top of whatever stands at this spot: the ground, or a rock on it.
    fn lands_on(&self, x: f32, z: f32) -> (f32, bool) { let h = self.g.h(x, z); let mut top = h; self.pl.each_solid(x, z, 0.0, |s| if s.r > 0.8 && s.top > top { top = s.top; }); (top, top > h + 0.9) }
    /// Send one rock on its way. It is never moved again.
    pub fn send(&mut self, x: f32, z: f32, d: f32, left: f32) -> Rock { let from = self.rng.r(-0.10, 0.10); let seed = self.rng.f(); let y = self.lands_on(x, z).0; let r = Rock::new(x, y, z, self.t + left, d, from, seed); self.storm.rocks.push(r); r }
    /// The gate is bare stone. Only the smaller rocks may come down right beside it, so that it still stands when it opens.
    fn by_the_gate(&self, x: f32, z: f32) -> f32 { self.target.map_or(99.0, |g| hyp(x - g.0, z - g.1).min(hyp(x - g.0 - 5.4, z - g.1 - 6.0))) }
    /// One rock near `x, z`, small ones more often than large. It stays away if it would leave you nowhere to run.
    fn one_more(&mut self, x: f32, z: f32, small: f32, large: f32, left: f32) { let u = self.rng.f(); let d = (small + (large - small) * u * u).min(NEAR_MAX); let d = if self.by_the_gate(x, z) < 6.0 { d.min(0.5) } else if self.by_the_gate(x, z) < 11.0 { d.min(0.9) } else { d }; let r = Rock::new(x, 0.0, z, self.t + left, d, 0.0, 0.5); if self.ways_out(&r) >= WAYS { self.send(x, z, d, left); } }
    fn volley(&mut self, most: i32, aim: f32, small: f32, large: f32) {
        let p = self.ahead(LEAD); let a = self.rng.f() * 6.283; let l = if self.rng.f() < aim { (MISS.0 + MISS.1 * self.storm.pace) * (-2.0 * self.rng.f().max(1e-4).ln()).sqrt() } else { self.rng.r(8.0, 22.0 + 2.4 * self.storm.pace) }; let (x, z) = (p.x + a.sin() * l, p.z + a.cos() * l); let n = ((0.4 + 0.6 * self.rng.f()) * most as f32).round().max(1.0) as i32; let turn = self.rng.f() * 6.283; let mut left = LEAD;
        for k in 0..n { if k == 0 { self.one_more(x, z, small, large, left); } else { left += self.rng.r(0.10, 0.45); let a = turn + 6.283 * (k as f32 + self.rng.r(-0.3, 0.3)) / (n - 1) as f32; let l = self.rng.r(SPREAD.0, SPREAD.1); self.one_more(x + a.sin() * l, z + a.cos() * l, small, large, left); } }
    }
    /// Everywhere else in the valley, whatever you do: never so near that it could reach you.
    fn far_off(&mut self) { let (m, p) = (self.me.pos, self.ahead(LEAD)); for _ in 0..6 { let a = self.rng.f() * 6.283; let l = 48.0 + 95.0 * self.rng.f().powf(1.3); let u = self.rng.f(); let d = lerp(0.6, 2.5, u * u); let (x, z) = (m.x + a.sin() * l, m.z + a.cos() * l); let r = Rock::new(x, 0.0, z, 0.0, d, 0.0, 0.5).r; if hyp(x - p.x, z - p.z) < 20.0 + r * 4.5 || self.by_the_gate(x, z) < 12.0 + r * 3.0 { continue; } self.send(x, z, d, LEAD); return; } }
    /// Decide what comes next.
    pub fn barrage(&mut self, dt: f32, title: bool) {
        let v = self.me.vel; let q = &mut self.storm; let sp = v.flat(); q.pace = damp(q.pace, sp, 0.9, dt); let a = f32::atan2(v.x, v.z); if sp > 1.0 { q.turn = damp(q.turn, clamp(wrap(a - q.was) / dt, -4.0, 4.0), 1.1, dt); } else { q.turn = damp(q.turn, 0.0, 2.0, dt); } q.was = a;
        let et = self.facts.eject_t; let early = smooth(et - 97.0, et - 60.0, self.t); if early <= 0.0 || self.t > 900.0 { return; } let left = if self.storm.open > 0.0 && self.storm.open < 1e6 { self.storm.open - self.t - LEAD } else { 1e6 };
        // far off, all round, whatever you do
        self.storm.far -= dt * lerp(0.4, 1.0, early); if self.storm.far < 0.0 { self.storm.far = self.rng.r(0.9, 2.6); self.far_off(); }
        if title || self.storm.calm { return; }
        // the huge ones, well away, where you are looking
        for (i, (when, d)) in HUGE.iter().enumerate() { if self.storm.big & (1 << i) == 0 && left < *when && left > *when - 4.0 { self.storm.big |= 1 << i; for k in 0..24 { let a = self.me.yaw + 3.1416 + self.rng.r(-0.45, 0.45) * (1.0 + k as f32 * 0.25); let l = self.rng.r(135.0, 215.0); let (x, z) = (self.me.pos.x + a.sin() * l, self.me.pos.z + a.cos() * l); if self.g.h(x, z) < WATER + 0.5 || self.by_the_gate(x, z) < 110.0 || k < 20 && !self.open_view(x, z) { continue; } self.send(x, z, *d, LEAD); break; } } }
        let w = if left > 1e5 { Some((DRIZZLE.0 * early, DRIZZLE.1, DRIZZLE.2, DRIZZLE.3, DRIZZLE.4)) } else { WAVES.iter().find(|w| left < w.0 && left >= w.1).map(|w| (w.2, w.3, w.4, w.5, w.6)) };
        if let Some((rate, most, aim, small, large)) = w { self.storm.next -= dt * rate; if self.storm.next < 0.0 { self.storm.next = self.rng.r(0.55, 1.45); self.volley(most, aim, small, large); } } else { self.storm.next = self.storm.next.min(0.4); }
    }
    fn open_view(&self, x: f32, z: f32) -> bool { let a = self.me.pos + Y * 2.4; let b = v3(x, self.g.h(x, z) + 14.0, z); for k in 1..40 { let q = a.mix(b, k as f32 / 40.0); if self.g.h(q.x, q.z) > q.y { return false; } let mut hit = false; self.pl.each_solid(q.x, q.z, 0.1, |s| if s.r > 1.5 && s.top > q.y { hit = true; }); if hit { return false; } } true }

    /// A rock hits the ground, or a bigger rock standing on it.
    pub fn strike(&mut self, k: Rock) {
        let (top, on_rock) = self.lands_on(k.x, k.z); let r = k.r; let (e, air) = blow(k.d); let y = if on_rock { top } else { self.g.h(k.x, k.z) }; let p = v3(k.x, y, k.z); let wet = y < WATER - 0.05; let bare = on_rock || self.by_the_gate(k.x, k.z) < 5.0 + r * 1.3;
        if !bare { if terrace(k.x, k.z) > 30.0 || r < 1.6 { self.g.crater(k.x, k.z, r); } else { self.g.crater(k.x, k.z, r * 0.6); } }     // under the terrace there is stone, so holes stay shallow
        let (_, v) = k.place(0.0); let lean = (v.x / k.v, v.z / k.v); let blast = if air > 1e8 { 1.0 } else { 0.0 };
        if self.storm.hits.len() >= 14 { let c = self.me.cam; let i = (0..14).min_by(|a, b| World::weight(&self.storm.hits[*a], c).total_cmp(&World::weight(&self.storm.hits[*b], c))).unwrap(); self.storm.hits.remove(i); } self.storm.hits.push(Hit { p, r: if bare { r * 0.55 } else { r }, t: 0.0, seed: k.seed, lean, wet: wet as u8 as f32, blast });
        self.fx.soil(p, r, v, k.d, wet, k.whole && !bare); if !wet && !bare && r > 1.6 { if self.scars.len() > 15 { self.scars.remove(0); } self.scars.push((p, r, 0.0)); }
        // it stays whole: buried to the waist, or out again with a hop and rolling on
        if k.whole && !bare && !wet { let stuck = k.seed < 0.32; let h = self.g.h(k.x, k.z); let u = v3(lean.0 + self.rng.r(-0.5, 0.5), 0.0, lean.1 + self.rng.r(-0.3, 0.6)); let spin = v3(u.z, 0.2, -u.x) * 7.0; let v = if stuck { V3::default() } else { u * self.rng.r(4.0, 8.5) + Y * self.rng.r(3.5, 7.5) }; if self.storm.bodies.len() >= 16 { self.storm.bodies.remove(0); } let sunk = if stuck { 0.22 } else { 0.0 }; self.storm.bodies.push(Body { p: v3(k.x, h + k.d * (0.45 - sunk), k.z), v, q: Q::axis(v3(0.3, 0.9, 0.2).norm(), k.seed * 40.0), spin, d: k.d, hot: k.hot, still: false, sunk }); }
        let mut fall = vec![]; let mut lit = vec![]; let mut gone = vec![]; let reach = 6.0 + r * 5.0 + if air > 1e6 { 60.0 } else { 0.0 }; let hot = k.hot; let rng = &mut self.rng;
        self.pl.near(k.x, k.z, reach, |i, o| { let d = hyp(o.x - k.x, o.z - k.z); let op = if air > 1e6 { overpressure(air, d.max(1.0)) } else { 0.0 }; let m = o.model as usize; if d < r * 1.05 && !lasting(m) { if !bare { gone.push(i); } } else if m < TREES && (op > 26.0 * (0.8 + 0.5 * o.tint) || d < r * 1.7) { fall.push((i, f32::atan2(o.x - k.x, o.z - k.z), clamp(op * 0.010, 0.25, 1.5))); } else if m < 8 && hot > 0.2 && d < r * 2.0 + 2.0 && rng.f() < 0.30 { lit.push(i); } });
        for i in gone { let o = &mut self.pl.items[i]; if (o.model as usize) < TREES && o.state == 0 { let a = f32::atan2(o.x - k.x, o.z - k.z); self.pl.topple(i, a, 1.8); } else { o.s = 0.0; } }
        for (i, a, v) in fall { let q = self.pl.items[i]; self.fx.leaves(v3(q.x, q.y + MODEL[q.model as usize].h * q.s * 0.7, q.z), 3.0, 8); self.pl.topple(i, a, v); } for i in lit { self.pl.ignite(i, 1.2); }
        for b in self.life.all.iter_mut() { if b.a.dead != 0.0 || b.a.k.flyer { continue; } let q = b.a.pos; let d = hyp(q.x - k.x, q.z - k.z); if d < r * 1.1 || air > 1e6 && overpressure(air, d.max(1.0)) > 90.0 { b.a.dead = if (q.x - k.x) * b.a.yaw.cos() - (q.z - k.z) * b.a.yaw.sin() > 0.0 { -1.0 } else { 1.0 }; b.a.dead_t = 0.0; } }
        let m = self.me.pos; let d = (m - p).len(); self.me.shake(clamp(r * 1.5 / (d + 5.0) + if air > 1e6 { r * 1.2 / (d + 40.0) } else { 0.0 }, 0.0, 0.95));
        if d < k.d * 0.5 + 0.55 { self.struck(p, 999.0, 1.0); } else { self.storm.blows.push(Blow { p, r: if bare { r * 0.8 } else { r }, e: air, t: 0.0, soil: true, air: air > 1e6 }); }
        self.event(5.0, p, r, e, d); if !bare { self.g.brush(k.x, k.z, r * 1.4, 1, 0.5, false); }
    }
    /// Harm from a hit at `p`. Kills are told apart from knocks by what is left of your health.
    fn struck(&mut self, p: V3, harm: f32, k: f32) { if !self.me.alive || self.quiet || harm < 1.0 { return; } let m = self.me.pos; let u = v3(m.x - p.x, 0.0, m.z - p.z).norm(); let u = v3(u.x, 0.0, u.z); self.stage.hit_from = p; let push = u * (2.0 + 7.0 * k) + Y * (0.6 + 3.2 * k); self.me.hurt(harm, push); let c = self.me.cam; self.event(3.0, c, harm, 20.0, 0.0); }
    /// Is there something solid between you and a hit? It has to be taller than your chest where the soil flies.
    fn covered(&self, p: V3) -> bool { let (a, b) = (p + Y * 1.0, self.me.pos + Y * 1.1); let n = ((b - a).len() / 0.4).ceil().max(2.0) as i32; for i in 1..n { let q = a.mix(b, i as f32 / n as f32); if self.g.h(q.x, q.z) > q.y { return true; } let mut hit = false; self.pl.each_solid(q.x, q.z, 0.0, |s| if s.r > 0.45 && s.top > q.y { hit = true; }); if hit { return true; } } false }
    fn weight(h: &Hit, eye: V3) -> f32 { h.r / ((h.p - eye).len() + 4.0) * (-h.t / 6.0).exp() }

    /// Everything that has already been sent: it falls, lands, throws soil, hops and rolls. Then the lists for the renderer.
    pub fn storm_step(&mut self, dt: f32) {
        let t = self.t; let mut i = 0; while i < self.storm.rocks.len() { if self.storm.rocks[i].at <= t { let r = self.storm.rocks.swap_remove(i); self.strike(r); self.storm.gone.push(r); } else { i += 1; } } for r in self.storm.gone.iter_mut() { r.down += dt; } self.storm.gone.retain(|r| r.down < TRAIL);
        for h in self.storm.hits.iter_mut() { h.t += dt; } self.storm.hits.retain(|h| h.t < 9.0 + 3.0 * h.r.sqrt());
        // soil reaches you at about 24 m/s, the blast a little faster than sound
        let mut blows = std::mem::take(&mut self.storm.blows); for b in blows.iter_mut() { b.t += dt; let d = (self.me.pos - b.p).len(); let front = b.r * 0.6 + 24.0 * b.t;
            if b.soil && front >= d { b.soil = false; let x = d / b.r; let mut harm = clods(x); if harm > 0.0 && self.covered(b.p) { harm *= 0.1; } self.struck(b.p, harm, clamp(harm / 90.0, 0.0, 1.0)); }
            if b.air && 380.0 * b.t >= d { b.air = false; let op = overpressure(b.e, (d - b.r * 0.3).max(1.0)) * if self.covered(b.p) { 0.6 } else { 1.0 }; self.me.shake(clamp(op / 26.0, 0.0, 0.9)); if self.me.alive && !self.quiet { let u = v3(self.me.pos.x - b.p.x, 0.0, self.me.pos.z - b.p.z).norm(); self.me.vel += u * clamp(op * 0.22, 0.0, 5.0); if op > 38.0 { self.struck(b.p, 6.0 + 94.0 * clamp((op - 38.0) / 210.0, 0.0, 1.0), clamp((op - 38.0) / 120.0, 0.2, 1.0)); } else if op > 13.0 { self.me.down = self.me.down.max(0.55); } } let c = self.me.pos; self.fx.scuff(c - v3(0.0, 0.0, 3.0), 6.0, (op * 1.6).min(40.0) as usize); self.event(72.0, b.p, op, d, 0.0); } } blows.retain(|b| b.t < 3.0 && (b.soil || b.air)); self.storm.blows = blows;
        // boulders that hop and roll
        let mut bodies = std::mem::take(&mut self.storm.bodies); for b in bodies.iter_mut() { b.hot = (b.hot - dt * 0.05).max(0.0); if b.still { continue; } let r = b.d * 0.45; b.v.y -= 9.81 * dt; b.p += b.v * dt; let w = b.spin.len(); if w > 0.01 { b.q = Q::axis(b.spin * (1.0 / w), w * dt) * b.q; let q = b.q; let l = 1.0 / (q.x * q.x + q.y * q.y + q.z * q.z + q.w * q.w).sqrt(); b.q = Q { x: q.x * l, y: q.y * l, z: q.z * l, w: q.w * l }; }
            let h = self.g.h(b.p.x, b.p.z) + r - b.sunk * b.d; if b.p.y <= h { b.p.y = h; let n = self.g.normal(b.p.x, b.p.z); let vn = b.v.dot(n); if vn < 0.0 { if vn < -2.0 { self.fx.scuff(b.p - Y * r, b.d * 0.7, (6.0 + 5.0 * b.d) as usize); self.event(71.0, b.p, b.d, -vn, 1.0); } b.v = (b.v - n * (vn * 1.22)) * if vn < -1.5 { 0.72 } else { 1.0 }; } let k = (-0.85 * dt).exp(); b.v.x *= k; b.v.z *= k; b.spin = v3(b.v.z, 0.0, -b.v.x) * (1.0 / r); if b.v.dot(b.v) < 0.20 { b.still = true; b.v = V3::default(); } }
            let m = self.me.pos + Y * 0.8; let u = m - b.p; let sp = b.v.len(); if self.me.alive && !self.quiet && u.len() < r + 0.55 && sp > 2.5 { let harm = clamp(b.d * b.d * b.d * sp * 14.0, 6.0, 90.0); let from = b.p; self.struck(from, harm, clamp(harm / 90.0, 0.1, 1.0)); b.v = b.v * 0.4; } } self.pl.loose.clear(); for b in bodies.iter().filter(|b| b.still) { self.pl.loose.push(Solid { x: b.p.x, z: b.p.z, r: b.d * 0.42, top: b.p.y + b.d * 0.4, item: NOBODY }); } self.storm.bodies = bodies;
        self.grit(dt); self.storm_lists(dt);
    }
    /// Most of what falls is gravel and pea-sized stones: pings and puffs, all the time. Harmless in armour.
    fn grit(&mut self, dt: f32) {
        let et = self.facts.eject_t; let k = smooth(et - 97.0, et - 45.0, self.t) * (1.0 - smooth(et + 60.0, et + 400.0, self.t)); if k <= 0.0 { return; } self.storm.grit += dt * 26.0 * k; let c = self.me.cam;
        while self.storm.grit > 1.0 { self.storm.grit -= 1.0; let (a, l) = (self.rng.f() * 6.283, 2.0 + 26.0 * self.rng.f().sqrt()); let (x, z) = (c.x + a.sin() * l, c.z + a.cos() * l); let (y, hard) = self.lands_on(x, z); let u = self.rng.f(); let size = 0.008 + 0.035 * u * u * u; let p = v3(x, y + 0.04, z); if y < WATER - 0.05 { self.fx.step(v3(x, WATER, z), 0.25, true); continue; } let s = 0.05 + size * 5.0; self.fx.one(p, v3(0.0, 0.7 + size * 30.0, 0.0), s, s * 5.0, 0.9, 0.30, fx::DUST); if u > 0.45 { let (vx, vz) = (self.rng.r(-1.3, 1.3), self.rng.r(-1.0, 1.6)); let up = self.rng.r(1.0, 3.6); self.fx.stone(p, v3(vx, up, vz), size * 1.3, 0.0); } if self.rng.f() < 0.45 { self.event(70.0, p, size, l, hard as u8 as f32); } }
    }
    /// Sixteen numbers for each rock: where it is, its size | how it is turned | how far it moved this frame, its glow | where it lands, in how many seconds, how far to keep off.
    /// Those that have landed stay in the list for a while with a time below zero, because their trail still hangs in the air; boulders lying about have 99.
    fn storm_lists(&mut self, dt: f32) {
        let mut o = std::mem::take(&mut self.storm.out); o.clear(); let mut put = |p: V3, s: f32, q: Q, m: V3, hot: f32, e: [f32; 4]| o.extend_from_slice(&[p.x, p.y, p.z, s, q.x, q.y, q.z, q.w, m.x, m.y, m.z, hot, e[0], e[1], e[2], e[3]]);
        for r in &self.storm.rocks { let left = r.at - self.t; let (p, v) = r.place(left); let turn = (LEAD - left) * (1.4 + 3.0 * r.seed) / r.d.sqrt(); let q = Q::axis(v3((r.seed * 9.0).sin(), 0.4, (r.seed * 9.0).cos()).norm(), turn + r.seed * 30.0); put(p, r.d, q, v * dt, r.hot, [r.x, r.z, left, r.r * KEEP_OFF]); }
        for r in &self.storm.gone { put(v3(r.x, r.y, r.z), r.d, Q::default(), r.place(0.0).1 * dt, 0.0, [r.x, r.z, -r.down.max(0.001), 0.0]); }
        for b in &self.storm.bodies { put(b.p, b.d, b.q, b.v * dt, b.hot, [b.p.x, b.p.z, 99.0, 0.0]); } self.storm.out = o;
        // the trail: where the rock was, moment by moment, carried off by the wind. Twelve numbers a piece: from, width | to, width | age at each end, strength, seed
        let wind = self.fx.wind * 1.6; let mut o = std::mem::take(&mut self.storm.trail); o.clear(); let list: Vec<(Rock, f32)> = self.storm.rocks.iter().map(|r| (*r, r.at - self.t)).chain(self.storm.gone.iter().map(|r| (*r, -r.down))).collect();
        for (r, left) in list { let on = smooth(LEAD + 0.1, LEAD - 1.2, left); if on <= 0.0 { continue; } let at = |age: f32| -> (V3, f32) { let p = r.place((left + age).max(0.0)).0; (p + wind * age + Y * (0.25 * age), r.d * (0.45 + 1.1 * age.sqrt() + 0.45 * age)) }; let mut a = (-left).max(0.0); let last = TRAIL.min(12.8 - left); let mut q = at(a); while a < last - 0.05 { let b = (a + 0.10 + (a - (-left).max(0.0)) * 0.42).min(last); let e = at(b); o.extend_from_slice(&[q.0.x, q.0.y, q.0.z, q.1, e.0.x, e.0.y, e.0.z, e.1, a, b, on * smooth(0.15, 0.9, r.d), r.seed]); a = b; q = e; } } self.storm.trail = o;
        // what you hear is older than what you see: find the moment the sound left. Loudest and nearest to landing on you first
        let ear = self.me.cam; let me = self.me.pos; let mut say: Vec<(f32, [f32; 8])> = vec![]; for r in self.storm.rocks.iter().chain(&self.storm.gone) { let left = r.at - self.t; let mut s = left.max(0.0); let mut found = false; while s < 12.6 { let p = r.place(s).0; if (p - ear).len() <= 340.0 * (s - left) { found = true; break; } s += 0.06; } if !found || s <= 0.0 { continue; } let (p, v) = r.place(s); let u = ear - p; let l = u.len().max(1.0); let close = v.dot(u) * (1.0 / l); if close > 330.0 { continue; }
            let loud = clamp(46.0 * r.d * (v.len() / 170.0) / (l + 8.0), 0.0, 1.3); let on = hyp(r.x - me.x, r.z - me.z); if loud > 0.02 { say.push((loud * (1.0 + 30.0 / (on + 6.0)), [p.x, p.y, p.z, clamp(340.0 / (340.0 - close), 0.6, 3.0), loud, 1.0 + (r.seed * 8000.0).floor(), r.d, 0.0])); } } say.sort_by(|a, b| b.0.total_cmp(&a.0)); let mut o = std::mem::take(&mut self.storm.heard); o.clear(); for q in say.iter().take(6) { o.extend_from_slice(&q.1); } self.storm.heard = o;
        let c = self.me.cam; let mut near: Vec<&Hit> = self.storm.hits.iter().collect(); near.sort_by(|a, b| World::weight(b, c).total_cmp(&World::weight(a, c))); let mut o = std::mem::take(&mut self.storm.air); o.clear(); for h in near.iter().take(6) { o.extend_from_slice(&[h.p.x, h.p.y, h.p.z, h.r, h.t, h.seed, h.lean.0, h.lean.1 + h.wet * 10.0]); } for h in &self.storm.hits { if h.blast > 0.0 && h.t < 3.0 && o.len() == near.len().min(6) * 8 { o.extend_from_slice(&[h.p.x, h.p.y, h.p.z, h.r, h.t, -1.0, 0.0, 0.0]); } } self.storm.air = o;
    }
}
