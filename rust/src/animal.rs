//! One living animal: a procedural gait. Nothing is a recorded clip. Feet are planted on the real
//! ground, the legs are solved from hip to foot, and the body rides on top.
use crate::math::*;
use crate::terrain::Ground;
use std::f32::consts::PI;

pub struct Leg { pub hip: usize, pub knee: usize, pub ankle: usize, pub ball: usize, pub side: f32, pub front: bool, pub sole: f32 }
pub struct Arm { pub upper: usize, pub fore: usize, pub hand: usize, pub side: f32 }
pub struct Kind {
    pub name: &'static str, pub joints: usize, pub parent: &'static [usize], pub bind: &'static [[f32; 3]],
    pub pelvis: usize, pub chest: usize, pub head: usize, pub jaw: usize, pub tail: &'static [usize], pub neck: &'static [usize], pub spine: &'static [usize], pub wings: &'static [usize],
    pub legs: &'static [Leg], pub arms: &'static [Arm],
    pub width: f32, pub width_f: f32, pub fwd: f32, pub fwd_f: f32, pub lift: f32, pub theta: [f32; 4], pub theta_f: [f32; 4], pub stride: [f32; 2], pub duty: [f32; 2],
    pub bob: f32, pub sway: f32, pub roll: f32, pub hip: f32, pub tail_base: f32, pub tail_curve: f32, pub tail_wave: f32, pub radius: f32, pub height: f32, pub length: f32,
    pub eye: [f32; 5], pub iris: [f32; 3], pub neck_rest: f32, pub head_rest: f32, pub jaw_rest: f32, pub lie_drop: f32, pub belly: f32, pub flyer: bool,
}

#[derive(Clone, Copy, Default)]
struct Bones { f: f32, t: f32, m: f32, fd: V3, td: V3, md: V3, n: V3 }
/// Measurements taken once from the sculpted pose.
pub struct Rig { q0: Vec<Q>, legs: Vec<Bones>, hip_y: f32, wing: Vec<(V3, V3)> }
impl Rig {
    pub fn new(k: &Kind) -> Rig {
        let b = |i: usize| V3::from(k.bind[i]);
        let mut q0 = vec![Q::default(); k.joints];
        for (i, &t) in k.tail.iter().enumerate() {
            if i + 1 < k.tail.len() { let d = b(k.tail[i + 1]) - b(t); q0[t] = Q::axis(Y, -f32::atan2(-d.x, -d.z)); } else { q0[t] = q0[k.tail[i - 1]]; }
        }
        for (i, &n) in k.neck.iter().enumerate() { let d = b(*k.neck.get(i + 1).unwrap_or(&k.head)) - b(n); q0[n] = Q::axis(Y, -f32::atan2(d.x, d.z)); }
        let legs = k.legs.iter().map(|l| {
            let (h, kn, a, bl) = (b(l.hip), b(l.knee), b(l.ankle), b(l.ball));
            let mut n = (a - h).cross(kn - h); if n.len() < 0.02 { n = X; }
            Bones { f: (kn - h).len(), t: (a - kn).len(), m: (a - bl).len(), fd: (kn - h).norm(), td: (a - kn).norm(), md: (a - bl).norm(), n: n.norm() }
        }).collect();
        let hip_y = if k.hip > 0.0 { k.hip + b(k.pelvis).y - b(k.legs[0].hip).y } else { b(k.pelvis).y };
        let mut wing = vec![];
        for s in 0..k.wings.len() / 5 { for i in 0..5 {
            let j = |q: usize| b(k.wings[s * 5 + q]);
            let d = if i < 4 { (j(i + 1) - j(i)).norm() } else { (j(4) - j(3)).norm() };
            let c = v3(0.0, -0.70, -0.71); wing.push((d, (c - d * c.dot(d)).norm()));
        } }
        Rig { q0, legs, hip_y, wing }
    }
}

