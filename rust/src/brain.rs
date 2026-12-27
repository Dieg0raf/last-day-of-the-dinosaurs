//! What the animals do: herds graze, watch, drink and run; two tyrannosaurs hunt; raptors work as a pack.
use crate::animal::*;
use crate::math::*;
use crate::plants::Plants;
use crate::terrain::*;

pub const REX: usize = 0; pub const TRIKE: usize = 1; pub const EDMO: usize = 2; pub const PACHY: usize = 3; pub const STRU: usize = 4; pub const QUET: usize = 5; pub const RAPTOR: usize = 6; pub const ALAMO: usize = 7;
/// Collision radius, turning rate slow and fast, acceleration, clearance, walking and running speed (m/s), reach of its alarm and of its flight.
struct Spec { r: f32, turn: [f32; 2], acc: f32, avoid: f32, walk: f32, run: f32, alert: f32, flee: f32, spread: f32 }
static SPEC: [Spec; 8] = [
    Spec { r: 1.25, turn: [0.85, 0.62], acc: 2.6, avoid: 1.7, walk: 1.7, run: 7.8, alert: 0.0, flee: 0.0, spread: 0.0 },
    Spec { r: 1.15, turn: [0.7, 0.55], acc: 3.0, avoid: 1.6, walk: 1.1, run: 6.6, alert: 24.0, flee: 0.0, spread: 24.0 },
    Spec { r: 1.0, turn: [0.75, 0.7], acc: 2.8, avoid: 1.5, walk: 1.3, run: 8.6, alert: 34.0, flee: 15.0, spread: 34.0 },
    Spec { r: 0.45, turn: [1.7, 1.4], acc: 5.0, avoid: 0.8, walk: 1.0, run: 8.0, alert: 22.0, flee: 11.0, spread: 15.0 },
    Spec { r: 0.4, turn: [2.1, 1.7], acc: 6.5, avoid: 0.7, walk: 1.3, run: 13.0, alert: 38.0, flee: 21.0, spread: 20.0 },
    Spec { r: 0.0, turn: [0.5, 0.5], acc: 1.0, avoid: 0.0, walk: 11.0, run: 15.0, alert: 0.0, flee: 0.0, spread: 0.0 },
    Spec { r: 0.42, turn: [2.6, 2.2], acc: 9.0, avoid: 0.7, walk: 1.5, run: 9.6, alert: 0.0, flee: 0.0, spread: 0.0 },
    Spec { r: 2.3, turn: [0.28, 0.24], acc: 0.7, avoid: 2.6, walk: 1.75, run: 4.2, alert: 0.0, flee: 0.0, spread: 40.0 },
];
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum St { Graze, Alert, Flee, March, Hunt, Feed, Roar, Charge, Lose, Circle, Lunge, Back }
pub struct Beast { pub a: Animal, pub herd: usize, slot: (f32, f32), wait: f32, phase: f32, graz: bool, rage: f32, charge: f32, cx: f32, cz: f32, hit: f32, say: f32, pub st: St, pub t: f32, seen: f32, pub tint: [f32; 3], pub burn: f32, pub home: (f32, f32), target: usize, pub young: bool, orbit: f32, was: (f32, f32), check: f32, dodge: f32, side: f32 }
pub struct Herd { pub kind: usize, pub m: Vec<usize>, pub zone: (f32, f32, f32), way: (f32, f32), pub st: St, t: f32, next: f32, from: (f32, f32), c: (f32, f32), hush: f32, route: Vec<(f32, f32)>, leg: usize, tick: f32 }
/// What the animals know about the player and the world this frame.
#[derive(Clone, Copy, Default)]
pub struct Senses { pub p: V3, pub vel: V3, pub yaw: f32, pub visible: f32, pub noise: f32, pub alive: bool, pub title: bool, pub flare: Option<(f32, f32)>, pub panic: bool, pub heat: f32, pub now: f32 }
pub struct Hurt { pub amount: f32, pub kind: usize, pub push: V3 }
pub struct Life { pub all: Vec<Beast>, pub herds: Vec<Herd>, pub rng: Rng, pub chase: f32, pub raptors_up: bool, me: (f32, f32, bool) }
/// Things the rest of the game reacts to: sounds, dust, damage.
pub enum Say { Step(V3, f32, f32, usize), Call(V3, usize, u8), Hurt(Hurt), Kill(V3) }

