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
    Spec { r: 1.15, turn: [0.7, 0.55], acc: 3.0, avoid: 1.6, walk: 1.1, run: 6.6, alert: 24.0, flee: 0.0, spread: 33.0 },
    Spec { r: 1.0, turn: [0.75, 0.7], acc: 2.8, avoid: 1.5, walk: 1.3, run: 8.6, alert: 34.0, flee: 15.0, spread: 42.0 },
    Spec { r: 0.45, turn: [1.7, 1.4], acc: 5.0, avoid: 0.8, walk: 1.0, run: 8.0, alert: 22.0, flee: 11.0, spread: 15.0 },
    Spec { r: 0.4, turn: [2.1, 1.7], acc: 6.5, avoid: 0.7, walk: 1.3, run: 13.0, alert: 38.0, flee: 21.0, spread: 20.0 },
    Spec { r: 0.0, turn: [0.5, 0.5], acc: 1.0, avoid: 0.0, walk: 11.0, run: 15.0, alert: 0.0, flee: 0.0, spread: 0.0 },
    Spec { r: 0.42, turn: [2.6, 2.2], acc: 9.0, avoid: 0.7, walk: 1.5, run: 9.6, alert: 0.0, flee: 0.0, spread: 0.0 },
    Spec { r: 2.3, turn: [0.28, 0.24], acc: 0.7, avoid: 2.6, walk: 1.75, run: 4.2, alert: 0.0, flee: 0.0, spread: 40.0 },
];
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum St { Graze, Alert, Flee, March, Hunt, Feed, Roar, Charge, Lose, Circle, Lunge, Back }
const KILL: (f32, f32) = (-118.0, -205.0);
const DEN: (f32, f32) = (170.0, -312.0);
#[derive(Clone, Copy, Default)]
struct Target { x: f32, z: f32, r: f32, tree: bool, live: bool }
#[derive(Default)]
struct Memory {
    alarm: f32, danger: (f32, f32), reply: f32, warning: f32, angry: f32,
    scent: f32, trail: (f32, f32), track: f32, exposed: bool, scan: f32,
    swing: f32, flank: f32, rush: f32, cover: Option<(f32, f32)>,
}
pub struct Beast { mind: Memory, pub a: Animal, pub herd: usize, slot: (f32, f32), wait: f32, phase: f32, graz: bool, rage: f32, charge: f32, hit: f32, say: f32, pub st: St, pub t: f32, seen: f32, pub tint: [f32; 3], pub burn: f32, pub home: (f32, f32), target: usize, pub young: bool, orbit: f32, was: (f32, f32), check: f32, dodge: f32, side: f32 }
pub struct Herd { pub kind: usize, pub m: Vec<usize>, pub zone: (f32, f32, f32), way: (f32, f32), pub st: St, t: f32, next: f32, from: (f32, f32), c: (f32, f32), hush: f32, route: Vec<(f32, f32)>, leg: usize, tick: f32 }
/// What the animals know about the player and the world this frame.
#[derive(Clone, Copy, Default)]
pub struct Senses { pub story: f32, pub sun: V3, pub p: V3, pub vel: V3, pub yaw: f32, pub visible: f32, pub noise: f32, pub alive: bool, pub title: bool, pub flare: Option<(f32, f32)>, pub panic: bool, pub heat: f32, pub now: f32 }
pub struct Hurt { pub amount: f32, pub kind: usize, pub push: V3 }
pub struct Life {
    targets: [Target; 32], wind_override: Option<(f32, f32)>, pub wind: (f32, f32), pub smell: f32,
    guarded: bool, carcass: (f32, f32),
    /// Animals moved by hand, for tests and staged scenes: which, speed, turn.
    pub puppet: Vec<(usize, f32, f32)>,
    pub all: Vec<Beast>, pub herds: Vec<Herd>, pub rng: Rng, pub chase: f32, pub raptors_up: bool, me: (f32, f32, bool) }
/// Things the rest of the game reacts to: sounds, dust, damage.
pub enum Say { Break(V3, usize, usize, f32), Smell(V3, usize), Step(V3, f32, f32, usize), Call(V3, usize, u8), Hurt(Hurt), Kill(V3) }

impl Life {
    pub fn new(g: &Ground) -> Life {
        let mut l = Life { guarded: true, carcass: KILL, targets: Default::default(), wind_override: None, wind: (0.0, 0.0), smell: 0.0, puppet: vec![], all: vec![], herds: vec![], rng: Rng(20261), chase: 0.0, raptors_up: false, me: (0.0, 0.0, false) };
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
        l.add(g, REX, -113.0, -202.0, -2.11, 1.0, usize::MAX); l.add(g, REX, -330.0, 10.0, 1.4, 0.94, usize::MAX);
        let n = l.all.len(); l.all[n - 2].st = St::Feed; l.all[n - 1].st = St::Graze;
        for i in 0..5 { let a = i as f32 * 1.3; l.add(g, RAPTOR, DEN.0 + a.cos() * 8.0, DEN.1 + a.sin() * 4.0, a, 0.94 + 0.05 * (i % 3) as f32, usize::MAX); let k = l.all.len() - 1; l.all[k].st = St::Graze; l.all[k].orbit = a; }
        for i in 0..7 { let a = i as f32 * 0.9; l.add(g, QUET, a.cos() * 90.0, 240.0 + a.sin() * 80.0, a, 1.0, usize::MAX); let k = l.all.len() - 1; let b = &mut l.all[k]; b.home = if i < 4 { (0.0, 250.0) } else { (110.0, -180.0) }; b.orbit = a; b.wait = 60.0 + i as f32 * 21.0; b.a.pos.y = 60.0 + i as f32 * 8.0; }
        // the carcass the first tyrannosaur is feeding on
        l.add(g, EDMO, KILL.0, KILL.1, 1.1, 0.96, usize::MAX); let k = l.all.len() - 1; l.all[k].a.dead = 1.0; l.all[k].a.dead_t = 4.0;   // long down, with a few seconds left to settle on its side
       
        // Keep original animal rows stable. Two pack stragglers wait near the kill.
        l.herd(g, ALAMO, 3, (-215.0, 80.0, 14.0), (-215.0, 80.0), 17.0, vec![]);
        for (j, x) in [-215.0, -234.0, -198.0].into_iter().enumerate() {
            let b = &mut l.all[k + 1 + j];
            b.home = (x, 79.0 + j as f32 * 5.0); b.a.place(g, b.home.0, b.home.1, 0.0);
            b.slot = ((x + 215.0) / 40.0, j as f32 * 0.12);
        }
        for x in [-133.0, -101.0] {
            l.add(g, RAPTOR, x, -216.0, 0.0, 0.92, usize::MAX);
        }
        l
    }
    fn add(&mut self, g: &Ground, kind: usize, x: f32, z: f32, yaw: f32, s: f32, herd: usize) {
        let r = &mut self.rng; let n = self.all.len(); let mut a = Animal::new(kind, s, n as u32 + 3); a.place(g, x, z, yaw); a.update(g, 0.016); let tint = [r.r(-0.16, 0.10), r.r(-0.06, 0.06), r.r(-0.2, 0.1)];
        self.all.push(Beast { mind: Memory { scan: (n % 12) as f32 * 0.017, ..Default::default() }, a, herd, slot: (r.r(-1.0, 1.0), r.r(-1.0, 1.0)), wait: r.r(0.0, 6.0), phase: r.f() * 100.0, graz: false, rage: 0.0, charge: 0.0, hit: 0.0, say: r.r(6.0, 40.0), st: St::Graze, t: 0.0, seen: 0.0, tint, burn: 0.0, home: (x, z), target: usize::MAX, young: s < 0.75, orbit: 0.0, was: (x, z), check: 1.0, dodge: -10.0, side: 1.0 });
    }
    fn herd(&mut self, g: &Ground, kind: usize, n: usize, zone: (f32, f32, f32), at: (f32, f32), spread: f32, route: Vec<(f32, f32)>) {
        let id = self.herds.len(); let first = self.all.len(); let march = !route.is_empty();
        for i in 0..n {
            let (a, d) = (self.rng.f() * 6.28, self.rng.f().sqrt() * spread * 0.9); let (mut x, mut z) = (at.0 + a.cos() * d, at.1 + a.sin() * d); let mut yaw = self.rng.f() * 6.28;
            let mut s = self.rng.r(0.88, 1.08); if (i % 4 == 3 || (kind == ALAMO && i == 2)) && kind != STRU { s = self.rng.r(0.42, 0.66); }
            if s < 0.75 { x = at.0 + (x - at.0) * 0.22; z = at.1 + (z - at.1) * 0.22; }
            if march { let k = i as f32; x = at.0 - k * 19.0 + 6.0 * (k * 2.0).sin(); z = at.1 + 2.0 * k + 5.0 * (k * 3.1).cos(); yaw = 1.55; }
            for _ in 0..12 { if self.all[first..].iter().all(|b| hyp(b.a.pos.x - x, b.a.pos.z - z) > SPEC[kind].r + KIND(kind).length * 0.72) { break; } x += self.rng.r(-7.0, 7.0); z += self.rng.r(-7.0, 7.0); }
            self.add(g, kind, x, z, yaw, s, id); if march { let k = self.all.len() - 1; self.all[k].slot = (-(i as f32) * 17.0, 3.0 * (i as f32 * 2.3).sin()); }
            else { let k = self.all.len() - 1; let w = SPEC[kind].spread * 0.78; if w > 0.0 { self.all[k].slot = (clamp((x - at.0) / w, -1.1, 1.1), clamp((z - at.1) / w, -1.1, 1.1)); } }
        }
        let sp = SPEC[kind].spread; let _ = sp; self.herds.push(Herd { kind, m: (first..first + n).collect(), zone, way: at, st: if march { St::March } else { St::Graze }, t: 0.0, next: 4.0 + self.rng.f() * 12.0, from: (0.0, 0.0), c: at, hush: 0.0, route, leg: 0, tick: 0.0 });
    }

