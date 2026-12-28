//! The Last Afternoon: simulation core, compiled to WebAssembly.
//! It owns the land, every animal and plant, the player's body, the physics of the impact and all particles, and
//! hands the page flat arrays that go straight to the graphics card. No outside libraries.
#![allow(static_mut_refs)]
pub mod animal; pub mod brain; pub mod fx; pub mod hero; pub mod impact; pub mod math; pub mod plants; pub mod player; pub mod rocks; pub mod species; pub mod stage; pub mod terrain;
use animal::Rig; use brain::*; use fx::Fx; use hero::Hero; use impact::*; use math::*; use plants::*; use player::*; use rocks::*; use terrain::*;
use std::sync::OnceLock;

static RIGS: OnceLock<Vec<Rig>> = OnceLock::new();
pub fn rigs() -> &'static Vec<Rig> { RIGS.get_or_init(|| species::KINDS.iter().map(Rig::new).collect()) }

pub const JOINTS: usize = 32; pub const MAXA: usize = 136;
const ANIMAL_LISTS: usize = FAR + 1;            // where the animals' lists start in the table
const TAB: usize = FAR + 1 + 24;
struct Flare { p: V3, v: V3, t: f32, down: bool }
struct Saved { height: Vec<f32>, ctrl: Vec<u8>, aux: Vec<u8>, items: Vec<Item>, solids: Vec<Solid>, falling: Vec<u32>, burning: Vec<u32> }
/// What the valley was like before anything was damaged: every plant, but only those squares of land that have changed since.
#[derive(Default)] struct Untouched { items: Vec<Item>, solids: Vec<Solid>, land: Vec<(usize, Vec<f32>, Vec<u8>, Vec<u8>)> }

pub struct World {
    probe: [f32; 6],
    pub g: Ground, pub pl: Plants, pub life: Life, pub me: Player, pub hero: Hero, pub fx: Fx, facts: Facts, pub t: f32, clock: bool, now: f32, rng: Rng,
    input: [f32; 32], out: [f32; 128], ev: Vec<f32>, bones: Vec<f32>, lists: Lists, shade: Lists, inst: Vec<f32>, tab: Vec<u32>, eyes: Vec<f32>, lights: Vec<f32>, rects: Vec<u32>, says: Vec<Say>,
    pub storm: Storm, flare: Option<Flare>, blocks: Vec<(i32, i32, Vec<f32>)>, buf: Vec<f32>, saved: Option<Saved>, roll: usize, emit: f32, scars: Vec<(V3, f32, f32)>, pub quiet: bool, target: Option<(f32, f32)>, tall: f32, pub stage: stage::Stage, motes: f32, shield: f32, first: Untouched,

}
static mut W: Option<World> = None;
fn w() -> &'static mut World { unsafe { W.as_mut().unwrap() } }

impl World {
    pub fn new() -> World {
        let mut g = Ground::new(); let pl = Plants::new(&mut g); let life = Life::new(&g); let mut me = Player::new(); me.place(&g, CAMP.0, CAMP.1, 0.0);
        World { probe: [0.0; 6], motes: 0.0, shield: 1.0, first: Default::default(), g, pl, life, me, hero: Hero::new(), fx: Fx::new(), facts: facts(), t: -1170.0, clock: false, now: 0.0, rng: Rng(5150), input: [0.0; 32], out: [0.0; 128], ev: vec![], bones: vec![0.0; (MAXA + 1) * JOINTS * 12], lists: Lists::new(), shade: Lists::new(), inst: vec![], tab: vec![0; TAB * 2], eyes: vec![], lights: vec![], rects: vec![], says: vec![], storm: Default::default(), flare: None, blocks: vec![], buf: vec![], saved: None, roll: 0, emit: 0.0, scars: vec![], quiet: false, target: None, tall: 1.0, stage: Default::default() }
    }
    fn event(&mut self, kind: f32, p: V3, a: f32, b: f32, c: f32) { if self.ev.len() < 8 * 96 { self.ev.extend_from_slice(&[kind, p.x, p.y, p.z, a, b, c, self.now]); } }

