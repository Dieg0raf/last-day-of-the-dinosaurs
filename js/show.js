// The short films: the impact and how it reaches you, what comes after you have left, and the ways to die.
// LA.show.play('impact') and LA.show.play('after') give a promise that ends with the film. LA.show.death(cause) does the same.
(() => {
const { clamp, lerp, smooth } = LA, C = LA.core, R = LA.render, G = LA.gl, S = LA.glsl, A = LA.audio; const X = LA.show = { active: null, films: {} };
const add = (a, b, k = 1) => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k], { dot, cross, norm } = R.math; const mix3 = (a, b, t) => a.map((v, i) => lerp(v, b[i], t));

S.late(); const P = {}; let vol;
X.programs = () => { const v = 'precision highp float;' + S.fullV; P.vol = G.program('volume', v, S.volF); P.scorch = G.program('scorch', S.scorchV, S.scorchF); };
/** The block of 3D noise that all smoke and fire is cut from. Made once. */
X.volume = () => {
  const gl = G.gl, N = R.quality === 'low' ? 64 : 128, t = gl.createTexture(); gl.activeTexture(gl.TEXTURE15); G.forget(); gl.bindTexture(gl.TEXTURE_3D, t); gl.texStorage3D(gl.TEXTURE_3D, 5, gl.RGBA8, N, N, N); for (const [k, v] of [[gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR], [gl.TEXTURE_MAG_FILTER, gl.LINEAR], [gl.TEXTURE_WRAP_S, gl.REPEAT], [gl.TEXTURE_WRAP_T, gl.REPEAT], [gl.TEXTURE_WRAP_R, gl.REPEAT]]) gl.texParameteri(gl.TEXTURE_3D, k, v);
  const f = gl.createFramebuffer(); gl.bindFramebuffer(gl.FRAMEBUFFER, f); gl.viewport(0, 0, N, N); gl.disable(gl.DEPTH_TEST); gl.disable(gl.BLEND); const u = G.use(P.vol); for (let z = 0; z < N; z++) { gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, t, 0, z); gl.uniform1f(u.uZ, (z + .5) / N); G.full(); } gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.deleteFramebuffer(f); G.forget(); G.mips(t, gl.TEXTURE_3D); G.forget(); return vol = X.vol = t;
};

// ---- the film. Everything too big for the valley was drawn ahead of time, many seconds for each picture, by tools/film with the
// laws in blast.js, and is played from a file. Each shot: its name, its length, and which second after the impact it shows
const pace = { entry: t => -6.82 + t, contact: t => { const x = Math.max(t - 3.4, 0); return t < 3.4 ? .03 + 7.6 * Math.pow(t / 3.4, 1.35) : 7.63 + 3.02 * x + .46 * x * x; }, travel: t => 44 + 51 * t / 8.1 }, SHOTS = [['entry', 6.8], ['contact', 9.6], ['travel', 8.1]], LONG = 24.5; let reel = null, white, lost = false;
const FILES = [['film/impact.mp4', 'av01.0.12M.10'], ['film/impact-small.mp4', 'avc1.64002A']];
/** Start fetching the film. It has the whole game up to the impact to arrive. */
X.warm = () => {
  if (reel) return; reel = document.createElement('video'); reel.id = 'reel'; reel.muted = reel.playsInline = true; reel.preload = 'auto'; reel.setAttribute('aria-hidden', 'true');
  for (const [src, codec] of FILES) { const s = document.createElement('source'); s.src = src; s.type = `video/mp4; codecs="${codec}"`; reel.append(s); } reel.lastChild.onerror = () => { lost = true; }; reel.onerror = () => { lost = true; };
  white = document.createElement('div'); white.id = 'reelw'; document.body.append(reel, white); reel.load();
};
const ready = () => reel && !lost && reel.readyState > 2, rest = () => { if (!reel) return; reel.pause(); reel.classList.remove('on'); white.style.opacity = 0; };

