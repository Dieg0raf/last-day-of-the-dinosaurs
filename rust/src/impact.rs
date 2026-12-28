//! The Chicxulub impact seen from 475 km away, from published equations.
//! "Collins" below is Collins, Melosh & Marcus 2005 (Meteoritics & Planetary Science 40:817), the paper behind the
//! Earth Impact Effects Program; the numbers in brackets are its equation numbers. Energy, size and angle: Collins et
//! al. 2020 (Nature Communications 11:1480). Every value, its source, and where the game bends time: IMPACT-NUMBERS.md.
use crate::math::*;
use std::f64::consts::PI;

pub const V: f32 = 20.0;               // km/s, a typical speed for something hitting Earth
pub const DIAM: f32 = 12.0;            // km
pub const DENSITY: f64 = 2630.0;       // kg/m3
pub const ANGLE: f64 = 60.0;           // degrees above the ground it came in at, from the north-east
pub const RANGE: f32 = 475.0;          // km from the crater to this valley
pub const EARTH: f32 = 6371.0;
pub const GRAV: f64 = 9.81;
const RE: f64 = EARTH as f64 * 1e3; const SIGMA: f64 = 5.67e-8;
/// How much of the energy leaves as light. The paper uses 0.003 and gives a range of 0.0001 to 0.01. The game takes the
/// low end, which makes the light last about a minute and not half an hour.
pub const LIGHT_SHARE: f64 = 1e-4;

// ---------- Collins et al. 2005, one function for each equation. SI units unless the name says otherwise.
/// Energy of the blow, J (1).
pub fn energy(d: f64, rho: f64, v: f64) -> f64 { PI / 12.0 * rho * d.powi(3) * v * v }
/// The hole at its widest, before it falls in: diameter, m (21). `rock` is the density of the ground.
pub fn transient_crater(d: f64, rho: f64, v: f64, angle: f64, rock: f64) -> f64 { 1.161 * (rho / rock).powf(1.0 / 3.0) * d.powf(0.78) * v.powf(0.44) * GRAV.powf(-0.22) * angle.to_radians().sin().powf(1.0 / 3.0) }
/// The crater that is left, rim to rim, m (22 and 27).
pub fn final_crater(dtc: f64) -> f64 { let k = dtc / 1e3; if k < 2.56 { 1.25 * dtc } else { 1.17 * k.powf(1.13) / 3.2f64.powf(0.13) * 1e3 } }
/// Depth of the hole at its widest, m (25).
pub fn transient_depth(dtc: f64) -> f64 { dtc / (2.0 * 2f64.sqrt()) }
/// Radius of the fireball when it shines brightest, m (32).
pub fn fireball(e: f64) -> f64 { 0.002 * e.powf(1.0 / 3.0) }
/// How far the ground has curved away at distance `r`, m (37).
pub fn horizon_drop(r: f64) -> f64 { (1.0 - (r / RE).cos()) * RE }
/// Share of the fireball that stands above the horizon (36).
pub fn above_horizon(r: f64, rf: f64) -> f64 { let q = horizon_drop(r) / rf; if q >= 1.0 { return 0.0; } let a = q.acos(); 2.0 / PI * (a - q * a.sin()) }
/// Heat that reaches each square metre facing the fireball, J/m2, before the horizon takes its share (34).
pub fn heat_dose(e: f64, r: f64, share: f64) -> f64 { share * e / (2.0 * PI * r * r) }
/// How long the fireball shines at 3000 K, s (35).
pub fn shine_time(e: f64, rf: f64, share: f64) -> f64 { share * e / (2.0 * PI * rf * rf * SIGMA * 3000f64.powi(4)) }
/// Heat needed to set something alight, J/m2, from what a one megaton bomb needs (39).
pub fn to_ignite(one_mt: f64, e: f64) -> f64 { one_mt * (e / 4.2e15).powf(1.0 / 6.0) }
/// Earthquake magnitude (40).
pub fn magnitude(e: f64) -> f64 { 0.67 * e.log10() - 5.87 }
/// Magnitude of an earthquake under your feet that would shake as hard (41). `km` from the crater.
pub fn felt(m: f64, km: f64) -> f64 { if km < 60.0 { m - 0.0238 * km } else if km < 700.0 { m - 0.0048 * km - 1.1644 } else { m - 1.66 * (km * 1e3 / RE).log10() - 6.399 } }
/// Launch speed, m/s (52), and flight time, s (49 to 51), of rock thrown out at 45 degrees that lands `r` metres away on a round Earth.
pub fn ejecta(r: f64) -> (f64, f64) {
    let d = r / RE; let t = (d / 2.0).tan(); let v2 = 2.0 * GRAV * RE * t / (1.0 + t); let e = -(0.5 * ((v2 / (GRAV * RE) - 1.0).powi(2) + 1.0)).sqrt(); let a = v2 / (2.0 * GRAV * (1.0 - e * e));
    let k = 2.0 * (((1.0 - e) / (1.0 + e)).sqrt() * (d / 4.0).tan()).atan() - e * (1.0 - e * e).sqrt() * (d / 2.0).sin() / (1.0 + e * (d / 2.0).cos()); (v2.sqrt(), 2.0 * a.powf(1.5) / (GRAV * RE * RE).sqrt() * k)
}
/// Thickness of the thrown rock on the ground, m (47).
pub fn blanket(dtc: f64, r: f64) -> f64 { dtc.powi(4) / (112.0 * r.powi(3)) }
/// Peak pressure of the air blast above normal, Pa (54 and 57). For blows as large as this one the paper says it is 2 to 5 times too high.
pub fn blast_pressure(e: f64, r: f64) -> f64 { let r1 = r / (e / 4.2e12).powf(1.0 / 3.0); 75000.0 * 290.0 / (4.0 * r1) * (1.0 + 3.0 * (290.0 / r1).powf(1.3)) }
/// Wind behind the blast, m/s (59).
pub fn blast_wind(p: f64) -> f64 { 5.0 * p / 7e5 * 330.0 / (1.0 + 6.0 * p / 7e5).sqrt() }
/// When the blast arrives, s. The paper's short rule is the speed of sound (64). `strength` above 0 uses its shock speed (62, 63) with that share of the pressure.
pub fn blast_arrival(e: f64, r: f64, strength: f64) -> f64 { if strength <= 0.0 { return r / 330.0; } let n = 4000; (0..n).map(|i| { let x = (i as f64 + 0.5) / n as f64 * r; r / n as f64 / (330.0 * (1.0 + 6.0 * strength * blast_pressure(e, x) / 7e5).sqrt()) }).sum() }