    pub fn update(&mut self, g: &Ground, pl: &Plants, w: &Senses, dt: f32, out: &mut Vec<Say>) {
        // Player yaw looks down -Z. Animal yaw looks down +Z.
        let gust = 0.45 + 0.13 * (w.now * 0.24).sin();
        let angle = 0.22 * (w.now * 0.09).sin();
        self.wind = self.wind_override.unwrap_or((-angle.sin() * gust, -angle.cos() * gust));
        self.smell = 0.0;
        self.guarded = self.all.iter().any(|b| b.a.kind == REX && b.a.dead == 0.0 &&
            hyp(b.a.pos.x - self.carcass.0, b.a.pos.z - self.carcass.1) < 13.0);
        for h in 0..self.herds.len() { self.think(h, w, dt, out); }
        self.chase = 0.0; self.raptors_up = false; self.me = (w.p.x, w.p.z, w.alive && !w.title);
        for i in 0..self.all.len() {
            if self.all[i].a.dead != 0.0 { let b = &mut self.all[i]; b.a.speed = damp(b.a.speed, 0.0, 2.0, dt); b.a.turn = 0.0; continue; }
            if let Some(q) = self.puppet.iter().find(|q| q.0 == i) { let (v, t) = (q.1, q.2); let a = &mut self.all[i].a; a.speed = v; a.turn = t; continue; }
            self.all[i].t += dt; self.all[i].say -= dt; self.all[i].hit = (self.all[i].hit - dt).max(0.0);
            let b = &mut self.all[i];
            b.a.want.swing = 0.0; b.a.want.sniff = 0.0; b.a.want.scratch = 0.0;
            b.mind.angry = (b.mind.angry - dt).max(0.0);
            b.mind.scan -= dt;
            let scan = b.mind.scan <= 0.0;
            if scan { b.mind.scan += 0.22; }
            if (w.panic || (matches!(b.a.kind, STRU | RAPTOR | PACHY) && w.story > -18.0 + b.phase * 0.12)) && !b.a.k.flyer { self.escape(i, g, pl, w, dt, scan, out); continue; }
            if self.uneasy(i, w, dt, out) { continue; }
            if matches!(self.all[i].a.kind, REX | RAPTOR) { self.scent(i, w, dt, out); }
            match self.all[i].a.kind { REX => self.rex(i, g, pl, w, dt, out), RAPTOR => self.raptor(i, g, pl, w, dt, out), QUET => self.quet(i, g, w, dt), _ => self.member(i, g, pl, w, dt, out) }
            self.trample(i, w, out);
        }
        self.separate();
        for b in self.all.iter_mut() {
            if !b.a.k.flyer {
                let old = b.a.pos; b.a.step(dt); if b.a.dead == 0.0 { let r = SPEC[b.a.kind].r * b.a.s * 0.62; let mut p = b.a.pos; pl.each_solid(p.x, p.z, r, |s| { if s.top - p.y < 0.5 * b.a.s { return; } let (dx, dz) = (p.x - s.x, p.z - s.z); let d = hyp(dx, dz); let k = r + s.r; if d < 0.001 { p.x = s.x + k; } else if d < k { p.x = s.x + dx / d * k; p.z = s.z + dz / d * k; } }); // A missed charge or a stampede can carry an animal into the shallows.
                let floor = g.h(p.x, p.z);
                if floor < WATER - 0.72 && floor < g.h(old.x, old.z) {
                    p.x = old.x; p.z = old.z;
                    if b.charge > 0.0 { b.charge = 0.0; b.rage = -3.0; }
                }
                b.a.pos.x = p.x; b.a.pos.z = p.z; } }
            let far = hyp(b.a.pos.x - w.p.x, b.a.pos.z - w.p.z);
            b.a.update(g, dt); if far < 170.0 && b.a.speed.abs() > 0.2 { for k in 0..b.a.steps.len() { let (p, run) = b.a.steps[k]; out.push(Say::Step(p, b.a.k.length * b.a.s * (1.0 + run), run, b.a.kind)); } }
        }
    }