    /// The squares of land are 64 by 64 points: where each row of square `t` starts in the heights, and in the coarser map of extras.
    fn square(t: usize) -> (impl Iterator<Item = usize> + Clone, impl Iterator<Item = usize> + Clone) { let (x, y) = (t % 32 * 64, t / 32 * 64); ((0..64).map(move |r| (y + r) * 2048 + x), (0..32).map(move |r| ((y / 2 + r) * 1024 + x / 2) * 4)) }
    /// Before the safe point moves on: keep the squares that were damaged since the last one, as they were.
    fn keep_first(&mut self) {
        let Some(s) = &self.saved else { return }; let (g, f) = (&self.g, &mut self.first); if f.items.is_empty() { f.items = s.items.clone(); f.solids = s.solids.clone(); }
        for t in 0..1024 { if f.land.iter().any(|q| q.0 == t) { continue; } let (a, b) = Self::square(t); if a.clone().all(|i| s.height[i..i + 64] == g.height[i..i + 64] && s.ctrl[i * 4..i * 4 + 256] == g.ctrl[i * 4..i * 4 + 256]) && b.clone().all(|i| s.aux[i..i + 128] == g.aux[i..i + 128]) { continue; }
            let mut q = (t, vec![], vec![], vec![]); for i in a { q.1.extend_from_slice(&s.height[i..i + 64]); q.2.extend_from_slice(&s.ctrl[i * 4..i * 4 + 256]); } for i in b { q.3.extend_from_slice(&s.aux[i..i + 128]); } f.land.push(q); }
    }
    fn back_to_first(&mut self) {
        let f = &self.first; let Some(s) = &mut self.saved else { return }; if f.items.is_empty() { return; } s.items.copy_from_slice(&f.items); s.solids.clone_from(&f.solids); s.falling.clear(); s.burning.clear();
        for q in &f.land { let (a, b) = Self::square(q.0); for (r, i) in a.enumerate() { s.height[i..i + 64].copy_from_slice(&q.1[r * 64..r * 64 + 64]); s.ctrl[i * 4..i * 4 + 256].copy_from_slice(&q.2[r * 256..r * 256 + 256]); } for (r, i) in b.enumerate() { s.aux[i..i + 128].copy_from_slice(&q.3[r * 128..r * 128 + 128]); } }
    }
    pub fn frame(&mut self) {
        let i = self.input; let dt = clamp(i[0], 0.0005, 0.05); let fl = i[5] as u32; self.now += dt; self.clock = fl & 32 != 0; if self.clock { self.t += dt; } let title = fl & 64 != 0; self.quiet = title || fl & 128 != 0; self.ev.clear(); self.target = if i[15] > 0.0 { Some((i[13], i[14])) } else { None };
        let inp = Input { x: i[1], y: i[2], look: (i[3], i[4]), sprint: fl & 1 != 0, crouch: fl & 2 != 0, jump: fl & 4 != 0, zoom: fl & 8 != 0, frozen: fl & 16 != 0 || title };
        self.me.calm = i[11]; self.me.update(&self.g, &self.pl, &inp, dt); let me = self.me.pos; for k in 0..self.me.steps.len() { let (p, s, v) = self.me.steps[k]; if s == 3 { self.fx.step(p + Y * 0.3, 0.6 * v, true); } else if s < 2 { self.fx.step(p, 0.16 * v, false); } self.event(9.0, p, s as f32, v, self.me.breath); }
        self.hero.update(&self.me, &self.g, inp.zoom, fl & 512 != 0, dt); self.hero.write(&mut self.bones[MAXA * JOINTS * 12..(MAXA + 1) * JOINTS * 12]);
        let s = sky(self.t, &self.facts); let after = self.t > 0.0; let flare = self.flare.as_ref().filter(|f| f.t < 9.0).map(|f| (f.p.x, f.p.z));
        // ---- animals
        let sense = Senses { story: self.t, sun: v3(0.0, s.elev.max(0.03).sin(), -s.elev.max(0.03).cos()), p: me, vel: self.me.vel, yaw: self.me.cam_yaw + 3.14159, visible: self.me.visible, noise: self.me.noise, alive: self.me.alive && !self.quiet, title: self.quiet, flare, panic: self.t > 0.4, heat: s.heat, now: self.now };
        let mut says = std::mem::take(&mut self.says); says.clear(); self.life.update(&self.g, &self.pl, &sense, dt, &mut says);
        for q in &says { match q { Say::Step(p, size, run, kind) => { let wet = self.g.h(p.x, p.z) < WATER - 0.02; let k = size / 12.0; if *kind != STRU || self.rng.f() < 0.4 { self.fx.step(*p + if wet { Y * 0.4 } else { V3::default() }, k * (0.55 + run * 0.7), wet); } let d = hyp(p.x - me.x, p.z - me.z); if *size > 9.0 { self.me.shake((size / 16.0) * 0.17 * smooth(34.0, 3.0, d) * dt.max(0.016) * 40.0 * 0.5); } self.event(1.0, *p, *size, *run, d); }
            Say::Call(p, kind, what) => { let d = (*p - me).len(); if *kind == REX && *what == 3 { self.me.shake(0.5 * smooth(60.0, 10.0, d)); } self.event(2.0, *p, *kind as f32, *what as f32, d); }
            Say::Hurt(h) => { if self.me.alive && !self.quiet { self.me.hurt(h.amount, h.push); let c = self.me.cam; self.event(3.0, c, h.amount, h.kind as f32, 0.0); } }
            Say::Break(p, id, kind, speed) => self.event(30.0, *p, *id as f32, *kind as f32, *speed),
            Say::Smell(p, i) => self.event(31.0, *p, *i as f32, 0.0, 0.0),
            Say::Kill(p) => { self.fx.dust(*p, 3.0, 26, 2.0); } } }
        self.says = says;
        if self.stage.gaze { for b in self.life.all.iter_mut() { if b.a.k.flyer || b.a.dead != 0.0 || (b.a.pos - me).flat() > 190.0 { continue; } b.a.want.look = clamp(wrap(3.1416 - b.a.yaw), -1.1, 1.1); b.a.want.neck = b.a.k.neck_rest + 0.38; b.a.want.head = b.a.k.head_rest + 0.30; b.a.want.drop = 0.0; b.a.want.pitch = 0.0; } }
        // ---- the sky event
        let mut exposed = 0.0;
        if after {
            if s.heat > 0.01 { let dir = v3(0.0, s.elev.max(0.03).sin(), -s.elev.max(0.03).cos()); let head = self.me.pos + Y * (self.me.eye * 0.92); if self.pl.lit(&self.g, head, dir) { exposed += 0.6; } if self.pl.lit(&self.g, self.me.pos + Y * (self.me.eye * 0.55), dir) { exposed += 0.4; }
                self.scald(s.heat * self.facts.flux * self.shield, exposed, dt);
                // plants facing the fire take the real heat flux until they reach ignition energy
                let n = self.pl.items.len(); let per = (n / 24).max(1); let gain = s.heat * self.facts.flux * dt * 24.0 / 5.5e6; for _ in 0..per { self.roll = (self.roll + 1) % n; let o = self.pl.items[self.roll]; if o.state == 9 || o.burn > 0.0 { continue; } let d = hyp(o.x - me.x, o.z - me.z); if d > 420.0 { continue; } let shade = self.g.shade(o.x, o.z - 14.0); if self.pl.ignite(self.roll, gain * lerp(1.15, 0.15, shade)) && d < 90.0 { let q = v3(o.x, o.y + 3.0, o.z); self.event(6.0, q, d, 0.0, 0.0); } } }
            if s.heat <= 0.01 { self.scald(0.0, 0.0, dt); } self.scorch(&s, dt);
            let qk = smooth(self.facts.quake_t, self.facts.quake_t + 0.6, self.t) * smooth(self.facts.quake_t + 34.0, self.facts.quake_t + 14.0, self.t); self.me.quake = qk;
            if qk > 0.3 && self.rng.f() < dt * 3.4 * qk { let mut best = (0.0, usize::MAX); let (fx, fz) = (-self.me.yaw.sin(), -self.me.yaw.cos()); let r = &mut self.rng; self.pl.near(me.x + fx * 45.0, me.z + fz * 45.0, 90.0, |i, o| { if (o.model as usize) < TREES && o.state == 0 { let k = r.f(); if k > best.0 { best = (k, i); } } }); if best.1 != usize::MAX { let o = self.pl.items[best.1]; let mut a = self.rng.f() * 6.283; if hyp(o.x - me.x, o.z - me.z) < 9.0 { a = f32::atan2(o.x - me.x, o.z - me.z); } self.pl.topple(best.1, a, 0.25); self.event(7.0, v3(o.x, o.y + 2.0, o.z), hyp(o.x - me.x, o.z - me.z), 0.0, 0.0); } if self.me.grounded && self.rng.f() < 0.12 { let k = self.rng.r(-1.8, 1.8); self.me.vel.x += k; } }
            self.storm.open = i[12]; if !self.quiet || title { self.barrage(dt, title); }
        }
        self.storm_step(dt);
        let mut hits = vec![]; self.pl.step(&self.g, dt, |a, b, v| hits.push((a, b, v))); for (a, b, v) in hits { self.fx.dust(b, 3.0, 14, 1.5); self.fx.dust(a.mix(b, 0.6), 2.4, 10, 1.0); self.fx.leaves(b + Y * 1.5, 4.0, 30); let d = hyp(b.x - me.x, b.z - me.z); self.me.shake(0.32 * smooth(50.0, 4.0, d)); self.event(4.0, b, v, d, 0.0); let u = b - a; let l = u.len().max(0.1); let q = me - a; let f = q.dot(u) / l; let side = (q - u * (f / l)).flat(); if f > 1.0 && f < l * 1.15 && side < 1.1 && v > 5.0 && self.me.alive && !self.quiet { self.me.hurt(65.0, V3::default()); let c = self.me.cam; self.event(3.0, c, 65.0, 22.0, 0.0); } }
        self.fires(dt, s.heat); self.throw(dt); self.last_moments(dt);
        let (cam, yaw, pitch, roll, fov) = if let Some(v) = self.stage.view { (v3(v[0], v[1], v[2]), v[3], v[4], v[5], v[6]) } else if fl & 256 != 0 { (v3(i[16], i[17], i[18]), i[19], i[20], i[21], i[22]) } else { (self.me.cam, self.me.cam_yaw, self.me.cam_pitch, self.me.cam_roll, i[8] + self.me.fov.to_radians()) };
        let (sy, cy) = yaw.sin_cos(); let (sp, cp) = pitch.sin_cos(); let fwd = v3(-sy * cp, sp, -cy * cp); let cam = cam + Y * ripple(wave_past(self.t, &self.facts, cam.z)); self.wave(cam, dt); self.blow(cam, dt);
        if after { let n = if self.t > self.facts.pulse * 0.4 { 1.6 } else { 0.4 }; if self.rng.f() < n * dt * 20.0 { self.fx.embers(cam, 1); } if self.t > 60.0 { self.fx.ash(cam, if self.rng.f() < dt * 60.0 { 1 } else { 0 }); } }
        if self.motes > 0.0 && self.rng.f() < dt * 26.0 * self.motes { self.fx.ash(cam + fwd * 7.0, 1); }   // pollen on the wind, so you can see which way it blows
        self.fx.update(&self.g, cam, fwd, dt); self.draw(cam, yaw, pitch, fwd, fov, i[7], i[9].max(0.3), i[10]);
        // ---- report
        let near_rex = self.life.all.iter().filter(|b| b.a.kind == REX).map(|b| (b.a.pos - me).flat()).fold(9999.0, f32::min); let fp = self.flare.as_ref().map(|f| (f.p, f.t)).unwrap_or((V3::default(), 99.0));
        let o = &mut self.out; let put = |o: &mut [f32; 128], at: usize, v: &[f32]| o[at..at + v.len()].copy_from_slice(v);
        put(o, 0, &[cam.x, cam.y, cam.z, yaw, pitch, roll, fov, self.now, me.x, me.y, me.z, self.me.speed, (self.me.health - 100.0 * self.stage.dose).max(0.0), self.me.stamina, self.me.breath, self.me.grounded as u8 as f32, self.me.alive as u8 as f32, self.t, self.me.yaw, self.me.crouch]);
        put(o, 20, &[s.dir.x, s.dir.y, s.dir.z, s.ang, s.entry, s.ball, s.heat, s.elev, s.glow, s.ring, s.wall_h, s.wall, s.dark, s.rain, exposed, self.life.chase, self.life.raptors_up as u8 as f32, self.me.visible, self.me.noise, (self.ev.len() / 8) as f32]);
        put(o, 80, &[self.life.wind.0, self.life.wind.1, self.life.smell]);
        put(o, 40, &[(self.fx.out.len() / 8) as f32, (self.fx.chunk_out.len() / 8) as f32, (self.eyes.len() / 12) as f32, (self.lights.len() / 4) as f32, (self.storm.out.len() / 16) as f32, self.me.quake, self.me.wading, near_rex, (self.inst.len() / 8) as f32, self.life.all.len() as f32, fp.0.x, fp.0.y, fp.0.z, fp.1, self.me.hidden as u8 as f32, (self.storm.air.len() / 8) as f32, (self.storm.trail.len() / 12) as f32, (self.storm.heard.len() / 8) as f32]);
        let d = &self.pl.items[self.pl.drop_tree]; put(o, 104, &[d.tilt, d.dir, d.state as f32, if d.s > 0.0 { d.burn } else { 1.0 }]);   // the tree with the parachute
        let q = &self.stage; let c = self.me.cam; put(o, 88, &[q.dose, (self.t - self.facts.quake_t) * WAVE_SEEN - 500.0, q.char, q.gone]); put(o, 92, &if q.end.is_some() { q.stain } else { [c.x, c.y, c.z, self.me.cam_yaw] });
        let f = &self.facts; put(o, 60, &[(f.energy / 1e23) as f32, (f.megatons / 1e6) as f32, f.fireball, f.fire_t, f.flux / 1000.0, f.pulse, f.mag, f.felt, f.quake_t, f.eject_v, f.eject_t, f.blast_t, f.drop, f.crater, V, DIAM, RANGE]);
    }
    fn fires(&mut self, dt: f32, heat: f32) {
        self.lights.clear(); let me = self.me.cam; let mut near: Vec<(f32, u32)> = self.pl.burning.iter().filter_map(|&i| { let o = &self.pl.items[i as usize]; let d = hyp(o.x - me.x, o.z - me.z); if d < 170.0 && o.burn < 0.98 { Some((d, i)) } else { None } }).collect(); near.sort_by(|a, b| a.0.total_cmp(&b.0)); near.truncate(26);
        self.emit += dt * 60.0; let n = self.emit as usize; self.emit -= n as f32;
        if !near.is_empty() { for _ in 0..n.min(4) { let u = self.rng.f(); let k = near[((u * u) * near.len() as f32) as usize]; let o = self.pl.items[k.1 as usize]; let m = &MODEL[o.model as usize]; let h = m.h * o.s; let up = self.rng.r(0.06, lerp(0.92, 0.40, o.burn)); let r = m.rad * o.s * 0.55; let a = self.rng.f() * 6.283; let l = self.rng.f().sqrt() * r * up; let along = if o.state == 2 { v3(o.dir.sin() * h * up, 1.2, o.dir.cos() * h * up) } else { v3(a.cos() * l, h * up, a.sin() * l) }; let s = (0.5 + 0.09 * h) * smooth(0.0, 0.12, o.burn) * smooth(1.0, 0.75, o.burn) + 0.2; self.fx.flame(v3(o.x, o.y, o.z) + along, s); if k.0 > 45.0 && self.rng.f() < 0.12 { self.fx.plume(v3(o.x, o.y + h, o.z), 3.0); } } }
        // dust keeps drifting off a fresh crater for a while
        for s in self.scars.iter_mut() { s.2 += dt; } self.scars.retain(|s| s.2 < 40.0);
        for k in 0..self.scars.len() { let (p, r, t) = self.scars[k]; if hyp(p.x - me.x, p.z - me.z) > 220.0 { continue; } if self.rng.f() < dt * (0.9 + 0.2 * r) * smooth(40.0, 12.0, t) { let y = self.g.h(p.x, p.z); let (a, b) = (self.rng.r(-0.6, 0.6), self.rng.r(-0.6, 0.6)); let l = self.rng.r(4.0, 7.0); self.fx.one(v3(p.x + a * r, y + 0.3, p.z + b * r), v3(0.3, 0.8, 0.1), 0.35 + r * 0.10, 0.5, l, 0.16, fx::DUST); } }
        for k in near.iter().take(5) { let o = &self.pl.items[k.1 as usize]; let h = MODEL[o.model as usize].h * o.s; let f = 0.75 + 0.25 * noise(self.now * 9.0, k.1 as f32, 4); self.lights.extend_from_slice(&[o.x, o.y + h * if o.state == 2 { 0.1 } else { 0.4 }, o.z, (4.0 + h * 1.1) * f * smooth(0.0, 0.1, o.burn) * smooth(1.0, 0.8, o.burn)]); } let _ = heat;
        if let Some(f) = &self.flare { if f.t < 9.0 { self.lights.extend_from_slice(&[f.p.x, f.p.y + 0.4, f.p.z, -(3.6 + 1.8 * noise(self.now * 22.0, 1.0, 5)) * smooth(9.0, 7.5, f.t)]); } }
    }
    fn throw(&mut self, dt: f32) { let mut done = false; if let Some(f) = &mut self.flare { f.t += dt; if !f.down { f.v.y -= 9.81 * dt; f.p += f.v * dt; let h = self.g.h(f.p.x, f.p.z) + 0.05; if f.p.y < h { f.p.y = h; f.v = v3(f.v.x * 0.4, -f.v.y * 0.3, f.v.z * 0.4); if f.v.len() < 0.8 { f.down = true; } } } if f.t < 9.0 { let p = f.p; for _ in 0..2 { self.fx.embers(p - v3(0.0, 1.9, 0.0), 0); } if self.rng.f() < dt * 30.0 { self.fx.flame(p + Y * 0.05, 0.10); } } else if f.t > 10.0 { done = true; } } if done { self.flare = None; } }