pub struct Facts { pub energy: f64, pub megatons: f64, pub fireball: f32, pub fire_t: f32, pub flux: f32, pub pulse: f32, pub mag: f32, pub felt: f32, pub quake_t: f32, pub eject_v: f32, pub eject_t: f32, pub blast_t: f32, pub drop: f32, pub crater: f32 }
pub fn facts() -> Facts {
    let (d, v, r) = (DIAM as f64 * 1e3, V as f64 * 1e3, RANGE as f64 * 1e3); let energy = energy(d, DENSITY, v); let rf = fireball(energy);
    let flux = SIGMA * 3000f64.powi(4) * (rf / r).powi(2) * above_horizon(r, rf);          // (34) divided by (35), times the part above the horizon
    let mag = magnitude(energy); let (ev, et) = ejecta(r);
    Facts { energy, megatons: energy / 4.184e15, fireball: (rf / 1e3) as f32, fire_t: (rf / v) as f32, flux: flux as f32, pulse: shine_time(energy, rf, LIGHT_SHARE) as f32, mag: mag as f32, felt: felt(mag, RANGE as f64) as f32, quake_t: RANGE / 5.0, eject_v: (ev / 1e3) as f32, eject_t: et as f32, blast_t: blast_arrival(energy, r, 0.0) as f32, drop: (horizon_drop(r) / 1e3) as f32, crater: 180.0 }
}
/// Crater radius in dry sand, metres, for a rock of diameter `d` m. `v` is the downward part of its speed, m/s: that is what digs.
/// Holsapple's theory for the LPI crater calculator: K1 0.132, mu 0.41, nu 0.33, radius 1.4 V^(1/3). It warns that tests are few below 1 km/s.
pub fn crater_radius(d: f32, v: f32) -> f32 { let (rock, sand, mu) = (2600.0f32, 1700.0f32, 0.41f32); let a = d / 2.0; let m = 4.0 / 3.0 * 3.1416 * a * a * a * rock; let p2 = 9.81 * a / (v * v) * (sand / rock).powf((6.0 * 0.33 - 2.0 - mu) / (3.0 * mu)); let vol = 0.132 * (m / sand) * p2.powf(-3.0 * mu / (2.0 + mu)); 1.4 * vol.powf(1.0 / 3.0) }
/// Peak overpressure in kPa from an explosion of `e` joules at `r` metres (Kinney & Graham).
pub fn overpressure(e: f32, r: f32) -> f32 { let w = (e / 4.184e6).max(0.01); let z = r / w.powf(1.0 / 3.0); 101.3 * 808.0 * (1.0 + (z / 4.5).powi(2)) / ((1.0 + (z / 0.048).powi(2)).sqrt() * (1.0 + (z / 0.32).powi(2)).sqrt() * (1.0 + (z / 1.35).powi(2)).sqrt()) }