// ---- marks on the valley: what the shaders of solid things need to know. See the list at the top of that part in shaders-impact.js
const M = new Float32Array(16); let wall = null, shadowT = 0;
X.marks = o => {
  const T = o[17], dose = o[88]; M.fill(0); M[0] = dose; M[1] = T > 70 && T < 130 ? o[89] : -1e6; if (dying) { M.set(o.slice(92, 96), 4); M[8] = o[90]; M[9] = o[91]; M[10] = shadowT ? 1 - .92 * smooth(.6, 3.2, shadowT) : 0; M[11] = smooth(0, .9, shadowT); } else M[8] = .40 * smooth(.25, 1, dose);
  if (wall) M.set(wall, 12); else { const s = T - o[68]; if (T > 0 && s > -9 && s < 7) M.set([o[89], 11 * smooth(-9, -5, s) * smooth(7, 4.5, s) + .01, 70, 1], 12); } return M;
};

// ---- the words on the picture
const CSS = `#reel, #reelw { position: fixed; inset: 0; width: 100%; height: 100%; pointer-events: none; opacity: 0; } #reel { object-fit: cover; background: #000; } #reel.on { opacity: 1; } #reelw { background: #fff; } body[data-show] #hud, body[data-show] #touch, body[data-show] #knob, body[data-show] #hurt { visibility: hidden; } body[data-show] { cursor: none; }
#show { position: fixed; inset: 0; pointer-events: none; opacity: 0; transition: opacity .35s; text-shadow: 0 1px 2px rgba(0,0,0,.5), 0 0 18px rgba(0,0,0,.45); font-variant-numeric: tabular-nums; } #show.on { opacity: 1; }
#show i.bar { position: absolute; left: 0; right: 0; height: 9.5vh; background: #000; transition: transform .6s cubic-bezier(.3,.7,.2,1); } #show i.bar.t { top: 0; transform: translateY(-100%); } #show i.bar.b { bottom: 0; transform: translateY(100%); } #show.wide i.bar { transform: none; }
#showt { position: absolute; left: calc(clamp(20px, 4vw, 64px) + var(--l)); bottom: calc(13vh + var(--b)); transition: opacity .3s; } #showt b { display: block; font-size: clamp(34px, 4.4vw, 66px); font-weight: 300; line-height: 1; letter-spacing: -.02em; } #showt span { display: block; margin-top: 8px; font-size: clamp(14px, 1.15vw, 18px); font-weight: 500; } #showt em { display: block; font-style: normal; font-size: clamp(13px, 1vw, 15px); opacity: .72; margin-top: 2px; }
#showk { position: absolute; right: calc(clamp(20px, 4vw, 64px) + var(--r)); bottom: calc(13vh + var(--b)); width: min(300px, 40vw); font-size: 14px; opacity: 0; transition: opacity .3s; } #showk u { display: block; height: 2px; background: rgba(255,255,255,.28); text-decoration: none; margin-bottom: 7px; } #showk u i { display: block; height: 100%; background: #fff; transform-origin: 0 50%; } #showk span i { font-style: normal; } #showk span { display: flex; justify-content: space-between; }
#showl { position: absolute; left: 0; right: 0; bottom: calc(13vh + var(--b)); padding: 0 8vw; text-align: center; font-size: clamp(17px, 1.7vw, 25px); font-weight: 450; text-wrap: balance; transition: opacity .4s; } #shows { position: absolute; right: calc(22px + var(--r)); bottom: calc(3vh + var(--b)); font-size: 13px; opacity: .6; }`;
let ui = null; const el = {}; const words = () => {
  if (ui) return ui; const st = document.createElement('style'); st.textContent = CSS; document.head.append(st); ui = document.createElement('div'); ui.id = 'show'; ui.innerHTML = '<i class="bar t"></i><i class="bar b"></i><p id="showt"><b></b><span></span><em></em></p><p id="showk"><u><i></i></u><span><i></i><i></i></span></p><p id="showl" role="status"></p><p id="shows"></p>'; document.body.append(ui); const q = s => ui.querySelector(s);
  Object.assign(el, { t: q('#showt'), tb: q('#showt b'), ts: q('#showt span'), te: q('#showt em'), k: q('#showk'), kb: q('#showk u i'), ka: q('#showk span i'), kc: q('#showk span i:last-child'), l: q('#showl'), s: q('#shows') }); return ui;
};
const put = (e, v) => { if (e.textContent !== v) e.textContent = v; };
const clock = (T, fine) => { const a = Math.abs(T), s = a % 60; return (T < 0 ? '−' : '') + Math.floor(a / 60) + ':' + (s < 10 ? '0' : '') + (fine ? (Math.floor(s * 10) / 10).toFixed(1) : Math.floor(s)); };
/** `w`: {T, a, b} the clock and two short lines, {fine} with tenths; {km} how far along the way; {line} one sentence in the middle. */
const read = w => { words(); el.t.style.opacity = w.T === undefined ? 0 : 1; if (w.T !== undefined) { put(el.tb, clock(w.T, w.fine)); put(el.ts, w.a || ''); put(el.te, w.b || ''); } el.k.style.opacity = w.km === undefined ? 0 : 1; if (w.km !== undefined) { el.kb.style.transform = `scaleX(${clamp(w.km / 475, 0, 1).toFixed(4)})`; put(el.ka, Math.round(w.km) + ' km from the crater'); put(el.kc, Math.max(0, Math.round(475 - w.km)) + ' km to you'); } el.l.style.opacity = w.line ? 1 : 0; if (w.line) put(el.l, w.line); };