    fn planes(cam: V3, yaw: f32, pitch: f32, fov: f32, aspect: f32, reach: f32) -> [(V3, f32); 5] {
        let q = Q::axis(Y, yaw) * Q::axis(X, pitch); let t = (fov * 0.5).tan() * 1.06; let a = t * aspect; let mk = |n: V3| { let n = q.rot(n).norm(); (n, -n.dot(cam)) }; let f = q.rot(v3(0.0, 0.0, -1.0)); [mk(v3(1.0, 0.0, -a)), mk(v3(-1.0, 0.0, -a)), mk(v3(0.0, 1.0, -t)), mk(v3(0.0, -1.0, -t)), (-f, f.dot(cam) + reach)]
    }
    fn draw(&mut self, cam: V3, yaw: f32, pitch: f32, fwd: V3, fov: f32, aspect: f32, detail: f32, reach: f32) {
        let planes = World::planes(cam, yaw, pitch, fov, aspect, reach); self.lists.detail = detail * (0.95 / fov).clamp(0.8, 2.2); self.pl.view(cam, &planes, reach, &mut self.lists);
        // ground cover close enough to need real leaves
        let (bx, bz) = ((cam.x / COVER).floor() as i32, (cam.z / COVER).floor() as i32); let lim = MODEL[17].lod[0] * detail.min(1.3);
        for j in -1..=1 { for i in -1..=1 { let k = self.block(bx + i, bz + j); let v = std::mem::take(&mut self.blocks[k].2); for c in v.chunks_exact(4) { let (x, z) = (c[0], c[1]); let d = hyp(x - cam.x, z - cam.z); if d > lim { continue; } let y = self.g.h(x, z); let p = v3(x, y + 0.3, z); if planes[..4].iter().any(|(n, q)| n.dot(p) + q < -1.4) { continue; } let kind = c[3].floor(); let s = (c[3] - kind) * 2.0; let tone = ((x * 7.3 + z * 3.1).fract().abs() * 15.0).floor(); let lt = self.t - 1.9 - 0.40 * tone - 5.0 * smooth(0.25, 0.7, self.g.shade(x, z)); let burnt = if self.t > 0.0 && lt > 0.0 && self.g.shade(x, z) < 0.62 { (smooth(0.0, 3.0, lt) * 200.0).floor() * 16.0 } else { 0.0 }; self.lists.v[(17 + kind as usize) * 3].extend_from_slice(&[x, y, z, s, c[2], 0.0, 0.0, tone + burnt + kind * 4096.0]); } self.blocks[k].2 = v; } }
        self.inst.clear(); for k in 0..=FAR { self.tab[k * 2] = (self.inst.len() / 8) as u32; self.inst.extend_from_slice(&self.lists.v[k]); self.tab[k * 2 + 1] = (self.lists.v[k].len() / 8) as u32; }
        // animals
        self.eyes.clear(); let mut rows: [Vec<f32>; 24] = Default::default();
        for (i, b) in self.life.all.iter().enumerate().take(MAXA) { b.a.write(&mut self.bones[i * JOINTS * 12..(i + 1) * JOINTS * 12]); let r = b.a.k.length * 0.62 * b.a.s; let c = b.a.centre; if planes.iter().any(|(n, d)| n.dot(c) + d < -r) { continue; } let d = ((c - cam).len() - r * 0.5).max(0.0); let q = d / (b.a.s * b.a.k.length / 9.0).clamp(0.45, 1.6) / detail; let l = if q < 30.0 { 0 } else if q < 105.0 { 1 } else { 2 }; rows[b.a.kind * 3 + l].extend_from_slice(&[i as f32, b.tint[0], b.tint[1], b.tint[2], b.burn.max(b.a.burn), b.a.s, d, b.a.dead]);
            if l == 0 && b.a.k.eye[3] > 0.0 { for s in [1.0, -1.0] { let (p, r, q) = b.a.eye(s); if (p - cam).dot(fwd) < -1.0 { continue; } let e = b.a.k.iris; let lid = if b.a.dead != 0.0 { 0.55 } else { b.a.blink }; self.eyes.extend_from_slice(&[p.x, p.y, p.z, r, q.x, q.y, q.z, q.w, e[0], e[1], e[2], lid]); } } }
        for (k, v) in rows.iter().enumerate() { let t = ANIMAL_LISTS + k; self.tab[t * 2] = (self.inst.len() / 8) as u32; self.tab[t * 2 + 1] = (v.len() / 8) as u32; self.inst.extend_from_slice(v); }
    }
    fn block(&mut self, bx: i32, bz: i32) -> usize { if let Some(k) = self.blocks.iter().position(|b| b.0 == bx && b.1 == bz) { return k; } let mut v = vec![]; cover(&self.g, bx, bz, &mut v); if self.blocks.len() > 24 { self.blocks.remove(0); } self.blocks.push((bx, bz, v)); self.blocks.len() - 1 }
    /// Everything that can throw a shadow into a box of half-width `r` and half-height `ru` seen along the light.
    fn casters(&mut self, c: V3, r: f32, ru: f32, right: V3, up: V3, reach: f32, lod: usize, small: bool, animals: bool) {
        self.shade.clear(); let sh = &mut self.shade; let (cr, cu) = (c.dot(right), c.dot(up));
        self.pl.near(c.x, c.z, reach, |_, o| { if o.s == 0.0 { return; } let m = o.model as usize; let md = &MODEL[m]; if !small && (m == 6 || m == 7 || (m > 9 && md.rad * o.s < 1.6)) { return; } let p = v3(o.x, o.y + md.h * o.s * 0.5, o.z); let e = md.rad.max(md.h * 0.55) * o.s; if (p.dot(right) - cr).abs() > r + e || (p.dot(up) - cu).abs() > ru + e { return; } sh.push(m * 3 + lod, o, 0.0); });
        if small { let (bx, bz) = ((c.x / COVER).floor() as i32, (c.z / COVER).floor() as i32); for j in -1..=1 { for i in -1..=1 { let k = self.block(bx + i, bz + j); let v = std::mem::take(&mut self.blocks[k].2); for q in v.chunks_exact(4) { if hyp(q[0] - c.x, q[1] - c.z) > r { continue; } let y = self.g.h(q[0], q[1]); let kind = q[3].floor(); self.shade.v[(17 + kind as usize) * 3].extend_from_slice(&[q[0], y, q[1], (q[3] - kind) * 2.0, q[2], 0.0, 0.0, 0.0]); } self.blocks[k].2 = v; } } }
        self.inst.clear(); for k in 0..=FAR { self.tab[k * 2] = (self.inst.len() / 8) as u32; self.inst.extend_from_slice(&self.shade.v[k]); self.tab[k * 2 + 1] = (self.shade.v[k].len() / 8) as u32; }
        let mut rows: [Vec<f32>; 24] = Default::default(); if animals { for (i, b) in self.life.all.iter().enumerate().take(MAXA) { let e = b.a.k.length * 0.6 * b.a.s; let p = b.a.centre; if (p.dot(right) - cr).abs() > r + e || (p.dot(up) - cu).abs() > ru + e { continue; } let l = if r < 30.0 { 1 } else { 2 }; rows[b.a.kind * 3 + l].extend_from_slice(&[i as f32, 0.0, 0.0, 0.0, 0.0, b.a.s, 0.0, 0.0]); } }
        for (k, v) in rows.iter().enumerate() { let t = ANIMAL_LISTS + k; self.tab[t * 2] = (self.inst.len() / 8) as u32; self.tab[t * 2 + 1] = (v.len() / 8) as u32; self.inst.extend_from_slice(v); }
    }
}