impl Life {
    pub fn new(g: &Ground) -> Life {
        let mut l = Life { all: vec![], herds: vec![], rng: Rng(20261), chase: 0.0, raptors_up: false, me: (0.0, 0.0, false) };
        // the long-necks file past camp as the game begins
        l.herd(g, ALAMO, 5, (150.0, 28.0, 46.0), (-22.0, 364.0), 15.0, vec![(20.0, 350.0), (74.0, 300.0), (118.0, 190.0), (150.0, 40.0)]);
        l.herd(g, TRIKE, 14, (48.0, 208.0, 34.0), (48.0, 208.0), 24.0, vec![]);
        l.herd(g, EDMO, 15, (-62.0, 236.0, 48.0), (-62.0, 236.0), 30.0, vec![]);
        l.herd(g, EDMO, 8, (-120.0, 78.0, 46.0), (-120.0, 78.0), 26.0, vec![]);
        l.herd(g, EDMO, 9, (92.0, 60.0, 40.0), (92.0, 60.0), 24.0, vec![]);
        l.herd(g, STRU, 9, (-10.0, 270.0, 70.0), (-20.0, 300.0), 18.0, vec![]);
        l.herd(g, STRU, 7, (170.0, 160.0, 60.0), (170.0, 160.0), 18.0, vec![]);
        l.herd(g, PACHY, 8, (-78.0, 330.0, 26.0), (-78.0, 330.0), 14.0, vec![]);
        // more life along the way: a crossing at the river, browsers in the clearings, and a family on the far side
        l.herd(g, EDMO, 9, (4.0, 34.0, 26.0), (6.0, 52.0), 20.0, vec![]);
        l.herd(g, TRIKE, 6, (-46.0, 118.0, 24.0), (-46.0, 118.0), 16.0, vec![]);
        l.herd(g, PACHY, 7, (-24.0, -262.0, 18.0), (-24.0, -262.0), 10.0, vec![]);
        l.herd(g, STRU, 8, (70.0, -420.0, 26.0), (74.0, -424.0), 14.0, vec![]);
        l.herd(g, TRIKE, 5, (38.0, -462.0, 14.0), (44.0, -458.0), 12.0, vec![]);
        l.add(g, REX, -110.0, -190.0, 2.5, 1.0, usize::MAX); l.add(g, REX, -250.0, 60.0, 1.4, 0.94, usize::MAX);
        let n = l.all.len(); l.all[n - 2].st = St::Feed; l.all[n - 1].st = St::Graze;
        for i in 0..5 { let a = i as f32 * 1.3; l.add(g, RAPTOR, 196.0 + a.cos() * 14.0, -322.0 + a.sin() * 8.0, a, 0.94 + 0.05 * (i % 3) as f32, usize::MAX); let k = l.all.len() - 1; l.all[k].st = St::Graze; l.all[k].orbit = a; }
        for i in 0..7 { let a = i as f32 * 0.9; l.add(g, QUET, a.cos() * 90.0, 240.0 + a.sin() * 80.0, a, 1.0, usize::MAX); let k = l.all.len() - 1; let b = &mut l.all[k]; b.home = if i < 4 { (0.0, 250.0) } else { (110.0, -180.0) }; b.orbit = a; b.wait = 60.0 + i as f32 * 21.0; b.a.pos.y = 60.0 + i as f32 * 8.0; }
        // the carcass the first tyrannosaur is feeding on
        l.add(g, EDMO, -103.0, -196.0, 1.1, 0.96, usize::MAX); let k = l.all.len() - 1; l.all[k].a.dead = 1.0; l.all[k].a.dead_t = 9.0; l
    }
    fn add(&mut self, g: &Ground, kind: usize, x: f32, z: f32, yaw: f32, s: f32, herd: usize) {
        let r = &mut self.rng; let n = self.all.len(); let mut a = Animal::new(kind, s, n as u32 + 3); a.place(g, x, z, yaw); a.update(g, 0.016); let tint = [r.r(-0.16, 0.10), r.r(-0.06, 0.06), r.r(-0.2, 0.1)];
        self.all.push(Beast { a, herd, slot: (r.r(-1.0, 1.0), r.r(-1.0, 1.0)), wait: r.r(0.0, 6.0), phase: r.f() * 100.0, graz: false, rage: 0.0, charge: 0.0, cx: 0.0, cz: 0.0, hit: 0.0, say: r.r(6.0, 40.0), st: St::Graze, t: 0.0, seen: 0.0, tint, burn: 0.0, home: (x, z), target: usize::MAX, young: s < 0.75, orbit: 0.0, was: (x, z), check: 1.0, dodge: -10.0, side: 1.0 });
    }
    fn herd(&mut self, g: &Ground, kind: usize, n: usize, zone: (f32, f32, f32), at: (f32, f32), spread: f32, route: Vec<(f32, f32)>) {
        let id = self.herds.len(); let first = self.all.len(); let march = !route.is_empty();
        for i in 0..n {
            let (a, d) = (self.rng.f() * 6.28, self.rng.f().sqrt() * spread * 0.9); let (mut x, mut z) = (at.0 + a.cos() * d, at.1 + a.sin() * d); let mut yaw = self.rng.f() * 6.28;
            let mut s = self.rng.r(0.88, 1.08); if (i % 4 == 3 || (kind == ALAMO && i == 2)) && kind != STRU { s = self.rng.r(0.42, 0.66); }
            if march { let k = i as f32; x = at.0 - k * 19.0 + 6.0 * (k * 2.0).sin(); z = at.1 + 2.0 * k + 5.0 * (k * 3.1).cos(); yaw = 1.55; }
            for _ in 0..12 { if self.all[first..].iter().all(|b| hyp(b.a.pos.x - x, b.a.pos.z - z) > SPEC[kind].r * 2.6 + KIND(kind).length * 0.28) { break; } x += self.rng.r(-7.0, 7.0); z += self.rng.r(-7.0, 7.0); }
            self.add(g, kind, x, z, yaw, s, id); if march { let k = self.all.len() - 1; self.all[k].slot = (-(i as f32) * 17.0, 3.0 * (i as f32 * 2.3).sin()); }
        }
        let sp = SPEC[kind].spread; let _ = sp; self.herds.push(Herd { kind, m: (first..first + n).collect(), zone, way: at, st: if march { St::March } else { St::Graze }, t: 0.0, next: 4.0 + self.rng.f() * 12.0, from: (0.0, 0.0), c: at, hush: 0.0, route, leg: 0, tick: 0.0 });
    }

    pub fn update(&mut self, g: &Ground, pl: &Plants, w: &Senses, dt: f32, out: &mut Vec<Say>) {
        for h in 0..self.herds.len() { self.think(h, w, dt, out); }
        self.chase = 0.0; self.raptors_up = false; self.me = (w.p.x, w.p.z, w.alive && !w.title);
        for i in 0..self.all.len() {
            if self.all[i].a.dead != 0.0 { let b = &mut self.all[i]; b.a.speed = damp(b.a.speed, 0.0, 2.0, dt); b.a.turn = 0.0; continue; }
            self.all[i].t += dt; self.all[i].say -= dt; self.all[i].hit = (self.all[i].hit - dt).max(0.0);
            match self.all[i].a.kind { REX => self.rex(i, g, pl, w, dt, out), RAPTOR => self.raptor(i, g, pl, w, dt, out), QUET => self.quet(i, g, w, dt), _ => self.member(i, g, pl, w, dt, out) }
            self.trample(i, w, out);
        }
        for b in self.all.iter_mut() {
            if !b.a.k.flyer { b.a.step(dt); if b.a.dead == 0.0 { let r = SPEC[b.a.kind].r * b.a.s * 0.62; let mut p = b.a.pos; pl.each_solid(p.x, p.z, r, |s| { if s.top - p.y < 0.5 * b.a.s || (s.r < 0.42 && b.a.s * b.a.k.radius > 3.0) { return; } let (dx, dz) = (p.x - s.x, p.z - s.z); let d = hyp(dx, dz).max(0.01); let k = r + s.r; if d < k { p.x = s.x + dx / d * k; p.z = s.z + dz / d * k; } }); b.a.pos.x = p.x; b.a.pos.z = p.z; } }
            let far = hyp(b.a.pos.x - w.p.x, b.a.pos.z - w.p.z); if b.burn > 0.0 { b.burn = (b.burn + dt * 0.02).min(1.0); }
            b.a.update(g, dt); if far < 170.0 && b.a.speed.abs() > 0.2 { for k in 0..b.a.steps.len() { let (p, run) = b.a.steps[k]; out.push(Say::Step(p, b.a.k.length * b.a.s * (1.0 + run), run, b.a.kind)); } }
        }
    }