// ---- sound: its own way out, so the world can be hushed under it
let bus = null, NZ; const now = () => A.c.currentTime, on = () => { if (!A.on || !A.c) return false; if (!bus) { const c = A.c, k = c.createDynamicsCompressor(); k.threshold.value = -14; k.ratio.value = 6; bus = c.createGain(); bus.connect(k).connect(c.destination); NZ = c.createBuffer(2, c.sampleRate * 5, c.sampleRate); for (let h = 0; h < 2; h++) { const d = NZ.getChannelData(h); let b = 0; for (let i = 0; i < d.length; i++) { b = b * .97 + (Math.random() * 2 - 1) * .3; d[i] = b * .7 + (Math.random() * 2 - 1) * .3; } } } bus.gain.setTargetAtTime(A.vol, now(), .02); return true; };
/** Rushing air, stone or fire. keys: [seconds, loudness, tone in Hz] */
const roar = (keys, q = .6, type = 'lowpass', at = 0) => { if (!on()) return; const c = A.c, t = now() + at, s = c.createBufferSource(), f = c.createBiquadFilter(), g = c.createGain(), D = keys[keys.length - 1][0]; s.buffer = NZ; s.loop = true; f.type = type; f.Q.value = q; g.gain.setValueAtTime(.0001, t); f.frequency.setValueAtTime(keys[0][2], t); for (const [k, v, z] of keys) { g.gain.linearRampToValueAtTime(Math.max(v, .0001), t + k + .01); f.frequency.linearRampToValueAtTime(z, t + k + .01); } s.connect(f).connect(g).connect(bus); s.start(t, Math.random() * 4); s.stop(t + D + .1); X.live.add(g); s.onended = () => X.live.delete(g); };
const deep = (f0, f1, D, v, at = 0, rise = .02) => { if (!on()) return; const c = A.c, t = now() + at, o = c.createOscillator(), g = c.createGain(); o.frequency.setValueAtTime(f0, t); o.frequency.exponentialRampToValueAtTime(f1, t + D); g.gain.setValueAtTime(.0001, t); g.gain.exponentialRampToValueAtTime(v, t + rise); g.gain.exponentialRampToValueAtTime(.0001, t + D); o.connect(g).connect(bus); o.start(t); o.stop(t + D + .05); X.live.add(g); o.onended = () => X.live.delete(g); };
X.live = new Set(); const hush = (s = .15) => { if (!A.c) return; for (const g of X.live) { g.gain.cancelScheduledValues(now()); g.gain.setTargetAtTime(.0001, now(), s); } X.live.clear(); };
const crackle = (n, D, at = 0) => { for (let i = 0; i < n; i++) roar([[0, 0, 900], [.004, .5 * Math.random() + .15, 1200 + 2600 * Math.random()], [.03 + .05 * Math.random(), 0, 700]], 1.4, 'bandpass', at + Math.random() * D); };