    pub fn command(&mut self, k: u32, a: f32, b: f32, c: f32) {
        let id = a as usize;
        match k {
            30 if a >= 0.0 && id < 32 => self.targets[id] = Target { x: b, z: c, live: true, r: 1.0, tree: false },
            31 if a >= 0.0 && id < 32 => { self.targets[id].r = b.max(0.0); self.targets[id].tree = c == 1.0; }
            32 => self.targets.fill(Target::default()),
            33 => { let (x, z) = a.sin_cos(); let v = clamp(b, 0.0, 1.0); self.wind_override = Some((-x * v, -z * v)); }
            34 if a >= 0.0 && id < self.all.len() => {
                let m = &mut self.all[id].mind;
                m.angry = clamp(m.angry + b * 8.0, 0.0, 16.0);
            }
            _ => {}
        }
    }
    fn scent(&mut self, i: usize, w: &Senses, dt: f32, out: &mut Vec<Say>) {
        let b = &mut self.all[i]; let p = b.a.pos;
        let (x, z) = (p.x - w.p.x, p.z - w.p.z);
        let d = hyp(x, z); let (u, v) = self.wind;
        let speed = hyp(u, v); let along = (x * u + z * v) / speed.max(0.001);
        let cross = (x * v - z * u).abs() / speed.max(0.001);
        let range = if b.a.kind == REX { 85.0 } else { 38.0 };
        let smell = if w.alive && !w.title && along > 0.0 {
            smooth(0.0, 0.15, speed) * smooth(range * (0.55 + speed), 0.0, d) *
                smooth(3.0 + along * 0.45, 0.0, cross)
        } else { 0.0 };
        if smell > 0.08 {
            if b.mind.track <= 0.0 { out.push(Say::Smell(p, i)); }
            b.mind.track = 5.0;
            // A nose gives a bearing, not a lock on a moving player.
            let step = along.min(10.0) / speed.max(0.001);
            b.mind.trail = (p.x - u * step, p.z - v * step);
        } else { b.mind.track -= dt; }
        b.mind.scent = smell; self.smell = self.smell.max(smell);
    }
    fn uneasy(&mut self, i: usize, w: &Senses, dt: f32, out: &mut Vec<Say>) -> bool {
        let b = &self.all[i]; let k = b.a.kind;
        if w.panic || w.story < -120.0 || k == QUET || b.charge > 0.0 || b.mind.swing > 0.0 ||
            matches!(b.st, St::Charge | St::Roar | St::Lunge | St::Flee) { return false; }
        let phase = b.phase; let p = b.a.pos;
        let cycle = (w.now + phase) % 15.0;
        if cycle > 8.0 * smooth(-120.0, 0.0, w.story) { return false; }
        if cycle < dt { out.push(Say::Call(b.a.head_pos, k, 2)); }
        self.face(i, p.x + 30.0, p.z - 30.0, dt, 1.0);
        self.pose(i, 0.32, 0.23, if cycle < 1.0 { 0.26 } else { 0.03 }, 0.0, 0.0);
        self.all[i].a.want.look = 0.2 * (phase + w.now).sin(); true
    }
    fn escape(&mut self, i: usize, g: &Ground, pl: &Plants, w: &Senses, dt: f32, scan: bool, out: &mut Vec<Say>) {
        let b = &mut self.all[i]; let p = b.a.pos; let k = b.a.kind;
        if b.st != St::Flee {
            b.st = St::Flee; b.t = 0.0;
            if b.phase < 22.0 { out.push(Say::Call(b.a.head_pos, k, 1)); }
        }
        if scan && w.heat > 0.01 { b.mind.exposed = pl.lit(g, b.a.centre, w.sun); }
        if b.mind.exposed && p.y > WATER {
            b.burn = (b.burn + dt * w.heat * (0.12 + b.phase * 0.0014)).min(1.0);
        }
        if b.burn >= 1.0 {
            b.a.dead = b.side; b.a.dead_t = 0.0; out.push(Say::Kill(p)); return;
        }
        let stumble = smooth(0.42, 0.98, b.burn) * (w.now * 5.0 + b.phase).sin().max(0.0);
        let (rz, rw) = river(p.x); let bank = rz + (p.z - rz).signum() * rw;
        let shelter = w.story > 6.0 && ((!b.mind.exposed && w.heat > 0.05) || (bank - p.z).abs() < 2.5);
        let initial = w.story < 4.0 + b.phase * 0.04;
        let tx = p.x + (b.phase * 2.1).sin() * 9.0;
        let speed = SPEC[k].run * (1.0 - stumble * 0.72) * if w.story > 28.0 { 0.38 } else { 1.0 };
        if shelter { self.halt(i, dt); } else { self.go(i, tx, if initial { p.z + 44.0 } else { bank }, speed, g, pl, dt, false); }
        self.pose(i, -0.25 * stumble, 0.1, 0.24, -stumble * 0.25, stumble * 0.55);
        self.all[i].a.want.roll = stumble * 0.31;
    }
    // Resolve contact even for resting neighbours. Solid contacts are resolved last.
    fn separate(&mut self) {
        for i in 0..self.all.len() {
            let (left, right) = self.all.split_at_mut(i); let a = &mut right[0].a;
            if a.k.flyer || a.dead != 0.0 { continue; }
            let r = SPEC[a.kind].r * a.s;
            for b in left {
                let b = &mut b.a; let x = a.pos.x - b.pos.x;
                if x.abs() > r + 2.6 || b.k.flyer || b.dead != 0.0 { continue; }
                let z = a.pos.z - b.pos.z; let gap = r + SPEC[b.kind].r * b.s;
                if x*x + z*z >= gap*gap { continue; }
                let d = hyp(x, z);
                let offset = if d < 0.001 { X * gap } else { v3(x, 0.0, z) * ((gap - d) / d) };
                let share = if a.kind == TRIKE && right[0].charge > 0.0 { 0.0 }
                    else if b.kind == TRIKE && b.speed > 3.0 { 1.0 } else { 1.0 - r / gap };
                a.pos += offset * share; b.pos += offset * (share - 1.0);
            }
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
        if !wild || g.h(px, pz) < WATER { let h1 = g.h(px + fx * (2.0 + sp), pz + fz * (2.0 + sp)); if h1 < WATER - 0.75 { let n = g.normal(px + fx * 5.0, pz + fz * 5.0); ax -= n.x * 6.0 + fx * 0.5; az -= n.z * 6.0 + fz * 0.5; } }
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
        let h = &mut self.herds[id]; let kind = h.kind; let sp = &SPEC[kind];
        h.t += dt; h.tick -= dt; h.hush -= dt;
        if h.tick > 0.0 || w.panic { return; }
        h.tick = 0.2;
        let mut n = 0; let mut c = (0.0, 0.0); let mut first = usize::MAX;
        for &i in &h.m {
            let a = &self.all[i].a; if a.dead != 0.0 { continue; }
            first = first.min(i); n += 1; c.0 += a.pos.x; c.1 += a.pos.z;
        }
        if n == 0 { return; }
        h.c = (c.0 / n as f32, c.1 / n as f32);
        // Only the closest observer starts a wave. A neighbour has to see an
        // animal already reacting on the previous tick before it can follow.
        let mut source = usize::MAX; let mut level = 0; let mut nearest = f32::MAX;
        let mut notice = |q: (f32, f32), alert: f32, flee: f32, player: bool| {
            for &i in &h.m {
                let b = &self.all[i]; if b.a.dead != 0.0 { continue; }
                let d = hyp(q.0 - b.a.pos.x, q.1 - b.a.pos.z);
                let angry = player && b.mind.angry > 0.0;
                let f = if d < flee { 2 } else if d < alert || angry { 1 } else { 0 };
                let score = if angry { -1.0 } else { d };
                if f > level || (f == level && f > 0 && score < nearest) {
                    level = f; source = i; nearest = score; h.from = q;
                }
            }
        };
        if w.alive && !w.title {
            notice((w.p.x, w.p.z), sp.alert * w.visible * (1.0 + w.noise * 0.55),
                sp.flee * (0.65 + 0.35 * w.visible) * (1.0 + w.noise * 0.5), true);
        }
        if kind != ALAMO {
            for b in &self.all { if b.a.kind == REX && b.a.dead == 0.0 {
                let r = if kind == STRU { 56.0 } else if kind == TRIKE { 0.0 } else { 26.0 + b.a.speed * 2.0 };
                notice((b.a.pos.x, b.a.pos.z), 65.0, r, false);
            } }
            if let Some(q) = w.flare { notice(q, 30.0, 24.0, false); }
        }
        if source != usize::MAX {
            let state = if level == 2 { St::Flee } else { St::Alert };
            if h.st != state && (h.st != St::Flee || h.t > 5.0) {
                h.st = state; h.t = 0.0;
                if h.hush <= 0.0 { h.hush = 4.0; out.push(Say::Call(self.all[source].a.head_pos, kind, 1)); }
            }
        } else if matches!(h.st, St::Alert | St::Flee) && h.t > 5.0 {
            h.st = if h.route.is_empty() { St::Graze } else { St::March }; h.t = 0.0;
        }
        let mut next = [false; crate::MAXA];
        for &i in &h.m {
            let b = &self.all[i]; if b.a.dead != 0.0 { continue; }
            next[i] = i == source || (source != usize::MAX && h.m.iter().any(|&j| {
                let other = &self.all[j]; other.a.dead == 0.0 && other.st == h.st &&
                    other.mind.alarm > 0.0 && other.t > 0.15 + b.phase * 0.004 &&
                    (other.a.pos - b.a.pos).flat() < 26.0 + h.t.min(8.0) * 5.0
            }));
        }
        for &i in &h.m {
            let b = &mut self.all[i]; if b.a.dead != 0.0 { continue; }
            b.mind.alarm = (b.mind.alarm - h.tick).max(0.0);
            if next[i] {
                b.mind.danger = h.from;
                b.mind.alarm = if h.st == St::Flee { 4.0 } else { 2.0 } + b.phase * 0.015;
                if b.st != h.st {
                    b.st = h.st; b.t = 0.0;
                    if i != source && b.phase < 35.0 { b.mind.reply = 0.3 + b.phase * 0.021; }
                }
            } else if b.mind.alarm <= 0.0 {
                if b.st == St::Flee { b.st = St::Alert; b.mind.alarm = 2.0 + b.phase * 0.02; b.t = 0.0; }
                else { b.st = if h.route.is_empty() { St::Graze } else { St::March }; }
            }
        }
        if h.st == St::March {
            let q = h.route[h.leg]; let p = self.all[first].a.pos;
            if hyp(p.x - q.0, p.z - q.1) < 9.0 {
                h.leg += 1;
                if h.leg >= h.route.len() {
                    h.route.clear(); h.leg = 0; h.st = St::Graze; h.t = 0.0;
                    let n = h.m.len() as f32; for (j, &i) in h.m.iter().enumerate() { let (a, d) = (j as f32 * 2.4 + self.rng.r(-0.3, 0.3), ((j as f32 + 0.5) / n).sqrt() * 0.9); self.all[i].slot = (d * a.cos(), d * a.sin()); }
                }
            }
        }
        if h.st == St::Graze {
            h.next -= h.tick;
            if h.next <= 0.0 {
                h.next = self.rng.r(22.0, 34.0);
                let angle = self.rng.f() * 6.28; let r = h.zone.2 * 0.36;
                h.way = (h.zone.0 + angle.sin() * r, h.zone.1 + angle.cos() * r);
            }
        }
    }

    // The horn tips sweep a short strip. A tail sweeps the rear sector once.
    fn strike_targets(&mut self, i: usize, g: &Ground, tail: bool, out: &mut Vec<Say>) {
        let a = &self.all[i].a; let (fx, fz) = a.yaw.sin_cos();
        for (id, q) in self.targets.iter_mut().enumerate() {
            if !q.live || q.tree != tail { continue; }
            let (x, z) = (q.x - a.pos.x, q.z - a.pos.z);
            let f = x * fx + z * fz; let side = (x * fz - z * fx).abs();
            let hit = if tail { f <= q.r && hyp(x, z) <= a.k.length * a.s * 0.48 + q.r }
                else { f >= -q.r && f < a.k.length * a.s * 0.43 + q.r && side < SPEC[TRIKE].r * a.s + q.r };
            if hit {
                q.live = false;
                out.push(Say::Break(v3(q.x, g.h(q.x, q.z), q.z), id, a.kind, if tail { a.k.length * a.s * 0.48 } else { a.speed }));
            }
        }
    }
    fn tail(&mut self, i: usize, g: &Ground, w: &Senses, dt: f32, out: &mut Vec<Say>) -> bool {
        let b = &mut self.all[i]; let p = b.a.pos; let (fx, fz) = b.a.yaw.sin_cos();
        let (x, z) = (w.p.x - p.x, w.p.z - p.z); let distance = hyp(x, z);
        let behind = x * fx + z * fz < -0.15 * distance && distance < b.a.k.length * b.a.s * 0.55;
        // a flare that burns close behind it counts as well
        let fire = w.flare.map(|q| (q.0 - p.x, q.1 - p.z)).filter(|q| { let d = hyp(q.0, q.1); q.0 * fx + q.1 * fz < -0.15 * d && d < b.a.k.length * b.a.s * 0.55 });
        if b.mind.swing <= 0.0 && b.hit <= 0.0 && (fire.is_some() || w.alive && !w.title && behind && (w.noise > 0.21 || b.mind.angry > 0.0)) {
            let (x, z) = fire.unwrap_or((x, z)); b.mind.swing = 2.2; b.mind.flank = if x * fz > z * fx { 1.0 } else { -1.0 };
            out.push(Say::Call(b.a.head_pos, ALAMO, 3));
        }
        if b.mind.swing <= 0.0 { return false; }
        let t = 2.2 - b.mind.swing; b.mind.swing -= dt;
        let side = b.mind.flank;
        if t < 1.45 && t + dt >= 1.45 {
            b.hit = 4.0;
            if behind && w.alive && !w.title {
                out.push(Say::Hurt(Hurt { amount: 36.0, kind: ALAMO, push: v3(fz*side*7.0, 2.0, -fx*side*7.0) }));
            }
            self.strike_targets(i, g, true, out);
        }
        self.halt(i, dt); self.pose(i, 0.2, -0.15, 0.18, 0.0, 0.0);
        let a = &mut self.all[i].a;
        a.want.look = side * 1.1; a.want.tail = 0.32 * smooth(1.6, 0.9, t);
        a.want.swing = side * lerp(-0.7, 1.0, smooth(1.0, 1.6, t)) * smooth(2.2, 1.6, t);
        true
    }
    fn defend(&mut self, i: usize, g: &Ground, w: &Senses, dt: f32, out: &mut Vec<Say>) -> bool {
        let b = &self.all[i]; let pos = b.a.pos; let d = (pos - w.p).flat();
        if b.charge > 0.0 {
            let b = &mut self.all[i]; b.charge -= dt;
            b.a.turn = 0.0; b.a.speed = (b.a.speed + SPEC[TRIKE].acc * dt).min(SPEC[TRIKE].run);
            b.a.want.look = 0.0;
            let over = b.charge <= 0.0; let hid = b.herd;
            if b.a.speed > 1.0 { self.strike_targets(i, g, false, out); }
            // once it has made its point, the whole herd gives you a moment
            if over { for j in 0..self.all.len() { let b = &mut self.all[j]; if b.herd == hid { b.rage = b.rage.min(-4.5); b.mind.warning = 0.0; } } }
            self.pose(i, -0.2, -0.42, 0.0, 0.0, 0.0); return true;
        }
        let h = &self.herds[b.herd];
        let angry = b.mind.angry > 0.0;
        let closer = h.m.iter().any(|&j| {
            let other = &self.all[j]; j != i && other.a.dead == 0.0 && !other.young &&
                (other.charge > 0.0 || other.mind.angry > b.mind.angry ||
                (other.mind.angry == b.mind.angry && (other.a.pos - w.p).flat() < d && other.rage >= 0.0))
        });
        if !w.alive || w.title || b.rage < 0.0 || closer || (!angry && (b.st != St::Alert || d > 18.0)) {
            let b = &mut self.all[i]; b.rage = (b.rage + dt).min(0.0); b.mind.warning = 0.0; return false;
        }
        let angle = self.face(i, w.p.x, w.p.z, dt, 1.8);
        let b = &mut self.all[i];
        if b.mind.warning == 0.0 { out.push(Say::Call(b.a.head_pos, TRIKE, 3)); }
        b.mind.warning += dt;
        let t = b.mind.warning;
        if t > 1.0 && t < 1.7 && angle < 0.45 && d > 5.0 { b.a.speed = 2.8; }
        if t > 2.7 && angle < 0.085 && d < 27.0 {
            b.charge = (d + 9.0) / SPEC[TRIKE].run + 1.1;
            b.a.yaw = f32::atan2(w.p.x - pos.x, w.p.z - pos.z); b.a.turn = 0.0;
            b.mind.angry = 0.0; out.push(Say::Call(b.a.head_pos, TRIKE, 4));
        }
        self.pose(i, -0.12, -0.35 + 0.16 * (t * 4.0).sin(), 0.12, 0.0, 0.0);
        self.all[i].a.want.look = 0.0; true
    }
    fn member(&mut self, i: usize, g: &Ground, pl: &Plants, w: &Senses, dt: f32, out: &mut Vec<Say>) {
        let hid = self.all[i].herd;
        if hid == usize::MAX { self.halt(i, dt); return; }
        let kind = self.all[i].a.kind; let sp = &SPEC[kind];
        let young = self.all[i].young;
        if kind == ALAMO && !young && self.tail(i, g, w, dt, out) { return; }
        if kind == TRIKE && !young && self.defend(i, g, w, dt, out) { return; }
        let h = &self.herds[hid]; let (way, lead, route) = (h.way, h.m[0], h.route.get(h.leg).copied());
        let b = &mut self.all[i]; let (t, id, phase, pos) = (b.a.t, i as f32, b.phase, b.a.pos);
        let (st, from, slot) = (b.st, b.mind.danger, b.slot);
        let reply = b.mind.reply > 0.0 && b.mind.reply <= dt;
        b.mind.reply -= dt;
        if reply || b.say <= 0.0 {
            b.say = self.rng.r(26.0, 66.0);
            out.push(Say::Call(b.a.head_pos, kind, if st == St::Flee { 1 } else { 0 }));
            if !reply {
                let j = h.m[(i - lead + 1) % h.m.len()];
                self.all[j].mind.reply = 0.6 + phase * 0.013;
            }
        }
        let (cx, cz) = h.c;
        let day = (w.now + hid as f32 * 17.0) % 96.0;
        let rank = i - lead;
        let grazing = st == St::Graze;
        let sentry = (w.now / 7.0) as usize % h.m.len();
        let watch = rank == sentry || (rank + 3) % h.m.len() == sentry;
        let west = kind == ALAMO && h.zone.0 < -180.0;
        let (mut sx, mut sz) = if young { (cx + slot.0 * 2.5, cz + slot.1 * 2.5) }
            else { (way.0 + slot.0 * sp.spread * 0.78, way.1 + slot.1 * sp.spread * 0.78) };
        if west {
            let home = self.all[i].home;
            // The central browser keeps its tail within reach of the drop.
            // The other two move between the crowns on either side.
            if rank == 0 {
                sx = home.0; sz = home.1;
            } else {
                sx = home.0 + slot.0 * 8.0;
                sz = home.1 + if (t + phase) % 56.0 < 28.0 { 15.0 } else { -12.0 };
            }
        }
        if grazing && kind == PACHY && rank < 2 && day % 42.0 < 15.0 {
            let other = &self.all[lead + 1 - rank].a;
            if other.dead == 0.0 {
                let q = other.pos; let d = (q - pos).flat(); let cycle = day % 42.0;
                self.look(i, q + Y * 1.6);
                if cycle < 5.0 && d < 7.0 {
                    self.go(i, q.x + pos.z - q.z, q.z + q.x - pos.x, 1.7, g, pl, dt, false);
                    self.pose(i, 0.26, 0.14, 0.2, 0.0, 0.0);
                } else if d > 3.0 {
                    self.go(i, q.x, q.z, if cycle > 8.0 { 4.5 } else { 1.6 }, g, pl, dt, false);
                    self.pose(i, -0.36, -0.5, 0.0, -0.09, 0.0);
                } else {
                    self.face(i, q.x, q.z, dt, 2.0);
                    if self.all[i].hit <= 0.0 {
                        self.all[i].a.shake = 0.5; self.all[i].hit = 3.0; self.all[i].a.speed = -1.4;
                        out.push(Say::Call(pos, PACHY, 3));
                    } else { self.all[i].a.shake *= 0.88; }
                    self.pose(i, -0.22, -0.4, 0.0, 0.0, 0.0);
                }
                return;
            }
        }
        if grazing && kind == EDMO && h.zone.1 < 100.0 && h.zone.1 > 0.0 {
            // Stagger arrivals. The next group waits on the bank.
            let x = h.zone.0 + slot.0 * 19.0;
            let (rz, rw) = river(x); let turn = (w.now + 96.0 - (rank % 3) as f32 * 15.0) % 96.0;
            if turn < 51.0 {
                let z = rz + rw + 1.4;
                if hyp(pos.x - x, pos.z - z) > 3.0 {
                    self.go(i, x, z, sp.walk * 1.25, g, pl, dt, false);
                    self.pose(i, 0.06, 0.0, 0.0, 0.0, 0.0);
                } else {
                    self.face(i, x, rz, dt, 1.1);
                    let up = (turn + phase) % 6.0 > 4.7;
                    self.pose(i, if up { 0.12 } else { -0.76 }, if up { 0.0 } else { -0.78 }, 0.07, -0.08, 0.12);
                }
                self.all[i].a.want.look = 0.12 * (t + phase).sin(); return;
            }
        }
        if grazing && !west && kind != ALAMO {
            if day > 76.0 + phase * 0.08 && day < 92.0 && !watch && (pos - v3(cx,0.0,cz)).flat() < sp.spread {
                self.halt(i, dt); self.pose(i, -0.12, -0.06, 0.0, 0.0, 0.0);
                self.all[i].a.want.lie = 0.85; self.all[i].a.want.look = (t * 0.4 + phase).sin() * 0.42; return;
            }
            if day > 32.0 + phase * 0.06 && day < 56.0 && !young && rank >= 3 {
                let front = self.all[i - 3].a.pos;
                let gap = sp.r * 4.0 + 2.0 + slot.0;
                let dir = self.all[i - 3].a.yaw;
                sx = front.x - dir.sin() * gap + slot.0 * 3.0; sz = front.z - dir.cos() * gap + slot.1 * 3.0;
            }
            if watch && hyp(pos.x - cx, pos.z - cz) < sp.spread {
                self.halt(i, dt); self.pose(i, 0.31, 0.08, 0.0, 0.0, 0.0);
                self.all[i].a.want.look = (t * 0.72 + phase).sin() * 0.96; return;
            }
        }
        let d = hyp(sx - pos.x, sz - pos.z);
        match st {
            St::March => { // single file behind the leader
                let q = route.unwrap_or(way); if i == lead { self.go(i, q.0, q.1, sp.walk, g, pl, dt, false); } else { let p = self.all[i - 1].a.pos; let gap = hyp(p.x - pos.x, p.z - pos.z); let want = 17.0 * (self.all[i].a.s + self.all[i - 1].a.s) * 0.5; self.go(i, p.x + slot.1, p.z, sp.walk * clamp((gap / want).powi(2), 0.35, 1.7), g, pl, dt, false); }
                self.pose(i, 0.10 * (t * 0.23 + id).sin(), 0.05 * (t * 0.31 + id).sin(), 0.0, 0.0, 0.0); self.all[i].a.want.look = (t * 0.17 + id * 1.7).sin() * 0.45;
            }
            St::Flee => {
                let (x, z) = (cx - from.0, cz - from.1); let l = hyp(x, z).max(1.0);
                let lane = if young { 2.0 } else { sp.spread * 0.48 };
                let v = sp.run * (0.86 + 0.24 * hash2(i as i32, 3, 8)) * smooth(-0.5, 2.0, self.all[i].mind.alarm);
                self.go(i, cx + x/l * 40.0 + slot.0 * lane, cz + z/l * 40.0 + slot.1 * lane, v, g, pl, dt, false);
                self.pose(i, -0.10, 0.05, 0.05, 0.0, 0.0);
                self.all[i].a.want.look = if self.all[i].mind.alarm < 1.5 { slot.0.signum() } else { 0.0 };
            }
            St::Alert => {
                let (x, z) = (from.0 - cx, from.1 - cz); let l = hyp(x, z).max(0.1);
                let (mut tx, mut tz) = (cx + slot.0 * 2.0, cz + slot.1 * 2.0);
                if !young {
                    if kind == TRIKE {
                        let angle = (rank as f32 * 2.4) + slot.1 * 0.18;
                        let radius = 5.0 + h.m.len() as f32 * 0.45 + slot.0;
                        tx = cx + angle.sin() * radius; tz = cz + angle.cos() * radius;
                    } else {
                        tx = cx + x / l * 5.0 + slot.0 * 8.0; tz = cz + z / l * 5.0 + slot.1 * 8.0;
                    }
                }
                if hyp(pos.x - tx, pos.z - tz) > 3.0 && self.all[i].mind.alarm > 1.2 {
                    self.go(i, tx, tz, sp.walk * 1.75, g, pl, dt, false);
                } else if kind == TRIKE && !young {
                    self.face(i, 2.0 * tx - cx, 2.0 * tz - cz, dt, 1.4);
                } else { self.face(i, from.0, from.1, dt, 1.2); }
                self.look(i, v3(from.0, pos.y + 1.4, from.1));
                self.pose(i, if kind == EDMO { 0.32 } else { 0.12 }, 0.06, 0.06, 0.0, 0.0);
            }
            _ => {
                let lim = if young { 3.5 } else if west && rank > 0 { 5.0 }
                    else { (if self.all[i].graz { 6.0 } else { 3.0 }) + sp.spread * 0.08 };
                if d > lim { self.all[i].graz = false; self.go(i, sx, sz, sp.walk * clamp(d / 14.0, 0.6, 1.3), g, pl, dt, false); self.pose(i, 0.0, 0.0, 0.0, 0.0, 0.0); self.all[i].a.want.look = (t * 0.35 + id).sin() * 0.35; }
                else {
                    self.all[i].graz = true; self.halt(i, dt); let c = (t * 0.085 + self.all[i].phase).fract();
                    if kind == ALAMO { // reaching into a tree crown, or sweeping low
                        let up = (t * 0.05 + id).sin(); self.pose(i, 0.26 + 0.14 * up, 0.12 * (t * 0.4 + id).sin(), 0.08 * (t * 2.2).sin().max(0.0), 0.0, 0.0); self.all[i].a.want.look = (t * 0.11 + id * 2.0).sin() * 0.7;
                    } else if c < 0.66 { let bob = (t * if kind == STRU { 3.2 } else { 1.7 }).sin(); match kind { STRU => self.pose(i, -1.35 + 0.10 * bob, -0.9 + 0.2 * bob, 0.05 * bob.max(0.0), 0.0, 0.0), PACHY => self.pose(i, -0.85, -0.6 + 0.06 * bob, 0.0, 0.0, 0.0), TRIKE => self.pose(i, -0.30, -0.50 + 0.05 * bob, 0.12 * bob.max(0.0), 0.0, 0.05), _ => self.pose(i, -0.62, -0.75 + 0.06 * bob, 0.13 * bob.max(0.0), -0.05, 0.0) }
                        self.all[i].a.want.look = (t * 0.22 + id * 2.0).sin() * 0.5; self.all[i].wait -= dt; if self.all[i].wait < 0.0 { self.all[i].wait = self.rng.r(7.0, 20.0); 
                            // wander on to the next mouthful, but not into a neighbour's
                            let (a, b) = (clamp(slot.0 + self.rng.r(-0.4, 0.4), -1.1, 1.1), clamp(slot.1 + self.rng.r(-0.4, 0.4), -1.1, 1.1)); let room = self.all[i].a.k.length * 0.8 * self.all[i].a.s / (sp.spread * 0.78);
                            if self.herds[hid].m.iter().all(|&j| { let q = self.all[j].slot; j == i || self.all[j].young || hyp(q.0 - a, q.1 - b) > room }) { self.all[i].slot = (a, b); } } }
                    else { self.pose(i, 0.08, 0.05, if kind == EDMO || kind == TRIKE { 0.07 * (t * 5.0).sin().max(0.0) } else { 0.0 }, 0.0, 0.0); self.all[i].a.want.look = (t * 0.5 + id).sin() * 0.8; if c > 0.72 && c < 0.92 && ((t * 0.085 + self.all[i].phase) as i32 + i as i32) % 5 == 0 { self.all[i].a.want.scratch = 1.0; } }
                }
            }
        }
    }
    /// Running bodies hurt.
    fn trample(&mut self, i: usize, w: &Senses, out: &mut Vec<Say>) {
        let b = &self.all[i]; let k = b.a.kind; if (b.charge <= 0.0 && (b.st != St::Flee || b.t < 0.9)) || !w.alive || w.title || b.hit > 0.0 || b.a.speed < 3.2 || k == QUET || k == REX || k == RAPTOR { return; } let p = b.a.pos; let r = SPEC[k].r * b.a.s; let (fx, fz) = b.a.yaw.sin_cos(); let (dx, dz) = (w.p.x - p.x, w.p.z - p.z); let f = dx * fx + dz * fz; let s = (dx * fz - dz * fx).abs(); let nose = b.a.k.length * 0.36 * b.a.s;
        if f > -nose * 0.6 && f < nose && s < r * 0.8 + 0.3 { let amt = match k { TRIKE => 38.0, EDMO => 30.0, ALAMO => 52.0, PACHY => 20.0, _ => 10.0 } * b.a.s * (if w.panic { 0.55 } else { 1.0 }); let push = v3(fx * 6.0 + fz * (if (dx * fz - dz * fx) > 0.0 { 2.0 } else { -2.0 }), 2.6, fz * 6.0); out.push(Say::Hurt(Hurt { amount: amt, kind: k, push })); self.all[i].hit = 2.5; }
    }

    // ---- the tyrannosaurs
    fn rex(&mut self, i: usize, g: &Ground, pl: &Plants, w: &Senses, dt: f32, out: &mut Vec<Say>) {
        let pos = self.all[i].a.pos; let t = self.all[i].a.t; let head = self.all[i].a.head_pos; let d = hyp(w.p.x - pos.x, w.p.z - pos.z); let st = self.all[i].st; let home = self.all[i].home;
        // sight, hearing and smell add up; hiding still and low drains it again
        let mut gain = -0.16; if w.alive && !w.title { let ang = wrap(f32::atan2(w.p.x - head.x, w.p.z - head.z) - self.all[i].a.yaw).abs(); let front = smooth(2.2, 0.7, ang); let r = 46.0; let feed = if st == St::Feed { 0.55 } else { 1.0 }; if d < 90.0 { gain += clamp(1.0 - d / (r * w.visible.max(0.25)), 0.0, 1.0) * front * 1.5 * feed + w.noise * clamp(1.0 - d / 40.0, 0.0, 1.0) * 0.75 * feed + (if d < 4.0 || (d < 9.0 && w.visible > 0.5) { 0.9 } else { 0.0 }); } if self.chase > 0.0 { gain -= 0.1; } }
        if self.all[i].mind.angry > 0.0 && w.alive { gain += 1.0; }
        self.all[i].seen = clamp(self.all[i].seen + gain * dt, 0.0, 1.2); let seen = self.all[i].seen; self.chase = self.chase.max(if d < 120.0 { seen.min(0.99) } else { 0.0 });
        if let Some(q) = w.flare { let fd = hyp(q.0 - pos.x, q.1 - pos.z); if fd < 70.0 { self.all[i].seen = (seen - dt * 0.8).max(0.0); if st != St::Back { self.all[i].st = St::Back; self.all[i].t = 0.0; } self.look(i, v3(q.0, pos.y + 1.0, q.1)); self.pose(i, 0.0, -0.1, 0.12, 0.0, 0.0); if fd > 7.0 { self.go(i, q.0, q.1, 2.6, g, pl, dt, false); } else { self.halt(i, dt); } return; } }
        if seen >= 1.0 && !matches!(st, St::Charge | St::Roar | St::Lose) && d < 48.0 {
            self.all[i].st = St::Roar; self.all[i].t = 0.0;
            out.push(Say::Call(head, REX, 3)); return;
        }
        if !matches!(st, St::Roar | St::Charge | St::Lose) {
            if self.all[i].mind.track > 0.0 && seen < 1.0 && self.near_dist(i, home.0, home.1) < 85.0 {
                let q = self.all[i].mind.trail;
                self.pose(i, -0.48, -0.34, 0.04, -0.08, 0.0);
                self.all[i].a.want.sniff = 1.0; self.all[i].a.want.look = 0.36 * (t * 2.2).sin();
                self.go(i, q.0, q.1, 2.1, g, pl, dt, false);
                if st == St::Feed { self.all[i].st = St::Back; self.all[i].t = 0.0; }
                return;
            }
            if let Some(j) = self.all.iter().enumerate().position(|(j,b)| j != i && b.a.kind == REX &&
                b.a.dead == 0.0 && (b.a.pos - pos).flat() < 19.0) {
                let q = self.all[j].a.pos;
                if self.all[i].hit <= 0.0 { self.all[i].hit = 6.0; out.push(Say::Call(head, REX, 3)); }
                self.pose(i, 0.2, 0.1, 0.45, 0.0, 0.0);
                if self.all[i].hit > 3.0 || i < j { self.face(i, q.x, q.z, dt, 1.5); }
                else { self.go(i, pos.x * 2.0 - q.x, pos.z * 2.0 - q.z, 3.0, g, pl, dt, false); }
                return;
            }
        }
        // The roaming animal visits the ford before challenging the kill's owner.
        // Use the shallow crossing in both directions.
        let visitor = self.all[i].home.1 > -180.0;
        if visitor && !matches!(st, St::Roar | St::Charge | St::Lose) {
            let cycle = w.now % 480.0;
            let (rz, _) = river(-24.0);
            if cycle > 55.0 && cycle < 405.0 {
                let outbound = cycle < 255.0; if !outbound { self.all[i].mind.warning = 0.0; }
                let side = if outbound { 1.0 } else { -1.0 };
                let bank = (pos.z - rz) * side;
                let q = if bank > 9.0 { (-24.0, rz + side * 6.0) }
                    else if bank > -12.0 { (-24.0, rz - side * 16.0) }
                    else if outbound { KILL } else { home };
                if outbound && bank.abs() < 10.0 && self.all[i].mind.warning < 5.0 {
                    self.all[i].mind.warning += dt; self.face(i, -24.0, rz, dt, 1.0);
                    self.pose(i, -0.76, -0.82, 0.08, -0.14, 0.2);
                } else {
                    self.go(i, q.0, q.1, 2.6, g, pl, dt, false);
                    self.pose(i, -0.18, -0.11, 0.04, 0.0, 0.0);
                    self.all[i].a.want.sniff = 0.6;
                }
                self.all[i].st = St::Back; self.all[i].t = 0.0; return;
            }
        }
        // it will not leave its kill far behind: past this distance it gives up, unless you are right under its nose
        let far = hyp(pos.x - home.0, pos.z - home.1) > 85.0; if far && d > 7.0 && (st == St::Lose || st == St::Back) { self.all[i].seen = self.all[i].seen.min(0.25); }
        match st {
            St::Feed => { let b = (t * 1.3).sin(); self.halt(i, dt); let (cx, cz) = if home.1 < -180.0 { KILL } else { self.carcass };
                if self.all[i].t > 18.0 {
                    if let Some(q) = self.all.iter().filter(|b| b.a.kind == RAPTOR && b.a.dead == 0.0 &&
                        (b.a.pos - pos).flat() < 27.0).map(|b| b.a.pos).next() {
                        self.look(i, q); self.pose(i, 0.15, 0.0, 0.28, 0.0, 0.0);
                        self.go(i, q.x, q.z, 4.0, g, pl, dt, false);
                        if self.all[i].t > 25.0 { self.all[i].st = St::Back; self.all[i].t = 0.0; }
                        return;
                    }
                    self.all[i].st = St::Back; self.all[i].t = 0.0;
                }
                 self.face(i, cx, cz, dt, 0.5); let up = (t * 0.09).fract() > 0.72 || seen > 0.30; if up { self.pose(i, 0.10, 0.0, 0.05, 0.0, 0.0); if seen > 0.3 { self.look(i, w.p + v3(0.0, 1.0, 0.0)); } else { self.all[i].a.want.look = (t * 0.6).sin() * 0.8; } } else { self.pose(i, -0.78, -0.85 + 0.12 * b, 0.25 * b.max(0.0), -0.16, 0.25); self.all[i].a.want.look = 0.1 * b; self.all[i].a.shake = 0.16 * (t * 0.7).sin().max(0.0); } if seen >= 1.0 { self.all[i].st = St::Roar; self.all[i].t = 0.0; self.all[i].a.shake = 0.0; out.push(Say::Call(head, REX, 3)); } }
            St::Roar => { self.face(i, w.p.x, w.p.z, dt, 2.2); self.look(i, w.p + v3(0.0, 1.2, 0.0)); let tt = self.all[i].t; self.pose(i, 0.12, 0.10, if tt < 1.7 { 0.62 } else { 0.1 }, 0.0, 0.0); if tt > 2.0 { self.all[i].st = St::Charge; self.all[i].t = 0.0; } }
            St::Charge => { let e = self.look(i, w.p + v3(0.0, 1.0, 0.0)); let lead = w.p + w.vel * clamp(d / 14.0, 0.0, 0.8); let open = smooth(9.0, 4.0, d); self.pose(i, -0.10 - 0.42 * open, e * 0.7 - 0.05, 0.16 + 0.42 * open, -0.05 * open, 0.0); let v = SPEC[REX].run * smooth(0.0, 1.8, self.all[i].t).max(0.4); self.go(i, lead.x, lead.z, v, g, pl, dt, true); let m = self.all[i].a.mouth;
                if w.alive && hyp(m.x - w.p.x, m.z - w.p.z) < 2.1 && self.all[i].hit <= 0.0 { let (fx, fz) = self.all[i].a.yaw.sin_cos(); out.push(Say::Hurt(Hurt { amount: 58.0, kind: REX, push: v3(fx * 8.0, 3.5, fz * 8.0) })); self.all[i].hit = 2.2; self.all[i].a.shake = 0.6; } if self.all[i].hit < 1.2 { self.all[i].a.shake = 0.0; }
                if !w.alive || self.all[i].t > 6.0 || d > 95.0 || (far && d > 7.0) || (seen < 0.35 && self.all[i].t > 5.0) { self.all[i].st = St::Lose; self.all[i].t = 0.0; } }
            St::Lose => { self.halt(i, dt); self.pose(i, 0.15, 0.05, 0.06, 0.0, 0.0); self.all[i].a.want.look = (t * 0.9).sin() * 1.0; if seen >= 1.0 && self.all[i].t > 4.0 && !far { out.push(Say::Call(head, REX, 3)); self.all[i].st = St::Roar; self.all[i].t = 0.0; } else if self.all[i].t > 6.0 { self.all[i].st = St::Back; self.all[i].t = 0.0; self.all[i].seen = 0.2; } }
            St::Back => { self.pose(i, 0.0, 0.0, 0.0, 0.0, 0.0); self.all[i].a.want.look = (t * 0.4).sin() * 0.5; let l = self.go(i, home.0, home.1, 1.9, g, pl, dt, false); if seen >= 1.0 && l < 60.0 { self.all[i].st = St::Roar; self.all[i].t = 0.0; out.push(Say::Call(head, REX, 3)); } if l < 5.0 { self.all[i].st = if home.1 < 0.0 { St::Feed } else { St::Graze }; self.all[i].t = 0.0; } }
            St::Hunt => {
                let k = self.all[i].target;
                if k >= self.all.len() || self.all[k].a.dead != 0.0 {
                    self.all[i].st = St::Back; self.all[i].t = 0.0; return;
                }
                let p = self.all[k].a.pos; let l = (p - pos).flat();
                let b = &mut self.all[i];
                if l < 31.0 || b.mind.rush > 0.0 { b.mind.rush += dt; }
                let rush = b.mind.rush;
                if rush == 0.0 && (b.mind.cover.is_none() || b.mind.scan <= dt) {
                    // Follow the shaded edge of a clearing while closing.
                    let dir = (p - pos).norm(); let side = v3(dir.z, 0.0, -dir.x);
                    let mut best = -1.0;
                    for offset in [-6.0_f32, 0.0, 6.0] {
                        let q = pos + dir * 13.0 + side * offset;
                        let score = g.shade(q.x, q.z) - offset.abs() * 0.02;
                        if score > best { best = score; b.mind.cover = Some((q.x, q.z)); }
                    }
                }
                let q = if rush > 0.0 { (p.x, p.z) } else { b.mind.cover.unwrap_or((p.x, p.z)) };
                self.look(i, p + Y * 2.0);
                self.pose(i, -0.26, -0.13, if l < 9.0 { 0.5 } else { 0.08 }, -0.06, 0.0);
                self.all[i].a.want.sniff = if rush > 0.0 { 0.0 } else { 0.75 };
                self.go(i, q.0, q.1, if rush > 0.8 { SPEC[REX].run } else { 2.0 }, g, pl, dt, false);
                if rush > 0.8 && (self.all[i].a.mouth - p).flat() < 2.4 {
                    self.all[k].a.dead = 1.0; self.all[k].a.dead_t = 0.0;
                    out.push(Say::Call(self.all[k].a.head_pos, EDMO, 4)); out.push(Say::Kill(p));
                    self.all[i].st = St::Feed; self.all[i].t = 0.0;
                    self.all[i].home = (pos.x, pos.z); self.carcass = (p.x, p.z);
                } else if rush > 6.0 || self.all[i].t > 38.0 {
                    self.all[i].st = St::Lose; self.all[i].t = 0.0;
                }
            }
            _ => {
                let (rz, rw) = river(pos.x); let shore = rz + (pos.z - rz).signum() * (rw + 3.0);
                if (pos.z - shore).abs() < 5.0 {
                    self.face(i, pos.x, rz, dt, 1.0); self.pose(i, -0.7, -0.8, 0.09, -0.15, 0.2);
                } else {
                    self.go(i, pos.x, shore, SPEC[REX].walk, g, pl, dt, false);
                    self.pose(i, -0.35, -0.17, 0.04, 0.0, 0.0);
                    self.all[i].a.want.sniff = 0.8; self.all[i].a.want.look = (t * 1.2).sin() * 0.55;
                }
                if self.all[i].t > 9.0 {
                    let mut best = (f32::MAX, usize::MAX);
                    for (k, b) in self.all.iter().enumerate() {
                        if b.a.kind != EDMO || b.a.dead != 0.0 || b.herd == usize::MAX { continue; }
                        let q = b.a.pos - pos;
                        let scent = (q.x * self.wind.0 + q.z * self.wind.1).min(0.0);
                        let cost = q.flat() + scent * 0.5 - if b.young { 12.0 } else { 0.0 };
                        if cost < best.0 { best = (cost, k); }
                    }
                    let b = &mut self.all[i]; b.target = best.1; b.st = St::Hunt; b.t = 0.0;
                    b.mind.rush = 0.0; b.mind.cover = None;
                }
            }
        }
    }
    // ---- the pack
    fn raptor(&mut self, i: usize, g: &Ground, pl: &Plants, w: &Senses, dt: f32, out: &mut Vec<Say>) {
        let pos = self.all[i].a.pos; let t = self.all[i].a.t; let d = hyp(w.p.x - pos.x, w.p.z - pos.z); let id = i as f32; let home = self.all[i].home; let hd = hyp(w.p.x - 178.0, w.p.z + 318.0); let st = self.all[i].st;
        let scavenger = home.0 < 0.0;
        let big = self.all.iter().find(|b| b.a.dead == 0.0 && matches!(b.a.kind, REX | TRIKE | ALAMO | EDMO)
            && (b.a.pos - pos).flat() < 10.0).map(|b| b.a.pos);
        if let Some(q) = w.flare.filter(|q| hyp(q.0 - pos.x, q.1 - pos.z) < 26.0 ||
            (!scavenger && hyp(q.0 - DEN.0, q.1 - DEN.1) < 24.0)) {
            // All den animals use the same exit even if the flare lands between them.
            let centre = if scavenger { (pos.x, pos.z) } else { DEN };
            let (dx, dz) = (centre.0 - q.0, centre.1 - q.1); let l = hyp(dx, dz);
            let (ux, uz) = if l < 0.2 { (1.0, 0.0) } else { (dx / l, dz / l) };
            let flank = self.all[i].slot.0 * 4.0;
            let dest = (centre.0 + ux * 35.0 + uz * flank, centre.1 + uz * 35.0 - ux * flank);
            self.pose(i, 0.0, 0.0, 0.2, 0.0, 0.0);
            if self.near_dist(i, dest.0, dest.1) > 3.0 { self.go(i, dest.0, dest.1, 8.6, g, pl, dt, false); }
            else { self.halt(i, dt); }
            self.all[i].st = St::Graze; self.all[i].t = 0.0; self.all[i].hit = 3.0; return;
        }
        if let Some(q) = big {
            self.go(i, 2.0*pos.x - q.x, 2.0*pos.z - q.z, 7.0, g, pl, dt, false);
            self.pose(i, 0.08, 0.0, 0.18, 0.0, 0.0);
            self.all[i].st = St::Graze; self.all[i].t = 0.0; return;
        }
        if scavenger {
            let q = if self.guarded { home } else { self.carcass };
            let l = self.near_dist(i, q.0, q.1);
            if l > 3.0 { self.go(i, q.0, q.1, 3.4, g, pl, dt, false); }
            else { self.face(i, q.0, q.1, dt, 1.2); }
            let down = !self.guarded && l < 3.0;
            self.pose(i, if down { -0.85 } else { 0.08 }, -0.2, 0.19 * (t * 4.0).sin().max(0.0), 0.0, 0.0);
            self.all[i].a.want.look = if down { 0.0 } else { 0.8 * (t * 0.7 + id).sin() }; return;
        }
        let hunting = w.alive && !w.title && hd < 85.0 && self.all[i].hit <= 0.0 && (self.all[i].mind.scent > 0.1 || self.all[i].mind.angry > 0.0 || d < 34.0 || (self.all[i].st != St::Graze && d < 60.0)); if hunting && d < 45.0 { self.raptors_up = true; }
        if !hunting && st != St::Graze { self.all[i].st = St::Graze; }
        match self.all[i].st {
            St::Graze => { if hunting { self.all[i].st = St::Circle; self.all[i].t = self.rng.r(-3.0, 0.0); out.push(Say::Call(self.all[i].a.head_pos, RAPTOR, 2)); return; } let c = (t * 0.05 + id * 0.37).fract(); if c < 0.35 && self.near_dist(i, home.0, home.1) < 13.0 { self.halt(i, dt); self.pose(i, 0.05, 0.0, 0.0, 0.0, 0.0); self.all[i].a.want.look = ((t * 1.1 + id).sin() * 1.6).round() * 0.45; } else { let a = id * 1.9 + (t * 0.05).floor(); self.go(i, home.0 + a.cos() * 11.0, home.1 + a.sin() * 9.0, 1.5, g, pl, dt, false); self.pose(i, 0.0, 0.0, 0.0, 0.0, 0.0); } }
            St::Circle => { // keep out of reach, drift behind you, take turns
                let dir = if i % 2 == 0 { 1.0 } else { -1.0 }; self.all[i].orbit += dt * 0.5 * dir; let r = 10.0 + 2.5 * (id * 2.1).sin(); let back = w.yaw + (id * 1.3).sin() * 1.4; let a = self.all[i].orbit + 0.16 * wrap(back - self.all[i].orbit); let (x, z) = (w.p.x + a.sin() * r, w.p.z + a.cos() * r); self.look(i, w.p + v3(0.0, 1.1, 0.0)); self.pose(i, -0.05, -0.05, 0.10 + 0.08 * (t * 6.0).sin(), 0.0, 0.05); self.go(i, x, z, clamp(hyp(x - pos.x, z - pos.z) * 1.1, 1.2, 8.8), g, pl, dt, false);
                let to = f32::atan2(pos.x - w.p.x, pos.z - w.p.z); let unseen = wrap(to - w.yaw).abs() > 1.1; let busy = self.all.iter().any(|b| b.a.kind == RAPTOR && b.st == St::Lunge); if self.all[i].t > (if unseen { 3.2 } else { 7.5 }) && !busy && d < 17.0 { self.all[i].st = St::Lunge; self.all[i].t = 0.0; out.push(Say::Call(self.all[i].a.head_pos, RAPTOR, 3)); } }
            St::Lunge => {
                if self.all[i].t < 0.95 {
                    self.face(i, w.p.x, w.p.z, dt, 3.0); self.pose(i, -0.2, 0.0, 0.36, -0.15, 0.22); return;
                }
                let e = self.look(i, w.p + v3(0.0, 1.1, 0.0)); self.pose(i, -0.25, e * 0.5, 0.45, 0.0, 0.0); let q = w.p + w.vel * 0.25; self.go(i, q.x, q.z, 10.2, g, pl, dt, false); if d < 1.9 && self.all[i].hit <= 0.0 { let (fx, fz) = self.all[i].a.yaw.sin_cos(); out.push(Say::Hurt(Hurt { amount: 17.0, kind: RAPTOR, push: v3(fx * 3.4, 1.2, fz * 3.4) })); self.all[i].hit = 2.0; self.all[i].st = St::Back; self.all[i].t = 0.0; } if self.all[i].t > 3.55 { self.all[i].st = St::Back; self.all[i].t = 0.0; } }
            _ => { let (dx, dz) = (pos.x - w.p.x, pos.z - w.p.z); let l = d.max(0.1); self.pose(i, 0.0, 0.0, 0.05, 0.0, 0.0); self.go(i, pos.x + dx / l * 14.0, pos.z + dz / l * 14.0, 7.6, g, pl, dt, false); if self.all[i].t > 1.7 { self.all[i].st = St::Circle; self.all[i].t = self.rng.r(-3.5, 0.0); self.all[i].orbit = f32::atan2(dx, dz); } }
        }
    }
    // ---- pterosaurs, riding the warm air
    fn quet(&mut self, i: usize, g: &Ground, w: &Senses, dt: f32) {
        let b = &mut self.all[i]; let n = i as f32; let dir = if i % 2 == 0 { 1.0 } else { -1.0 }; b.orbit += dt * dir * 11.0 / b.wait; if b.home.1 < 0.0 && !w.panic {
            let dest = if self.guarded { (30.0, -180.0) } else { self.carcass };
            let dx = dest.0 - b.home.0; let dz = dest.1 - b.home.1;
            let step = (dt * 6.0 / hyp(dx, dz).max(0.1)).min(1.0);
            b.home.0 += dx * step; b.home.1 += dz * step;
            b.wait = damp(b.wait, if self.guarded { 94.0 } else { 24.0 + n % 3.0 * 7.0 }, 0.12, dt);
        }
        let mut c = b.home; if w.panic || w.story > -35.0 + b.phase * 0.1 { b.home.1 += dt * 14.0; c = b.home; } let (s, co) = b.orbit.sin_cos(); let p = v3(c.0 + s * b.wait, 0.0, c.1 + co * b.wait);
        let h = g.h(p.x, p.z).max(WATER) + 30.0 + (n * 13.0) % 47.0 + 6.0 * (b.a.t * 0.13 + n).sin(); let old = b.a.pos; let y = damp(old.y, h, 0.35, dt); let yaw = f32::atan2(co * dir, -s * dir); b.a.yaw = yaw; b.a.pos = v3(p.x, y, p.z); b.a.speed = 11.0; b.a.want.roll = -0.42 * dir * (90.0 / b.wait).min(1.4); b.a.want.pitch = clamp((h - y) * 0.03, -0.2, 0.25); b.a.want.look = -0.25 * dir; b.a.flap_want = if (b.a.t * 0.11 + n * 0.37).fract() < 0.34 || h - y > 3.0 { 1.0 } else { 0.06 };
    }
    /// Move a herd somewhere else while nobody is looking (used when the story jumps forward).
    pub fn restage(&mut self, g: &Ground, id: usize, x: f32, z: f32, r: f32) { let m = self.herds[id].m.clone(); let n = m.len() as f32; for (k, i) in m.into_iter().enumerate() { let a = k as f32 * 2.4; let q = r * ((k as f32 + 0.5) / n).sqrt(); let b = &mut self.all[i]; if b.a.dead == 0.0 { b.a.place(g, x + a.cos() * q, z + a.sin() * q, a); b.a.speed = 0.0; b.a.update(g, 0.016); } } let h = &mut self.herds[id];
        for &i in &h.m {
            let b = &mut self.all[i]; b.mind = Memory::default(); b.st = St::Graze;
            b.charge = 0.0; b.rage = 0.0; b.dodge = -10.0; b.was = (b.a.pos.x, b.a.pos.z);
        }
        h.zone = (x, z, r * 0.7); h.way = (x, z); h.c = (x, z); h.st = St::Graze; h.route = vec![]; h.t = 0.0; }
}
#[allow(non_snake_case)]
pub fn KIND(k: usize) -> &'static Kind { &crate::species::KINDS[k] }

#[cfg(test)]
mod behavior {
    use super::*;
    use crate::World;

