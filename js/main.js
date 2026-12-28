// Starts everything, then runs one frame after another.
(() => {
const { clamp, lerp, smooth, damp } = LA, $ = q => document.querySelector(q), C = LA.core, R = LA.render, I = LA.input, S = LA.story, U = LA.ui, A = LA.audio; const G = LA.game = { mode: 'load', held: false }; const view = $('#view'); let ears = { wood: 0, river: 99, fire: 0 };

// ---- the look of the picture, and what the world is told each frame
const look = { dt: .016, hurt: 0, fade: 0, blur: 0, bright: 1 }; const FL = { run: 1, crouch: 2, jump: 4, zoom: 8, frozen: 16, clock: 32, title: 64, quiet: 128, camera: 256, busy: 512 };
const feed = (dt, flags, cam, l = [0, 0], m = [0, 0]) => { const i = C.input(), z = innerWidth / innerHeight; i.fill(0); i[0] = dt; i[1] = m[0]; i[2] = m[1]; i[3] = l[0]; i[4] = l[1]; i[5] = flags; i[7] = z; i[8] = lerp(z < 1 ? Math.min(100, U.opt.fov * 1.25) : U.opt.fov, 39, scope) * Math.PI / 180; i[9] = R.q.detail; i[10] = R.q.reach; i[11] = U.opt.calm ? .8 : 0; if (S.step === 6) { i[13] = S.AT.gate[0]; i[14] = S.AT.gate[1]; i[15] = 1; i[12] = S.late ? S.open : 0; } if (cam) for (let k = 0; k < 7; k++) i[16 + k] = cam[k]; C.frame(); return C.out().slice(); };   // a copy: keeping a safe point can make the memory grow, and that empties every older view of it
let scope = 0; // 0 to 1: how far the field scope is up. The camera itself takes another 26 degrees off, see player.rs
let hush = 0; const heard = o => { try { sounds(o); } catch (e) { if (hush++ < 3) console.warn('A sound was skipped', e); } }; // a bad sound must never stop the game
const sounds = o => { A.falling(C.heard(o[57])); // everything that happened this frame and makes a sound or a mark
  const n = o[39]; if (!n) return; const e = C.events(n).slice(); for (let k = 0; k < n * 8; k += 8) { const [t, x, y, z, a, b, c] = e.subarray(k, k + 7); if (!Number.isFinite(x + y + z + a + b)) continue;
    if (G.mode === 'play' && (t === 3 || t === 30 || t === 31)) S.hear(t, x, y, z, a, b, c);
    if (t === 1) A.foot(x, y, z, clamp(a / 26, .05, 1.6) * (1 + .3 * b), false, c); else if (t === 2) A.call(a, b, x, y, z); else if (t === 3) { if (G.mode !== 'play') continue; A.ui('hit'); G.hitBy = b; if (navigator.vibrate) try { navigator.vibrate(60); } catch { } } else if (t === 4) A.treeFall(x, y, z, a); else if (t === 5) { A.crater(x, y, z, a); } else if (t === 70) A.ping(x, y, z, a, c); else if (t === 71) A.tumble(x, y, z, a, b); else if (t === 72) A.pressure(x, y, z, a); else if (t === 7) A.treeCrack(x, y, z); else if (t === 6) A.whoosh(x, y, z); else if (t === 9 && G.mode === 'play') A.step(a, .35 + .65 * b); }
};
let slow = 0; const listen = (dt, o) => {
  if ((slow -= dt) < 0) { slow = .35; const K = C.ctrl(), x = o[0], z = o[2], a = clamp((x + 768) / .75 | 0, 0, 2047) + 2048 * clamp((z + 768) / .75 | 0, 0, 2047); ears.wood = K[a * 4 + 2] / 255; ears.river = 99; for (let r = 4; r < 80 && ears.river > 90; r += 9) for (let q = 0; q < 10; q++) if (C.h(x + Math.cos(q * .628) * r, z + Math.sin(q * .628) * r) < 9.8) { ears.river = r; break; } let f = 0; const n = o[43], L = n ? C.lights(n) : null; for (let i = 0; i < n; i++) if (L[i * 4 + 3] > 0) f += 1 / (1 + Math.hypot(L[i * 4] - x, L[i * 4 + 2] - z) * .09); ears.fire = Math.min(1, f); }
  A.hum(G.mode === 'play' ? (S.hum || 0) * clamp(1 - Math.hypot(o[0] - S.AT.gate[0], o[2] - S.AT.gate[1]) / 48, 0, 1) ** 2 : 0);
  const T = o[17], c = R.cam, fall = G.mode === 'play' || G.mode === 'title' ? o[33] : 0; A.update(dt, { eye: c.p, fwd: c.f, wood: ears.wood, river: ears.river, fire: ears.fire, title: G.mode !== 'play', after: T > 0, ending: S.over === 'home', dusk: S.got.length > 1 || S.phase !== 'hunt', gale: T > 0 ? .5 * smooth(0, 6, T) * smooth(80, 20, T) + .5 * smooth(150, 280, T) : 0, rumble: 1.5 * o[45] + .5 * fall + (T > 0 && T < 12 ? .5 * smooth(0, 3, T) * smooth(12, 6, T) : 0), danger: G.mode === 'play' ? clamp(Math.max(o[35] > .3 ? o[35] : 0, o[36] ? .6 : 0, T > -60 && T < 60 && S.phase !== 'hunt' ? .5 : 0, 1 - o[12] / 60), 0, 1) : 0, breath: o[14], speed: o[11] });
};

// ---- keeping it smooth: count late frames, and draw a little smaller or larger to suit. The picture is rebuilt at full
// size from several frames either way. On a 120 Hz screen it runs at 120 only when there is time to spare, else at a steady 60.
const pace = { hz: 60, step: 1, n: 0, late: 0, calm: 0, sum: 0, hold: 0, skip: 0, trial: null };
/** Drawing smaller only helps when the pictures themselves are the slow part, so try it once, keep it if the game really got faster, and otherwise go back to the sharp picture. */
const judge = ms => {
  const p = pace, want = 1000 / p.hz * p.step; p.n++; p.sum += ms; if (ms > want * 1.45) p.late++; p.hold -= ms; if (p.n < 45) return; const late = p.late / p.n, fps = 1000 * p.n / p.sum; p.n = p.late = p.sum = 0; U.fps(Math.round(fps), R.scale, R.sizes()); if (document.hidden || G.auto === false) return; const q = R.q;
  if (p.skip) { p.skip = 0; return; }
  if (p.trial) { const t = p.trial; p.trial = null; if (fps < t.fps * 1.1) { R.scale = t.scale; p.hold = 240000; p.skip = 1; p.calm = 0; return; } }
  if (late > .10) {
    p.calm = 0; if (p.hz > 90 && p.step === 1) { p.step = 2; return; } if (p.hold > 0 || R.scale < q.min + .02) return;
    p.trial = { scale: R.scale, fps }; R.scale = Math.max(q.min, R.scale - .12); p.skip = 1;
  } else if (late < .025) { if (++p.calm >= 5) { R.scale = Math.min(q.max, R.scale + .04); p.calm = 0; } } else p.calm = 0;
};
/** After a short timing during loading: what this graphics card can do, before the first frame is shown. */
const settle = () => { const c = G.cost, o = U.opt; if (!o.chosen && c > 30 && o.quality !== 'low') { o.quality = c > 60 ? 'low' : 'medium'; R.setQuality(o.quality); R.scale = R.q.min + .1; } else R.scale = clamp(.74 * Math.min(1, Math.sqrt(12.5 / c)), R.q.min, R.q.max); pace.step = pace.hz > 90 && c > 6.2 ? 2 : 1; };
G.pace = pace; Object.assign(G, { feed, FL, heard, listen });
/** For tests and staged scenes: move the world on by hand and draw it from any camera [x, y, z, yaw, pitch, roll, fov]. Pause the game first. */
G.studio = (cam, dt = 1 / 60, n = 1, o2 = {}) => { let o; for (let k = 0; k < n; k++) { o = feed(dt, FL.title | FL.quiet | FL.camera | (o2.clock ? FL.clock : 0), typeof cam === 'function' ? cam(k) : cam); R.draw(o, { ...look, fade: 0, hurt: 0, blur: 0, bright: 1, dt, ...o2 }); } return o; };

// ---- the title: slow shots of the valley while the menu is up
const SHOTS = [
  { at: [-26, 0, 404], to: [-44, 0, 364], up: 2.6, aim: 6.5, fov: .84, drift: [.42, .05, -.10] }, { at: [27, 0, 186], to: [48, 0, 208], up: 1.6, aim: 2.0, fov: .74, drift: [-.35, .02, .10] }, { at: [-97, 0, -187.5], to: [-106, 0, -193], up: 1.5, aim: 2.6, fov: .86, drift: [.22, .02, .12] }, { at: [-30, 0, 206], to: [-62, 0, 236], up: 2.4, aim: 2.6, fov: .72, drift: [.1, .02, -.42] },
]; let shot = 0, shotT = 0;
/** The wardrobe: you on the camp's hill in the low sun, turning slowly. */
let turnT = 0, MIRA = .55; const mirror = dt => { turnT += dt; const x = -30, z = 426, y = C.h(x, z), a = MIRA; C.command(2, x, z, a + Math.sin(turnT * .5) * .75); const wide = innerWidth > 900, d = wide ? 3.9 : 4.6, cx = x - Math.sin(a) * d, cz = z - Math.cos(a) * d; look.fade = 0; return [cx, Math.max(y + 1.25, C.h(cx, cz) + .5), cz, a + Math.PI + (wide ? .30 : 0), wide ? -.03 : -.16, 0, .72]; };
const film = dt => { if (G.dressing) return mirror(dt); shotT += dt; const L = 13; if (shotT > L) { shotT = 0; shot = (shot + 1) % SHOTS.length; R.cut(); } const s = SHOTS[shot], x = s.at[0] + s.drift[0] * shotT, z = s.at[2] + s.drift[2] * shotT, y = C.h(x, z) + s.up + s.drift[1] * shotT, dx = s.to[0] - x, dz = s.to[2] - z, dy = C.h(s.to[0], s.to[2]) + s.aim - y, wide = innerWidth > 900 ? .17 : 0; look.fade = Math.max(smooth(.7, 0, shotT), smooth(L - .7, L, shotT)); return [x, y, z, Math.atan2(-dx, -dz) + wide, Math.atan2(dy, Math.hypot(dx, dz)), 0, s.fov]; };
let endT = 0; const farewell = dt => { endT += dt; const a = -.35 + endT * .012; look.fade = 0; return [26 - endT * .05, C.h(26, -486) + 9 + endT * .02, -470, a * .5, .06, 0, .95]; };

// ---- one frame
let last = 0, sdt = 1 / 60; const loop = t => {
  requestAnimationFrame(loop); if (G.mode === 'load' || G.mode === 'pause' || G.dead) { last = t; return; } const gap = 1000 / pace.hz; if (pace.step === 2 && t - last < gap * 1.5 || G.mode === 'title' && !document.hasFocus() && t - last < 24) return; const ms = t - last; last = t; if (ms <= 0) return; if (ms < 400) judge(ms); const raw = Math.min(ms / 1000, .15); sdt = Math.abs(raw - sdt) < .006 ? lerp(sdt, raw, .2) : raw; const n = Math.ceil(sdt / .05), dt = sdt / n; let o;
  try {
    if (LA.show && LA.show.frame(sdt)) return;
    for (let k = 0; k < n; k++) {
      if (G.mode === 'title') o = feed(dt, FL.title | FL.quiet | FL.camera | (G.dressing ? FL.zoom : 0), film(dt)), heard(o); else if (G.mode === 'home') o = feed(dt, FL.title | FL.quiet | FL.camera | FL.clock, farewell(dt)), heard(o);
      else { const show = LA.show.active, live = G.mode === 'play' && !G.held && !show, freeze = !live, l = I.read(dt), want = live && I.zoom && !S.aiming ? 1 : 0; scope = damp(scope, want, want ? 9 : 14, dt); if (scope < .004) scope = 0; S.scopeK = scope; S.scoping = scope > .6; const z = lerp(1, .20, scope); look.fade = 0; o = feed(dt, freeze ? FL.frozen | FL.quiet | (G.mode === 'lost' || show ? FL.clock : 0) : FL.clock | (I.sprint ? FL.run : 0) | (I.crouch ? FL.crouch : 0) | (I.jump ? FL.jump : 0) | (I.zoom ? FL.zoom : 0) | (S.near && !S.near.info && !S.scoping && I.use ? FL.busy : 0), null, live ? [l[0] * z, l[1] * z] : [0, 0], live ? I.move : [0, 0]); heard(o); if (live) { S.tick(dt, o, I.use); if (o[16] < .5 && !S.over) S.fail(S.WHO[G.hitBy] || 'herd'); } }
    }
    look.dt = sdt; look.hurt = G.mode === 'lost' ? .55 : 0; look.heat = G.mode === 'play' ? .85 * smooth(.08, .9, o[88]) : 0; look.blur = o[26] > .5 && o[17] < 14 ? .25 : 0; const T = o[17]; look.bright = 1 + (T > 0 && T < 3 ? 1.2 * smooth(0, .4, T) * smooth(3, .6, T) : 0); if (scope > .5) o[54] = 1; R.draw(o, look); document.body.classList.toggle('film', !!LA.show.active); if (G.mode === 'play') U.tick(sdt, o); try { listen(sdt, o); } catch (e) { if (hush++ < 3) console.warn('A sound was skipped', e); }
  } catch (e) { G.dead = true; stop(e); }
};

// ---- changing what is going on
const into = m => { G.mode = m; scope = S.scopeK = 0; S.scoping = S.aiming = false; I.live = m === 'play'; document.body.dataset.mode = m; U.mode(m); if (m !== 'play') I.clear(); };
const play = () => { U.close(); into('play'); I.look = [0, 0]; I.crouch = false; last = performance.now(); A.start(); A.sleep(false); A.muffle(false); I.lock(); view.focus({ preventScroll: true }); };
const title = () => { I.unlock(); if (LA.show) LA.show.clear(); C.command(52); C.command(6); C.command(1, -1170); C.command(50, 1); R.reland(); S.run++; S.fresh(); S.over = null; S.dress(); R.portal.on = 0; shot = 0; shotT = 0; R.cut(); U.close(); U.menu(G); U.hush(); into('title'); };
G.begin = async (k, cp, back) => { if (G.dead) { location.reload(); return; } U.fade(true); await new Promise(r => setTimeout(r, 420)); S.timers.length = 0; if (LA.show) LA.show.clear(); S.begin(k, cp, back); if (!cp) U.fresh(); play(); G.held = false; setTimeout(() => U.fade(false), 180); };
G.start = () => { A.start(); S.deaths = 0; U.brief(() => G.begin(0)); }; G.cont = () => { A.start(); const s = S.saved(); if (!s) { G.start(); return; } S.deaths = s.deaths || 0; S.cp = s; G.begin(s.phase, s, true); }; G.impact = () => { A.start(); S.deaths = 0; G.begin(4); }; G.again = () => { S.deaths = 0; G.begin(0); };
G.retry = () => S.cp ? G.begin(S.cp.phase, S.cp) : G.begin(0); G.quit = () => G.dead ? location.reload() : title(); G.resume = () => { play(); }; G.pause = () => { if (G.dead || G.mode !== 'play' || G.held || S.over) return; into('pause'); I.unlock(); A.sleep(true); U.pause(G); };
/** You died: a short film of how, then the way back. */
G.lost = async why => { G.mode = 'lost'; I.live = false; U.map(false); A.muffle(true); try { await LA.show.death(why); } catch (e) { console.warn('The film was skipped', e); } if (G.mode !== 'lost') return; I.unlock(); into('lost'); U.lost(why, G); };
G.home = async () => { A.ui('best'); U.fade(true); I.live = false; G.held = true; const rest = ms => new Promise(r => setTimeout(r, ms)), facts = Array.from(C.out().slice(60, 77)); await rest(1300); I.unlock(); U.hush(); document.querySelector('#hud').hidden = true; setTimeout(() => U.fade(false), 120); try { await LA.show.play('after'); } catch (e) { console.warn('The film was skipped', e); } U.fade(true); await rest(420); endT = 0; R.portal.on = 1; into('home'); G.held = false; A.muffle(false); R.cut(); U.home(G, facts); U.fade(false); };
G.dress = () => { G.dressing = true; turnT = 0; look.fade = 0; R.cut(); U.dress(G, () => { G.dressing = false; shotT = 0; R.cut(); U.close(); U.mode('title'); }); };
/** Change clothes. While paused the picture stands still, so a few frames are drawn by hand. */
G.suit = async id => { const h = await LA.assets.suit(id); C.wear(h.rest, h.turn); R.hero = h; U.opt.suit = id; U.apply(true); if (G.mode === 'pause') { let o; for (let k = 0; k < 10; k++) o = feed(.0005, FL.frozen | FL.quiet), R.draw(o, { ...look, dt: .001 }); } };
G.quality = q => { R.setQuality(q); R.scale = clamp(.7, R.q.min, R.q.max); pace.calm = pace.hold = pace.skip = 0; pace.trial = null; if (G.mode === 'pause') { const o = C.out(); R.draw(o, { ...look, dt: .001 }); } };
I.on.pause = () => { if (G.mode === 'play') G.pause(); else if (G.mode === 'pause' && $('#sheet button.main')) $('#sheet button.main').click(); }; I.on.unlocked = () => { if (G.mode === 'play') G.pause(); }; I.on.crouch = () => { if (I.live) { I.crouch = !I.crouch; } }; I.on.map = () => { if (I.live && !G.held) U.map(); }; I.on.help = () => { if (I.live && !G.held) S.help(); }; I.on.nolock = () => U.say(['Hold the left mouse button and drag to look around, or use the arrow keys.']);
/** Hold F to see where the flare will land, let go to throw it. */
I.on.flare = () => { if (!I.live || G.held || LA.show.active) return; if (S.flares < 1 || S.phase !== 'hunt' || C.out()[53] < 6) { A.ui('empty'); return; } S.aiming = true; }; I.on.throw = () => { if (!S.aiming) return; S.aiming = false; if (!I.live || G.held) return; S.flares--; C.command(3); A.ui('flare'); }; I.on.calm = () => { S.aiming = false; };
document.addEventListener('visibilitychange', () => { if (document.hidden && G.mode === 'play') G.pause(); }); addEventListener('resize', () => { if (G.mode === 'pause') requestAnimationFrame(() => R.draw(C.out(), { ...look, dt: .001 })); });

// ---- loading
const bar = $('#bar'), note = $('#note'), stop = e => {
  console.error(e && e.stack ? e.message + '\n' + e.stack : e); I.unlock && I.unlock(); G.dead = true; const won = G.mode === 'home', lost = /stopped responding/.test(e.message); document.body.dataset.mode = 'broken'; I.live = false; if (won) return;
  U.close(); U.fade(false); $('#hud').hidden = true; $('#title').hidden = false; $('#menu').hidden = true; $('#load').hidden = false; bar.parentNode.hidden = true; note.textContent = /context|WebGL/i.test(e.message) ? 'Your browser could not start 3D graphics. Turn on hardware acceleration, or try another browser.' : lost ? 'The graphics card stopped responding. Reload to carry on from your last step.' : 'Something went wrong: ' + e.message + '. Reload to try again.';
  if (!$('#load button')) $('#load').append(U.E('button', { type: 'button', cls: 'main', onclick: () => location.reload() }, 'Reload'));
};
view.addEventListener('webglcontextlost', e => { e.preventDefault(); G.dead = true; stop(new Error('the graphics card stopped responding')); });
/** Draw every kind of scene once behind the loading bar, so nothing has to be prepared in the middle of play. */
const warm = async step => {
  const h = (x, z, u) => C.h(x, z) + u, at = (x, z, u, yaw, p = 0) => [x, h(x, z, u), z, yaw, p, 0, 1.1]; C.command(5); const L = [[-1170, at(-30, 426, 1.7, .3)], [-1170, at(48, 190, 1.7, 3.1)], [-1170, at(-62, 210, 2, 3)], [-1170, at(-97, -186, 1.6, .7)], [-1170, at(-60, -130, 1.7, 0)], [-1170, at(0, 40, 2, .4)], [-1170, at(180, -300, 1.7, 0)], [-60, at(10, -490, 1.7, -.5)], [6, at(10, -490, 1.7, 0, .1)], [40, at(10, -490, 1.7, 0, .1)], [290, at(10, -490, 1.7, 0, .2)], [300, at(10, -490, 1.7, 3.1)]];
  for (let k = 0; k < L.length; k++) { const [T, cam] = L[k]; C.command(1, T); if (k === 8) { C.command(7, 40, -540, 1.2); C.command(9, -40, -560, 30); } if (k === 10) R.portal.on = 1; const m = k > 8 ? 5 : 2; for (let j = 0; j < m; j++) { const o = feed(.05, FL.quiet | FL.camera | (T > 0 ? FL.clock : 0), cam); R.draw(o, { ...look, dt: .05 }); } LA.gl.gl.readPixels(0, 0, 1, 1, LA.gl.gl.RGBA, LA.gl.gl.UNSIGNED_BYTE, new Uint8Array(4)); step((k + 1) / L.length); await new Promise(r => requestAnimationFrame(r)); }
  const px = new Uint8Array(4), gl = LA.gl.gl; G.cost = 99; for (let k = 0; k < 9; k++) { const o = feed(.016, FL.quiet | FL.camera, L[4][1]), t = performance.now(); R.draw(o, { ...look, dt: .016 }); gl.readPixels(0, 0, 1, 1, gl.RGBA, gl.UNSIGNED_BYTE, px); if (k > 2) G.cost = Math.min(G.cost, performance.now() - t); }
  if (LA.show) LA.show.warm();
  R.portal.on = 0; C.command(6); C.command(1, -1170); R.reland(); R.cut();
};
const refresh = () => new Promise(ok => { const a = []; let p = 0; const f = t => { if (p) a.push(t - p); p = t; if (a.length < 24) requestAnimationFrame(f); else { a.sort((x, y) => x - y); const m = a[a.length >> 1]; ok(m < 5 ? 165 : m < 7.6 ? 144 : m < 9.6 ? 120 : m < 12 ? 100 : m < 14.6 ? 75 : 60); } }; requestAnimationFrame(f); });
(async () => {
  try {
    I.start(view); U.apply(); LA.gl.start(view); R.start(view, U.opt.quality); const NAMES = { a_: 'Waking the animals', t_: 'Growing the forest', gr: 'Laying the ground', sk: 'Lighting the sky' }; const set = (v, t) => { bar.style.transform = `scaleX(${v.toFixed(3)})`; if (t) note.textContent = t; };
    LA.assets.files.push('h_' + U.opt.suit); set(.01, 'Loading the valley'); await Promise.all([C.start(), LA.assets.load(R.q.tex, (v, n) => set(v * .88, NAMES[n.slice(0, 2)] || 'Loading the valley'))]); set(.9, 'Preparing the first frames'); await new Promise(r => setTimeout(r, 30)); R.setup(); { const h = LA.assets.heroes[U.opt.suit]; C.wear(h.rest, h.turn); R.hero = h; } C.command(10, R.q.parts); S.build(); U.makeMap(); R.scale = clamp(.7, R.q.min, R.q.max); await warm(v => set(.9 + .1 * v)); pace.hz = await refresh(); settle(); $('#load').hidden = true; title(); requestAnimationFrame(loop); G.ready = true;
  } catch (e) { stop(e); G.failed = e.message; }
})();
})();