/// Pose controls. The brain sets `want`; `is` eases towards it.
#[derive(Clone, Copy, Default)]
pub struct Pose { pub neck: f32, pub head: f32, pub look: f32, pub jaw: f32, pub drop: f32, pub pitch: f32, pub roll: f32, pub lie: f32, pub rear: f32, pub tail: f32 }
#[derive(Clone, Copy, Default)]
struct Foot { pos: V3, from: V3, swing: bool, th: f32, st: f32, sw: f32, off: f32, d: f32 }

pub struct Animal {
    pub kind: usize, pub k: &'static Kind, pub s: f32, pub pos: V3, pub yaw: f32, pub speed: f32, pub turn: f32, pub vel: V3, pub want: Pose, pub is: Pose,
    pub p: Vec<V3>, pub q: Vec<Q>, chest_scale: f32, feet: [Foot; 4], tail_yaw: [f32; 8],
    phase: f32, pub t: f32, seed: f32, first: bool, first_tail: bool, gy: f32, gp: f32, gr: f32, ground_init: bool, sink: f32, run: f32, duty: f32,
    pub shake: f32, pub dead: f32, pub dead_t: f32, pub flap_want: f32, flap: f32, fph: f32, pub blink: f32, next_blink: f32, rng: Rng,
    pub steps: Vec<(V3, f32)>, pub head_pos: V3, pub mouth: V3, pub centre: V3, pub breath: f32,
}
impl Animal {
    pub fn new(kind: usize, scale: f32, seed: u32) -> Animal {
        let k = &crate::species::KINDS[kind]; let mut rng = Rng(seed.wrapping_mul(977).wrapping_add(13));
        let want = Pose { neck: k.neck_rest, head: k.head_rest, ..Default::default() };
        let mut feet = [Foot::default(); 4];
        for (i, l) in k.legs.iter().enumerate() { feet[i].off = if k.legs.len() == 2 { i as f32 * 0.5 } else { [0.0, 0.5, 0.25, 0.75][i] }; feet[i].th = if l.front { 0.0 } else { 0.3 }; feet[i].st = 0.3; }
        Animal { kind, k, s: scale, pos: V3::default(), yaw: 0.0, speed: 0.0, turn: 0.0, vel: V3::default(), want, is: want, p: k.bind.iter().map(|&b| b.into()).collect(), q: vec![Q::default(); k.joints], chest_scale: 1.0, feet, tail_yaw: [0.0; 8],
            phase: rng.f(), t: rng.f() * 50.0, seed: seed as f32, first: true, first_tail: true, gy: 0.0, gp: 0.0, gr: 0.0, ground_init: false, sink: 0.0, run: 0.0, duty: 0.6, shake: 0.0, dead: 0.0, dead_t: 0.0, flap_want: 1.0, flap: 1.0, fph: rng.f() * 6.0, blink: 0.0, next_blink: 2.0, rng,
            steps: vec![], head_pos: V3::default(), mouth: V3::default(), centre: V3::default(), breath: 1.0 }
    }
    pub fn place(&mut self, g: &Ground, x: f32, z: f32, yaw: f32) { self.pos = v3(x, g.h(x, z), z); self.yaw = yaw; self.first = true; self.first_tail = true; self.ground_init = false; }
    fn home(&self, i: usize) -> V3 {
        let (k, l) = (self.k, &self.k.legs[i]); let b = k.bind[l.hip];
        let w = (if l.front { k.width_f } else { k.width }) * (1.0 + self.is.lie * 0.35); let z = b[2] + (if l.front { k.fwd_f } else { k.fwd }) + self.is.lie * (if l.front { 0.5 } else { 0.7 });
        let (s, c) = self.yaw.sin_cos(); let (x, zz) = (l.side * w * self.s, z * self.s); v3(self.pos.x + x * c + zz * s, 0.0, self.pos.z - x * s + zz * c)
    }
    pub fn step(&mut self, dt: f32) { self.yaw = wrap(self.yaw + self.turn * dt); self.vel = v3(self.yaw.sin() * self.speed, 0.0, self.yaw.cos() * self.speed); self.pos.x += self.vel.x * dt; self.pos.z += self.vel.z * dt; }
    pub fn update(&mut self, g: &Ground, dt: f32) {
        self.t += dt; self.steps.clear(); let (w, i) = (self.want, &mut self.is);
        i.neck = damp(i.neck, w.neck, 2.2, dt); i.head = damp(i.head, w.head, 2.6, dt); i.look = damp_a(i.look, w.look, 2.4, dt); i.jaw = damp(i.jaw, w.jaw, 9.0, dt); i.drop = damp(i.drop, w.drop, 2.4, dt); i.pitch = damp(i.pitch, w.pitch, 2.0, dt); i.roll = damp(i.roll, w.roll, 3.0, dt); i.lie = damp(i.lie, w.lie, 0.8, dt); i.rear = damp(i.rear, w.rear, 2.0, dt); i.tail = damp(i.tail, w.tail, 2.0, dt);
        self.next_blink -= dt; if self.next_blink < 0.0 { self.blink = 1.0; self.next_blink = 2.5 + self.rng.f() * 5.0; } self.blink = (self.blink - dt * 5.5).max(0.0);
        if self.k.flyer { self.fly(dt); } else { self.walk(g, dt); self.body(g, dt); self.limbs(); if self.dead != 0.0 { self.dead_t += dt; self.fall(g); } }
        let k = self.k; let h = self.p[k.head]; self.head_pos = h;
        self.mouth = h + self.q[k.head].rot(v3(0.0, -0.35, 1.2 * k.length / 12.0) * self.s); self.centre = self.p[k.chest].mix(self.p[k.pelvis], 0.5);
    }
    fn walk(&mut self, g: &Ground, dt: f32) {
        let k = self.k; let s = self.s; let n = k.legs.len(); let v = self.speed.abs(); let rs = s.sqrt();
        let run = smooth(k.stride[0] * 1.1, k.stride[0] * 3.4, v / rs); self.run = run; let stride = (k.stride[0] + k.stride[1] * v / rs) * s; let duty = lerp(k.duty[0], k.duty[1], run); self.duty = duty;
        let mut f = v / stride; let mut need = false; let tol = 0.30 * s * (if n > 2 { 1.0 } else { 1.1 }) * (k.radius / 4.0 + 0.35);
        for i in 0..n { let h = self.home(i); self.feet[i].d = hyp(self.feet[i].pos.x - h.x, self.feet[i].pos.z - h.z); if self.feet[i].swing || self.feet[i].d > tol { need = true; } }
        let shuffle = if k.length > 20.0 { 0.24 } else { 0.42 };
        if f < shuffle && (need || self.turn.abs() > 0.12) && self.dead == 0.0 { f = f.max(shuffle / rs); }
        self.phase = (self.phase + f * dt).fract(); let trot = if n > 2 { run } else { 0.0 };
        for i in 0..n {
            let l = &k.legs[i]; let off = if l.front { self.feet[i].off + 0.25 * trot } else { self.feet[i].off }; let ph = (self.phase + off).fract(); let h = self.home(i); let b = &self.feet[i];
            let reach = self.speed.signum() * (stride * duty * 0.5).min(k.length * 0.35 * s); let mut nf = *b;
            if self.first { nf.pos = v3(h.x, g.h(h.x, h.z), h.z); nf.swing = false; nf.from = nf.pos; self.feet[i] = nf; continue; }
            if ph < duty || f == 0.0 { if b.swing { nf.swing = false; nf.pos.y = g.h(b.pos.x, b.pos.z); self.steps.push((nf.pos, run)); } nf.st = ph / duty; }
            else {
                if !b.swing { nf.swing = true; nf.from = b.pos; }
                let w = (ph - duty) / (1.0 - duty); let left = if f > 0.0 { (1.0 - w) * (1.0 - duty) / f } else { 0.0 }; let (sn, cs) = self.yaw.sin_cos();
                let mut to = v3(h.x + self.vel.x * left + sn * reach, 0.0, h.z + self.vel.z * left + cs * reach); to.y = g.h(to.x, to.z);
                let e = w * w * (3.0 - 2.0 * w); nf.pos = nf.from.mix(to, e); nf.pos.y += (PI * w.powf(0.85)).sin() * k.lift * s * lerp(0.75, 1.5, run) * (if v < 0.3 { 0.6 } else { 1.0 }); nf.sw = w; nf.st = -1.0;
            }
            self.feet[i] = nf;
        }
        self.first = false;
    }
    fn hang(&mut self, j: usize, par: usize) { let k = self.k; self.p[j] = self.p[par] + self.q[par].rot((V3::from(k.bind[j]) - V3::from(k.bind[par])) * self.s); }
    fn body(&mut self, g: &Ground, dt: f32) {
        let k = self.k; let rig = &crate::rigs()[self.kind]; let (s, is, t) = (self.s, self.is, self.t); let quad = k.legs.len() > 2; let v = self.speed.abs(); let run = self.run;
        let mv = smooth(0.0, k.stride[0] * 0.5, v); let (sn, cs) = self.yaw.sin_cos(); let pz = k.bind[k.pelvis][2];
        let at = |z: f32| g.h(self.pos.x + sn * z * s, self.pos.z + cs * z * s);
        let gh = at(pz); let ahead = if quad { k.bind[k.chest][2] } else { pz + 2.2 * k.length / 12.0 }; let gf = at(ahead); let dz = ahead - pz;
        let side = g.h(self.pos.x + cs * 0.8 * s, self.pos.z - sn * 0.8 * s) - g.h(self.pos.x - cs * 0.8 * s, self.pos.z + sn * 0.8 * s);
        let slope = f32::atan2(gf - gh, dz * s) * (if quad { 1.0 } else { 0.3 }); if !self.ground_init { self.gy = gh; self.gp = slope; self.ground_init = true; }
        self.gy = damp(self.gy, gh, 7.0, dt); self.gp = damp(self.gp, slope, 4.0, dt); self.gr = damp(self.gr, -f32::atan2(side, 1.6 * s) * 0.45, 4.0, dt); self.pos.y = self.gy;
        let mid = self.phase - self.duty * 0.5; let c2 = (4.0 * PI * mid).cos(); let (s1, c1) = (2.0 * PI * mid).sin_cos(); let br = (t * (1.1 + 0.5 * run) * (1.6 - k.length.min(13.0) * 0.06)).sin() * self.breath;
        let bob = k.bob * c2 * mv * lerp(1.0, 1.8, run) + br * 0.008 * k.length / 8.0; let idle = (1.0 - mv) * (1.0 - is.lie); let pel = k.bind[k.pelvis][1];
        // keep every planted foot within reach
        let mut need = 0.0f32;
        for i in 0..2 {
            let l = &k.legs[i]; let b = &rig.legs[i]; let h = k.bind[l.hip]; let f = &self.feet[i]; let max = (b.f + b.t) * 0.985; let a = b.m * 0.96 + l.sole;
            let dzf = (f.pos.x - self.pos.x) * sn + (f.pos.z - self.pos.z) * cs - h[2] * s; let ax = dzf / s - (if f.st >= 0.0 { 0.12 } else { 0.0 });
            let vy = (max * max - ax * ax * 0.8).max(0.05).sqrt(); need = need.max(rig.hip_y - (pel - h[1]) - ((f.pos.y - self.gy) / s + a + vy));
        }
        self.sink = damp(self.sink, clamp(need, 0.0, 1.0), 12.0, dt);
        let py = self.gy + (rig.hip_y + bob - is.lie * k.lie_drop - is.drop - self.sink * 0.9) * s; let px = k.sway * c1 * mv * s + (t * 0.31 + self.seed).sin() * 0.03 * idle * k.length / 8.0;
        self.p[k.pelvis] = v3(self.pos.x + cs * px + sn * pz * s, py, self.pos.z - sn * px + cs * pz * s);
        let yo = 0.05 * s1 * mv; let roll = self.gr - k.roll * c1 * mv + is.roll; let pit = self.gp + is.pitch + 0.012 * (4.0 * PI * mid + 1.0).sin() * mv + is.rear; let turn = clamp(self.turn, -1.0, 1.0);
        self.q[k.pelvis] = ypr(self.yaw + yo, pit, roll); let mut par = k.pelvis;
        for (i, &j) in k.spine.iter().enumerate() { let w = (i + 1) as f32 / k.spine.len() as f32; self.hang(j, par); self.q[j] = ypr(self.yaw - yo * w + turn * 0.10 * w + is.look * 0.08 * w, pit - (if quad { 0.0 } else { 0.02 * w }), roll * (1.0 - w * 0.5)); par = j; }
        self.chest_scale = 1.0 + 0.012 * br; let chest = par; let cy = self.yaw + turn * 0.10;
        // neck and head: steadied against the body's bounce, as birds do
        let n = k.neck.len() as f32; let hy = cy + is.look; let hp = is.head + self.gp * 0.4 + is.rear * 0.5 - 0.03 * (4.0 * PI * mid + 0.6).sin() * mv; let idn = 0.03 * (t * 0.7 + self.seed).sin(); let mut prev = chest;
        for (i, &j) in k.neck.iter().enumerate() {
            let w = (i + 1) as f32 / (n + 1.0); self.hang(j, prev);
            self.q[j] = ypr(lerp(cy, hy, w * 0.85), pit * (1.0 - w) + (is.neck - k.neck_rest) * lerp(0.65, 1.0, w) + idn * w - (bob - br * 0.008) * 0.12 * w, roll * (1.0 - w)) * rig.q0[j]; prev = j;
        }
        let h = k.head; self.hang(h, prev); self.q[h] = ypr(hy, hp + (is.neck - k.neck_rest) * 0.35 + idn * 0.5, is.look * -0.12 + (t * 0.43 + self.seed * 2.0).sin() * 0.025);
        if self.shake > 0.0 { self.q[h] = self.q[h] * Q::axis(Y, (t * 17.0).sin() * 0.22 * self.shake); }
        if k.jaw != 255 { self.hang(k.jaw, h); self.q[k.jaw] = self.q[h] * Q::axis(X, k.jaw_rest * (1.0 - (is.jaw * 4.0).min(1.0)) + is.jaw); }
        // tail: every joint follows the one before with a little delay
        let mut tp = k.pelvis; let nt = k.tail.len() as f32;
        for (i, &j) in k.tail.iter().enumerate() {
            let fi = i as f32; let w = (fi + 1.0) / nt; let tgt = if i > 0 { self.tail_yaw[i - 1] } else { self.yaw + yo * 0.5 }; if self.first_tail { self.tail_yaw[i] = self.yaw; }
            self.tail_yaw[i] = damp_a(self.tail_yaw[i], tgt, 9.0 - fi * 0.55, dt); self.hang(j, tp);
            let wave = (2.0 * PI * self.phase - fi * 0.75).sin() * k.tail_wave * w * mv * 1.6 + (t * 0.55 - fi * 0.5 + self.seed).sin() * 0.055 * w * (1.0 - mv * 0.6) + is.tail * w;
            let pt = -(k.tail_base + k.tail_curve * fi) + pit * (1.0 - w * 0.8) + (4.0 * PI * self.phase - fi * 0.6).sin() * 0.014 * mv + (t * 0.4 - fi * 0.4).sin() * 0.012;
            self.q[j] = ypr(self.tail_yaw[i] + wave, pt - is.lie * 0.05 * (if i < 2 { 1.2 } else { -0.3 }), roll * (1.0 - w)) * rig.q0[j]; tp = j;
        }
        self.first_tail = false;
        for a in k.arms {
            let sw = (2.0 * PI * self.phase + (if a.side > 0.0 { 0.0 } else { PI })).sin() * 0.10 * mv + br * 0.02; self.hang(a.upper, chest); self.q[a.upper] = self.q[chest] * Q::axis(X, sw); self.hang(a.fore, a.upper); self.q[a.fore] = self.q[a.upper] * Q::axis(X, -sw * 0.6 + (t * 0.9 + a.side).sin() * 0.03);
            if a.hand != 255 { self.hang(a.hand, a.fore); self.q[a.hand] = self.q[a.fore] * Q::axis(X, (t * 0.7 + a.side).sin() * 0.05); }
        }
    }
    fn limbs(&mut self) {
        let k = self.k; let s = self.s; let is = self.is; let rig = &crate::rigs()[self.kind]; let (sn, cs) = self.yaw.sin_cos(); let fw = v3(sn, 0.0, cs); let lat = v3(cs, 0.0, -sn); let mv = smooth(0.0, k.stride[0] * 0.5, self.speed.abs()) * 0.9 + 0.1;
        for (i, l) in k.legs.iter().enumerate() {
            let b = rig.legs[i]; let th = if l.front { k.theta_f } else { k.theta }; self.hang(l.hip, if l.front { k.chest } else { k.pelvis }); let hip = self.p[l.hip]; let f = self.feet[i];
            // heel angle through the step: reaching, flat, pushing off, folded
            let (mut a, toe);
            if f.st >= 0.0 { let u = f.st; a = if u < 0.45 { lerp(th[0], th[1], u / 0.45) } else { lerp(th[1], th[2], ((u - 0.45) / 0.55).powf(1.6)) }; a = lerp(lerp(th[0], th[1], 0.55), a, mv); toe = -(u - 0.82).max(0.0) * 1.2 * mv; }
            else { let u = f.sw; a = if u < 0.45 { lerp(th[2] * mv, th[3], smooth(0.0, 0.45, u)) } else { lerp(th[3], th[0], smooth(0.45, 1.0, u)) }; toe = -(PI * (u * 1.15).min(1.0)).sin() * 0.75; }
            a = lerp(a, if l.front { 0.2 } else { 1.25 }, is.lie); a = damp(f.th, a, 26.0, 1.0 / 60.0); self.feet[i].th = a;
            let mut ball = f.pos; ball.y += l.sole * s + (if f.st < 0.0 { 0.0 } else { (-toe).max(0.0) * 0.06 });
            let mut md = Y * a.cos() + fw * -a.sin(); let mut an = ball + md * (b.m * s); let mut d = an - hip; let mut r = d.len(); let (max, min) = ((b.f + b.t) * s * 0.999, (b.f - b.t).abs() * s * 1.05);
            if r > max { an = hip + d * (max / r); let e = an - ball; an = ball + e * (b.m * s / e.len().max(1e-4)); d = an - hip; r = d.len(); md = (an - ball).norm(); if r > max { r = max; } } else if r < min { r = min; }
            d = d.norm(); let (fl, tl) = (b.f * s, b.t * s); let x = (fl * fl - tl * tl + r * r) / (2.0 * r); let y = (fl * fl - x * x).max(0.0).sqrt();
            let mut pole = fw * (if l.front { -1.0 } else { 1.0 }) + lat * (l.side * (if l.front { 0.22 } else { 0.16 }) * (1.0 + is.lie * 2.5)); pole = (pole - d * pole.dot(d)).norm();
            let knee = hip + d * x + pole * y; let n = d.cross(pole).norm();
            self.p[l.knee] = knee; self.p[l.ankle] = an; self.p[l.ball] = ball;
            self.q[l.hip] = align(b.fd, b.n, (knee - hip).norm(), n); self.q[l.knee] = align(b.td, b.n, (an - knee).norm(), n); self.q[l.ankle] = align(b.md, X, md, lat);
            self.q[l.ball] = ypr(self.yaw, toe * (if l.front { 0.5 } else { 1.0 }) + (if f.st >= 0.0 { self.gp } else { 0.0 }), 0.0);
        }
    }
    /// Dying: the whole posed body tips over its feet and settles on its side.
    fn fall(&mut self, g: &Ground) {
        let k = self.k; let side = self.dead.signum(); let u = clamp(self.dead_t / (0.8 + k.height * 0.16), 0.0, 1.0); let e = u * u * (3.0 - 2.0 * u) * (1.0 - 0.05 * (u * 9.0).sin() * (1.0 - u)); let ang = side * 1.45 * e;
        let (sn, cs) = self.yaw.sin_cos(); let fw = v3(sn, 0.0, cs); let r = Q::axis(fw, ang); let pivot = v3(self.pos.x, self.gy + k.belly * 0.55 * self.s * e, self.pos.z);
        for i in 0..k.joints {
            let d = self.p[i] - v3(self.pos.x, self.gy, self.pos.z); let mut p = pivot + r.rot(d); let floor = g.h(p.x, p.z) + 0.16 * self.s; if p.y < floor { p.y = floor; }
            self.p[i] = p; self.q[i] = r * self.q[i];
        }
    }
    fn fly(&mut self, dt: f32) {
        let k = self.k; let rig = &crate::rigs()[self.kind]; let (s, is, yaw) = (self.s, self.is, self.yaw); self.flap = damp(self.flap, self.flap_want, 1.6, dt); self.fph += dt * (3.4 + 0.8 * self.flap); let a = self.flap; let w = self.fph.sin(); let fph = self.fph; let lag = |o: f32| (fph - o).sin();
        let pv = k.pelvis; self.q[pv] = ypr(yaw, is.pitch - 0.95, is.roll); self.p[pv] = self.pos; self.p[pv].y -= w * 0.28 * a * s; let c = k.chest; self.hang(c, pv); self.q[c] = ypr(yaw, is.pitch - 0.80, is.roll); let mut pr = c;
        for (i, &j) in k.neck.iter().enumerate() { let q = (i + 1) as f32 / 5.0; self.hang(j, pr); self.q[j] = ypr(yaw + is.look * q, is.pitch + lerp(-0.86, -0.72, q) + is.neck * q * 0.4 + w * 0.02 * a, is.roll * (1.0 - q)); pr = j; }
        let h = k.head; self.hang(h, pr); self.q[h] = ypr(yaw + is.look, -0.12 + is.head + w * 0.02 * a, is.roll * 0.15); self.hang(k.jaw, h); self.q[k.jaw] = self.q[h] * Q::axis(X, -0.33 + is.jaw);
        let base = ypr(yaw, is.pitch, is.roll); const AMP: [f32; 5] = [0.36, 0.20, 0.16, 0.16, 0.14]; const GLIDE: [f32; 5] = [0.13, 0.02, -0.09, -0.05, 0.10]; const SWEEP: [f32; 5] = [0.10, 0.22, 0.02, -0.16, -0.40];
        for sd in 0..2 {
            let sg = 1.0 - 2.0 * sd as f32; let mut p = c; let mut el = 0.0;
            for i in 0..5 {
                let fi = i as f32; let j = k.wings[sd * 5 + i]; self.hang(j, p); let outer = if i > 1 { 1.0 } else { 0.0 }; el += GLIDE[i] + AMP[i] * a * lag(fi * 0.5) - outer * 0.10 * a * (-(fph - fi * 0.5).cos()).max(0.0);
                let sw = SWEEP[i] - outer * 0.10 * a * (-fph.cos()).max(0.0); let tw = 0.10 * a * (fph - fi * 0.4).cos() * (fi / 4.0);
                let d = v3(sg * el.cos() * sw.cos(), el.sin(), sw.sin()).norm(); let c0 = v3(0.0, tw - 0.06, -1.0); let c1 = (c0 - d * c0.dot(d)).norm(); let (bd, bc) = rig.wing[sd * 5 + i]; self.q[j] = align(bd, bc, base.rot(d), base.rot(c1)); p = j;
            }
        }
        for l in k.legs { self.hang(l.hip, pv); self.q[l.hip] = ypr(yaw + l.side * 0.06, is.pitch - 1.15 + lag(1.0) * 0.05, is.roll); let mut q = l.hip; for j in [l.knee, l.ankle, l.ball] { self.hang(j, q); self.q[j] = ypr(yaw + l.side * 0.05, is.pitch - 1.0 + lag(1.6) * 0.06, is.roll); q = j; } }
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
