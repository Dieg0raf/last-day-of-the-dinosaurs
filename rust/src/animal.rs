//! One living animal: a procedural gait. Nothing is a recorded clip. Feet are planted on the real
//! ground, the legs are solved from hip to foot, and the body rides on top. Every rig is stored
//! standing naturally, so all the angles here are bends away from that pose. Measurements and
//! where they come from: species.rs, and CREDITS.md.
use crate::math::*;
use crate::terrain::Ground;
use std::f32::consts::{PI, TAU};

pub struct Leg { pub hip: usize, pub knee: usize, pub ankle: usize, pub ball: usize, pub side: f32, pub front: bool, pub sole: f32, pub toe: f32 }
pub struct Arm { pub upper: usize, pub fore: usize, pub hand: usize, pub side: f32 }
pub struct Kind {
    pub name: &'static str, pub joints: usize, pub parent: &'static [usize], pub bind: &'static [[f32; 3]],
    pub pelvis: usize, pub chest: usize, pub head: usize, pub jaw: usize, pub tail: &'static [usize], pub neck: &'static [usize], pub spine: &'static [usize], pub wings: &'static [usize],
    pub legs: &'static [Leg], pub arms: &'static [Arm],
    pub stride: f32, pub duty: [f32; 2], pub reach: f32, pub width: [f32; 2], pub lift: [f32; 2], pub theta: [f32; 3], pub theta_f: [f32; 3], pub bob: [f32; 2], pub sway: f32, pub roll: f32, pub yaw: f32, pub wave: [f32; 2], pub stiff: f32, pub shift: [f32; 2], pub fast: f32, pub steady: f32,
    pub radius: f32, pub height: f32, pub length: f32, pub eye: [f32; 5], pub iris: [f32; 3], pub neck_rest: f32, pub head_rest: f32, pub lie: f32, pub belly: f32, pub side: f32, pub mouth: [f32; 3], pub tail_tip: [f32; 3], pub rad: &'static [f32], pub graze: [f32; 5], pub flyer: bool,
}

#[derive(Clone, Copy, Default)]
struct Bones { f: f32, t: f32, m: f32, fd: V3, td: V3, md: V3, n: V3, pole: V3, a: f32, h: f32, long: f32, reach: f32 }
/// Measurements taken once from the standing pose.
pub struct Rig { legs: Vec<Bones>, hip: f32, quick: f32, wing: Vec<(V3, V3, f32, f32)> }
impl Rig {
    pub fn new(k: &Kind) -> Rig {
        let b = |i: usize| V3::from(k.bind[i]);
        let legs: Vec<Bones> = k.legs.iter().map(|l| {
            let (h, kn, a, bl) = (b(l.hip), b(l.knee), b(l.ankle), b(l.ball)); let d = (a - h).norm(); let e = kn - h; let pole = (e - d * e.dot(d)).norm(); let m = a - bl; let (f, t) = (e.len(), (a - kn).len()); let long = ((a - h).len() + 0.010 * (f + t)).max(0.965 * (f + t)); // the knee never locks straight
            Bones { f, t, m: m.len(), fd: e.norm(), td: (a - kn).norm(), md: m.norm(), n: d.cross(pole).norm(), pole, a: f32::atan2(-m.z, m.y), h: h.y, long, reach: long + m.len() }
        }).collect();
        let mut wing = vec![]; let chord = v3(0.0, -0.06, -1.0);
        for s in 0..k.wings.len() / 5 { for i in 0..5 { let j = |q: usize| b(k.wings[s * 5 + q]); let d = if i < 4 { (j(i + 1) - j(i)).norm() } else { (j(4) - j(3)).norm() }; wing.push((d, (chord - d * chord.dot(d)).norm(), d.y.asin(), f32::atan2(d.z, d.x.abs()))); } }
        let hip = legs[0].h; Rig { legs, hip, quick: clamp((3.0 / hip).sqrt(), 0.8, 1.6), wing }
    }
}

/// Pose controls. The brain sets `want`; `is` eases towards it. swing: tail swipe, +1 to its left. sniff, scratch: 0 to 1.
#[derive(Clone, Copy, Default)]
pub struct Pose { pub neck: f32, pub head: f32, pub look: f32, pub jaw: f32, pub drop: f32, pub pitch: f32, pub roll: f32, pub lie: f32, pub rear: f32, pub tail: f32, pub swing: f32, pub sniff: f32, pub scratch: f32 }
/// st: how far through its time on the ground (-1 in the air), sw: how far through the air, th, tp, ball: lean of the foot, droop of the toes and place of the ball when it left the ground, v*: how fast each was moving.
#[derive(Clone, Copy, Default)]
struct Foot { pos: V3, from: V3, swing: bool, st: f32, sw: f32, off: f32, d: f32, yaw: f32, yaw0: f32, tilt: f32, floor: f32, th: f32, tp: f32, ball: V3, vth: f32, vtp: f32, vb: V3, air: f32, ox: f32, oz: f32 }

/// Critically damped easing: starts gently, arrives gently.
fn ease(x: &mut f32, v: &mut f32, to: f32, k: f32, dt: f32) { let d = *x - to; let u = (*v + d * k) * dt; let e = (-k * dt).exp(); *v = (*v - u * k) * e; *x = to + (d + u) * e; }
fn blend(a: Q, b: Q, t: f32) -> Q { let g = if a.x * b.x + a.y * b.y + a.z * b.z + a.w * b.w < 0.0 { -t } else { t }; let u = 1.0 - t; unit(Q { x: a.x * u + b.x * g, y: a.y * u + b.y * g, z: a.z * u + b.z * g, w: a.w * u + b.w * g }) }
fn unit(q: Q) -> Q { let l = 1.0 / (q.x * q.x + q.y * q.y + q.z * q.z + q.w * q.w).sqrt().max(1e-9); Q { x: q.x * l, y: q.y * l, z: q.z * l, w: q.w * l } }
/// Shortest turn that takes direction `a` onto `b`.
fn swing_to(a: V3, b: V3) -> Q { let c = a.cross(b); unit(Q { x: c.x, y: c.y, z: c.z, w: (1.0 + a.dot(b)).max(1e-4) }) }
/// From a to b with the speed it already had, coming to rest: u runs 0 to 1, v is the speed per u.
fn carry(a: f32, v: f32, b: f32, u: f32) -> f32 { let w = 1.0 - u; a + v * u * w * w + (b - a) * u * u * (3.0 - 2.0 * u) }
fn soft(x: f32) -> f32 { 0.5 * (x + (x * x + 0.0009).sqrt()) }