    // ---- moving about
    fn go(&mut self, i: usize, tx: f32, tz: f32, speed: f32, g: &Ground, pl: &Plants, dt: f32, wild: bool) -> f32 {
        let (px, pz, yaw, sp, s, kind) = { let a = &self.all[i].a; (a.pos.x, a.pos.z, a.yaw, a.speed, a.s, a.kind) }; let sc = &SPEC[kind]; let (dx, dz) = (tx - px, tz - pz); let l = hyp(dx, dz).max(0.01); let (mut dx, mut dz) = (dx / l, dz / l);
        // pushing against something and getting nowhere: back out, then go round it, and round the other side next time
        { let b = &mut self.all[i]; b.check -= dt; if b.check < 0.0 { b.check = 1.0; if b.dodge <= -9.0 && b.side < 0.0 { b.side = 1.0; } if sp > 1.0 && b.dodge <= 0.0 && hyp(px - b.was.0, pz - b.was.1) < sp * 0.35 { b.side = if b.dodge > -5.0 { -b.side } else { b.side }; b.dodge = 7.0; } b.was = (px, pz); } b.dodge = (b.dodge - dt).max(-10.0); if b.dodge > 0.0 { let (s1, c1) = ((if b.dodge > 3.0 { 2.7 } else { 1.3 }) * b.side).sin_cos(); (dx, dz) = (dx * c1 - dz * s1, dx * s1 + dz * c1); } }
        let look = 3.5 + sp * 1.15 + sc.avoid * 1.5; let (fx, fz) = yaw.sin_cos(); let (mut ax, mut az) = (0.0, 0.0); let py = self.all[i].a.pos.y; let big = s * sc.r > 0.8;
        pl.each_solid(px + fx * look * 0.55, pz + fz * look * 0.55, look * 0.8, |q| {
            if q.top - py < 0.5 * s || (q.r < 0.42 && big) { return; } let (ox, oz) = (q.x - px, q.z - pz); let f = ox * fx + oz * fz; if f < -0.5 { return; }
            let side = ox * fz - oz * fx; let gap = sc.avoid * s + q.r + 0.4; if side.abs() < gap { let k = (1.0 - side.abs() / gap) * clamp(1.6 - f / look, 0.2, 1.6) * 1.8; let sg = if side > 0.0 { -1.0 } else { 1.0 }; ax += fz * sg * k; az -= fx * sg * k; }
        });
        // a running herd splits around you if you give it room to
        if self.me.2 && kind != REX && kind != RAPTOR && self.all[i].charge <= 0.0 { let (ox, oz) = (self.me.0 - px, self.me.1 - pz); let f = ox * fx + oz * fz; let far = look * 1.6; if f > -0.5 && f < far { let side = ox * fz - oz * fx; let gap = sc.avoid * s + 2.4; if side.abs() < gap { let k = (1.0 - side.abs() / gap) * clamp(1.6 - f / far, 0.2, 1.6) * 1.5; let sg = if side > 0.0 { -1.0 } else { 1.0 }; ax += fz * sg * k; az -= fx * sg * k; } } }
        for (j, b) in self.all.iter().enumerate() { if j == i || b.a.k.flyer { continue; } let (ox, oz) = (px - b.a.pos.x, pz - b.a.pos.z); let gg = (sc.r * s + SPEC[b.a.kind].r * b.a.s) * 1.5 + KIND(kind).length * s * 0.26 + 1.0; if ox.abs() > gg || oz.abs() > gg { continue; } let d = hyp(ox, oz).max(0.1); if d < gg { let k = (1.0 - d / gg) * 1.7; ax += ox / d * k; az += oz / d * k; } }
        if !wild && kind != ALAMO { let h1 = g.h(px + fx * (4.0 + sp), pz + fz * (4.0 + sp)); if h1 < WATER - 0.75 { let n = g.normal(px + fx * 5.0, pz + fz * 5.0); ax -= n.x * 6.0 + fx * 0.5; az -= n.z * 6.0 + fz * 0.5; } }
        if self.all[i].dodge > 3.0 { ax *= 0.1; az *= 0.1; }                       // backing out: do not shy away from what is all around
        let r = hyp(px, pz); if r > 660.0 { ax -= px / r * (r - 660.0) * 0.05; az -= pz / r * (r - 660.0) * 0.05; }
        let d = wrap(f32::atan2(dx + ax, dz + az) - yaw); let run = clamp(sp / 7.0, 0.0, 1.0); let mt = lerp(sc.turn[0], sc.turn[1], run); let a = &mut self.all[i].a; a.turn = damp(a.turn, clamp(d * 1.9, -mt, mt), 5.0, dt);
        let v = speed * (1.0 - 0.62 * clamp((d.abs() - 0.3) / 1.6, 0.0, 1.0)) * (if g.h(px, pz) < WATER - 0.5 { 0.7 } else { 1.0 }); a.speed = damp(a.speed, v, sc.acc / speed.max(1.0) * (if v > a.speed { 1.0 } else { 1.5 }), dt); l
    }
    fn halt(&mut self, i: usize, dt: f32) { let a = &mut self.all[i].a; a.speed = damp(a.speed, 0.0, SPEC[a.kind].acc * 0.8, dt); if a.speed.abs() < 0.06 { a.speed = 0.0; } a.turn = damp(a.turn, 0.0, 5.0, dt); }
    fn face(&mut self, i: usize, tx: f32, tz: f32, dt: f32, k: f32) -> f32 { let a = &mut self.all[i].a; let d = wrap(f32::atan2(tx - a.pos.x, tz - a.pos.z) - a.yaw); a.turn = damp(a.turn, if d.abs() < 0.06 { 0.0 } else { clamp(d * 1.4, -0.5, 0.5) * k }, 4.0, dt); a.speed = damp(a.speed, 0.0, 3.0, dt); d.abs() }
    fn look(&mut self, i: usize, t: V3) -> f32 { let a = &mut self.all[i].a; let h = a.head_pos; let d = wrap(f32::atan2(t.x - h.x, t.z - h.z) - a.yaw); let e = f32::atan2(t.y - h.y, hyp(t.x - h.x, t.z - h.z)); a.want.look = clamp(d, -1.15, 1.15); if d.abs() < 1.3 { e } else { 0.0 } }
    fn pose(&mut self, i: usize, neck: f32, head: f32, jaw: f32, pitch: f32, drop: f32) { let a = &mut self.all[i].a; a.want.neck = a.k.neck_rest + neck; a.want.head = a.k.head_rest + head; a.want.jaw = jaw; a.want.pitch = pitch; a.want.drop = drop; a.want.lie = 0.0; a.want.roll = 0.0; a.want.rear = 0.0; a.want.tail = 0.0; }
    fn near_dist(&self, i: usize, x: f32, z: f32) -> f32 { let p = self.all[i].a.pos; hyp(p.x - x, p.z - z) }

