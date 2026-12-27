//! The Chicxulub impact seen from 475 km away, from published equations.
//! Energy and angle: Collins et al. 2020 (Nature Communications 11:1480). Fireball, heat, shaking, ejecta: Collins,
//! Melosh & Marcus 2005 (Meteoritics & Planetary Science 40:817). Small craters: Holsapple's pi-group scaling.
use crate::math::*;

pub const V: f32 = 20.0;               // km/s, a typical speed for something hitting Earth
pub const DIAM: f32 = 12.0;            // km
pub const DENSITY: f64 = 2630.0;       // kg/m3
pub const RANGE: f32 = 475.0;          // km from the crater to this valley
pub const EARTH: f32 = 6371.0;
pub struct Facts { pub energy: f64, pub megatons: f64, pub fireball: f32, pub fire_t: f32, pub flux: f32, pub pulse: f32, pub mag: f32, pub felt: f32, pub quake_t: f32, pub eject_v: f32, pub eject_t: f32, pub blast_t: f32, pub drop: f32, pub crater: f32 }
pub fn facts() -> Facts {
    let r = DIAM as f64 * 500.0; let m = 4.0 / 3.0 * std::f64::consts::PI * r.powi(3) * DENSITY; let energy = 0.5 * m * (V as f64 * 1e3).powi(2);
    let rf = 0.002 * energy.powf(1.0 / 3.0);                                   // m, fireball radius at its brightest
    let sigma = 5.67e-8f64; let flux = sigma * 3000f64.powi(4) * 0.5 * (rf / (RANGE as f64 * 1e3)).powi(2) * 2.0;   // W/m2 from a 3000 K half-dome
    let eta = 1e-4; let pulse = eta * energy / (2.0 * std::f64::consts::PI * rf * rf * sigma * 3000f64.powi(4));     // s, at the low end of the published range
    let mag = 0.67 * energy.log10() - 5.87; let felt = mag - 0.0048 * RANGE as f64 - 1.1644;
    // thrown out at 45 degrees, flat-earth ballistics corrected for curvature
    let g = 9.81f64; let d = RANGE as f64 * 1e3; let a = d / 2.0 / (EARTH as f64 * 1e3); let v = (g * EARTH as f64 * 1e3 * (2.0 * a.tan()) / (1.0 + a.tan())).sqrt(); let t = 2.0 * v * std::f64::consts::FRAC_1_SQRT_2 / g * (1.0 + a * 0.35);
    Facts { energy, megatons: energy / 4.184e15, fireball: (rf / 1e3) as f32, fire_t: (rf / 1e3 / V as f64) as f32, flux: flux as f32, pulse: pulse as f32, mag: mag as f32, felt: felt as f32, quake_t: RANGE / 5.0, eject_v: (v / 1e3) as f32, eject_t: t as f32, blast_t: (RANGE as f64 * 1e3 / 330.0) as f32, drop: RANGE * RANGE / (2.0 * EARTH), crater: 180.0 }
}
/// Final crater radius in soil, metres, for a rock of diameter `d` m landing at `v` m/s, 45 degrees.
pub fn crater_radius(d: f32, v: f32) -> f32 { let a = d / 2.0; let m = 4.0 / 3.0 * 3.1416 * a * a * a * 2600.0; let u = v * 0.7071; let p2 = 9.81 * a / (u * u); let vol = 0.24 * (m / 1750.0) * p2.powf(-3.0 * 0.41 / 2.41); 1.1 * vol.powf(1.0 / 3.0) }
/// Peak overpressure in kPa from an explosion of `e` joules at `r` metres (Kinney & Graham).
pub fn overpressure(e: f32, r: f32) -> f32 { let w = (e / 4.184e6).max(0.01); let z = r / w.powf(1.0 / 3.0); 101.3 * 808.0 * (1.0 + (z / 4.5).powi(2)) / ((1.0 + (z / 0.048).powi(2)).sqrt() * (1.0 + (z / 0.32).powi(2)).sqrt() * (1.0 + (z / 1.35).powi(2)).sqrt()) }

/// Everything about the sky event at time `t` seconds from impact. Directions use game axes (x east, y up, z south).
#[derive(Clone, Copy, Default)]
pub struct Sky { pub dir: V3, pub ang: f32, pub entry: f32, pub ball: f32, pub heat: f32, pub elev: f32, pub glow: f32, pub wall: f32, pub ring: f32, pub wall_h: f32, pub dark: f32, pub rain: f32 }
pub fn sky(t: f32, f: &Facts) -> Sky {
    let mut s = Sky::default(); let u = v3(0.3536, 0.8660, -0.3536);              // back along the path: up and to the north-east, 60 degrees
    if t < 0.0 {
        let l = V * -t; let p = v3(u.x * l, -f.drop + u.y * l, -RANGE + u.z * l); let d = p.len(); s.dir = p.norm(); s.ang = (DIAM * 0.5) / d;
        s.entry = smooth(115.0, 45.0, u.y * l) * (if u.y * l > 0.0 { 1.0 } else { 0.0 });           // it lights up in the last hundred kilometres
    } else {
        let k = clamp(t / f.fire_t, 0.0, 1.0); s.ball = f.fireball * k.powf(0.8) * (1.0 + 0.10 * smooth(f.fire_t, 70.0, t)); s.dir = v3(0.0, 0.0, -1.0);
        s.heat = smooth(0.0, f.fire_t * 0.9, t) * (if t > f.fire_t { (-(t - f.fire_t) / (f.pulse * 0.36)).exp() } else { 1.0 }); if t > f.pulse * 1.5 { s.heat *= smooth(f.pulse * 2.2, f.pulse * 1.5, t); }
        s.elev = f32::atan2((s.ball - f.drop).max(1.0) * 0.52, RANGE - s.ball * 0.7); s.glow = smooth(0.0, 4.0, t) * (0.10 + 0.90 * (-(t - 8.0).max(0.0) / 55.0).exp());
        // the leading edge of the thrown rock: each piece is on its own arc
        let v = f.eject_v * 0.7071; let tt = t * 0.93; s.ring = v * tt; s.wall_h = (v * tt - 0.5 * 0.00981 * tt * tt).max(0.0); s.wall = smooth(12.0, 40.0, t); s.dark = smooth(110.0, 285.0, t); s.rain = smooth(f.eject_t - 95.0, f.eject_t - 20.0, t);
    }
    s
}

/// A rock on its way down.
#[derive(Clone, Copy, Default)]
pub struct Rock { pub x: f32, pub y: f32, pub z: f32, pub at: f32, pub d: f32, pub dir: V3, pub e: f32 }
pub const FALL: f32 = 2150.0;          // m/s as it arrives
