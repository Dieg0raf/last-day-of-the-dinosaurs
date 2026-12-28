//! You: weight, breath, footing, and the camera that follows over your shoulder.
use crate::math::*;
use crate::plants::Plants;
use crate::terrain::*;
use std::f32::consts::PI;

#[derive(Clone, Copy, Default)]
pub struct Input { pub x: f32, pub y: f32, pub sprint: bool, pub crouch: bool, pub jump: bool, pub look: (f32, f32), pub zoom: bool, pub frozen: bool }
#[derive(Clone, Default)]
pub struct Player {
    pub pos: V3, pub vel: V3, pub yaw: f32, pub pitch: f32, pub eye: f32, pub health: f32, pub stamina: f32, pub breath: f32, pub grounded: bool, pub stride: f32, side: f32, pub crouch: f32,
    pub land: f32, land_v: f32, lean: f32, sway: (f32, f32), trauma: f32, pub quake: f32, t: f32, pub since: f32, pub fov: f32, bob: (f32, f32, f32), jolt: f32, jolt_v: f32, pub cam: V3, pub cam_yaw: f32, pub cam_pitch: f32, pub cam_roll: f32, pub speed: f32, pub alive: bool, pub tired: bool, pub steps: Vec<(V3, u8, f32)>, pub noise: f32, pub visible: f32, pub down: f32, pub wading: f32, brush: f32, pub air: f32, pub calm: f32, look_v: (f32, f32),
    pivot: V3, back: f32, side_c: f32, pub hidden: bool, pub cells: f32,
}
impl Player {
    pub fn new() -> Player { Player { health: 100.0, stamina: 1.0, eye: 1.68, alive: true, grounded: true, side: 1.0, visible: 1.0, ..Default::default() } }
    pub fn place(&mut self, g: &Ground, x: f32, z: f32, yaw: f32) { self.pos = v3(x, g.h(x, z), z); self.vel = V3::default(); self.yaw = yaw; self.pitch = 0.0; self.health = 100.0; self.stamina = 1.0; self.alive = true; self.trauma = 0.0; self.down = 0.0; self.breath = 0.0; self.quake = 0.0; }
    pub fn trauma2(&self) -> f32 { self.trauma * self.trauma }
    pub fn shake(&mut self, k: f32) { self.trauma = (self.trauma + k).min(1.0); }
    pub fn hurt(&mut self, a: f32, push: V3) { self.health -= a; self.since = 0.0; self.vel += push; if push.y > 0.5 { self.grounded = false; } self.shake((a / 40.0).min(0.9)); self.jolt_v -= (a * 0.05).min(2.2); if a > 28.0 { self.down = 1.15; } if self.health <= 0.0 { self.health = 0.0; self.alive = false; } }
    pub fn update(&mut self, g: &Ground, pl: &Plants, i: &Input, dt: f32) {
        self.t += dt; self.since += dt; self.steps.clear(); let f = !i.frozen && self.alive;
        let turn = if f { i.look } else { (0.0, 0.0) }; self.yaw = wrap(self.yaw - turn.0); self.pitch = clamp(self.pitch - turn.1, -1.15, 1.20); self.look_v = (damp(self.look_v.0, turn.0 / dt, 12.0, dt), damp(self.look_v.1, turn.1 / dt, 12.0, dt));
        self.down = (self.down - dt).max(0.0); let floored = self.down > 0.0 || !self.alive;
        // legs
        let (mut mx, mut my) = if f && !floored { (i.x, i.y) } else { (0.0, 0.0) }; let l = hyp(mx, my); if l > 1.0 { mx /= l; my /= l; } let moving = l > 0.05 && f;
        if self.stamina <= 0.02 { self.tired = true; } if self.stamina > 0.30 { self.tired = false; } let sprint = i.sprint && !self.tired && self.crouch < 0.4 && moving;
        let low = pl.roof(self.pos.x, self.pos.z).map_or(false, |r| r.under - self.pos.y < 2.0 && r.top > self.pos.y + 0.6); // under a low roof you cannot stand up
        self.crouch = damp(self.crouch, if (i.crouch && f) || low { 1.0 } else { 0.0 }, 9.0, dt); let h = g.h(self.pos.x, self.pos.z); self.wading = clamp((WATER - h) / 0.9, 0.0, 1.0) * if self.pos.y < WATER { 1.0 } else { 0.0 };
        let (sn, cs) = self.yaw.sin_cos(); let dir = v3(-sn * my + cs * mx, 0.0, -cs * my - sn * mx); let grade = if moving { (g.h(self.pos.x + dir.x * 0.8, self.pos.z + dir.z * 0.8) - h) / 0.8 } else { 0.0 };
        let mut top = if sprint { 7.0 } else { 3.9 }; top = lerp(top, 1.65, self.crouch); top *= clamp(1.0 - grade * 0.55, 0.45, 1.10) * (1.0 - 0.5 * self.wading) * (if self.health < 35.0 { 0.9 } else { 1.0 }); if i.zoom { top *= 0.6; }
        let want = dir * (top * if moving { l.min(1.0) } else { 0.0 }); let grip = if self.grounded { if moving { if sprint { 5.2 } else { 8.0 } } else { 9.5 } } else { 0.8 }; let k = 1.0 - (-grip * dt).exp(); self.vel.x += (want.x - self.vel.x) * k; self.vel.z += (want.z - self.vel.z) * k;
        if i.jump && self.grounded && f && !floored && self.stamina > 0.08 { self.vel.y = 4.3; self.grounded = false; self.stamina -= 0.07; self.jolt_v -= 0.5; }
        if !self.grounded { self.vel.y -= 9.81 * dt; self.air += dt; } self.pos += v3(self.vel.x * dt, if self.grounded { 0.0 } else { self.vel.y * dt }, self.vel.z * dt);
        // trunks and boulders
        let mut p = self.pos; let mut bump = false; pl.each_solid(p.x, p.z, 0.32, |s| { if s.top < p.y + 0.35 { return; } let (dx, dz) = (p.x - s.x, p.z - s.z); let d = hyp(dx, dz).max(0.001); let r = s.r + 0.32; if d < r { p.x = s.x + dx / d * r; p.z = s.z + dz / d * r; bump = true; } }); self.pos.x = clamp(p.x, -705.0, 705.0); self.pos.z = clamp(p.z, -690.0, 660.0);
        if bump { self.vel.x *= 0.9; self.vel.z *= 0.9; }
        // too steep to climb: you lose the uphill part of your step, and on a cliff you slide back
        let n = g.normal(self.pos.x, self.pos.z); if self.grounded && n.y < 0.70 { let l = hyp(n.x, n.z).max(0.01); let (ux, uz) = (-n.x / l, -n.z / l); let v = self.vel.x * ux + self.vel.z * uz; let k = smooth(0.70, 0.58, n.y); if v > 0.0 { self.vel.x -= ux * v * k; self.vel.z -= uz * v * k; self.pos.x -= ux * v * k * dt; self.pos.z -= uz * v * k * dt; } let slide = 7.0 * smooth(0.60, 0.42, n.y) * dt; self.vel.x -= ux * slide; self.vel.z -= uz * slide; }
        let h = g.h(self.pos.x, self.pos.z); if self.grounded { if self.pos.y > h + 0.45 { self.grounded = false; self.vel.y = 0.0; self.air = 0.0; } else { self.pos.y = h; } } else if self.pos.y <= h { let v = -self.vel.y; self.pos.y = h; self.grounded = true; self.vel.y = 0.0; self.air = 0.0; self.land_v -= v * 0.62; self.shake((v - 3.0).max(0.0) * 0.05); self.steps.push((self.pos, self.surface(g), 1.4)); if v > 11.0 { self.hurt((v - 11.0) * 9.0, V3::default()); } }
        let sp = hyp(self.vel.x, self.vel.z); self.speed = sp;
        // effort
        let effort = if sprint && sp > 3.0 { 0.105 + grade.max(0.0) * 0.10 } else { 0.0 }; if effort > 0.0 { self.stamina = (self.stamina - effort * dt).max(0.0); } else { self.stamina = (self.stamina + dt * (if moving { 0.095 } else { 0.17 })).min(1.0); } self.breath = damp(self.breath, clamp(1.15 - self.stamina, 0.0, 1.0) * 0.9 + if sprint { 0.35 } else { 0.0 }, if sprint { 0.5 } else { 0.22 }, dt).min(1.0);
        if self.since > 6.0 && self.alive { self.health = (self.health + dt * 7.0).min(100.0); }
        // stride: longer and quicker with speed, as measured in people
        let len = sp / (2.0 * crate::hero::cadence(sp)) * if self.crouch > 0.5 { 0.8 } else { 1.0 }; if self.grounded && sp > 0.4 { let old = self.stride; self.stride += sp / len * dt; if (self.stride * 1.0).floor() != old.floor() { self.side = -self.side; let k = clamp(sp / 6.5, 0.15, 1.1); let lat = v3(cs, 0.0, -sn) * (0.13 * self.side); self.steps.push((self.pos + lat, self.surface(g), k)); self.jolt_v -= 0.42 * k * k; self.brush += 1.0; } } else { self.stride = damp(self.stride, self.stride.round(), 6.0, dt); }
        let run = smooth(3.4, 6.4, sp); let amp = clamp(sp / 3.5, 0.0, 1.0) * (1.0 - 0.8 * self.calm) * if self.grounded { 1.0 } else { 0.2 }; let ph = self.stride.fract() * PI; let up = ph.sin(); let lr = (self.stride * PI).cos();
        self.bob.0 = damp(self.bob.0, amp * lerp(0.030, 0.062, run) * (up - 0.55), 26.0, dt); self.bob.1 = damp(self.bob.1, amp * lerp(0.018, 0.034, run) * lr, 20.0, dt); self.bob.2 = damp(self.bob.2, amp * lerp(0.0035, 0.0125, run) * lr, 16.0, dt);
        let spring = |x: &mut f32, v: &mut f32, k: f32, c: f32| { *v += (-k * *x - c * *v) * dt; *x += *v * dt; }; spring(&mut self.jolt, &mut self.jolt_v, 260.0, 22.0); let (mut a, mut b) = (self.land, self.land_v); spring(&mut a, &mut b, 95.0, 13.0); self.land = clamp(a, -0.55, 0.2); self.land_v = b;
        let str_v = self.vel.x * cs - self.vel.z * sn; self.lean = damp(self.lean, -str_v * 0.0052 - self.look_v.0 * 0.006 * (0.3 + run), 7.0, dt); let br = (self.t * lerp(1.5, 5.6, self.breath)).sin(); let calm = 1.0 - 0.6 * run;
        self.sway = (0.0016 * (self.t * 0.63).sin() + 0.0010 * (self.t * 1.37).sin(), 0.0014 * (self.t * 0.81).cos() + br * lerp(0.0009, 0.0052, self.breath) * calm);
        self.trauma = (self.trauma - dt * 0.75).max(0.0); let tr = (self.trauma * self.trauma + self.quake * self.quake * 0.8).min(1.3) * (1.0 - self.calm); let n = |s: u32, f: f32| noise(self.t * f, s as f32 * 7.7, s) * 2.0 - 1.0; let lie = if !self.alive { 1.0 } else { smooth(0.0, 0.35, self.down) }; self.eye = damp(self.eye, lerp(lerp(1.68, 1.02, self.crouch), 0.42, lie), 8.0, dt);
        // over the shoulder: the camera trails a little, pulls back when you run, and never goes through the ground or a trunk
        let side = v3(cs, 0.0, -sn); let head = self.pos + Y * (lerp(1.60, 1.12, self.crouch) * (1.0 - 0.55 * lie)); if (head - self.pivot).len() > 5.0 { self.pivot = head; self.back = 3.0; }
        self.pivot = v3(damp(self.pivot.x, head.x, 17.0, dt), damp(self.pivot.y, head.y, 10.0, dt), damp(self.pivot.z, head.z, 17.0, dt)); let aim = i.zoom && f; self.side_c = damp(self.side_c, if aim { 0.52 } else { 0.44 }, 6.0, dt);
        let yaw = self.yaw + self.sway.0 + n(3, 12.0) * 0.030 * tr; let pitch = self.pitch + self.sway.1 + n(4, 14.0) * 0.034 * tr + self.land * 0.05; let (sy, cy) = yaw.sin_cos(); let (sp2, cp2) = pitch.sin_cos(); let fwd = v3(-sy * cp2, sp2, -cy * cp2);
        let far = if aim { 1.55 } else { lerp(lerp(2.95, 3.55, run), 2.55, self.crouch) + 0.9 * lie } + 0.5 * smooth(0.2, 1.1, self.pitch) * 0.0; let free = |from: V3, dir: V3, l: f32| { let mut t = 0.12; while t < l { let q = from + dir * t; if g.h(q.x, q.z) + 0.20 > q.y || pl.roof(q.x, q.z).map_or(false, |r| q.y > r.under - 0.14 && q.y < r.top) { return (t - 0.12).max(0.0); } let mut hit = false; pl.each_solid(q.x, q.z, 0.16, |s| if s.top > q.y { hit = true; }); if hit { return (t - 0.12).max(0.0); } t += 0.12; } l };
        let out = free(self.pivot, side, self.side_c + 0.1).min(self.side_c); let from = self.pivot + side * out + Y * 0.14; let room = free(from, -fwd, far); self.back = if room < self.back { damp(self.back, room, 26.0, dt).min(room + 0.35) } else { damp(self.back, room, 3.6, dt) };
        self.cam = from - fwd * self.back + Y * (self.bob.0 * 0.45 + self.jolt * 0.02 + n(1, 13.0) * 0.09 * tr) + side * (self.bob.1 * 0.4 + n(2, 11.0) * 0.08 * tr); let floor = g.h(self.cam.x, self.cam.z) + 0.16; if self.cam.y < floor { self.cam.y = floor; } self.cam_yaw = yaw; self.cam_pitch = pitch; self.cam_roll = self.lean * 0.6 + self.bob.2 * 0.35 + n(5, 10.0) * 0.045 * tr; self.hidden = self.back < 0.62;
        self.fov = damp(self.fov, if i.zoom && f { -26.0 } else { run * 6.0 }, if i.zoom { 9.0 } else { 3.5 }, dt);
        // how easy you are to notice
        let fern = pl_cover(g, self.pos.x, self.pos.z); self.noise = damp(self.noise, if sp < 0.4 { 0.0 } else if self.crouch > 0.5 { 0.10 } else if sprint { 1.0 } else { 0.38 }, 5.0, dt); self.visible = damp(self.visible, lerp(1.0, 0.45, self.crouch) * lerp(1.0, 0.55, fern * self.crouch) * (0.75 + 0.25 * smooth(0.2, 3.0, sp)) * (1.0 + 0.12 * self.cells), 4.0, dt);   // every power cell you carry hums and glows
    }
    pub fn surface(&self, g: &Ground) -> u8 { let y = g.h(self.pos.x, self.pos.z); if y < WATER - 0.05 { 3 } else if terrace(self.pos.x, self.pos.z) < 40.0 { 2 } else if forest(self.pos.x, self.pos.z) > 0.3 { 1 } else { 0 } }
}
fn pl_cover(_g: &Ground, x: f32, z: f32) -> f32 { smooth(1.5, 4.0, trail(x, z)) * lerp(0.6, 1.0, forest(x, z)) }