    // ---- herds
    fn think(&mut self, id: usize, w: &Senses, dt: f32, out: &mut Vec<Say>) {
        let kind = self.herds[id].kind; let sp = &SPEC[kind]; let mut h = std::mem::replace(&mut self.herds[id], Herd { kind, m: vec![], zone: (0.0, 0.0, 0.0), way: (0.0, 0.0), st: St::Graze, t: 0.0, next: 0.0, from: (0.0, 0.0), c: (0.0, 0.0), hush: 0.0, route: vec![], leg: 0, tick: 0.0 });
        h.t += dt; h.tick -= dt; h.hush -= dt; let live: Vec<usize> = h.m.iter().copied().filter(|&i| self.all[i].a.dead == 0.0).collect(); if live.is_empty() { self.herds[id] = h; return; }
        if h.tick < 0.0 {
            h.tick = 0.2; let n = live.len() as f32; h.c = live.iter().fold((0.0, 0.0), |c, &i| (c.0 + self.all[i].a.pos.x / n, c.1 + self.all[i].a.pos.z / n)); let mut f = 0; let near = |x: f32, z: f32| live.iter().map(|&i| self.near_dist(i, x, z)).fold(1e9, f32::min);
            if w.alive && !w.title { let d = near(w.p.x, w.p.z); let (a, b) = (sp.alert * w.visible * (1.0 + w.noise * 0.55), sp.flee * (0.65 + 0.35 * w.visible) * (1.0 + w.noise * 0.5)); f = if d < b { 2 } else if d < a { 1 } else { 0 }; if f > 0 { h.from = (w.p.x, w.p.z); } }
            for b in self.all.iter().filter(|b| b.a.kind == REX && b.a.dead == 0.0) { let d = near(b.a.pos.x, b.a.pos.z); let r = (if kind == ALAMO { 0.0 } else if kind == TRIKE { 14.0 } else { 34.0 }) * (if b.a.speed > 3.0 { 1.5 } else if b.a.speed > 0.4 { 1.0 } else { 0.5 }); if d < r { f = 2; h.from = (b.a.pos.x, b.a.pos.z); } else if d < r * 2.0 && f == 0 { f = 1; h.from = (b.a.pos.x, b.a.pos.z); } }
            if let Some(q) = w.flare { if near(q.0, q.1) < 24.0 && kind != ALAMO { f = 2; h.from = q; } }
            if w.panic { f = 2; h.from = (h.c.0 * 0.6, -4000.0); }
            match h.st {
                St::Flee => if f < 2 && h.t > 6.0 && !w.panic { h.st = St::Alert; h.t = 0.0; h.way = h.c; },
                _ if f == 2 => { h.st = St::Flee; h.t = 0.0; if h.hush < 0.0 { h.hush = 5.0; let k = live[(self.rng.f() * live.len() as f32) as usize % live.len()]; out.push(Say::Call(self.all[k].a.head_pos, kind, 1)); } }
                St::Graze if f == 1 => { h.st = St::Alert; h.t = 0.0; if h.hush < 0.0 { h.hush = 9.0; out.push(Say::Call(self.all[live[0]].a.head_pos, kind, 2)); } }
                St::Alert if f == 0 && h.t > 5.0 => { h.st = St::Graze; h.t = 0.0; h.next = 6.0; }
                _ => {}
            }
        }
        if h.st == St::March { let lead = live[0]; let q = h.route[h.leg]; if self.near_dist(lead, q.0, q.1) < 9.0 { h.leg += 1; if h.leg >= h.route.len() { h.st = St::Graze; h.leg = 0; h.route = vec![]; } } }
        if h.st == St::Graze { h.next -= dt; if h.next < 0.0 { h.next = self.rng.r(26.0, 60.0); let (a, d) = (self.rng.f() * 6.28, self.rng.f().sqrt() * h.zone.2); h.way = (h.zone.0 + a.cos() * d, h.zone.1 + a.sin() * d); if kind == EDMO && self.rng.f() < 0.4 { let (rz, rw) = river(h.way.0); h.way.1 = rz + rw + 3.0; } } }
        if h.st == St::Flee { let (mut dx, mut dz) = (h.c.0 - h.from.0, h.c.1 - h.from.1); let mut l = hyp(dx, dz).max(1.0); if !w.panic { let (hx, hz) = (h.zone.0 - h.c.0, h.zone.1 - h.c.1); let hl = hyp(hx, hz); if hl > 90.0 { dx = dx / l + hx / hl * 0.9; dz = dz / l + hz / hl * 0.9; l = hyp(dx, dz).max(0.1); } } h.way = (h.c.0 + dx / l * 60.0, h.c.1 + dz / l * 60.0); }
        self.herds[id] = h;
    }
    fn member(&mut self, i: usize, g: &Ground, pl: &Plants, w: &Senses, dt: f32, out: &mut Vec<Say>) {
        let hid = self.all[i].herd; if hid == usize::MAX { self.halt(i, dt); return; } let (st, way, from, lead, route) = { let h = &self.herds[hid]; (h.st, h.way, h.from, h.m[0], h.route.get(h.leg).copied()) }; let kind = self.all[i].a.kind; let sp = &SPEC[kind]; let (t, id) = (self.all[i].a.t, i as f32); let pos = self.all[i].a.pos;
        if self.all[i].say < 0.0 { self.all[i].say = self.rng.r(14.0, 60.0); if hyp(pos.x - w.p.x, pos.z - w.p.z) < 260.0 { out.push(Say::Call(self.all[i].a.head_pos, kind, if st == St::Flee { 1 } else { 0 })); } }
        let slot = self.all[i].slot; let sx = way.0 + slot.0 * sp.spread; let sz = way.1 + slot.1 * sp.spread; let d = hyp(sx - pos.x, sz - pos.z);
        match st {
            St::March => { // single file behind the leader
                let q = route.unwrap_or(way); if i == lead { self.go(i, q.0, q.1, sp.walk, g, pl, dt, false); } else { let p = self.all[i - 1].a.pos; let gap = hyp(p.x - pos.x, p.z - pos.z); let want = 17.0 * (self.all[i].a.s + self.all[i - 1].a.s) * 0.5; self.go(i, p.x + slot.1, p.z, sp.walk * clamp((gap / want).powi(2), 0.35, 1.7), g, pl, dt, false); }
                self.pose(i, 0.10 * (t * 0.23 + id).sin(), 0.05 * (t * 0.31 + id).sin(), 0.0, 0.0, 0.0); self.all[i].a.want.look = (t * 0.17 + id * 1.7).sin() * 0.45;
            }
            St::Flee => { self.pose(i, -0.10, 0.05, 0.05, 0.0, 0.0); self.all[i].a.want.look = 0.0; let v = sp.run * (0.86 + 0.24 * hash2(i as i32, 3, 8)) * (if self.all[i].young { 0.93 } else { 1.0 }); let wild = w.panic; self.go(i, sx, sz, v, g, pl, dt, wild); }
            St::Alert => {
                let e = self.look(i, v3(from.0, w.p.y + 1.4, from.1)); let near = hyp(from.0 - pos.x, from.1 - pos.z); let player = hyp(from.0 - w.p.x, from.1 - w.p.z) < 6.0;
                if kind == TRIKE && player && !self.all[i].young && near < 17.0 { // horns down, then it comes at you
                    let q = self.face(i, from.0, from.1, dt, 1.4); self.pose(i, -0.12, -0.35 + 0.16 * (t * 3.2).sin(), 0.0, 0.0, 0.0); let r0 = self.all[i].rage; let r = r0 + dt * (if near < 9.0 { 1.5 } else { 0.45 }) * (1.0 + w.noise * 0.4); self.all[i].rage = r; if r0 < 1.0 && r >= 1.0 { out.push(Say::Call(self.all[i].a.head_pos, kind, 3)); }
                    if r > 3.0 && q < 0.5 && self.all[i].charge <= 0.0 { self.all[i].charge = 3.4; self.all[i].hit = 0.0; self.all[i].cx = w.p.x; self.all[i].cz = w.p.z; out.push(Say::Call(self.all[i].a.head_pos, kind, 4)); }
                } else { self.halt(i, dt); self.pose(i, if kind == EDMO { 0.32 } else { 0.12 }, clamp(e, -0.4, 0.4), 0.0, 0.0, 0.0); self.all[i].rage = (self.all[i].rage - dt * 0.4).max(0.0); }
            }
            _ => {
                self.all[i].rage = 0.0; let lim = (if self.all[i].graz { 9.0 } else { 4.0 }) + sp.spread * 0.12;
                if d > lim { self.all[i].graz = false; self.go(i, sx, sz, sp.walk * clamp(d / 14.0, 0.6, 1.3), g, pl, dt, false); self.pose(i, 0.0, 0.0, 0.0, 0.0, 0.0); self.all[i].a.want.look = (t * 0.35 + id).sin() * 0.35; }
                else {
                    self.all[i].graz = true; self.halt(i, dt); let c = (t * 0.085 + self.all[i].phase).fract();
                    if kind == ALAMO { // reaching into a tree crown, or sweeping low
                        let up = (t * 0.05 + id).sin(); self.pose(i, 0.30 * up, 0.12 * (t * 0.4 + id).sin(), 0.08 * (t * 2.2).sin().max(0.0), 0.0, 0.0); self.all[i].a.want.look = (t * 0.11 + id * 2.0).sin() * 0.7;
                    } else if c < 0.66 { let bob = (t * if kind == STRU { 3.2 } else { 1.7 }).sin(); match kind { STRU => self.pose(i, -1.35 + 0.10 * bob, -0.9 + 0.2 * bob, 0.05 * bob.max(0.0), 0.0, 0.0), PACHY => self.pose(i, -0.85, -0.6 + 0.06 * bob, 0.0, 0.0, 0.0), TRIKE => self.pose(i, -0.30, -0.50 + 0.05 * bob, 0.12 * bob.max(0.0), 0.0, 0.05), _ => self.pose(i, -0.62, -0.75 + 0.06 * bob, 0.13 * bob.max(0.0), -0.05, 0.0) }
                        self.all[i].a.want.look = (t * 0.22 + id * 2.0).sin() * 0.5; self.all[i].wait -= dt; if self.all[i].wait < 0.0 { self.all[i].wait = self.rng.r(7.0, 20.0); let (a, b) = (self.rng.r(-0.5, 0.5), self.rng.r(-0.5, 0.5)); let s = &mut self.all[i].slot; s.0 = clamp(s.0 + a, -1.0, 1.0); s.1 = clamp(s.1 + b, -1.0, 1.0); } }
                    else { self.pose(i, 0.08, 0.05, if kind == EDMO || kind == TRIKE { 0.07 * (t * 5.0).sin().max(0.0) } else { 0.0 }, 0.0, 0.0); self.all[i].a.want.look = (t * 0.5 + id).sin() * 0.8; }
                }
            }
        }
        if self.all[i].charge > 0.0 { self.all[i].charge -= dt; if self.all[i].charge > 2.4 { self.all[i].cx = w.p.x; self.all[i].cz = w.p.z; } let (cx, cz) = (self.all[i].cx, self.all[i].cz); self.pose(i, -0.2, -0.42, 0.0, 0.0, 0.0); self.all[i].a.want.look = 0.0; let l = self.go(i, cx, cz, 6.8, g, pl, dt, false); if l < 1.5 { self.all[i].charge = 0.0; } if self.all[i].charge <= 0.0 { self.all[i].rage = -2.0; } }
    }
    /// Running bodies hurt.
    fn trample(&mut self, i: usize, w: &Senses, out: &mut Vec<Say>) {
        let b = &self.all[i]; let k = b.a.kind; if !w.alive || w.title || b.hit > 0.0 || b.a.speed < 3.2 || k == QUET || k == REX || k == RAPTOR { return; } let p = b.a.pos; let r = SPEC[k].r * b.a.s; let (fx, fz) = b.a.yaw.sin_cos(); let (dx, dz) = (w.p.x - p.x, w.p.z - p.z); let f = dx * fx + dz * fz; let s = (dx * fz - dz * fx).abs(); let nose = b.a.k.length * 0.36 * b.a.s;
        if f > -nose * 0.6 && f < nose && s < r * 0.8 + 0.3 { let amt = match k { TRIKE => 46.0, EDMO => 34.0, ALAMO => 90.0, PACHY => 20.0, _ => 10.0 } * b.a.s * (if w.panic { 0.55 } else { 1.0 }); let push = v3(fx * 6.0 + fz * (if (dx * fz - dz * fx) > 0.0 { 2.0 } else { -2.0 }), 2.6, fz * 6.0); out.push(Say::Hurt(Hurt { amount: amt, kind: k, push })); self.all[i].hit = 2.5; }
    }