// ---------- what the page can call
#[no_mangle] pub extern "C" fn init() { unsafe { W = Some(World::new()); } }
#[no_mangle] pub extern "C" fn frame() { w().frame(); }
#[no_mangle] pub extern "C" fn input() -> *mut f32 { w().input.as_mut_ptr() }
#[no_mangle] pub extern "C" fn out() -> *const f32 { w().out.as_ptr() }
/// Pointers to the arrays the page reads: see `js/core.js` for the order.
#[no_mangle] pub extern "C" fn ptr(k: u32) -> *const u8 { let q = w(); match k { 0 => q.g.height.as_ptr() as _, 1 => q.g.ctrl.as_ptr() as _, 2 => q.g.aux.as_ptr() as _, 3 => q.g.far.as_ptr() as _, 4 => q.bones.as_ptr() as _, 5 => q.inst.as_ptr() as _, 6 => q.tab.as_ptr() as _, 7 => q.ev.as_ptr() as _, 8 => q.fx.out.as_ptr() as _, 9 => q.fx.chunk_out.as_ptr() as _, 10 => q.eyes.as_ptr() as _, 11 => q.lights.as_ptr() as _, 12 => q.storm.out.as_ptr() as _, 13 => q.rects.as_ptr() as _, 14 => q.buf.as_ptr() as _, 15 => q.hero.rig.as_ptr() as _, 16 => q.storm.air.as_ptr() as _, 17 => q.storm.trail.as_ptr() as _, 18 => q.storm.heard.as_ptr() as _, _ => std::ptr::null() } }
#[no_mangle] pub extern "C" fn len(k: u32) -> u32 { let q = w(); (match k { 5 => q.inst.len(), 13 => q.rects.len(), 14 => q.buf.len(), _ => 0 }) as u32 }
#[no_mangle] pub extern "C" fn height(x: f32, z: f32) -> f32 { w().g.h(x, z) }
#[no_mangle] pub extern "C" fn cover_block(bx: i32, bz: i32) -> u32 { let q = w(); let mut b = std::mem::take(&mut q.buf); cover(&q.g, bx, bz, &mut b); q.buf = b; (q.buf.len() / 4) as u32 }
#[no_mangle] pub extern "C" fn cover_wide_block(bx: i32, bz: i32) -> u32 { let q = w(); let mut b = std::mem::take(&mut q.buf); cover_wide(&q.g, bx, bz, &mut b); q.buf = b; (q.buf.len() / 4) as u32 }
#[no_mangle] pub extern "C" fn casters(x: f32, y: f32, z: f32, r: f32, ru: f32, rx: f32, ry: f32, rz: f32, ux: f32, uy: f32, uz: f32, reach: f32, lod: u32, flags: u32) { w().casters(v3(x, y, z), r, ru, v3(rx, ry, rz), v3(ux, uy, uz), reach, lod as usize, flags & 1 != 0, flags & 2 != 0); }
/// Patches of the map that changed since last asked: four numbers each, in height-map texels.
#[no_mangle] pub extern "C" fn dirty() -> u32 { let q = w(); q.rects.clear(); for r in q.g.dirty.drain(..) { q.rects.extend_from_slice(&[r.x0 as u32, r.y0 as u32, r.x1 as u32, r.y1 as u32]); } (q.rects.len() / 4) as u32 }
#[no_mangle] pub extern "C" fn lit(x: f32, y: f32, z: f32, dx: f32, dy: f32, dz: f32) -> u32 { let q = w(); q.pl.lit(&q.g, v3(x, y, z), v3(dx, dy, dz)) as u32 }
/// Story commands from the page.
#[no_mangle] pub extern "C" fn command(k: u32, a: f32, b: f32, c: f32) {
    let q = w();
    match k {
        1 => { q.t = a; q.storm.empty_sky(); }
        2 => { q.me.place(&q.g, a, b, c); q.stage.end = None; q.stage.view = None; q.stage.dose = 0.0; q.stage.char = 0.0; q.stage.gone = 0.0; q.fx.gust = V3::default(); }
        3 => { let (sy, cy) = q.me.cam_yaw.sin_cos(); let p = q.me.cam_pitch; let f = v3(-sy * p.cos(), p.sin(), -cy * p.cos()); q.flare = Some(Flare { p: q.hero.hand() + f * 0.3, v: f * 14.0 + Y * 3.5 + q.me.vel, t: 0.0, down: false }); }
        4 => { // the animals drift north while you wait for the gate
            q.life.restage(&q.g, 4, -60.0, -560.0, 34.0); q.life.restage(&q.g, 6, -120.0, -552.0, 20.0); q.life.restage(&q.g, 3, 60.0, -575.0, 30.0); q.life.restage(&q.g, 1, -20.0, -640.0, 46.0); q.life.restage(&q.g, 8, 90.0, -540.0, 26.0); }
        5 => { q.keep_first(); match &mut q.saved { Some(s) => { s.height.copy_from_slice(&q.g.height); s.ctrl.copy_from_slice(&q.g.ctrl); s.aux.copy_from_slice(&q.g.aux); s.items.copy_from_slice(&q.pl.items); s.solids.copy_from_slice(&q.pl.solids); s.falling.clone_from(&q.pl.falling); s.burning.clone_from(&q.pl.burning); } None => q.saved = Some(Saved { height: q.g.height.clone(), ctrl: q.g.ctrl.clone(), aux: q.g.aux.clone(), items: q.pl.items.clone(), solids: q.pl.solids.clone(), falling: q.pl.falling.clone(), burning: q.pl.burning.clone() }) } }
        6 => if let Some(s) = &q.saved { q.g.height.copy_from_slice(&s.height); q.g.ctrl.copy_from_slice(&s.ctrl); q.g.aux.copy_from_slice(&s.aux); q.pl.items.copy_from_slice(&s.items); q.pl.solids.copy_from_slice(&s.solids); q.pl.falling.clone_from(&s.falling); q.pl.burning.clone_from(&s.burning); q.fx.clear(); q.storm.clear(); q.pl.loose.clear(); q.scars.clear(); q.blocks.clear(); q.stage = Default::default(); q.fx.gust = V3::default(); q.life = Life::new(&q.g); q.flare = None; q.now += 0.0; },
        7 => { let r = Rock::new(a, q.g.h(a, b), b, q.t, c, 0.0, 0.5); q.strike(r); }
        90 => { q.send(a, b, c, LEAD); }         // a rock c metres wide that lands at a, b in LEAD seconds
        91 => q.storm.calm = a > 0.0,            // 1: no more rocks near you, only the far ones
        8 => q.me.health = a,
        9 => { let mut n = vec![]; q.pl.near(a, b, c, |i, o| if (o.model as usize) < TREES { n.push(i) }); for i in n { q.pl.topple(i, i as f32, 0.3); } }
        10 => q.fx.cap = a as usize,
        50 => q.motes = a,                      // how much pollen drifts past
        52 => q.back_to_first(),               // a new game starts in an untouched valley: call this just before 6
        53 => q.shield = a,                     // how much of the heat gets through to you: 1 is all of it
        51 => q.me.cells = a,                   // how many power cells you carry
        13 => q.hero.wear(),
        12 => { let c = (q.me.pos.x, q.me.pos.z); q.pl.elapse(&q.g, b, a, c); }
        11 => for x in q.life.all.iter_mut() { if x.a.kind == RAPTOR { x.st = St::Graze; } },
        20 => { let i = a as usize; let y = q.life.all[i].a.yaw; q.life.all[i].a.place(&q.g, b, c, y); q.life.puppet.retain(|p| p.0 != i); q.life.puppet.push((i, 0.0, 0.0)); }
        21 => { let i = a as usize; q.life.all[i].a.yaw = b; if let Some(p) = q.life.puppet.iter_mut().find(|p| p.0 == i) { p.1 = c; } }
        22 => { let i = a as usize; if let Some(p) = q.life.puppet.iter_mut().find(|p| p.0 == i) { p.2 = b; } }
        23 => q.life.puppet.clear(),
        30..=34 => q.life.command(k, a, b, c),
        70 => { let p = &mut q.life.all[a as usize].a.want; let f = [&mut p.neck, &mut p.head, &mut p.look, &mut p.jaw, &mut p.drop, &mut p.pitch, &mut p.roll, &mut p.lie, &mut p.rear, &mut p.tail, &mut p.swing, &mut p.sniff, &mut p.scratch]; for (i, v) in f.into_iter().enumerate() { if i == b as usize { *v = c; } } } // pose a puppet
        71 => { let e = &mut q.life.all[a as usize].a; e.dead = b; e.dead_t = 0.0; e.burn = c; }
        // 60 to 64: the places. Solid things people left (x, z, radius; 63 sets their height first), 64 forgets them, 61 puts them in force. 62 pushes the parachute tree over.
        60 => { let top = q.g.h(a, b) + q.tall; q.pl.gear.push(Solid { x: a, z: b, r: c, top, item: NOBODY }); }
        61 => { q.pl.settle(); if let Some(s) = &mut q.saved { s.solids = q.pl.solids.clone(); } }
        62 => { let i = q.pl.drop_tree; q.pl.topple(i, a, b); }
        63 => q.tall = a,
        64 => q.pl.gear.clear(),
        40 => q.die(a as u8, b as usize),                                          // the last seconds: stage.rs has the numbers
        41 => q.stage.gaze = a > 0.0,                                              // every animal near you looks north
        42 => { q.me.yaw = a; q.me.pitch = b; if c > 0.0 { q.me.crouch = c; } }
        44 => if c > 0.0 { q.cast(a, b); } else { q.life.puppet.clear(); },          // big animals for the film, and their release
        43 => { q.stage.front = a; q.stage.rush = b; }                             // the air blast: where its front is, and its speed
        _ => {}
    }
}
/// Where an animal is, for tests: x, y, z, yaw, speed, kind.
#[no_mangle] pub extern "C" fn animal(i: u32) -> *const f32 { let q = w(); let b = &q.life.all[i as usize]; q.probe = [b.a.pos.x, b.a.pos.y, b.a.pos.z, b.a.yaw, b.a.speed, b.a.kind as f32]; q.probe.as_ptr() }
#[cfg(test)]
mod tests;
