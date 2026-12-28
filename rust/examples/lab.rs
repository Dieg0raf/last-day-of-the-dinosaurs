//! Animal lab: walks one animal on flat (or tilted) ground and writes its joints for tools/lab/lab.cjs to photograph.
//! Reads lines from a file: kind scale speed turn warm frames every key=value...   kind bind = the sculpted pose, untouched
//! keys: neck head look jaw drop pitch roll lie rear tail swing sniff shake burn dead t0 slope from(speed before)
use lastafternoon::{animal::*, math::*, species::KINDS, terrain::*};
use std::io::Write;
fn main() {
    let a: Vec<String> = std::env::args().collect(); let spec = std::fs::read_to_string(&a[1]).unwrap(); let mut out: Vec<u8> = vec![];
    for line in spec.lines() {
        let w: Vec<&str> = line.split_whitespace().collect(); if w.len() < 7 { continue; } let f = |i: usize| w[i].parse::<f32>().unwrap(); let kv = |k: &str| w.iter().find_map(|q| q.strip_prefix(k).and_then(|r| r.strip_prefix('=')).map(|v| v.parse::<f32>().unwrap()));
        let bind = w[0].starts_with("bind:"); let name = w[0].trim_start_matches("bind:"); let kind = KINDS.iter().position(|k| k.name == name).unwrap(); let slope = kv("slope").unwrap_or(0.0);
        let mut g = Ground { height: vec![20.0; N * N], ctrl: vec![], aux: vec![], far: vec![], dirty: vec![] }; if slope != 0.0 { for j in 0..N { for i in 0..N { g.height[j * N + i] = 20.0 + slope * (j as f32 - N as f32 / 2.0) * CELL; } } }
        let mut b = Animal::new(kind, f(1), kv("seed").unwrap_or(7.0) as u32); b.place(&g, 0.0, 0.0, 0.0); let dt = 1.0 / 60.0; let every = f(6); let sub = ((every / dt).round() as usize).max(1);
        let set = |b: &mut Animal| { let k = b.k; let p = &mut b.want; p.neck = k.neck_rest + kv("neck").unwrap_or(0.0); p.head = k.head_rest + kv("head").unwrap_or(0.0); for (n, v) in [("look", &mut p.look), ("jaw", &mut p.jaw), ("drop", &mut p.drop), ("pitch", &mut p.pitch), ("roll", &mut p.roll), ("lie", &mut p.lie), ("rear", &mut p.rear), ("tail", &mut p.tail), ("swing", &mut p.swing), ("sniff", &mut p.sniff), ("scratch", &mut p.scratch)] { if let Some(q) = kv(n) { *v = q; } } };
        set(&mut b); if b.k.flyer { b.pos.y = 24.0; } b.speed = kv("from").unwrap_or(f(2)); b.turn = f(3);
        for _ in 0..(f(4) / dt) as usize { b.step(dt); if b.k.flyer { b.pos.y = 24.0; } b.update(&g, dt); }
        b.speed = f(2); if let Some(d) = kv("dead") { b.dead = d; b.dead_t = kv("t0").unwrap_or(0.0); }
        let mut m = vec![0.0f32; 32 * 12];
        for n in 0..f(5) as usize {
            if n > 0 { for _ in 0..sub { if b.dead != 0.0 { b.speed = damp(b.speed, 0.0, 2.0, dt); b.turn = 0.0; } b.step(dt); if b.k.flyer { b.pos.y = 24.0; } b.update(&g, dt); } }
            if bind { for i in 0..b.k.joints { b.p[i] = V3::from(b.k.bind[i]) + v3(0.0, 20.0, 0.0); b.q[i] = Q::default(); } b.pos = v3(0.0, 20.0, 0.0); b.yaw = 0.0; }
            b.write(&mut m); for v in m.iter().chain([kind as f32, b.pos.x, b.pos.y, b.pos.z, b.yaw, b.s, kv("burn").unwrap_or(0.0), if slope != 0.0 { slope } else { 0.0 }].iter()) { out.extend_from_slice(&v.to_le_bytes()); }
        }
    }
    std::fs::File::create(&a[2]).unwrap().write_all(&out).unwrap();
}