/// Everything about the sky event at time `t` seconds from impact. Directions use game axes (x east, y up, z south).
#[derive(Clone, Copy, Default)]
pub struct Sky { pub dir: V3, pub ang: f32, pub entry: f32, pub ball: f32, pub heat: f32, pub elev: f32, pub glow: f32, pub wall: f32, pub ring: f32, pub wall_h: f32, pub dark: f32, pub rain: f32 }
/// Where the thrown rock is coming down, km from the crater. The curtain is a cone, open at the top, and this is its foot:
/// rock thrown at 45 degrees lands after a time that grows with the root of the distance, and reaches this valley at `eject_t`.
pub fn curtain_foot(t: f32, f: &Facts) -> f32 { let q = (t / f.eject_t).max(0.0); 39.0 * smooth(0.0, 40.0, t) * (1.0 - q).max(0.0) + RANGE * q * q }
pub fn sky(t: f32, f: &Facts) -> Sky {
    let mut s = Sky::default(); let u = v3(0.3536, 0.8660, -0.3536);              // back along the path: up and to the north-east, 60 degrees
    if t < 0.0 {
        let l = V * -t; let p = v3(u.x * l, -f.drop + u.y * l, -RANGE + u.z * l); let d = p.len(); s.dir = p.norm(); s.ang = (DIAM * 0.5) / d;
        s.entry = smooth(115.0, 45.0, u.y * l) * (if u.y * l > 0.0 { 1.0 } else { 0.0 });           // it lights up in the last hundred kilometres
    } else {
        let k = clamp(t / f.fire_t, 0.0, 1.0); s.ball = f.fireball * k.powf(0.8) * (1.0 + 0.10 * smooth(f.fire_t, 70.0, t)); s.dir = v3(0.0, 0.0, -1.0);
        s.heat = smooth(0.0, f.fire_t * 0.9, t) * (if t > f.fire_t { (-(t - f.fire_t) / (f.pulse * 0.36)).exp() } else { 1.0 }); if t > f.pulse * 1.5 { s.heat *= smooth(f.pulse * 2.2, f.pulse * 1.5, t); }
        s.elev = f32::atan2((s.ball - f.drop).max(1.0) * 0.52, RANGE - s.ball * 0.7); s.glow = smooth(0.0, 4.0, t) * (0.10 * (1.0 - smooth(105.0, 205.0, t)) + 0.90 * (-(t - 8.0).max(0.0) / 55.0).exp());
        // the wall of thrown rock. Its foot lands here at `eject_t`; pieces thrown at a lower angle fly faster and flatter and come first
        s.ring = curtain_foot(t, f); s.wall_h = (RANGE - s.ring).max(0.0); s.wall = smooth(5.0, 22.0, t); s.dark = smooth(110.0, 285.0, t); s.rain = smooth(f.eject_t - 111.0, f.eject_t - 36.0, t) * (1.0 - 0.93 * smooth(480.0, 1200.0, t));   // the last pieces take a quarter of an hour
    }
    s
}
/// Heat the traveller has soaked up, 0 to 1, where 1 is the end: a megajoule on each square metre, which is what sets
/// clothes alight (Collins table 1). `flux` in W/m2. Shade lets the armour cool again.
pub const DEADLY: f32 = 1.0e6;
pub fn soak(dose: f32, flux: f32, lit: f32, dt: f32) -> f32 { let gain = (flux * lit - 2.0e4).max(0.0) / DEADLY; if gain > 0.0 { dose + gain * dt } else { (dose - dt * 0.28).max(0.0) } }

/// The ground wave as you see it: metres from the line of the wave to a place `z`, positive once it has passed. The real wave
/// crosses the valley in a third of a second. The game slows this last stretch so you can see it come.
pub const WAVE_SEEN: f32 = 170.0;      // m/s on the screen; the real one does 5000
pub fn wave_past(t: f32, f: &Facts, z: f32) -> f32 { (t - f.quake_t) * WAVE_SEEN - (z + 500.0) }
/// How far the ground is lifted `s` metres behind that line. shaders-world.js has the same few lines.
pub fn ripple(s: f32) -> f32 { if s < -20.0 || s > 1500.0 { return 0.0; } let on = smooth(-20.0, 26.0, s); 1.05 * on * (0.75 * (-s / 95.0).exp() * (s * 0.0785).cos() + 0.10 * (-s / 520.0).exp() * (s * 0.121).sin()) }