// ---- playing a film: a list of beats, one after another. Each draws its own picture.
let run = null, dying = null, spent = null; const LOOK = { hurt: 0, fade: 0, blur: 0, bright: 1, sat: 1.12, warm: -.02, heat: 0 };
/** Move the world on and hand back its report, with the camera where you say. */
const world = (dt, cam, flags = 0) => { const { FL, feed } = LA.game; const n = Math.max(1, Math.ceil(dt / .05)); let o; for (let k = 0; k < n; k++) { o = feed(dt / n, FL.frozen | FL.quiet | FL.camera | FL.clock | flags, cam); LA.game.heard(o); } LA.game.listen(dt, o); return o; };
const look = (at, to, roll = 0, fov = .8) => { const d = norm(add(to, at, -1)); return [...at, Math.atan2(-d[0], -d[2]), Math.asin(d[1]), roll, fov]; };
/** On the river bank, looking north at the burnt forest: `t` seconds in, `hit` once the blast is here, `j` how hard the camera shakes. */
const bank = (r, t, hit, j, s = 0) => { const [x, z] = r.at, y = C.h(x, z), k = smooth(0, 14, t), n = a => (Math.sin(s * a) + Math.sin(s * a * 1.7 + 2)) * .5 * j; return look([x + 5 * k + n(41) * 3, y + lerp(6.5, 3.2, k) + n(53) * 3, z - 9 * k + 2.2 * hit], [x + 8 + n(37) * 60, y + lerp(12, 21, smooth(0, 9, t)) + n(47) * 60, z - 90], n(29), lerp(.86, 1.0, hit)); };
const beats = {
  // you and the herds look up: the pale dot has become a second sun
  up: { D: 5.2, enter(r) { const [x, z] = LA.story.AT.watch; r.p = [x, z]; C.command(1, -10.1); C.command(2, x, z, -.12); C.command(41, 1); C.command(44, x, z, 1); read({}); deep(38, 31, 6, .35, .2, 2.5); roar([[0, 0, 300], [3.4, .05, 500], [4.8, .22, 1500], [5.2, .3, 2200], [5.4, 0, 2600]], .7, 'bandpass'); },
    draw(r, t, dt) { const [x, z] = r.p, y = C.h(x, z), k = smooth(0, 5.2, t), T = -10.1 + t; C.command(42, -.12, lerp(.33, .16, k)); const at = [x - lerp(1.5, 1.05, k), y + lerp(1.0, 1.35, k), z + lerp(4.0, 3.3, k)], to = [x + lerp(3, 8, k), y + lerp(11, 9.5, k), z - 60]; const o = world(dt, look(at, to, .015 * Math.sin(t), lerp(.86, .56, k)), LA.game.FL.zoom); read({ T, fine: 1, a: 'Twelve kilometres wide. Twenty kilometres every second.' }); R.draw(o, { ...LOOK, dt, bright: 1 + .7 * smooth(3.8, 5.2, t) ** 2, sat: 1.2 }); } },
  // the impact itself, from a file. Its own clock leads: words and sounds follow whatever it is showing
  film: { D: LONG, enter(r) { C.command(41, 0); A.muffle(true); read({}); r.shot = -1; r.stuck = 0; r.last = -1; if (reel.currentTime > .01) reel.currentTime = 0; reel.classList.add('on'); reel.play().catch(() => { lost = true; }); },
    draw(r, t, dt) {
      const now2 = reel.currentTime; r.stuck = now2 === r.last ? r.stuck + dt : 0; r.last = now2; if (lost || reel.ended || r.stuck > 2.5) { r.t = LONG; return; } r.t = Math.min(now2, LONG - .001); let i = 0, s = r.t; while (i < 2 && s >= SHOTS[i][1]) s -= SHOTS[i++][1];
      const n = SHOTS[i][0], T = pace[n](s); if (i !== r.shot) { r.shot = i; reels[n](); } white.style.opacity = i === 2 ? smooth(7.72, 8.08, s) ** 2 : 0;
      if (i === 0) read(s > 6.3 ? {} : { T, fine: 1, a: Math.max(0, Math.round(20 * -T * .866)) + ' km up', b: T > -5.2 ? 'The air in front cannot move aside in time, and glows' : '' });
      else if (i === 1) { const v = Math.round((pace.contact(s + .05) - pace.contact(s - .05)) * 10); read(s < 1 ? {} : { T, a: T < 8 ? 'A ball of fire, 310 km across' : T < 24 ? 'The sea and the rock under it are thrown out. The hole is 28 km deep' : 'Hot rock and gas leave the air behind', b: v > 1 ? `Shown ${v} times faster than real` : '' }); }
      else { const km = 5 * T; read(s > 7.9 ? {} : { T, km, a: km < 340 ? 'The ground wave crosses the sea at 5 km every second' : 'It reaches the coast and lifts the land as it passes', b: 'Shown 6 times faster than real, and the wave far taller' }); }
    } },
  // but the light was there first: back to the first second, in the shade of the rock
  arrive: { D: 9.6, enter(r) { hush(.03); C.command(41, 0); const [x, z, yaw] = r.o.at || [...LA.story.AT.rock, .55]; r.p = [x, z, yaw]; C.command(1, .3); C.command(2, x, z, yaw); C.command(42, yaw, .02, 1); if (!r.o.at) C.command(44, LA.story.AT.watch[0], LA.story.AT.watch[1], 1); roar([[0, .4, 2600], [.5, .02, 300], [.55, 0, 200]], .7, 'bandpass'); roar([[0, 0, 200], [2.0, .02, 300], [4.2, .5, 900], [7, .75, 1300], [9.2, .3, 700], [10.4, 0, 500]], .5, 'bandpass'); deep(52, 27, 7, .9, 2.2, 2.6); crackle(46, 5.5, 3.4); A.muffle(false); },
    draw(r, t, dt) { const [x, z, yaw] = r.p, y = C.h(x, z), T = .3 + t * .92, back = [Math.sin(yaw), Math.cos(yaw)], k = smooth(0, 6, t); const { FL } = LA.game, me = r.me; if (t > .9 && !r.free) { r.free = 1; C.command(44, 0, 0, 0); } const at = [x + back[0] * lerp(2.5, 3.1, k) + .55 * back[1] - .2, y + lerp(1.45, 1.6, k), z + back[1] * lerp(2.5, 3.1, k) - .55 * back[0]], to = [x - 16 * back[0], y + lerp(1.4, 2.4, k), z - 16 * back[1]]; let cam = look(at, to, 0, .95); if (me && t > 8.3) { const q = smooth(8.3, 9.6, t); let dy = me[3] - cam[3]; dy -= 6.2832 * Math.round(dy / 6.2832); cam = [...cam.slice(0, 3).map((v, i) => lerp(v, me[i], q)), cam[3] + dy * q, lerp(cam[4], .02, q), 0, lerp(.95, (LA.ui.opt.fov || 68) * Math.PI / 180, q)]; }
      const o = world(dt * .92, cam, FL.crouch); r.me = Array.from(o.slice(92, 96)); r.end = o[17]; read(t < .75 ? { T: lerp(95, 1, smooth(0, .7, t)), fine: 1, a: '' } : t < 5.6 ? { T, fine: 1, a: 'But the light reached you first', b: 'Everything that can see it burns' } : {}); R.draw(o, { ...LOOK, dt, sat: 1.35, warm: 0, bright: 1 + 4.5 * smooth(1.1, 0, t) + .2 * smooth(1.2, 2.4, t) * smooth(4.5, 2.6, t) }); } },
  // ---- and 24 minutes later, when nobody is left to see it
  still: { D: 7.2, enter(r) { hush(.4); C.command(1, 1432); C.command(2, -640, 600, 0); C.command(12, 1432, 40); C.command(43, -99999, 0); R.portal && (R.portal.on = 0); A.muffle(true); deep(33, 29, 9, .4, 0, 3); r.skip = R.skip; R.skip = new Set(['beasts']); r.at = [40, 34]; r.f = r.at[1] - 440 - 330 * 7.2; },
    draw(r, t, dt) { r.f += 330 * dt; wall = [r.f, 340, 560, 2]; const o = world(dt, bank(r, t, 0, 0)).slice(); o[54] = 1; o[13] = 0; read({ T: 1432 + t, a: 'The air blast has crossed 475 kilometres', b: t > 2.4 ? 'It is the first sound from the impact to reach this valley' : '' }); R.draw(o, { ...LOOK, dt, sat: 1.2, fade: smooth(1.6, 0, t), warm: .02 }); } },
  blow: { D: 9.4, enter(r) { roar([[0, .02, 60], [3.0, .5, 160], [4.2, 2.2, 900], [4.7, 2.6, 1700], [7, 1.3, 600], [9, .1, 160], [9.6, 0, 100]]); roar([[0, 0, 500], [3.6, .2, 1200], [4.4, 1.2, 3000], [6.6, .4, 1800], [8.4, 0, 900]], .5, 'bandpass'); deep(60, 19, 5, 1.9, 4.2, .06); for (let i = 0; i < 30; i++) roar([[0, 0, 700], [.006, .9, 1500], [.12, 0, 300]], .9, 'bandpass', .8 + i * .11 + Math.random() * .1); },
    draw(r, t, dt) { const v = 330 * .30; r.f += v * dt; C.command(43, r.f, v); const near = r.f - r.at[1], hit = smooth(-60, 10, near), j = hit * smooth(300, 60, near) * .05; wall = [r.f, 340, 560, 2]; const o = world(dt * .55, bank(r, 7.2 + t, hit, j, t)).slice(); o[54] = 1; o[13] = 0; read(t < 3 ? { T: 1439, a: 'Shown at a third of its real speed' } : {}); R.draw(o, { ...LOOK, dt, sat: 1.2, warm: .02, fade: smooth(6.0, 9.0, t), blur: .35 * hit * smooth(240, 40, near), bright: 1 - .35 * hit }); } },
};
/** What each shot sounds like. */
const reels = {
  entry() { hush(.05); roar([[0, .02, 70], [1.9, .30, 160], [4.8, .75, 420], [6.6, 1.1, 900], [6.8, 0, 900]]); roar([[0, 0, 900], [2.8, .08, 1500], [6.5, .34, 3400], [6.8, 0, 3000]], .8, 'bandpass'); deep(55, 34, 6.9, .8, 0, 3.4); },
  contact() { hush(.01); deep(46, 21, 7.5, 1.7, .05, .05); deep(31, 18, 9, 1.2, .5, .8); roar([[0, 0, 60], [.15, 1.6, 120], [2.6, 1.2, 210], [6, .8, 130], [9.6, .3, 90], [10.4, 0, 70]]); roar([[0, 0, 200], [.8, 0, 200], [2.6, .22, 700], [9, .10, 380], [10, 0, 300]], .5, 'bandpass'); },
  travel() { roar([[0, .3, 110], [2.2, .9, 190], [5, 1.2, 260], [7.6, 1.7, 420], [8.1, 0, 700]]); roar([[0, 0, 500], [3.4, .06, 900], [4.4, .28, 1500], [5.6, .12, 900], [7.8, .5, 2600], [8.1, 0, 3000]], .7, 'bandpass'); for (let i = 0; i < 10; i++) deep(44 - i, 26, .8, .5 + .07 * i, .3 + i * .76); },
};
X.films = { impact: ['up', 'film', 'arrive'], after: ['still', 'blow'] }; X.beats = beats;
const step = i => { if (run.list[run.i] === 'film') rest(); run.i = i; run.t = 0; R.cut(); const b = beats[run.list[i]]; b.enter && b.enter(run); };
/** Play a film. The promise ends with it, or as soon as someone skips it. */
X.play = (name, o = {}) => new Promise(ok => {
  if (!X.films[name] || LA.game.mode === 'load') return ok(); if (run) finish(); const g = LA.game; words(); X.active = name; run = { name, list: X.films[name], o, ok, all: 0, i: 0, t: 0, held: g.held, live: LA.input.live }; g.held = true; LA.input.live = false; LA.input.clear(); document.body.dataset.show = name; ui.classList.add('on', 'wide'); put(el.s, LA.phone ? 'Tap to skip' : 'Space to skip'); el.s.style.opacity = 0; step(0);
});
const finish = () => { const r = run; if (!r) return; run = null; X.active = null; wall = null; if (r.name === 'after') R.skip = r.skip; rest(); hush(.5); C.command(41, 0); C.command(43, 0, 0); C.command(44, 0, 0, 0); A.muffle(false); delete document.body.dataset.show; ui.classList.remove('on', 'wide'); const g = LA.game; if (r.name === 'impact') { if (r.i < 2) { const [x, z, yaw] = r.o.at || [...LA.story.AT.rock, .55]; C.command(1, 8.6); C.command(2, x, z, yaw); C.command(42, yaw, .02, 1); LA.input.crouch = true; } } g.held = r.held; LA.input.live = r.live; LA.input.crouch = r.name === 'impact'; R.cut(); r.ok(); };
/** End the film early. Nothing happens in its first second. */
X.skip = () => { if (dying && dying.t > 1.2) { dying.skip = true; return; } if (run && run.all > 1 && !run.out) run.out = .001; };
addEventListener('keydown', e => { if (!e.repeat && (run || dying) && /^(Space|Enter|Escape)$/.test(e.code)) { e.preventDefault(); e.stopImmediatePropagation(); X.skip(); } }, true); addEventListener('pointerdown', () => { if (run || dying) X.skip(); }, true);
/** One frame of whatever is showing. True when it has drawn the picture itself. */
X.frame = dt => {
  if (dying) { fall(dt); return true; } if (!run) return false; const b = beats[run.list[run.i]]; run.t += dt; run.all += dt; el.s.style.opacity = run.all > 1 && run.all < 6 ? .6 : 0; if (run.out) { run.out += dt; ui.classList.remove('on'); if (run.out > .28) { finish(); return false; } }
  if (run.t >= b.D) { const film = run.list[run.i + 1] === 'film'; if (film && !lost && !ready() && (run.wait = (run.wait || 0) + dt) < 3) run.t = b.D - .001; else { const next = run.i + (film && !ready() ? 2 : 1); if (next >= run.list.length) { finish(); return false; } step(next); } } beats[run.list[run.i]].draw(run, run.t, dt); return true;
};