pub struct Animal {
    pub kind: usize, pub k: &'static Kind, pub s: f32, pub pos: V3, pub yaw: f32, pub speed: f32, pub turn: f32, pub vel: V3, pub want: Pose, pub is: Pose, iv: Pose,
    pub p: Vec<V3>, pub q: Vec<Q>, chest_scale: f32, feet: [Foot; 4], tail: [[f32; 4]; 8],
    phase: f32, pub t: f32, seed: f32, first: bool, first_tail: bool, gy: f32, gp: f32, gr: f32, ground_init: bool, sink: f32, run: f32, duty: f32, v: f32, amp: f32, go: f32, f: f32, lean: f32, turned: f32,
    rest: f32, shift: [f32; 3], flick: f32, kick: f32, bend: [f32; 2], hold: V3, held: bool, graze: f32, br: f32, pant: f32, down: [f32; 2],
    pub shake: f32, pub dead: f32, pub dead_t: f32, pub burn: f32, pub flap_want: f32, flap: f32, fph: f32, fell: f32, pub blink: f32, next_blink: f32, rng: Rng,
    pub steps: Vec<(V3, f32)>, pub head_pos: V3, pub mouth: V3, pub centre: V3, pub breath: f32,
}
impl Animal {
    pub fn new(kind: usize, scale: f32, seed: u32) -> Animal {
        let k = &crate::species::KINDS[kind]; let mut rng = Rng(seed.wrapping_mul(977).wrapping_add(13));
        let want = Pose { neck: k.neck_rest, head: k.head_rest, ..Default::default() };
        // hind left, fore left, hind right, fore right: the order in which nearly every walking four-legged animal puts its feet down
        let mut feet = [Foot::default(); 4]; for i in 0..k.legs.len() { feet[i].off = [0.0, 0.5, 0.75, 0.25][i]; feet[i].st = 0.3; }
        Animal { kind, k, s: scale, pos: V3::default(), yaw: 0.0, speed: 0.0, turn: 0.0, vel: V3::default(), want, is: want, iv: Pose::default(), p: k.bind.iter().map(|&b| b.into()).collect(), q: vec![Q::default(); k.joints], chest_scale: 1.0, feet, tail: [[0.0; 4]; 8],
            phase: rng.f(), t: rng.f() * 50.0, seed: seed as f32, first: true, first_tail: true, gy: 0.0, gp: 0.0, gr: 0.0, ground_init: false, sink: 0.0, run: 0.0, duty: 0.6, v: 0.0, amp: 0.0, go: 0.0, f: 0.0, lean: 0.0, turned: 0.0,
            rest: rng.f() * 9.0, shift: [0.0; 3], flick: rng.f() * 6.0, kick: 0.0, bend: [0.0; 2], hold: V3::default(), held: false, graze: 0.0, br: rng.f() * 6.0, pant: 0.0, down: [0.0; 2],
            shake: 0.0, dead: 0.0, dead_t: 0.0, burn: 0.0, flap_want: 1.0, flap: 1.0, fph: rng.f() * 6.0, fell: 0.0, blink: 0.0, next_blink: 2.0, rng,
            steps: vec![], head_pos: V3::default(), mouth: V3::default(), centre: V3::default(), breath: 1.0 }
    }
    pub fn place(&mut self, g: &Ground, x: f32, z: f32, yaw: f32) { self.pos = v3(x, g.h(x, z), z); self.yaw = yaw; self.first = true; self.first_tail = true; self.ground_init = false; self.held = false; }
    pub fn step(&mut self, dt: f32) { self.yaw = wrap(self.yaw + self.turn * dt); self.vel = v3(self.yaw.sin() * self.speed, 0.0, self.yaw.cos() * self.speed); self.pos.x += self.vel.x * dt; self.pos.z += self.vel.z * dt; }
    pub fn update(&mut self, g: &Ground, dt: f32) {
        let k = self.k; let rig = &crate::rigs()[self.kind]; let alive = self.dead == 0.0;
        self.t += dt; self.steps.clear(); if !alive { self.dead_t += dt; if self.dead_t > 9.0 && self.speed.abs() < 0.01 && !k.flyer { return; } }
        let w = if alive { self.want } else { Pose { neck: k.neck_rest, head: k.head_rest, jaw: 0.24, ..Default::default() } }; let q = rig.quick; let (i, v) = (&mut self.is, &mut self.iv);
        i.look += wrap(w.look - i.look) - (w.look - i.look); ease(&mut i.look, &mut v.look, w.look, 4.4 * q, dt);
        ease(&mut i.neck, &mut v.neck, w.neck, 4.2 * q, dt); ease(&mut i.head, &mut v.head, w.head, 5.0 * q, dt); i.jaw = damp(i.jaw, w.jaw, 9.0, dt); ease(&mut i.drop, &mut v.drop, w.drop, 4.6 * q, dt); ease(&mut i.pitch, &mut v.pitch, w.pitch, 4.0 * q, dt); ease(&mut i.roll, &mut v.roll, w.roll, 5.0, dt); ease(&mut i.lie, &mut v.lie, w.lie, 1.5 * q, dt); ease(&mut i.rear, &mut v.rear, w.rear, 3.4 * q, dt); ease(&mut i.tail, &mut v.tail, w.tail, 4.0 * q, dt);
        ease(&mut i.swing, &mut v.swing, clamp(w.swing, -1.0, 1.0), 9.0 * q, dt); ease(&mut i.sniff, &mut v.sniff, w.sniff, 5.0 * q, dt); ease(&mut i.scratch, &mut v.scratch, w.scratch, 4.0 * q, dt);
        self.next_blink -= dt; if self.next_blink < 0.0 { self.blink = 1.0; self.next_blink = 2.5 + self.rng.f() * 5.0; } self.blink = (self.blink - dt * 5.5).max(0.0);
        // breathing: small ones faster, and all of them hard after a run
        self.pant = damp(self.pant, self.run, if self.run > self.pant { 0.3 } else { 0.06 }, dt); self.br = (self.br + dt * TAU * 0.17 * q.powf(1.7) * (1.0 + 2.0 * self.pant)) % TAU;
        if !alive { // topple slowly, land hard, rock once
            let u = self.dead_t / (0.60 + 0.42 * (rig.hip * self.s).sqrt()); let e = if u < 1.0 { u.powf(2.3) } else { 1.0 - 0.05 * ((u - 1.0) * 8.0).sin().abs() * (-(u - 1.0) * 3.2).exp() }; self.down = [e, smooth(0.0, 0.6, u)];
        }
        if k.flyer { self.fly(g, dt); } else { self.walk(g, dt); self.body(g, dt); self.limbs(dt); if !alive { self.limp(g); } }
        let h = self.p[k.head]; self.head_pos = h; self.mouth = h + self.q[k.head].rot((V3::from(k.mouth) - V3::from(k.bind[k.head])) * self.s); self.centre = self.p[k.chest].mix(self.p[k.pelvis], 0.5);
    }
    /// Where a foot belongs under the body, seen from the animal.
    fn home(&self, i: usize) -> V3 {
        let (k, l) = (self.k, &self.k.legs[i]); let b = &crate::rigs()[self.kind].legs[i]; let ball = k.bind[l.ball]; let hz = k.bind[l.hip][2]; let lie = self.is.lie; let f = &self.feet[i]; let still = 1.0 - smooth(0.05, 0.6, self.v);
        let x = ball[0] * lerp(k.width[0], k.width[1], smooth(0.02, 0.30, self.v / (9.81 * b.h).sqrt())) * (1.0 + 0.25 * lie) + f.ox * still; let z = lerp(ball[2] + f.oz * still - if k.legs.len() == 2 { 0.45 * self.run * (ball[2] - hz).max(0.0) } else { 0.0 }, hz + if l.front { 0.10 * b.h } else { b.m * 0.95 }, lie); v3(x, 0.0, z)
    }
    fn at(&self, p: V3, yaw: f32) -> V3 { let (s, c) = yaw.sin_cos(); v3((p.x * c + p.z * s) * self.s, 0.0, (p.z * c - p.x * s) * self.s) }
    fn walk(&mut self, g: &Ground, dt: f32) {
        let k = self.k; let rig = &crate::rigs()[self.kind]; let s = self.s; let rs = s.sqrt(); let n = k.legs.len(); let h = rig.hip; let alive = self.dead == 0.0;
        // a young one at speed v moves like a grown one at v / sqrt(size): same angles, quicker steps
        let v0 = self.speed.abs() / rs; self.v = if self.first { v0 } else { damp(self.v, v0, 6.0, dt) }; let v = self.v; let fr = v / (9.81 * h).sqrt(); self.run = smooth(0.45, 1.2, fr); let run = self.run;
        let duty = lerp(k.duty[0], k.duty[1], (v / k.fast).min(1.0).powf(0.75)); self.duty = duty;
        let free = 2.3 * h * (fr * fr).powf(0.3) * k.stride; let most = k.reach * h / duty; let stride = (free.powi(-4) + most.powi(-4)).powf(-0.25); let mut f = if v > 0.03 { v / stride.max(0.12 * h) / rs } else { 0.0 };
        // standing about: every so often a foot is moved and the weight goes onto another leg
        let turn = self.turn.abs(); let still = v < 0.05 && turn < 0.06; self.rest -= dt;
        if self.rest < 0.0 { self.rest = 5.0 + self.rng.f() * 11.0; if still && alive && self.f == 0.0 && self.is.lie < 0.1 { let i = (self.rng.f() * n as f32) as usize % n; let (a, b) = (self.rng.r(-0.10, 0.13), self.rng.r(-0.015, 0.04)); let l = &k.legs[i]; self.feet[i].oz = a * h; self.feet[i].ox = b * h * l.side; self.shift[1] = if self.rng.f() < 0.25 { 0.0 } else { -l.side }; } }
        let tol = (if still { 0.07 } else { 0.13 }) * h * s; let mut need = false;
        for i in 0..n { let q = self.pos + self.at(self.home(i), self.yaw); let b = &mut self.feet[i]; b.d = hyp(b.pos.x - q.x, b.pos.z - q.z); if self.is.lie > 0.3 { let e = 1.0 - (-3.0 * dt).exp(); b.pos.x += (q.x - b.pos.x) * e; b.pos.z += (q.z - b.pos.z) * e; } else if b.swing || b.d > tol { need = true; } }
        if alive && (need || turn > 0.10) { let q = 0.42 * rig.quick / rs; f = f.max(q.max((turn / 0.8).min(5.5 * q))); }
        self.f = f; self.go = damp(self.go, if f > 0.0 && alive { 1.0 } else { 0.0 }, 4.0, dt); let amp = if f > 0.0 { (self.speed.abs() * duty / f / (k.reach * h * s)).min(1.1) } else { 0.0 }; self.amp = if self.first { amp } else { damp(self.amp, amp, 7.0, dt) };
        self.phase = (self.phase + f * dt).fract(); let shift = lerp(k.shift[0], k.shift[1], run); let air = (1.0 - duty) / f.max(1e-3);
        for i in 0..n {
            let l = &k.legs[i]; let ph = (self.phase + self.feet[i].off - if l.front { shift } else { 0.0 }).rem_euclid(1.0); let mut b = self.feet[i];
            if self.first { let q = self.pos + self.at(self.home(i), self.yaw); b.pos = v3(q.x, g.h(q.x, q.z), q.z); b.from = b.pos; b.ball = b.pos; b.yaw = self.yaw; b.swing = false; b.st = 0.3; self.feet[i] = b; continue; }
            // aim so that the body passes over the foot in the middle of its time on the ground, wherever the turn takes it
            let w = clamp((ph - duty) / (1.0 - duty), 0.0, 1.0); let aim = |a: &Animal, w: f32| { let tm = (1.0 - w) * air + 0.5 * duty / f.max(1e-3); let dy = clamp(a.turn * tm, -0.9, 0.9); let go = a.speed * tm; let (sn, cs) = (a.yaw + dy * 0.5).sin_cos(); let q = a.pos + v3(sn * go, 0.0, cs * go) + a.at(a.home(i), a.yaw + dy); (v3(q.x, g.h(q.x, q.z), q.z), a.yaw + dy) };
            if ph < duty || f == 0.0 || (!b.swing && still && b.d < tol * 0.4) {
                if b.swing && f > 0.0 { let (to, y) = aim(self, 1.0); b.swing = false; b.pos = to; b.yaw = y; let (sn, cs) = y.sin_cos(); let r = 0.35 * s; b.tilt = f32::atan2(g.h(to.x + sn * r, to.z + cs * r) - g.h(to.x - sn * r, to.z - cs * r), 2.0 * r); self.steps.push((b.pos, run)); }
                b.st = (ph / duty).min(1.0); b.floor = b.pos.y;
            } else if alive {
                if !b.swing { b.swing = true; b.from = b.ball; b.yaw0 = b.yaw; b.air = air; }
                let (to, y) = aim(self, w); let e = w * w * (3.0 - 2.0 * w); let c = w * (1.0 - w) * (1.0 - w) * b.air; let q = b.from.mix(to, e) + b.vb * c; b.floor = lerp(b.floor, to.y, e); b.yaw = b.yaw0 + wrap(y - b.yaw0) * e;
                b.pos = v3(q.x, q.y + w * w * (1.0 - w).powi(3) * 28.9 * h * s * lerp(k.lift[0], k.lift[1], run) * lerp(0.5, 1.0, (self.amp * 1.4).min(1.0)), q.z); b.sw = w; b.st = -1.0;
            }
            self.feet[i] = b;
        }
        self.first = false;
    }
    fn hang(&mut self, j: usize, par: usize) { let k = self.k; self.p[j] = self.p[par] + self.q[par].rot((V3::from(k.bind[j]) - V3::from(k.bind[par])) * self.s); }
    fn body(&mut self, g: &Ground, dt: f32) {
        let k = self.k; let rig = &crate::rigs()[self.kind]; let (s, is, t) = (self.s, self.is, self.t); let quad = k.legs.len() > 2; let (run, mv, amp, duty) = (self.run, self.go, self.amp, self.duty); let h = rig.hip; let b = |i: usize| V3::from(k.bind[i]); let [fall, buckle] = self.down; let alive = 1.0 - fall;
        let (sn, cs) = self.yaw.sin_cos(); let pel = b(k.pelvis); let at = |z: f32| g.h(self.pos.x + sn * z * s, self.pos.z + cs * z * s);
        let dz = if quad { b(k.chest).z - pel.z } else { 0.7 * h }; let gh = at(pel.z); let gf = at(pel.z + dz); let r = 0.27 * h * s; let side = g.h(self.pos.x + cs * r, self.pos.z - sn * r) - g.h(self.pos.x - cs * r, self.pos.z + sn * r);
        let slope = f32::atan2(gf - gh, dz * s) * (if quad { 1.0 } else { 0.3 }); if !self.ground_init { self.gy = gh; self.gp = slope; self.ground_init = true; }
        self.gy = damp(self.gy, gh, 7.0, dt); self.gp = damp(self.gp, slope, 4.0, dt); self.gr = damp(self.gr, f32::atan2(side, 2.0 * r) * 0.4, 4.0, dt); self.pos.y = self.gy;
        self.lean = damp(self.lean, clamp(self.speed * self.turn / 9.81 * 0.8, -0.34, 0.34), 4.0, dt); self.turned = damp(self.turned, clamp(self.turn, -1.2, 1.2), 3.0 * rig.quick, dt); let lean = self.lean * alive;
        let [mut a, to, mut b1] = self.shift; ease(&mut a, &mut b1, to, 1.6, dt); self.shift = [a, to, b1]; let idle = (1.0 - mv) * (1.0 - is.lie) * alive * (1.0 - is.scratch);
        let br = self.br.sin() * self.breath * (1.0 + 0.8 * self.pant) * if self.dead == 0.0 { 1.0 } else { 0.0 }; self.chest_scale = 1.0 + 0.011 * br;
        // the hips ride over each standing leg in turn: highest over it in a walk, lowest over it in a run
        let mid = self.phase - duty * 0.5; let wave = |m: f32| { let a = TAU * m; (a.cos(), (2.0 * a).cos()) }; let (c1, c2) = wave(mid); let part = mv * lerp(0.35, 1.0, (amp * 1.6).min(1.0)); let bob = lerp(k.bob[0], -k.bob[1], run) * part; let half = 0.45 * amp * k.reach * h;
        let dip = |i: usize| { let l = &rig.legs[i]; soft(l.h - k.legs[i].sole - (l.reach * l.reach - half * half).max(0.1).sqrt()) }; let crouch = 0.03 * h * run;
        let (mut dyf, mut cf) = (0.0, (0.0, 0.0)); let mf = mid + self.feet[2].off - lerp(k.shift[0], k.shift[1], run); if quad { cf = wave(mf); dyf = bob * 0.9 * cf.1 - dip(2) - crouch; } let dyh = bob * c2 - dip(0) - crouch;
        let mut need = 0.0f32; // on broken ground the hips come down until every standing foot is in reach
        for i in 0..2 { let l = &k.legs[i]; let f = &self.feet[i]; if f.st < 0.0 || self.dead != 0.0 { continue; } let hp = b(l.hip); let z = ((f.pos.x - self.pos.x) * sn + (f.pos.z - self.pos.z) * cs) / s - hp.z; let up = l.sole + l.toe * f.tp.sin(); let r = 0.99 * rig.legs[i].reach; need = need.max(hp.y + dyh - is.drop - ((f.pos.y - self.gy) / s + up + (r * r - z * z * 0.8).max(0.05).sqrt())); }
        self.sink = damp(self.sink, clamp(need, 0.0, 0.3 * h) * (1.0 - is.lie), 14.0, dt);
        // scratching: all the weight on one leg
        let itch = if self.seed as i32 & 1 == 0 { 1.0 } else { -1.0 }; let foot_x = b(k.legs[0].ball).x.abs();
        let px = k.sway * c1 * part * (1.0 - 0.6 * run) + self.shift[0] * foot_x * 0.55 * idle + (t * 0.31 + self.seed).sin() * 0.006 * h * idle + lean * h * 0.55 - itch * foot_x * if quad { 0.0 } else { is.scratch };
        let base = pel.y + dyh - is.lie * k.lie - is.drop - self.sink + br * 0.003 * h; let off = -self.dead.signum() * fall * 0.42 * h * if self.dead == 0.0 { 0.0 } else { 1.0 };
        let mut p = v3(self.pos.x + (cs * (px + off) + sn * pel.z) * s, 0.0, self.pos.z + (cs * pel.z - sn * (px + off)) * s); p.y = lerp(self.gy + (base - buckle * 0.40 * h) * s, g.h(p.x, p.z) + k.side * 0.96 * s, fall.clamp(0.0, 1.0)); if self.dead != 0.0 { p.y = p.y.max(g.h(p.x, p.z) + k.side * 0.9 * s); } self.p[k.pelvis] = p;
        // the hip of the swinging leg goes forward and drops a little; shoulders answer the other way
        let fwd = |m: f32| -(TAU * (m - (duty - 0.5) * 0.5 + duty * 0.5)).cos() * k.yaw * part; let yo = fwd(mid) + if quad { (k.sway * 0.8 * cf.0 - k.sway * c1) * part * (1.0 - 0.6 * run) / dz } else { 0.0 }; let yc = if quad { fwd(mf) * 0.6 } else { -0.7 * yo };
        let swing = is.swing; let roll = self.gr * alive + k.roll * c1 * part - lean + is.roll + self.shift[0] * 0.022 * idle - 0.05 * itch * is.scratch; let drop = self.dead * 1.42 * fall; let rollc = if quad { self.gr * alive + k.roll * 0.8 * cf.0 * part - lean * 0.8 } else { roll * 0.35 - lean * 0.4 };
        let nose = if quad { (dyf - dyh) / dz } else { 0.010 * (2.0 * TAU * mid + 1.0).sin() * part }; let stumble = if self.dead != 0.0 { -(0.10 + 0.22 * run) * (PI * buckle).sin() } else { 0.0 }; let feed = self.graze * k.graze[2];
        let pit = self.gp + (is.pitch * (1.0 - self.graze) + feed + nose + is.rear) * alive + stumble; let tw = self.turned * alive;
        self.q[k.pelvis] = ypr(self.yaw + yo - 0.10 * swing, pit, roll + drop); let mut par = k.pelvis;
        for (i, &j) in k.spine.iter().enumerate() { let w = (i + 1) as f32 / k.spine.len() as f32; self.hang(j, par); self.q[j] = ypr(self.yaw + lerp(yo, yc, w) + (tw * 0.12 + is.look * 0.10 * alive + 0.10 * swing) * w, pit - (if quad { 0.0 } else { 0.012 * br * w }), lerp(roll, rollc, w) + drop); par = j; }
        // neck and head
        let chest = par; let n = k.neck.len() as f32; let sf = is.sniff; let puff = sf * smooth(-0.1, 0.5, (t * 1.3 + self.seed).sin()); let scr = is.scratch; let idn = (0.022 * (t * 0.7 + self.seed).sin() + 0.012 * (t * 1.63).sin()) * alive;
        let low = lerp(is.neck, is.neck.max(lerp(k.neck_rest, k.graze[0], 0.45)), run); /* no feeding on the run */ let look = (is.look + tw * 0.28 + scr * itch * 0.75 + self.graze * 0.12 * (t * 0.45 + self.seed).sin()) * alive; let nk = (low - k.neck_rest) - 0.20 * sf - scr * if n > 1.0 { 0.9 } else { 0.25 }; let cy = self.yaw + yc * 0.4 + tw * 0.12; let hy = cy + look;
        let gz = if k.graze[0] > -5.0 { smooth(0.50, 0.88, is.neck / k.graze[0]) * alive * (1.0 - run) } else { 0.0 }; self.graze = gz; let hr = drop + is.look * -0.12 * alive + (t * 0.43 + self.seed * 2.0).sin() * 0.025 * alive + scr * itch * 0.4;
        let hp = lerp(lerp(is.head - k.head_rest, (is.head - k.head_rest).max(-0.40), run) + (low - k.neck_rest) * 0.35, k.graze[1] + 0.07 * (t * 2.1 + self.seed).sin() * (t * 0.37).sin().max(0.0), gz) + self.gp * 0.4 + is.rear * 0.5 + idn * 0.5 - 0.14 * sf + 0.05 * puff * (t * 15.0).sin() + 0.02 * mv * run * (2.0 * TAU * mid + 0.6).sin();
        let part_of = |i: usize| { let w = (i + 1) as f32 / n; ((2.0 * w).min(1.0), if n > 1.0 { (2.0 * w - 1.0).max(0.0) } else { 0.0 }) }; let mut prev = chest; // the neck bends as two halves, so the head can be moved without tilting it
        for (i, &j) in k.neck.iter().enumerate() {
            let w = (i + 1) as f32 / (n + 1.0); let (wa, wb) = part_of(i); self.hang(j, prev);
            self.q[j] = ypr(lerp(cy, hy, w * 0.85), pit * (1.0 - w) + nk * lerp(0.65, 1.0, w) + idn * w + self.bend[0] * wa + self.bend[1] * wb, lerp(rollc * (1.0 - w), 0.0, w) + drop + hr * 0.4 * w * alive); prev = j;
        }
        let hd = k.head; self.hang(hd, prev); self.q[hd] = ypr(hy, hp, hr);
        if self.shake > 0.0 { self.q[hd] = self.q[hd] * Q::axis(Y, (t * 17.0).sin() * 0.22 * self.shake); }
        if !k.neck.is_empty() && self.dead == 0.0 {
            let (sy, cy) = self.yaw.sin_cos(); let fw = v3(sy, 0.0, cy); let lat = v3(cy, 0.0, -sy); let (mut ja, mut jb) = ((0.0, 0.0), (0.0, 0.0));
            for (i, &j) in k.neck.iter().enumerate() { let to = if i + 1 < k.neck.len() { k.neck[i + 1] } else { hd }; let d = self.p[to] - self.p[j]; let (z, y) = (d.dot(fw), d.y); let (wa, wb) = part_of(i); ja.0 -= y * wa; ja.1 += z * wa; jb.0 -= y * wb; jb.1 += z * wb; }
            // feeding: bring the mouth down to the plants
            if gz > 0.01 { let m = self.p[hd] + self.q[hd].rot((V3::from(k.mouth) - b(hd)) * s); let e = g.h(m.x, m.z) + k.graze[4] * s - m.y; let r = e / (ja.1 * ja.1 + jb.1 * jb.1 + 0.02 * h * h * s * s) * gz * (1.0 - (-5.0 * dt).exp()); self.bend[0] = clamp(self.bend[0] + ja.1 * r, -1.1, 0.7); self.bend[1] = clamp(self.bend[1] + jb.1 * r, -0.9, 0.9); }
            if gz < 0.99 { let e = (-3.2 * rig.quick * (1.0 - gz) * dt).exp(); self.bend[0] *= e; self.bend[1] *= e; }
            // steady the head: hold it where it was on average while the body bounces beneath it
            let c = self.p[hd] - v3(self.pos.x, self.gy, self.pos.z); let c = v3(c.dot(lat), c.y, c.dot(fw)); if !self.held { self.hold = c; self.held = true; } let e = 1.0 - (-2.6 * dt).exp(); self.hold = self.hold.mix(c, e); let m = 0.10 * h * s; let d = self.hold - c;
            let (ez, ey, ex) = (clamp(d.z, -m, m) * k.steady, clamp(d.y, -m, m) * k.steady, clamp(d.x, -m, m) * k.steady); let lm = 0.004 * h * h * s * s; let (a, bb, cc) = (ja.0 * ja.0 + ja.1 * ja.1 + lm, ja.0 * jb.0 + ja.1 * jb.1, jb.0 * jb.0 + jb.1 * jb.1 + lm); let (u, v) = (ja.0 * ez + ja.1 * ey, jb.0 * ez + jb.1 * ey); let det = a * cc - bb * bb; let (xa, xb) = (clamp((cc * u - bb * v) / det, -0.35, 0.35), clamp((a * v - bb * u) / det, -0.35, 0.35));
            let far = (self.p[hd] - self.p[k.neck[0]]).dot(fw).max(0.25 * h * s); let side = clamp(ex / far, -0.2, 0.2); prev = chest;
            for (i, &j) in k.neck.iter().enumerate() { let (wa, wb) = part_of(i); self.hang(j, prev); self.q[j] = Q::axis(Y, side * wa) * Q::axis(lat, -(xa * wa + xb * wb)) * self.q[j]; prev = j; } self.hang(hd, prev);
        }
        if k.jaw != 255 { let chew = if gz > 0.6 && is.jaw < 0.05 { 0.05 * (t * 6.5).sin().max(0.0) * smooth(-0.3, 0.3, (t * 0.8 + self.seed).sin()) } else { 0.0 }; self.hang(k.jaw, hd); self.q[k.jaw] = self.q[hd] * Q::axis(X, is.jaw + chew + 0.02 * self.pant * (1.0 + br)); }
        // tail: a chain of springs, each joint pulled after the one before it
        let nt = k.tail.len(); let mut tp = k.pelvis; let om = 8.5 * k.stiff.sqrt() / s.sqrt() * (1.0 + 0.9 * swing.abs()); let lim = 0.34 / k.stiff.max(0.7);
        self.flick -= dt; if self.flick < 0.0 { self.flick = 3.0 + self.rng.f() * 9.0; self.kick = self.rng.r(5.0, 12.0) * if self.rng.f() < 0.5 { -1.0 } else { 1.0 }; } if self.flick < 0.45 && k.stiff < 2.0 { let v = self.kick * (PI * self.flick / 0.45).sin() * idle * dt; for i in nt / 3..nt { self.tail[i][1] += v; } }
        for (i, &j) in k.tail.iter().enumerate() {
            let fi = i as f32; let w = (fi + 1.0) / nt as f32; let to = if i > 0 { [self.tail[i - 1][0], self.tail[i - 1][2]] } else { [self.yaw + yo * 0.6 - 0.10 * swing, (pit - is.rear * 0.72 * alive) * 0.75] }; let q = &mut self.tail[i]; if self.first_tail { *q = [self.yaw, 0.0, pit * 0.5, 0.0]; }
            let dy = wrap(to[0] - q[0]); q[1] += (dy * om * om - q[1] * 1.15 * om) * dt; q[0] += q[1] * dt; q[3] += ((to[1] * 0.93 - q[2]) * om * om - q[3] * 1.15 * om) * dt; q[2] += q[3] * dt; let over = wrap(q[0] - to[0]); if over.abs() > lim { q[0] = to[0] + lim * over.signum(); }
            let yaw = q[0] + ((TAU * self.phase - fi * 0.6).sin() * k.wave[0] * w * part * 1.5 + ((t * 0.50 - fi * 0.45 + self.seed).sin() * 0.07 + (t * 0.21 - fi * 0.3).sin() * 0.05) * w * (1.0 - mv * 0.7)) * alive + is.tail * w - swing * 1.1 * w.powf(0.8);
            let pt = q[2] + ((2.0 * TAU * self.phase - fi * 0.65).sin() * k.wave[1] * part + (t * 0.4 - fi * 0.4 + self.seed).sin() * 0.012 * w) * alive - is.lie * (if i < 2 { 0.10 } else { -0.03 }); self.hang(j, tp); self.q[j] = ypr(yaw, pt, roll * (1.0 - w) + drop); tp = j;
        }
        self.first_tail = false;
        for a in k.arms {
            let sw = (TAU * self.phase + (if a.side > 0.0 { 0.0 } else { PI })).sin() * 0.09 * part - bob * c2 * 0.5 / h.max(1.0) + br * 0.02; let out = a.side * (0.10 * run + 0.5 * soft(-lean * a.side - 0.05)) * alive; self.hang(a.upper, chest); self.q[a.upper] = self.q[chest] * Q::axis(Z, out) * Q::axis(X, sw); self.hang(a.fore, a.upper); self.q[a.fore] = self.q[a.upper] * Q::axis(X, -sw * 0.6 + (t * 0.9 + a.side).sin() * 0.03);
            if a.hand != 255 { self.hang(a.hand, a.fore); self.q[a.hand] = self.q[a.fore] * Q::axis(X, (t * 0.7 + a.side).sin() * 0.05 + sw * 0.5); }
        }
    }
    fn limbs(&mut self, dt: f32) {
        let k = self.k; let s = self.s; let is = self.is; let rig = &crate::rigs()[self.kind]; let two = k.legs.len() == 2; let amp = self.amp.min(1.0); let turn = Q::axis(Y, self.yaw); let lat0 = turn.rot(X); let itch = if self.seed as i32 & 1 == 0 { 1.0 } else { -1.0 }; let lie = is.lie;
        for (i, l) in k.legs.iter().enumerate() {
            let b = rig.legs[i]; let f = self.feet[i]; let th = if l.front { k.theta_f } else { k.theta }; let par = if l.front { k.chest } else { k.pelvis }; self.hang(l.hip, par);
            let yaw = f.yaw; let (sn, cs) = yaw.sin_cos(); let fw = v3(sn, 0.0, cs); let (t0, t1, tf) = (lerp(b.a, th[0], amp), lerp(b.a, th[1], amp), lerp(b.a, th[2], 0.35 + 0.65 * amp)); let toe = l.toe * s;
            // through the step the foot lands leaning back, rolls forward, peels off the toes, folds up, and reaches again
            let (mut a, mut tp); let mut ball = f.pos;
            if f.st >= 0.0 { let u = f.st; a = if u < 0.5 { lerp(t0, b.a, smooth(0.0, 0.5, u)) } else { b.a + (t1 - b.a) * ((u - 0.5) * 2.0).powf(1.6) }; tp = (if two { 0.80 } else { 0.55 }) * amp * clamp((u - 0.58) / 0.42, 0.0, 1.0).powf(1.7); ball = ball + fw * (toe * (1.0 - tp.cos())) + Y * (toe * tp.sin()); let r = 1.0 / dt.max(1e-3); let q = &mut self.feet[i]; q.vth = (a - q.th) * r; q.vtp = (tp - q.tp) * r; q.vb = (ball - q.ball) * r; q.th = a; q.tp = tp; q.ball = ball; }
            else { let u = f.sw; a = if u < 0.38 { carry(f.th, f.vth * f.air * 0.38, tf, u / 0.38) } else { lerp(tf, t0, smooth(0.38, 0.96, u)) }; let dr = lerp(0.30, if two { 1.05 } else { 0.85 }, amp); tp = if u < 0.32 { carry(f.tp, f.vtp * f.air * 0.32, dr, u / 0.32) } else if u < 0.86 { lerp(dr, -0.14 * amp, smooth(0.32, 0.86, u)) } else { lerp(-0.14 * amp, 0.0, (u - 0.86) / 0.14) }; ball.y = ball.y.max(f.floor + toe * tp.max(0.0).sin() * 0.96); }
            ball.y += l.sole * s * (1.0 - 0.35 * lie); a = lerp(a, if l.front { -1.30 } else { 1.42 }, lie); tp *= 1.0 - lie; let mut hip = self.p[l.hip];
            if l.front { let z = (ball - hip).dot(fw); hip += fw * clamp(z * 0.13, -0.07 * b.h * s, 0.07 * b.h * s); self.p[l.hip] = hip; } // the shoulder blade slides with the leg
            let sc = if two && l.side == itch { is.scratch } else { 0.0 }; if sc > 0.01 { let to = self.p[k.neck[0]].mix(self.p[k.head], 0.62) + lat0 * (l.side * 0.05 * b.h * s) + (fw * 0.5 + Y) * ((self.t * 26.0).sin() * 0.030 * b.h * s) - Y * (0.05 * b.h * s); let e = smooth(0.0, 1.0, sc); ball = ball.mix(to, e); ball += lat0 * (l.side * 0.18 * b.h * s * (PI * e).sin()); a = lerp(a, 1.9, e); tp = lerp(tp, 0.25, e); }
            let foot = |a: f32| ypr(yaw, a - b.a, 0.0); let max = b.long * s; let min = (b.f - b.t).abs() * s * 1.08 + 0.02 * s; let m = b.m * s;
            let reach = (ball - hip).len(); if reach > (max + m) * 0.999 { ball = hip + (ball - hip) * ((max + m) * 0.999 / reach); }
            // if thigh and shin cannot span it, lean the foot towards the hip until they can
            let mut an = ball + foot(a).rot(b.md) * m; if (an - hip).len() > max { let d = hip - ball; let best = f32::atan2(-d.dot(fw), d.y); let (mut lo, mut hi) = (0.0, 1.0); for _ in 0..7 { let u = (lo + hi) * 0.5; if (ball + foot(lerp(a, best, u)).rot(b.md) * m - hip).len() > max { lo = u; } else { hi = u; } } a = lerp(a, best, hi * if f.st < 0.0 { smooth(0.45, 1.0, f.sw) } else { 1.0 }); an = ball + foot(a).rot(b.md) * m; }
            let mut d = an - hip; let r = clamp(d.len(), min, max); d = d.norm(); if d.len() < 0.5 { d = -Y; } an = hip + d * r; let (fl, tl) = (b.f * s, b.t * s); let x = (fl * fl - tl * tl + r * r) / (2.0 * r); let y = (fl * fl - x * x).max(0.0).sqrt();
            let mut pole = turn.rot(b.pole) + lat0 * (l.side * 0.45 * lie) + Y * (if l.front { 1.3 * lie } else { 0.3 * lie }); pole = (pole - d * pole.dot(d)).norm(); let knee = hip + d * x + pole * y; let nn = d.cross(pole).norm();
            self.p[l.knee] = knee; self.p[l.ankle] = an; self.q[l.hip] = align(b.fd, b.n, (knee - hip).norm(), nn); self.q[l.knee] = align(b.td, b.n, (an - knee).norm(), nn); self.q[l.ankle] = foot(a); self.hang(l.ball, l.ankle);
            self.q[l.ball] = ypr(yaw, -tp + if f.st >= 0.0 { f.tilt * (1.0 - tp) } else { 0.0 }, 0.0);
            // hanging free: a reared-up animal's forelegs, or a dead one's
            let free = if self.dead != 0.0 { smooth(0.12, 0.75, self.dead_t / (0.6 + 0.42 * (rig.hip * s).sqrt())) } else if l.front { smooth(0.10, 0.34, is.rear) } else { 0.0 };
            if free > 0.0 {
                let up = if self.dead * l.side < 0.0 { 0.0 } else { 1.0 }; let limp: [f32; 4] = if l.front { [0.10 + 0.25 * up, 0.35, -0.25 - 0.3 * up, -0.55] } else { [0.30 - 0.35 * up, -0.35 + 0.15 * up, 0.05, -0.55] }; let base = self.q[par]; let mut w = base; let mut from = par;
                for (j, r) in [l.hip, l.knee, l.ankle, l.ball].into_iter().zip(limp) { w = base * Q::axis(X, -r); if j != l.hip { self.hang(j, from); } self.q[j] = blend(self.q[j], w, free); from = j; } let _ = w;
            }
        }
    }
    /// A dead weight: neck, tail and legs sink until the ground holds them.
    fn limp(&mut self, g: &Ground) {
        let k = self.k; let e = self.down[0]; let u = self.dead_t; let late = |d: f32| smooth(d, d + 0.9, u) * e; let mut c: Vec<usize> = k.neck.to_vec(); c.push(k.head);
        self.drape(g, k.chest, &c, V3::from(k.mouth), late(0.45)); if k.jaw != 255 { let jaw = self.is.jaw; self.hang(k.jaw, k.head); self.q[k.jaw] = self.q[k.head] * Q::axis(X, jaw); }
        self.drape(g, k.pelvis, k.tail, V3::from(k.tail_tip), late(0.55));
        for l in k.legs { let b = V3::from(k.bind[l.ball]); self.drape(g, if l.front { k.chest } else { k.pelvis }, &[l.hip, l.knee, l.ankle, l.ball], b + Z * l.toe - Y * (l.sole * 0.5), late(0.35) * 0.8); }
        for a in k.arms { self.hang(a.upper, k.chest); self.hang(a.fore, a.upper); if a.hand != 255 { self.hang(a.hand, a.fore); } }
    }
    fn drape(&mut self, g: &Ground, par: usize, chain: &[usize], tip: V3, sag: f32) {
        let k = self.k; let s = self.s;
        for (i, &j) in chain.iter().enumerate() {
            if i > 0 { self.hang(j, chain[i - 1]); } else { self.hang(j, par); } let (to, r) = if i + 1 < chain.len() { (V3::from(k.bind[chain[i + 1]]), k.rad[chain[i + 1]]) } else { (tip, k.rad[j] * 0.7) };
            let d = self.q[j].rot((to - V3::from(k.bind[j])) * s); let l = d.len(); if l < 1e-3 { continue; } let q = self.p[j] + d; let y = (q.y - sag * l).max(g.h(q.x, q.z) + r * 0.86 * s) - self.p[j].y; let flat = d.flat().max(l * 0.2); let y = clamp(y, -l * 0.97, l * 0.97); let h = (l * l - y * y).max(0.0).sqrt() / flat;
            self.q[j] = unit(swing_to(d * (1.0 / l), v3(d.x * h, y, d.z * h).norm()) * self.q[j]);
        }
    }
    fn fly(&mut self, g: &Ground, dt: f32) {
        let k = self.k; let rig = &crate::rigs()[self.kind]; let (s, is, yaw) = (self.s, self.is, self.yaw); let dead = self.dead != 0.0; let mut limp = 0.0; let floor = g.h(self.pos.x, self.pos.z) + 0.55 * s;
        if dead { self.fell = (self.fell + 9.81 * dt).min(24.0); self.pos.y = (self.pos.y - self.fell * dt).max(floor); limp = smooth(0.0, 0.9, self.dead_t); } let grounded = dead && self.pos.y <= floor + 0.01; if dead && !grounded { self.yaw = wrap(self.yaw + dt * 1.4 * self.dead); }
        self.flap = damp(self.flap, if dead { 0.0 } else { self.flap_want }, 1.6, dt); self.fph += dt * (3.4 + 0.8 * self.flap); let a = self.flap; let fph = self.fph; let lag = |o: f32| (fph - o).sin(); let w = fph.sin(); let flat = if grounded { 1.0 } else { 0.0 };
        let pit = is.pitch - limp * 0.7 * (1.0 - flat); let roll = is.roll + limp * 0.5 * self.dead * (1.0 - flat); let pv = k.pelvis; self.q[pv] = ypr(yaw, pit - lag(0.6) * 0.02 * a, roll); self.p[pv] = self.pos; self.p[pv].y -= w * 0.28 * a * s; let c = k.chest; self.hang(c, pv); self.q[c] = ypr(yaw, pit + lag(0.3) * 0.02 * a, roll); let mut pr = c; let n = k.neck.len() as f32;
        for (i, &j) in k.neck.iter().enumerate() { let q = (i + 1) as f32 / (n + 1.0); self.hang(j, pr); self.q[j] = ypr(yaw + is.look * q, pit * (1.0 - 0.6 * q) + (is.neck - k.neck_rest) * q * 0.4 - 0.24 * q + lag(0.8 + q) * 0.035 * a * q - limp * (0.5 - 0.5 * flat) * q, roll * (1.0 - q)); pr = j; }
        let h = k.head; self.hang(h, pr); self.q[h] = ypr(yaw + is.look, pit * 0.4 + is.head - k.head_rest + lag(2.0) * 0.015 * a - 0.10 - limp * 0.4 * (1.0 - flat), roll * 0.15); self.hang(k.jaw, h); self.q[k.jaw] = self.q[h] * Q::axis(X, is.jaw);
        let base = ypr(yaw, pit, roll); const AMP: [f32; 5] = [0.32, 0.17, 0.13, 0.13, 0.12];
        for sd in 0..2 {
            let sg = 1.0 - 2.0 * sd as f32; let mut p = c; let mut add = 0.0;
            for i in 0..5 {
                let fi = i as f32; let j = k.wings[sd * 5 + i]; let (bd, bc, e0, s0) = rig.wing[sd * 5 + i]; self.hang(j, p); let outer = if i > 1 { 1.0 } else { 0.0 }; let fold = outer * a * (-(fph - fi * 0.5).cos()).max(0.0); add += AMP[i] * a * lag(fi * 0.5) - 0.10 * fold + limp * (1.0 - flat) * [0.75, 0.15, 0.1, 0.1, 0.1][i];
                let el = e0 + add - limp * flat * 0.05 * fi; let sw = s0 - 0.10 * fold - limp * flat * 0.18 * fi; let tw = 0.10 * a * (fph - fi * 0.4).cos() * (fi / 4.0); let d = v3(sg * el.cos() * sw.cos(), el.sin(), el.cos() * sw.sin()).norm(); let c0 = v3(0.0, tw - 0.06, -1.0); self.q[j] = align(bd, bc, base.rot(d), base.rot((c0 - d * c0.dot(d)).norm())); p = j;
            }
        }
        for l in k.legs { self.hang(l.hip, pv); self.q[l.hip] = ypr(yaw + l.side * 0.04, pit * 0.8 + lag(1.0) * 0.05 * a, roll); let mut q = l.hip; for (i, j) in [l.knee, l.ankle, l.ball].into_iter().enumerate() { self.hang(j, q); self.q[j] = ypr(yaw + l.side * 0.04, pit * 0.6 + lag(1.6 + i as f32 * 0.4) * 0.06 * a, roll); q = j; } }
    }
    /// Skinning matrices, three rows of four for each joint.
    pub fn write(&self, out: &mut [f32]) {
        for i in 0..self.k.joints {
            let k = self.s * if i == self.k.chest { self.chest_scale } else { 1.0 }; let b = V3::from(self.k.bind[i]); let r = self.q[i].rows(); let p = self.p[i]; let t = [p.x, p.y, p.z];
            for a in 0..3 { let v = r[a] * k; let o = i * 12 + a * 4; out[o] = v.x; out[o + 1] = v.y; out[o + 2] = v.z; out[o + 3] = t[a] - v.dot(b); }
        }
    }
    pub fn eye(&self, side: f32) -> (V3, f32, Q) { let e = self.k.eye; let h = self.k.head; let p = self.p[h] + self.q[h].rot((v3(e[0] * side, e[1], e[2]) - V3::from(self.k.bind[h])) * self.s); (p, e[3] * self.s, self.q[h] * Q::axis(Y, side * PI / 2.0 * e[4])) }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn flat() -> Ground { Ground { height: vec![20.0; crate::terrain::N * crate::terrain::N], ctrl: vec![], aux: vec![], far: vec![], dirty: vec![] } }
    /// Walks every animal at every speed and measures it: bones keep their length, standing feet stay put, nothing jumps.
    #[test] fn animals_move_like_bodies() {
        let g = flat(); let dt = 1.0 / 60.0;
        for (kind, k) in crate::species::KINDS.iter().enumerate() {
            if k.flyer { continue; }
            for (part, turn) in [(0.0, 0.0), (0.0, 0.5), (0.2, 0.0), (0.2, 0.4), (0.5, 0.3), (1.0, 0.0), (1.0, 0.5)] {
                let mut a = Animal::new(kind, 1.0, 5); a.place(&g, 0.0, 0.0, 0.0); let v = k.fast * part; let (mut slip, mut stretch, mut jump, mut hip) = (0.0f32, 0.0f32, 0.0f32, (9.0f32, 0.0f32)); let mut last = a.p.clone(); let mut feet = a.feet; let mut vel = vec![V3::default(); k.joints]; let mut lost = 0.0f32;
                for i in 0..1500 {
                    a.speed = damp(a.speed, v, 1.5, dt); a.turn = damp(a.turn, turn, 2.0, dt); a.step(dt); a.update(&g, dt); if i < 500 { last = a.p.clone(); feet = a.feet; continue; }
                    for (n, l) in k.legs.iter().enumerate() { let (f, o) = (a.feet[n], feet[n]); if f.st >= 0.0 && o.st >= 0.0 && f.st > o.st { slip = slip.max((f.pos - o.pos).len()); let want = f.pos.y + l.sole; lost = lost.max((a.p[l.ball] - v3(f.pos.x, want, f.pos.z)).len() - l.toe * 0.75); } }
                    for j in 0..k.joints { if k.parent[j] < 255 && !k.legs.iter().any(|l| l.hip == j) { let b = (V3::from(k.bind[j]) - V3::from(k.bind[k.parent[j]])).len(); stretch = stretch.max(((a.p[j] - a.p[k.parent[j]]).len() - b).abs() / b.max(0.1)); } let w = a.p[j] - last[j]; if i > 501 { jump = jump.max((w - vel[j]).len()); } vel[j] = w; }
                    let h = a.p[k.pelvis].y - 20.0; hip = (hip.0.min(h), hip.1.max(h)); last = a.p.clone(); feet = a.feet;
                }
                println!("{:7} {:5.2} m/s turn {:.1}: hz {:.2} duty {:.2} hips {:.2}..{:.2} slip {:.4} off {:.3} stretch {:.3} jerk {:.3}", k.name, v, turn, a.f, a.duty, hip.0, hip.1, slip, lost, stretch, jump);
                assert!(slip < 1e-4 && stretch < 0.03 && lost < 0.12 * k.legs[0].toe.max(0.3) + 0.05, "{} {}", k.name, v); for q in &a.q { assert!(q.w.is_finite()); }
            }
        }
    }
    /// A dead animal ends up lying on the ground, on its side, and stays there.
    #[test] fn the_dead_lie_down() {
        let g = flat(); let dt = 1.0 / 60.0;
        for (kind, k) in crate::species::KINDS.iter().enumerate() { for side in [1.0, -1.0] {
            let mut a = Animal::new(kind, 1.0, 9); a.place(&g, 0.0, 0.0, 0.0); if k.flyer { a.pos.y = 50.0; } a.speed = 3.0; for _ in 0..200 { a.step(dt); a.update(&g, dt); } a.dead = side; for _ in 0..700 { a.speed = damp(a.speed, 0.0, 2.0, dt); if !k.flyer { a.step(dt); } a.update(&g, dt); }
            let top = a.p.iter().fold(0.0f32, |m, p| m.max(p.y - 20.0)); let low = a.p.iter().fold(9.0f32, |m, p| m.min(p.y - 20.0)); println!("{:7} highest joint {:.2} lowest {:.2} (hip was {:.2})", k.name, top, low, k.bind[k.legs[0].hip][1]); assert!(low > -0.25); if !k.flyer { assert!(top < k.bind[k.pelvis][1] * 0.75, "{}", k.name); }
        } }
    }
}