    // ---- the tyrannosaurs
    fn rex(&mut self, i: usize, g: &Ground, pl: &Plants, w: &Senses, dt: f32, out: &mut Vec<Say>) {
        let pos = self.all[i].a.pos; let t = self.all[i].a.t; let head = self.all[i].a.head_pos; let d = hyp(w.p.x - pos.x, w.p.z - pos.z); let st = self.all[i].st; let home = self.all[i].home;
        if w.panic { let (x, z) = (pos.x * 1.02, pos.z + 80.0); self.pose(i, 0.0, 0.0, 0.1, 0.0, 0.0); self.go(i, x, z, 7.0, g, pl, dt, true); return; }
        // sight, hearing and smell add up; hiding still and low drains it again
        let mut gain = -0.16; if w.alive && !w.title { let ang = wrap(f32::atan2(w.p.x - head.x, w.p.z - head.z) - self.all[i].a.yaw).abs(); let front = smooth(2.2, 0.7, ang); let r = 46.0; let feed = if st == St::Feed { 0.55 } else { 1.0 }; if d < 90.0 { gain += clamp(1.0 - d / (r * w.visible.max(0.25)), 0.0, 1.0) * front * 1.5 * feed + w.noise * clamp(1.0 - d / 40.0, 0.0, 1.0) * 0.75 * feed + (if d < 9.0 { 0.9 } else { 0.0 }); } if self.chase > 0.0 { gain -= 0.1; } }
        self.all[i].seen = clamp(self.all[i].seen + gain * dt, 0.0, 1.2); let seen = self.all[i].seen; self.chase = self.chase.max(if d < 120.0 { seen.min(0.99) } else { 0.0 });
        if let Some(q) = w.flare { let fd = hyp(q.0 - pos.x, q.1 - pos.z); if fd < 70.0 { self.all[i].seen = (seen - dt * 0.8).max(0.0); if st == St::Charge { self.all[i].st = St::Lose; self.all[i].t = 0.0; } self.look(i, v3(q.0, pos.y + 1.0, q.1)); self.pose(i, 0.0, -0.1, 0.12, 0.0, 0.0); if fd > 7.0 { self.go(i, q.0, q.1, 2.6, g, pl, dt, false); } else { self.halt(i, dt); } return; } }
        // it will not leave its kill far behind: past this distance it gives up, unless you are right under its nose
        let far = hyp(pos.x - home.0, pos.z - home.1) > 85.0; if far && d > 7.0 && (st == St::Lose || st == St::Back) { self.all[i].seen = self.all[i].seen.min(0.25); }
        match st {
            St::Feed => { let b = (t * 1.3).sin(); self.halt(i, dt); let cx = -103.0; let cz = -196.0; self.face(i, cx, cz, dt, 0.5); let up = (t * 0.09).fract() > 0.72 || seen > 0.30; if up { self.pose(i, 0.10, 0.0, 0.05, 0.0, 0.0); if seen > 0.3 { self.look(i, w.p + v3(0.0, 1.0, 0.0)); } else { self.all[i].a.want.look = (t * 0.6).sin() * 0.8; } } else { self.pose(i, -0.78, -0.85 + 0.12 * b, 0.25 * b.max(0.0), -0.16, 0.25); self.all[i].a.want.look = 0.1 * b; self.all[i].a.shake = 0.16 * (t * 0.7).sin().max(0.0); } if seen >= 1.0 { self.all[i].st = St::Roar; self.all[i].t = 0.0; self.all[i].a.shake = 0.0; out.push(Say::Call(head, REX, 3)); } }
            St::Roar => { self.face(i, w.p.x, w.p.z, dt, 2.2); self.look(i, w.p + v3(0.0, 1.2, 0.0)); let tt = self.all[i].t; self.pose(i, 0.12, 0.10, if tt < 1.7 { 0.62 } else { 0.1 }, 0.0, 0.0); if tt > 2.0 { self.all[i].st = St::Charge; self.all[i].t = 0.0; } }
            St::Charge => { let e = self.look(i, w.p + v3(0.0, 1.0, 0.0)); let lead = w.p + w.vel * clamp(d / 14.0, 0.0, 0.8); let open = smooth(9.0, 4.0, d); self.pose(i, -0.10 - 0.42 * open, e * 0.7 - 0.05, 0.16 + 0.42 * open, -0.05 * open, 0.0); let v = SPEC[REX].run * smooth(0.0, 1.8, self.all[i].t).max(0.4) * (if self.all[i].t > 14.0 { 0.8 } else { 1.0 }); self.go(i, lead.x, lead.z, v, g, pl, dt, true); let m = self.all[i].a.mouth;
                if w.alive && hyp(m.x - w.p.x, m.z - w.p.z) < 2.1 && self.all[i].hit <= 0.0 { let (fx, fz) = self.all[i].a.yaw.sin_cos(); out.push(Say::Hurt(Hurt { amount: 58.0, kind: REX, push: v3(fx * 8.0, 3.5, fz * 8.0) })); self.all[i].hit = 2.2; self.all[i].a.shake = 0.6; } if self.all[i].hit < 1.2 { self.all[i].a.shake = 0.0; }
                if !w.alive || self.all[i].t > 26.0 || d > 95.0 || (far && d > 7.0) || (seen < 0.35 && self.all[i].t > 5.0) { self.all[i].st = St::Lose; self.all[i].t = 0.0; } }
            St::Lose => { self.halt(i, dt); self.pose(i, 0.15, 0.05, 0.06, 0.0, 0.0); self.all[i].a.want.look = (t * 0.9).sin() * 1.0; if seen >= 1.0 && self.all[i].t > 2.0 && !far { self.all[i].st = St::Charge; self.all[i].t = 0.0; } else if self.all[i].t > 6.0 { self.all[i].st = St::Back; self.all[i].t = 0.0; self.all[i].seen = 0.2; } }
            St::Back => { self.pose(i, 0.0, 0.0, 0.0, 0.0, 0.0); self.all[i].a.want.look = (t * 0.4).sin() * 0.5; let l = self.go(i, home.0, home.1, 1.9, g, pl, dt, false); if seen >= 1.0 && l < 60.0 { self.all[i].st = St::Roar; self.all[i].t = 0.0; out.push(Say::Call(head, REX, 3)); } if l < 5.0 { self.all[i].st = if home.1 < 0.0 { St::Feed } else { St::Graze }; self.all[i].t = 0.0; } }
            St::Hunt => { // running down the duck-bills
                let k = self.all[i].target; if k == usize::MAX || self.all[k].a.dead != 0.0 { self.all[i].st = St::Back; return; } let p = self.all[k].a.pos; let l = hyp(p.x - pos.x, p.z - pos.z); let tt = self.all[i].t; self.look(i, p + v3(0.0, 2.0, 0.0)); let near = smooth(60.0, 38.0, l); let v = lerp(2.0, 8.6, near); self.pose(i, -0.12, 0.0, if l < 9.0 { 0.5 } else { 0.08 }, 0.0, 0.0); self.go(i, p.x, p.z, v, g, pl, dt, true);
                if l < 4.6 && self.all[k].a.s < 1.2 { self.all[k].a.dead = 1.0; self.all[k].a.dead_t = 0.0; let q = self.all[k].a.head_pos; out.push(Say::Call(q, EDMO, 4)); out.push(Say::Kill(self.all[k].a.centre)); self.all[i].st = St::Lose; self.all[i].t = -8.0; self.all[i].home = (p.x, p.z); } else if tt > 46.0 { self.all[i].st = St::Back; self.all[i].t = 0.0; } if seen >= 1.0 && d < 30.0 { self.all[i].st = St::Roar; self.all[i].t = 0.0; } }
            _ => { // the second one patrols the edge of the plain, then picks a victim
                let a = t * 0.02; let (x, z) = (-215.0 + 40.0 * a.sin(), 85.0 + 70.0 * a.cos()); self.go(i, x, z, SPEC[REX].walk, g, pl, dt, false); self.pose(i, 0.0, 0.0, 0.0, 0.0, 0.0); self.all[i].a.want.look = (t * 0.5).sin() * 0.6;
                if self.all[i].t > 55.0 && !w.title { let mut best = (1e9, usize::MAX); for (k, b) in self.all.iter().enumerate() { if b.a.kind == EDMO && b.a.dead == 0.0 && b.herd != usize::MAX { let l = hyp(b.a.pos.x - pos.x, b.a.pos.z - pos.z) + if b.young { -14.0 } else { 0.0 }; if l < best.0 { best = (l, k); } } } self.all[i].target = best.1; self.all[i].st = St::Hunt; self.all[i].t = 0.0; }
                if seen >= 1.0 { self.all[i].st = St::Roar; self.all[i].t = 0.0; out.push(Say::Call(head, REX, 3)); } }
        }
    }
    // ---- the pack
    fn raptor(&mut self, i: usize, g: &Ground, pl: &Plants, w: &Senses, dt: f32, out: &mut Vec<Say>) {
        let pos = self.all[i].a.pos; let t = self.all[i].a.t; let d = hyp(w.p.x - pos.x, w.p.z - pos.z); let id = i as f32; let home = self.all[i].home; let hd = hyp(w.p.x - 178.0, w.p.z + 318.0); let st = self.all[i].st;
        if w.panic { self.pose(i, 0.0, 0.0, 0.1, 0.0, 0.0); self.go(i, pos.x * 1.05, pos.z + 90.0, 9.6, g, pl, dt, true); return; }
        if let Some(q) = w.flare { if hyp(q.0 - pos.x, q.1 - pos.z) < 26.0 { let (dx, dz) = (pos.x - q.0, pos.z - q.1); let l = hyp(dx, dz).max(0.1); self.pose(i, 0.0, 0.0, 0.2, 0.0, 0.0); self.go(i, pos.x + dx / l * 20.0, pos.z + dz / l * 20.0, 8.6, g, pl, dt, false); self.all[i].st = St::Back; self.all[i].t = 0.0; return; } }
        let hunting = w.alive && !w.title && hd < 85.0 && (d < 34.0 || (self.all[i].st != St::Graze && d < 60.0)); if hunting && d < 45.0 { self.raptors_up = true; }
        if !hunting && st != St::Graze { self.all[i].st = St::Graze; }
        match self.all[i].st {
            St::Graze => { if hunting { self.all[i].st = St::Circle; self.all[i].t = self.rng.r(-3.0, 0.0); out.push(Say::Call(self.all[i].a.head_pos, RAPTOR, 2)); return; } let c = (t * 0.05 + id * 0.37).fract(); if c < 0.55 { self.halt(i, dt); self.pose(i, 0.05, 0.0, 0.0, 0.0, 0.0); self.all[i].a.want.look = ((t * 1.1 + id).sin() * 1.6).round() * 0.45; } else { let a = id * 1.9 + (t * 0.05).floor(); self.go(i, home.0 + a.cos() * 11.0, home.1 + a.sin() * 9.0, 1.5, g, pl, dt, false); self.pose(i, 0.0, 0.0, 0.0, 0.0, 0.0); } }
            St::Circle => { // keep out of reach, drift behind you, take turns
                let dir = if i % 2 == 0 { 1.0 } else { -1.0 }; self.all[i].orbit += dt * 0.5 * dir; let r = 10.0 + 2.5 * (id * 2.1).sin(); let back = w.yaw + (id * 1.3).sin() * 1.4; let a = lerp(self.all[i].orbit, back, 0.0); let (x, z) = (w.p.x + a.sin() * r, w.p.z + a.cos() * r); self.look(i, w.p + v3(0.0, 1.1, 0.0)); self.pose(i, -0.05, -0.05, 0.10 + 0.08 * (t * 6.0).sin(), 0.0, 0.05); self.go(i, x, z, clamp(hyp(x - pos.x, z - pos.z) * 1.1, 1.2, 8.8), g, pl, dt, false);
                let to = f32::atan2(pos.x - w.p.x, pos.z - w.p.z); let unseen = wrap(to - w.yaw).abs() > 1.1; let busy = self.all.iter().any(|b| b.a.kind == RAPTOR && b.st == St::Lunge); if self.all[i].t > (if unseen { 3.2 } else { 7.5 }) && !busy && d < 17.0 { self.all[i].st = St::Lunge; self.all[i].t = 0.0; out.push(Say::Call(self.all[i].a.head_pos, RAPTOR, 3)); } }
            St::Lunge => { let e = self.look(i, w.p + v3(0.0, 1.1, 0.0)); self.pose(i, -0.25, e * 0.5, 0.45, 0.0, 0.0); let q = w.p + w.vel * 0.25; self.go(i, q.x, q.z, 10.2, g, pl, dt, false); if d < 1.9 && self.all[i].hit <= 0.0 { let (fx, fz) = self.all[i].a.yaw.sin_cos(); out.push(Say::Hurt(Hurt { amount: 17.0, kind: RAPTOR, push: v3(fx * 3.4, 1.2, fz * 3.4) })); self.all[i].hit = 2.0; self.all[i].st = St::Back; self.all[i].t = 0.0; } if self.all[i].t > 2.6 { self.all[i].st = St::Back; self.all[i].t = 0.0; } }
            _ => { let (dx, dz) = (pos.x - w.p.x, pos.z - w.p.z); let l = d.max(0.1); self.pose(i, 0.0, 0.0, 0.05, 0.0, 0.0); self.go(i, pos.x + dx / l * 14.0, pos.z + dz / l * 14.0, 7.6, g, pl, dt, false); if self.all[i].t > 1.7 { self.all[i].st = St::Circle; self.all[i].t = self.rng.r(-3.5, 0.0); self.all[i].orbit = f32::atan2(dx, dz); } }
        }
    }
    // ---- pterosaurs, riding the warm air
    fn quet(&mut self, i: usize, g: &Ground, w: &Senses, dt: f32) {
        let b = &mut self.all[i]; let n = i as f32; let dir = if i % 2 == 0 { 1.0 } else { -1.0 }; b.orbit += dt * dir * 11.0 / b.wait; let mut c = b.home; if w.panic { b.home.1 += dt * 14.0; c = b.home; } let (s, co) = b.orbit.sin_cos(); let p = v3(c.0 + s * b.wait, 0.0, c.1 + co * b.wait);
        let h = g.h(p.x, p.z).max(WATER) + 30.0 + (n * 13.0) % 47.0 + 6.0 * (b.a.t * 0.13 + n).sin(); let old = b.a.pos; let y = damp(old.y, h, 0.35, dt); let yaw = f32::atan2(co * dir, -s * dir); b.a.yaw = yaw; b.a.pos = v3(p.x, y, p.z); b.a.speed = 11.0; b.a.want.roll = -0.42 * dir * (90.0 / b.wait).min(1.4); b.a.want.pitch = clamp((h - y) * 0.03, -0.2, 0.25); b.a.want.look = -0.25 * dir; b.a.flap_want = if (b.a.t * 0.11 + n * 0.37).fract() < 0.34 || h - y > 3.0 { 1.0 } else { 0.06 };
    }
    /// Move a herd somewhere else while nobody is looking (used when the story jumps forward).
    pub fn restage(&mut self, g: &Ground, id: usize, x: f32, z: f32, r: f32) { let m = self.herds[id].m.clone(); let n = m.len() as f32; for (k, i) in m.into_iter().enumerate() { let a = k as f32 * 2.4; let q = r * ((k as f32 + 0.5) / n).sqrt(); let b = &mut self.all[i]; if b.a.dead == 0.0 { b.a.place(g, x + a.cos() * q, z + a.sin() * q, a); b.a.speed = 0.0; b.a.update(g, 0.016); } } let h = &mut self.herds[id]; h.zone = (x, z, r * 0.7); h.way = (x, z); h.c = (x, z); h.st = St::Graze; h.route = vec![]; h.t = 0.0; }
}
#[allow(non_snake_case)]
pub fn KIND(k: usize) -> &'static Kind { &crate::species::KINDS[k] }