// ---- the ways to die. The scene itself is in rust/src/stage.rs; this sets its speed, its light and its sound.
const seg = (...k) => t => { for (let i = 0; i < k.length - 1; i++) if (t < k[i + 1][0]) return lerp(k[i][1], k[i + 1][1], smooth(k[i][0], k[i + 1][0], t)); return k[k.length - 1][1]; };   // speed of time over the scene's real seconds
const ENDS = {
  heat: { n: 7, D: 5.0, speed: seg([0, .85], [1.6, 1], [2.3, .55], [3.4, .75], [5, .95]), sound() { roar([[0, .3, 700], [1.6, .7, 1100], [2.5, 1.0, 1700], [3.4, .45, 900], [5, 0, 400]], .6, 'bandpass'); deep(58, 24, 4.6, .9, .1, .5); crackle(40, 3.2, .2); roar([[0, 0, 400], [.3, .9, 2200], [1.6, 0, 700]], .7, 'bandpass', 2.35); }, look: (t, k) => ({ heat: .9 * smooth(3.4, .4, t), bright: lerp(1, .62, smooth(3.6, 5, t)), warm: .04 }) },
  rex: { n: 0, k: 0, D: 5.0, speed: seg([0, 1], [.3, 1], [.42, .22], [.75, .75], [2.6, .95], [3.0, .5], [3.5, .8], [5, .9]), sound() { roar([[0, 0, 300], [.3, .5, 900], [.36, 1.6, 2400], [.5, 0, 300]], .8, 'bandpass'); deep(95, 32, .5, 1.8, .34); for (const s of [1.15, 1.5, 1.85, 2.2]) { roar([[0, 0, 400], [.05, .5, 900], [.2, 0, 260]], .8, 'bandpass', s); deep(70, 36, .22, .7, s); } deep(80, 30, .5, 1.4, 3.75); }, look: t => ({ hurt: .16 * smooth(.3, .5, t), bright: lerp(.92, .55, smooth(3.6, 5, t)), sat: lerp(1.2, .95, smooth(.4, 2, t)) }) },
  raptor: { n: 2, k: 6, D: 4.6, speed: seg([0, .8], [.25, .35], [.7, .7], [1.4, .95], [4.6, .85]), sound() { deep(90, 40, .3, 1.3, .35); roar([[0, 0, 500], [.04, .8, 1400], [.3, 0, 300]], .8, 'bandpass', .36); for (let i = 0; i < 9; i++) roar([[0, 0, 500], [.03, .35, 1300], [.12, 0, 400]], 1, 'bandpass', 1.1 + i * .27 + Math.random() * .1); }, look: t => ({ hurt: .18 * smooth(.3, .6, t), bright: lerp(.95, .5, smooth(2.6, 4.6, t)), sat: 1.05 }) },
  herd: { n: 1, k: 2, D: 4.4, speed: seg([0, .9], [.12, .22], [.9, .45], [1.5, .9], [4.4, .9]), sound() { deep(85, 30, .7, 1.8, .03); roar([[0, 1.2, 1400], [.3, .3, 300], [2.2, .7, 200], [4.2, 0, 90]]); for (let i = 0; i < 16; i++) deep(66, 34, .18, .5 + .4 * Math.random(), 1.2 + i * .15 + Math.random() * .05); }, look: t => ({ hurt: .18 * smooth(0, .3, t), bright: lerp(1, .55, smooth(2.6, 4.4, t)), sat: 1.1 }) },
  blast: { n: 3, D: 4.4, speed: seg([0, .8], [.15, .20], [1.0, .42], [1.8, .9], [4.4, .9]), sound() { deep(60, 22, 2.2, 2, 0); roar([[0, 2.2, 1800], [.2, 1, 500], [1.8, .4, 160], [4, 0, 80]]); roar([[0, .16, 6200], [2.6, .05, 6200], [3.4, 0, 6200]], 24, 'bandpass', .1); deep(80, 34, .35, 1.2, 1.95); }, look: t => ({ bright: 1 + 1.2 * smooth(.3, 0, t) - .45 * smooth(2.8, 4.4, t), sat: lerp(.6, 1.1, smooth(.2, 1.8, t)), blur: .5 * smooth(.5, 0, t) }) },
  tree: { n: 5, D: 3.6, speed: seg([0, .35], [.35, .6], [3.6, .9]), sound() { deep(70, 26, 1.1, 2, .22); roar([[0, .5, 2200], [.24, 1.7, 900], [1.2, .2, 300], [2.4, 0, 100]]); }, look: t => ({ hurt: .2 * smooth(.1, .4, t), bright: lerp(1, .5, smooth(1.9, 3.6, t)), sat: 1.05 }) },
}; ENDS.trike = { ...ENDS.herd, k: 1 }; ENDS.rock = ENDS.blast; ENDS.late = ENDS.heat;
const PB = [{ off: .042 }, { off: 0 }].map(b => ({ get p() { return P.scorch; }, set(u, p, T) { G.tex(p, 'tHeight', T.height); G.tex(p, 'tFar', T.far); const el = Math.max(C.out()[27], .30); G.gl.uniform4f(u.uL, 0, Math.sin(el), -Math.cos(el), b.off); } }));
/** Show how you died. The promise ends after three to five seconds; the last picture stays until the next life begins. */
X.death = cause => new Promise(ok => { const e = ENDS[cause] || ENDS.herd, by = LA.game.hitBy; words(); if (run) finish(); dying = { e, ok, t: 0, cause }; shadowT = 0; X.active = 'death'; document.body.dataset.show = 'death'; ui.classList.add('on'); ui.classList.remove('wide'); read({}); put(el.s, ''); C.command(40, e.n, e.k === 2 && [2, 3, 4, 7].includes(by) ? by : e.k || 0); R.cut(); A.muffle(true); e.sound(); });
const fall = dt => {
  const d = dying, { e } = d; d.t += dt; const { FL, feed, heard, listen } = LA.game, v = e.speed(Math.min(d.t, e.D)) * (d.t > e.D ? smooth(e.D + 2.5, e.D, d.t) * .6 + .4 : 1); const o = feed(Math.min(dt, .05) * v, FL.frozen | FL.quiet | FL.clock, null); heard(o); listen(dt, o); const gone = o[91]; if (gone > .1) shadowT += dt * v; R.ghost = gone > .985; R.burnt = shadowT ? PB : null;
  const l = { ...LOOK, dt, sat: 1.3, warm: 0, ...e.look(Math.min(d.t, e.D)) }; if (d.t > e.D) l.fade = .35 * smooth(e.D, e.D + 1.2, d.t); R.draw(o, l); if (d.ok && (d.t >= e.D || d.skip)) { const k = d.ok; d.ok = null; X.active = null; delete document.body.dataset.show; k(); }
};
/** A new life begins: put the last picture away. */
X.clear = () => { if (run) finish(); if (!dying) return; const k = dying.ok; dying = null; shadowT = 0; R.ghost = false; R.burnt = null; X.active = null; delete document.body.dataset.show; ui.classList.remove('on'); hush(.2); if (k) k(); };
/** For tests: run the film or the death on by hand, in steps of `dt`, to `t` seconds after its start. */
X.until = (t, dt = 1 / 60) => { while ((run ? run.all : dying ? dying.t : 1e9) < t - 1e-6) X.frame(dt); };
})();