    fn tick(w: &mut World, s: &mut Senses) {
        s.now += 0.05;
        w.says.clear();
        w.life.update(&w.g, &w.pl, s, 0.05, &mut w.says);
    }
    fn watcher(x: f32, z: f32) -> Senses {
        Senses { story: -700.0, p: v3(x, 13.0, z), alive: true, visible: 1.0, ..Default::default() }
    }
    #[test]
    fn wind_carries_scent_and_reports_first_contact() {
        let mut w = World::new();
        let i = w.life.all.iter().position(|b| b.a.kind == REX).unwrap();
        let p = w.life.all[i].a.pos;
        w.me.place(&w.g, p.x, p.z + 20.0, 0.0);
        w.input[0] = 0.05; w.input[7] = 1.5; w.input[8] = 1.0;
        w.life.command(33, 0.0, 0.8, 0.0); w.frame();
        assert_eq!(&w.out[80..82], &[0.0, -0.8]); assert!(w.out[82] > 0.5);
        assert!(w.ev.chunks_exact(8).any(|e| e[0] == 31.0 && e[4] == i as f32));
        w.frame(); assert!(!w.ev.chunks_exact(8).any(|e| e[0] == 31.0));
        w.life.command(33, std::f32::consts::PI, 0.8, 0.0); w.frame();
        assert_eq!(w.out[82], 0.0);
    }
    #[test]
    fn committed_charge_hits_box_after_dodge() {
        let mut w = World::new(); let mut s = watcher(48.0, 211.0);
        let i = w.life.herds[1].m[0]; w.life.all[i].a.place(&w.g, 48.0, 195.0, 0.0);
        w.life.command(30, 31.0, 48.0, 205.0); w.life.command(31, 31.0, 0.8, 0.0);
        w.life.command(34, i as f32, 1.0, 0.0);
        let mut hits = 0; let mut locked = false;
        for _ in 0..150 {
            tick(&mut w, &mut s);
            if w.life.all[i].charge > 0.0 {
                assert!(s.now > 0.8); locked = true; s.p.x = 61.0;
                assert!(w.life.all[i].a.yaw.abs() < 0.12);
            }
            for e in &w.says {
                if let Say::Break(p, 31, TRIKE, v) = e {
                    assert_eq!(p.z, 205.0); assert!(*v > 1.0); hits += 1;
                }
            }
        }
        assert!(locked); assert_eq!(hits, 1);
        w.life.command(30, 7.0, 0.0, 0.0); w.life.command(32, 0.0, 0.0, 0.0);
        assert!(w.life.targets.iter().all(|q| !q.live));
    }
    #[test]
    fn rear_noise_warns_then_sweeps_tree() {
        let mut w = World::new(); let mut s = watcher(-215.0, 69.0);
        let i = w.life.herds.last().unwrap().m[0];
        w.life.command(30, 5.0, -215.0, 70.0); w.life.command(31, 5.0, 0.4, 1.0);
        let mut hits = 0;
        for n in 0..85 {
            if n == 15 { s.noise = 0.6; }
            if n == 24 { s.p.x += 20.0; }
            tick(&mut w, &mut s);
            if n == 19 { assert!(w.life.all[i].a.want.tail > 0.0); }
            for e in &w.says {
                if let Say::Break(_, 5, ALAMO, _) = e { assert!(s.now > 1.55); hits += 1; }
                assert!(!matches!(e, Say::Hurt(_)));
            }
        }
        assert_eq!(hits, 1);
    }
    #[test]
    fn heat_builds_before_collapse_and_shelter_protects() {
        let mut w = World::new(); let mut s = watcher(-30.0, 430.0);
        s.panic = true;
        let mut warming = false; let mut sheltered = false;
        for frame in 0..360 {
            s.story = 0.5 + frame as f32 * 0.05;
            let sky = crate::impact::sky(s.story, &w.facts);
            let elevation = sky.elev.max(0.03);
            s.sun = v3(0.0, elevation.sin(), -elevation.cos()); s.heat = sky.heat;
            tick(&mut w, &mut s);
            for b in &w.life.all {
                if b.a.k.flyer || b.a.dead != 0.0 { continue; }
                warming |= b.burn > 0.1 && b.burn < 1.0;
                sheltered |= s.story > 9.0 && !b.mind.exposed && b.a.speed < 0.5;
            }
        }
        assert!(warming && sheltered);
        assert!(w.life.all.iter().any(|b| b.burn == 1.0 && b.a.dead != 0.0));
    }
    #[test]
    fn alarm_reaches_neighbours_in_stages() {
        let mut w = World::new(); let mut s = watcher(-62.0, 236.0);
        let alarmed = |w: &World| w.life.herds[2].m.iter().filter(|&&i| w.life.all[i].st == St::Flee).count();
        tick(&mut w, &mut s); assert_eq!(alarmed(&w), 1);
        for _ in 0..45 { tick(&mut w, &mut s); }
        assert!(alarmed(&w) >= 8);
    }
    #[test]
    fn calves_stay_inside_and_contacts_clear() {
        let mut w = World::new(); let mut s = watcher(-30.0, 430.0);
        let mut wet = [0; crate::MAXA]; let mut collision = [0; crate::MAXA];
        let mut young = (0.0, 0); let mut adult = (0.0, 0);
        for frame in 0..1800 {
            tick(&mut w, &mut s);
            if frame % 5 != 0 { continue; }
            for (i,b) in w.life.all.iter().enumerate() {
                if b.a.k.flyer || b.a.dead != 0.0 { continue; }
                let p = b.a.pos; let r = SPEC[b.a.kind].r * b.a.s;
                wet[i] = if w.g.h(p.x, p.z) < WATER - 0.8 { wet[i] + 1 } else { 0 };
                assert!(wet[i] < 20, "animal {i} stuck in deep water at {p:?}");
                let mut overlap = false;
                w.pl.each_solid(p.x, p.z, r * 0.55, |q| if q.top > p.y + b.a.s * 0.5 { overlap = true; });
                for other in &w.life.all[..i] {
                    if other.a.dead == 0.0 && !other.a.k.flyer && (other.a.pos - p).flat() < 0.82 * (r + SPEC[other.a.kind].r * other.a.s) { overlap = true; }
                }
                collision[i] = if overlap { collision[i] + 1 } else { 0 };
                assert!(collision[i] < 8, "animal {i} stuck in contact at {p:?}");
                if b.herd == 1 && frame > 300 {
                    let c = w.life.herds[1].c;
                    let group = if b.young { &mut young } else { &mut adult };
                    group.0 += hyp(p.x - c.0, p.z - c.1); group.1 += 1;
                }
            }
        }
        assert!(young.0 / (young.1 as f32) < adult.0 / (adult.1 as f32), "{young:?} {adult:?}");
    }
}

#[cfg(test)]
mod encounters {
    use super::*;
    #[test]
    fn flare_clears_den_and_draws_guard() {
        let mut w = crate::World::new();
        let mut s = Senses { story: -750.0, flare: Some((DEN.0 - 6.0, DEN.1)), ..Default::default() };
        for _ in 0..165 {
            s.now += 0.05; w.says.clear(); w.life.update(&w.g, &w.pl, &s, 0.05, &mut w.says);
        }
        let pack = w.life.all.iter().filter(|b| b.a.kind == RAPTOR && b.home.0 > 0.0);
        for b in pack { assert!(b.a.pos.x > DEN.0 + 5.0, "raptor at {:?}", b.a.pos); }
        s.flare = Some((KILL.0 + 34.0, KILL.1));
        for _ in 0..175 {
            s.now += 0.05; w.says.clear(); w.life.update(&w.g, &w.pl, &s, 0.05, &mut w.says);
        }
        assert!(!w.life.guarded);
    }
    #[test]
    fn visitor_drinks_and_meets_guard() {
        let mut w = crate::World::new();
        let mut s = Senses { story: -750.0, ..Default::default() };
        let i = w.life.all.iter().position(|b| b.a.kind == REX).unwrap();
        let mut drank = false; let mut met = false;
        for _ in 0..5100 {
            s.now += 0.05; w.says.clear(); w.life.update(&w.g, &w.pl, &s, 0.05, &mut w.says);
            let b = &w.life.all[i+1];
            drank |= b.mind.warning > 4.0;
            met |= (b.a.pos - w.life.all[i].a.pos).flat() < 19.0;
            if drank && met { break; }
        }
        assert!(drank && met, "drank {drank}, met {met}");
    }
}
