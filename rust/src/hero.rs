//! Your body, seen from outside. Movement clips are blended by how fast you really move, the feet are then set on the
//! ground under them, and the result is one matrix per joint, the same as for the animals.
use crate::math::*; use crate::player::Player; use crate::terrain::Ground; use std::f32::consts::PI;

pub const N: usize = 26;
static MOVES: &[u8] = include_bytes!("moves.bin");     // baked from the Universal Animation Library (CC0)
const PARENT: [usize; N] = [0, 0, 1, 2, 3, 4, 3, 6, 7, 8, 3, 10, 11, 12, 0, 14, 15, 16, 0, 18, 19, 20, 9, 22, 13, 24];
const IDLE: usize = 0; const WALK: usize = 1; const JOG: usize = 2; const SPRINT: usize = 3; const CROUCH: usize = 4; const SNEAK: usize = 5; pub const AIR: usize = 7; const LAND: usize = 8; pub const DEATH: usize = 9; pub const HIT: usize = 10; const REACH: usize = 11; const ROLL: usize = 12; pub const STRUCK: usize = 13; pub const KNEEL: usize = 14; pub const LIMP: usize = 15;
const START: [f32; 4] = [0.0, 0.20, 0.10, 0.14];       // where in each clip the left foot is planted
const STRIDE: [f32; 4] = [0.0, 1.31, 5.50, 5.94];      // metres covered by one full cycle

#[derive(Clone, Copy)]
struct Clip { n: usize, dur: f32, at: usize }
#[derive(Clone, Copy)]
struct Pose { q: [Q; N], hips: V3 }
pub struct Hero {
    clips: Vec<Clip>, rest0: [V3; N], pub rig: [f32; N * 7], rest: [V3; N], turn: [Q; N], k: f32, pub heading: f32, q: [Q; N], p: [V3; N], t: f32, air: f32, land: f32, fell: f32, dead: f32, hit: f32, reach: f32, reach_t: f32, down0: f32, lean: f32, tilt: f32, look: (f32, f32), speed: f32, drop: f32, foot: [f32; 2], last: f32, was_air: bool, was: Pose,
}
fn f(at: usize) -> f32 { f32::from_le_bytes([MOVES[at], MOVES[at + 1], MOVES[at + 2], MOVES[at + 3]]) }
/// Cycles a second that people use at this speed.
pub fn cadence(v: f32) -> f32 { if v < 1.65 { lerp(0.62, 0.86, clamp(v / 1.65, 0.0, 1.0)) } else { lerp(0.86, 1.44, smooth(1.2, 6.6, v)) } }
pub fn blend(a: Q, b: Q, t: f32) -> Q { slerpish(a, b, t) }
fn slerpish(a: Q, b: Q, t: f32) -> Q { let d = a.x * b.x + a.y * b.y + a.z * b.z + a.w * b.w; let s = if d < 0.0 { -t } else { t }; let u = 1.0 - t; let q = Q { x: a.x * u + b.x * s, y: a.y * u + b.y * s, z: a.z * u + b.z * s, w: a.w * u + b.w * s }; let l = 1.0 / (q.x * q.x + q.y * q.y + q.z * q.z + q.w * q.w).sqrt(); Q { x: q.x * l, y: q.y * l, z: q.z * l, w: q.w * l } }
impl Pose { fn mix(&mut self, o: &Pose, t: f32) { if t < 0.002 { return; } for i in 0..N { self.q[i] = slerpish(self.q[i], o.q[i], t); } self.hips = self.hips.mix(o.hips, t); } }
/// The shortest turn that takes direction `a` onto `b`.
fn swing(a: V3, b: V3) -> Q { let (a, b) = (a.norm(), b.norm()); let c = a.cross(b); let w = 1.0 + a.dot(b); if w < 1e-4 { return Q::default(); } let l = 1.0 / (c.dot(c) + w * w).sqrt(); Q { x: c.x * l, y: c.y * l, z: c.z * l, w: w * l } }

impl Hero {
    pub fn new() -> Hero {
        let nc = u32::from_le_bytes([MOVES[0], MOVES[1], MOVES[2], MOVES[3]]) as usize; let mut clips = vec![]; let mut at = 8 + nc * 12; let mut rest0 = [V3::default(); N]; for r in rest0.iter_mut() { *r = v3(f(at), f(at + 4), f(at + 8)); at += 12; }
        for c in 0..nc { let o = 8 + c * 12; let n = u32::from_le_bytes([MOVES[o], MOVES[o + 1], MOVES[o + 2], MOVES[o + 3]]) as usize; clips.push(Clip { n, dur: f(o + 4), at }); at += n * N * 8 + n * 12; }
        let mut h = Hero { clips, rest0, rig: [0.0; N * 7], rest: rest0, turn: [Q::default(); N], k: 1.0, heading: 0.0, q: [Q::default(); N], p: rest0, t: 0.0, air: 0.0, land: 9.0, fell: 0.0, dead: 0.0, hit: 0.0, reach: 0.0, reach_t: 0.0, down0: 0.0, lean: 0.0, tilt: 0.0, look: (0.0, 0.0), speed: 0.0, drop: 0.0, foot: [0.0; 2], last: 0.0, was_air: false, was: Pose { q: [Q::default(); N], hips: V3::default() } };
        for i in 0..N { h.rig[i * 3] = rest0[i].x; h.rig[i * 3 + 1] = rest0[i].y; h.rig[i * 3 + 2] = rest0[i].z; h.rig[N * 3 + i * 4 + 3] = 1.0; } h
    }
    /// A new suit has been written into `rig`: joint places, then the turn from its rest pose to the clips' rest pose.
    pub fn wear(&mut self) { for i in 0..N { let r = &self.rig; self.rest[i] = v3(r[i * 3], r[i * 3 + 1], r[i * 3 + 2]); let o = N * 3 + i * 4; self.turn[i] = Q { x: r[o], y: r[o + 1], z: r[o + 2], w: r[o + 3] }; } let leg = |r: &[V3; N]| (r[14] - r[15]).len() + (r[15] - r[16]).len() + r[16].y; self.k = leg(&self.rest) / leg(&self.rest0); }
    fn at(&self, c: usize, phase: f32, turns: bool) -> Pose {
        let c = self.clips[c]; let x = if turns { phase - phase.floor() } else { clamp(phase, 0.0, 1.0) } * (c.n - 1) as f32; let a = (x as usize).min(c.n - 2); let u = x - a as f32; let mut p = Pose { q: [Q::default(); N], hips: V3::default() };
        let g = |i: usize, k: usize| i16::from_le_bytes([MOVES[c.at + (a * N * 4 + i * 4 + k) * 2], MOVES[c.at + (a * N * 4 + i * 4 + k) * 2 + 1]]) as f32 / 32767.0; let g2 = |i: usize, k: usize| { let o = c.at + ((a + 1) * N * 4 + i * 4 + k) * 2; i16::from_le_bytes([MOVES[o], MOVES[o + 1]]) as f32 / 32767.0 };
        for i in 0..N { p.q[i] = slerpish(Q { x: g(i, 0), y: g(i, 1), z: g(i, 2), w: g(i, 3) }, Q { x: g2(i, 0), y: g2(i, 1), z: g2(i, 2), w: g2(i, 3) }, u); }
        let h = |j: usize| { let o = c.at + c.n * N * 8 + j * 12; v3(f(o), f(o + 4), f(o + 8)) }; p.hips = h(a).mix(h(a + 1), u); p
    }
    pub fn update(&mut self, me: &Player, g: &Ground, aim: bool, busy: bool, dt: f32) {
        self.t += dt; let sp = hyp(me.vel.x, me.vel.z); self.speed = damp(self.speed, sp, 14.0, dt); let v = self.speed;
        // face where you are going
        let want = if busy || (aim && sp < 0.6) { Some(me.yaw + PI) } else if sp > 0.35 && me.alive { Some(me.vel.x.atan2(me.vel.z)) } else { None }; let old = self.heading; if (me.pos - self.p[0]).flat() > 6.0 { self.heading = me.yaw + PI; self.drop = 0.0; self.foot = [0.0; 2]; } else if let Some(a) = want { self.heading = damp_a(self.heading, a, lerp(11.0, 7.5, smooth(3.0, 6.5, sp)), dt); }
        let rate = wrap(self.heading - old) / dt.max(1e-3); self.lean = damp(self.lean, clamp(-rate * v * 0.012, -0.24, 0.24), 6.0, dt); let push = (sp - self.last) / dt.max(1e-3); self.last = sp; self.tilt = damp(self.tilt, clamp(push * 0.010, -0.14, 0.16), 5.0, dt);
        // one cycle is two steps, and the steps are the ones you hear
        let ph = me.stride * 0.5; let mut pose = self.at(IDLE, self.t / self.clips[IDLE].dur, true);
        if v > 0.05 {
            let fast = smooth(4.4, 6.3, v); let lu = lerp(STRIDE[JOG], STRIDE[SPRINT], fast) * self.k; let lw = STRIDE[WALK] * self.k; let l = v / cadence(v); let w = clamp((l - lw) / (lu - lw), 0.0, 1.0);
            let mut go = self.at(WALK, ph + START[WALK], true); if w > 0.0 { let mut up = self.at(JOG, ph + START[JOG], true); if fast > 0.0 { let s = self.at(SPRINT, ph + START[SPRINT], true); up.mix(&s, fast); } go.mix(&up, w); } pose.mix(&go, smooth(0.05, 0.9, v));
        }
        if me.crouch > 0.01 { let mut c = self.at(CROUCH, self.t / self.clips[CROUCH].dur, true); if v > 0.05 { let s = self.at(SNEAK, ph, true); c.mix(&s, smooth(0.05, 0.7, v)); } pose.mix(&c, me.crouch); }
        // jumping, landing, reaching, being hit, being thrown, dying
        self.air = damp(self.air, if me.grounded || me.air < 0.06 { 0.0 } else { 1.0 }, if me.grounded { 16.0 } else { 9.0 }, dt); if self.air > 0.01 { let a = self.at(AIR, self.t / self.clips[AIR].dur, true); pose.mix(&a, self.air * 0.9); }
        if me.grounded && self.was_air { self.land = 0.0; } self.was_air = !me.grounded && me.air > 0.25; self.land += dt; if self.land < 0.5 && me.alive { let a = self.at(LAND, self.land / self.clips[LAND].dur, false); pose.mix(&a, smooth(0.5, 0.15, self.land) * smooth(4.5, 1.0, v) * 0.85); }
        self.reach = damp(self.reach, if busy { 1.0 } else { 0.0 }, 8.0, dt); self.reach_t = if busy { (self.reach_t + dt).min(1.0) } else if self.reach < 0.02 { 0.0 } else { self.reach_t }; if self.reach > 0.01 { let a = self.at(REACH, self.reach_t / self.clips[REACH].dur, false); pose.mix(&a, self.reach); }
        self.hit = if me.since < 0.02 && me.alive { 0.33 } else { (self.hit - dt).max(0.0) }; if self.hit > 0.0 { let a = self.at(HIT, 1.0 - self.hit / 0.33, false); pose.mix(&a, 0.6 * smooth(0.0, 0.1, self.hit)); }
        if me.down > self.down0 + 0.2 { self.fell = 0.0; } self.down0 = me.down; if me.down > 0.0 && me.alive { self.fell += dt; let a = self.at(ROLL, 1.0 - me.down / 1.15, false); pose.mix(&a, smooth(0.0, 0.1, self.fell) * smooth(0.0, 0.18, me.down)); }
        self.dead = if me.alive { 0.0 } else { self.dead + dt }; if self.dead > 0.0 { let a = self.at(DEATH, self.dead / self.clips[DEATH].dur, false); pose.mix(&a, smooth(0.0, 0.2, self.dead)); }
        // the head follows where you look
        let live = if me.alive && me.down <= 0.0 { 1.0 - smooth(3.5, 6.5, v) * 0.5 } else { 0.0 }; let dy = wrap(me.yaw + PI - self.heading); let dy = if dy.abs() > 2.3 { 0.0 } else { clamp(dy, -1.1, 1.1) }; self.look = (damp(self.look.0, dy * live, 6.0, dt), damp(self.look.1, clamp(me.pitch, -0.7, 0.7) * live, 6.0, dt));
        for (i, a) in [(3usize, 0.22), (4, 0.5), (5, 0.8)] { let l = Q::axis(Y, self.look.0 * a) * Q::axis(X, -self.look.1 * a * 0.8); pose.q[i] = l * pose.q[i]; } for i in [6usize, 7, 8, 9, 10, 11, 12, 13, 22, 23, 24, 25] { pose.q[i] = Q::axis(Y, self.look.0 * 0.22) * pose.q[i]; }
        self.was = pose; // ---- joints, in the world
        let root = Q::axis(Y, self.heading) * Q::axis(X, self.tilt) * Q::axis(Z, self.lean); for i in 0..N { self.q[i] = root * (pose.q[i] * self.turn[i]); }
        let down = if me.grounded { me.land * 0.30 } else { 0.0 }; self.p[0] = me.pos + root.rot(pose.hips * self.k) + Y * (self.drop + down); for i in 1..N { let p = PARENT[i]; self.p[i] = self.p[p] + self.q[p].rot(self.rest[i] - self.rest[p]); }
        // feet on the ground under them, hips lowered to let the lower foot reach
        let on = if me.grounded && me.alive && me.down <= 0.0 { 1.0 } else { 0.0 }; let mut low = 0.0f32; for s in 0..2 { let a = self.p[[16, 20][s]]; let rise = clamp(g.h(a.x, a.z) - me.pos.y, -0.45, 0.45) * on; self.foot[s] = damp(self.foot[s], rise, 16.0, dt); low = low.min(self.foot[s]); } self.drop = damp(self.drop, low * 0.9, 12.0, dt);
        for s in 0..2 { let h = [14, 18][s]; let toe = h + 3; let a = self.p[h + 2]; let bend = -(self.drop + down); let t = a + Y * (self.foot[s] + bend); self.leg(h, t); let e = 0.18; let n = v3(g.h(a.x - e, a.z) - g.h(a.x + e, a.z), 2.0 * e, g.h(a.x, a.z - e) - g.h(a.x, a.z + e)).norm(); let near = on * smooth(0.34, 0.12, t.y - me.pos.y - self.foot[s]); let q = slerpish(Q::default(), swing(Y, n), near * 0.8); self.q[h + 2] = q * self.q[h + 2]; self.q[toe] = q * self.q[toe]; self.p[toe] = self.p[h + 2] + self.q[h + 2].rot(self.rest[toe] - self.rest[h + 2]); }
    }
    /// Bend one leg so the ankle reaches `t`, keeping the knee pointing the way it did.
    fn leg(&mut self, h: usize, t: V3) {
        let (a, k, e) = (self.p[h], self.p[h + 1], self.p[h + 2]); let (l1, l2) = ((k - a).len(), (e - k).len()); let to = t - a; let d = clamp(to.len(), 0.2, (l1 + l2) * 0.999); let u = to.norm(); let mid = a.mix(e, 0.5); let mut pole = k - mid; pole = pole - u * pole.dot(u); let front = Q::axis(Y, self.heading).rot(Z); if pole.len() < 0.02 { pole = front - u * front.dot(u); } let pole = pole.norm();
        let x = (l1 * l1 - l2 * l2 + d * d) / (2.0 * d); let y = (l1 * l1 - x * x).max(0.0).sqrt(); let k2 = a + u * x + pole * y; let e2 = a + u * d; self.q[h] = swing(k - a, k2 - a) * self.q[h]; self.q[h + 1] = swing(e - k, e2 - k2) * self.q[h + 1]; self.p[h + 1] = k2; self.p[h + 2] = e2;
    }
    /// Place the whole body by hand, for the ways to die. Clips are laid one over another on top of the last pose you were in; `held` is the joint that sits at `at`.
    /// `pull` lets the limbs hang: which way, and how much. `up` is the ground to stay above.
    pub fn act(&mut self, at: V3, root: Q, held: Option<usize>, clips: &[(usize, f32, bool, f32)], pull: (V3, f32), up: Option<&Ground>) {
        let mut pose = self.was; for &(c, x, turns, k) in clips { let a = self.at(c, x, turns); pose.mix(&a, k); } self.p[0] = at + root.rot(pose.hips * self.k); const HANG: [(usize, usize, f32); 9] = [(4, 5, 0.6), (7, 8, 1.0), (8, 9, 1.0), (11, 12, 1.0), (12, 13, 1.0), (14, 15, 0.8), (15, 16, 1.0), (18, 19, 0.8), (19, 20, 1.0)];
        for i in 0..N { self.q[i] = root * (pose.q[i] * self.turn[i]); if pull.1 > 0.01 { if let Some(h) = HANG.iter().find(|h| h.0 == i) { let d = self.q[i].rot(self.rest[h.1] - self.rest[i]).norm(); self.q[i] = swing(d, d.mix(pull.0, pull.1 * h.2)) * self.q[i]; } } if i > 0 { let p = PARENT[i]; self.p[i] = self.p[p] + self.q[p].rot(self.rest[i] - self.rest[p]); } }
        let mut off = held.map(|j| at - self.p[j]).unwrap_or_default(); if let Some(g) = up { let mut low = 0.0f32; for i in 0..22 { let q = self.p[i] + off; low = low.max(g.h(q.x, q.z) + if i == 5 { 0.12 } else { 0.07 } - q.y); } off.y += low; } for p in self.p.iter_mut() { *p += off; }
    }
    /// Bring a hand to a place, `k` of the way: 11 is the right arm, 7 the left.
    pub fn arm(&mut self, h: usize, to: V3, k: f32) { let t = self.p[h + 2].mix(to, k); let old = self.q[h + 1]; self.leg(h, t); let d = self.q[h + 1] * Q { x: -old.x, y: -old.y, z: -old.z, w: old.w }; self.q[h + 2] = d * self.q[h + 2]; let hand = h + 2; for f in 22..N { if PARENT[f] == hand || PARENT[f] >= 22 && PARENT[PARENT[f]] == hand { let p = PARENT[f]; self.q[f] = d * self.q[f]; self.p[f] = self.p[p] + self.q[p].rot(self.rest[f] - self.rest[p]); } } }
    pub fn joint(&self, i: usize) -> V3 { self.p[i] }
    /// Somewhere on the body: along one of its bones, `u` picks which.
    pub fn flesh(&self, u: f32, v: f32) -> V3 { let i = 1 + (u * 20.99) as usize; self.p[PARENT[i]].mix(self.p[i], v) }
    pub fn write(&self, out: &mut [f32]) { for i in 0..N { let r = self.q[i].rows(); let p = [self.p[i].x, self.p[i].y, self.p[i].z]; for a in 0..3 { let v = r[a]; let o = i * 12 + a * 4; out[o] = v.x; out[o + 1] = v.y; out[o + 2] = v.z; out[o + 3] = p[a] - v.dot(self.rest[i]); } } }
    pub fn hand(&self) -> V3 { self.p[13] }
    pub fn chest(&self) -> V3 { self.p[3] }
}
