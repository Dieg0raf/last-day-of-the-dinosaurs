// The story. First you look for power cells, in any order you like. Then you plug them in, choose your own shelter, watch
// it land, and live through what follows. The goal is always on the screen; how to reach it is yours to work out.
(() => {
const { clamp, smooth, lerp } = LA, C = LA.core, A = LA.audio, R = LA.render, X = LA.sites, ORDER = X.ORDER; const NEED = 3, START = -1170, WAIT = -100, OPEN = 302;
const S = LA.story = { phase: 'hunt', T: START, flares: 4, deaths: 0, open: 1e9, reset: 0, sites: {}, got: [], extra: [], cross: [], route: [], near: null, hold: 0, run: 0, NEED };
const AT = S.AT = { camp: [-30, 426], gate: [10, -500], desk: [15.4, -494], mast: [-140, -503], rock: [12, -507.6], watch: [0, -508.4] };   // the last two are for the film of the impact
/** The old step numbers, 0 to 6, still tell other files roughly how far along things are. */
Object.defineProperties(S, { cells: { get: () => S.got.length }, step: { get: () => ({ hunt: Math.min(3, S.got.length), wait: 4, film: 4, heat: 5, rocks: 6 })[S.phase] } });
const cmd = (...a) => C.command(...a), say = (...l) => LA.ui.say(l), far = (x, z, p) => Math.hypot(x - p[0], z - p[1]);
const clock = t => { t = Math.max(0, Math.ceil(t)); return (t / 60 | 0) + ':' + String(t % 60).padStart(2, '0'); }; S.clock = clock;
/** Say something once, or drop everything else and say it now. */
const once = S.once = (id, ...l) => { if (!S.told.has(id)) { S.told.add(id); say(...l); } }; S.tell = (...l) => { LA.ui.drop(); say(...l); }; const urgent = (id, ...l) => { if (!S.told.has(id)) { S.told.add(id); S.tell(...l); } };
const ROCKS = [[12, -514], [-24, -515], [-55, -513], [-86, -515], [-114, -513], [-142, -516]], nearest = (a, o) => a.sort((p, q) => far(o[8], o[10], p) - far(o[8], o[10], q))[0];
const WAY = ['north', 'north-west', 'west', 'south-west', 'south', 'south-east', 'east', 'north-east'], way = S.way = (dx, dz) => WAY[Math.round(Math.atan2(-dx, -dz) / (Math.PI / 4) + 8) % 8], NUM = ['none', 'one', 'two', 'three', 'four', 'five'];

// ---- the ring and the far mast. Everything else that stands about is put down by places.js
const P = {}; const put = (id, kind, x, z, yaw = 0, s = 1, o = {}) => { P[id] = { kind, m: R.matrix(x, C.h(x, z) + (o.up || 0), z, yaw, s, o.lean || 0, 0), r: o.r || 1.2, glow: o.glow, hide: false }; R.props.push(P[id]); return P[id]; };
S.build = () => {
  R.props.length = 0; const [gx, gz] = AT.gate; put('gate', 'gate', gx, gz, 0, 1, { r: 5, glow: [.30, .70, 1, 0] }); R.portal = { at: [gx, C.h(gx, gz) + 2.36, gz, 1.78], on: 0 }; put('mast', 'mast', ...AT.mast, 0, 1, { r: 9, glow: [1, .16, .06, 0] });
  X.start(S); clean(); LA.places.build(); AT.desk = LA.places.list.gate.desk; if (LA.assets.props.chuteflat) put('cloth', 'chuteflat', ...X.CLOTH, .4, 1.5, { r: 9, lean: .30, up: .1 });   // the raft's parachute, on the bank where you can see it from the bluff
 
};
S.dress = () => { X.dress(); let n = S.phase !== 'hunt' ? 3 : 0; if (S.plugging) for (let i = 0; i < 3; i++) if (S.plugging > i / 3 + .15) n = Math.max(n, i + 1); if (LA.places.list.gate.state !== n) LA.places.set('gate', n); cmd(51, S.phase === 'hunt' ? S.got.length : 0); cmd(53, S.extra.includes('shield') ? .5 : 1); };

// ---- where you are up to, and keeping it
const clean = () => { S.sites = Object.fromEntries(ORDER.map(id => [id, {}])); S.got = []; S.extra = []; S.cross = []; S.route = []; S.spare = 0; }, copy = o => JSON.parse(JSON.stringify(o)), KEY = 'last-afternoon-v3';
S.fresh = () => { S.phase = 'hunt'; S.plugging = 0; clean(); };
const state = () => copy({ phase: S.phase, T: S.T, flares: S.flares, sites: S.sites, got: S.got, extra: S.extra, cross: S.cross, route: S.route, open: S.open, reset: S.reset, late: S.late, spare: S.spare, deaths: S.deaths });
const save = () => { try { localStorage.setItem(KEY, JSON.stringify({ v: 3, ...S.cp })); } catch { } };
/** The last game, if there is one worth going on with. A save from an older version is simply not used. */
S.saved = () => { try { const q = JSON.parse(localStorage.getItem(KEY)); return q && q.v === 3 && q.phase in { hunt: 1, wait: 1, heat: 1, rocks: 1 } && ORDER.every(id => q.sites[id]) && Number.isFinite(q.x + q.z + q.T) && (q.phase !== 'hunt' || q.T > START + 5 || ORDER.some(id => q.sites[id].seen)) ? q : null; } catch { return null; } };
/** What you have won so far, for the costumes. */
S.won = () => { try { const w = JSON.parse(localStorage.getItem('last-afternoon-won')) || {}, old = JSON.parse(localStorage.getItem('last-afternoon-v1')) || {}; return { runs: w.runs || (old.done ? 1 : 0), most: w.most || 0, sites: w.sites || [] }; } catch { return { runs: 0, most: 0, sites: [] }; } };
/** A safe point: if something kills you, you come back here. */
S.mark = (x, z, yaw) => { const o = C.out(); S.cp = { ...state(), x: x ?? o[8], z: z ?? o[10], yaw: yaw ?? o[18] }; cmd(5); save(); };
/** Keep what you have just won, but still come back to the last safe place. */
const keep = S.keep = () => { if (S.cp) { S.cp = { ...state(), x: S.cp.x, z: S.cp.z, yaw: S.cp.yaw }; cmd(5); save(); } };
/** Something got better, so the hints can wait. */
S.moved = () => { S.idle = 0; S.slow = 0; S.hint = null; S.beam = null; };

const FROM = { hunt: [...AT.camp, .16, START], wait: [10, -492, -.72, WAIT], heat: [12, -507.6, .9, 13], rocks: [-136, -500, -1.5, 100] };
/** Begin: a new game, a saved one, or trying again. `k` may be a phase or one of the old step numbers; `back` means you left and came back later. */
S.begin = (k, cp, back) => {
  if (!cp || back) cmd(52); cmd(6); S.run++; const ph = cp ? cp.phase : typeof k === 'string' ? k : ['hunt', 'hunt', 'hunt', 'hunt', 'wait', 'heat', 'rocks'][k] || 'hunt'; const f = FROM[ph]; clean();
  if (cp) { const q = copy(cp); for (const n of ['sites', 'got', 'extra', 'cross', 'route', 'spare']) S[n] = q[n]; S.deaths = Math.max(S.deaths, q.deaths || 0); } else if (ph !== 'hunt' || k > 0) { S.got = ORDER.slice(0, 3); for (const id of S.got) S.sites[id] = { seen: true, found: true, open: true, took: true, how: '' }; if (ph !== 'hunt') S.extra = ['shield']; }
  const c = cp || { x: f[0], z: f[1], yaw: f[2], T: f[3], flares: 4, open: ph === 'rocks' ? OPEN : 1e9, reset: 0 }; S.phase = ph; S.T = c.T; S.flares = Math.max(ph === 'hunt' && S.T > START + 5 ? 2 : 0, c.flares); S.open = c.open; S.reset = c.reset; S.late = !!c.late; if (ph === 'hunt' && cp && S.over === 'late') S.T = Math.min(c.T, -(200 + 130 * Math.max(0, NEED - S.got.length)));
  S.over = null; S.plugging = 0; S.told = new Set(); S.hold = 0; S.near = null; S.free = false; S.busy = false; S.hum = 0; S.shade = 1; S.flareAt = null; S.sight = null; S.here = null; S.warned = 0; S.moved(); S.anchor = [c.x, c.z]; if (S.route.length) S.route.push([c.x, c.z, 1]);
  cmd(1, S.T); if (ph === 'wait' || ph === 'heat') cmd(4); cmd(2, c.x, c.z, c.yaw); if ((!cp || back) && (ph === 'heat' || ph === 'rocks')) cmd(12, S.T, 0); cmd(50, ph === 'hunt' ? 1 : 0); S.dress(); X.arm(); R.reland(); R.cut(); LA.ui.hush();
  if (!cp) S.mark(c.x, c.z, c.yaw); if (cp && back) say('There you are. I lost you for a moment.', ph === 'hunt' ? S.got.length ? `You have ${NUM[S.got.length]} of the cells. Your map is as you left it.` : 'Your map is as you left it.' : ph === 'wait' ? 'Find shade, before the light comes from the north.' : ph === 'heat' ? 'Shadow to shadow. The red light is in the west.' : 'The gate has power. Come home.'); else if (cp && ph !== 'wait') say(ph === 'heat' ? 'Shadow to shadow. The heat gets weaker every second.' : ph === 'rocks' ? S.late ? 'Look up, and keep moving.' : 'Back to the gate.' : 'Still here. Try it another way.'); else HELLO[ph]();
};
const HELLO = {
  hunt() { say('Can you hear me? The gate home is dead. It needs three power cells.', 'I dropped five into the valley, and none of them landed well. Any three will do.', LA.phone ? 'You are high up. Look for things that do not belong here, and mark them on your map.' : 'You are high up. Hold the right mouse button and look for things that do not belong here.'); },
  wait() { S.hum = .35; say('Look to the north-east. That pale dot is the asteroid. It lands far beyond the northern horizon.', 'It is the light that kills. What it cannot see, it cannot burn. Find shade, and not from the sun: from the north.'); },
  heat() { A.ui('trip'); S.hum = 0; say('The flash tripped the breaker of the gate. The mast with the red light, at the west end of the rocks: reset it there.', 'Go from shadow to shadow. The heat is fading, so waiting makes every dash safer.'); },
  rocks() { say('Power is back. Come home to the gate.'); },
};
const enter = ph => { S.phase = ph; S.hold = 0; S.near = null; S.told = new Set(); S.busy = false; S.moved(); S.dress(); LA.ui.flash(); };

// ---- cells
S.gotCell = id => {
  S.got.push(id); const n = S.got.length; if (X[id].bonus) S.flares += X[id].bonus; A.ui('plug'); S.dress(); LA.ui.flash(); keep();
  S.tell(...[['That is one. It hums, so they will notice you sooner now.'], ['Two. One more will do it.'], ['Three. That is enough. The gate is north, on the stone terrace.', -S.T > 330 ? 'There is time for a fourth, if you dare. The gate would have power to spare.' : 'Go now. Do not be greedy.'], ['Four. Now the gate can do more than open.'], ['All five. I did not think that could be done.']][n - 1]); if (X[id].bonus) say('And two flares in the box. Good.');
};
S.pause = s => new Promise(r => S.timers.push([s, r])); S.timers = [];   // seconds of play, not of the wall clock: a paused game waits too
const GIFT = S.GIFT = { soon: ['Open sooner', 'The gate opens 45 seconds earlier.'], shield: ['Heat shield', 'The flash burns you half as fast.'], warn: ['Rock warning', 'Circles show where rocks will land.'] };
const plug = async () => {
  const run = S.run, n = S.got.length; S.busy = true; S.plugging = 1; S.dress(); A.ui('plug'); S.spare = -S.T; S.hum = .35; LA.ui.hush(); if (n < 5) S.extra = await LA.ui.choose(n - 2, GIFT); else S.extra = Object.keys(GIFT); if (S.run !== run || S.over) return;
  A.ui('best'); if (n === 5) say('All five. Everything is on.'); say('It is charging. But it cannot open until minutes after the impact. You have to live through that first.'); await S.pause(8.5); if (S.run !== run || S.over) return;
  const left = WAIT - S.T, m = Math.round(left / 60), go = () => { cmd(4); cmd(2, ...FROM.wait.slice(0, 3)); S.T = WAIT; cmd(1, WAIT); R.cut(); LA.ui.hush(); }; if (left > 15) { await LA.ui.curtain(m > 1 ? `${m} minutes later` : 'A little later', go); if (S.run !== run) return; } cmd(50, 0); enter('wait'); S.mark(); HELLO.wait();
};
const breaker = () => { S.reset = S.T; S.open = Math.max(OPEN, S.T + 62) - (S.extra.includes('soon') ? 45 : 0); A.ui('plug'); S.hum = .5; enter('rocks'); S.mark(); HELLO.rocks(); };
/** The hit itself is a film; you are back in control in the heat that follows. */
const hit = async () => { const run = S.run; S.phase = 'film'; S.busy = true; S.near = null; LA.ui.hush(); const a = C.out(), at = [a[8], a[10], .55]; try { await LA.show.play('impact', { at }); } catch (e) { console.warn('The film was skipped', e); } if (S.run !== run) return; const o = C.out(), lit = shaded(o) < .9; S.T = o[17]; if (S.T < 8) cmd(1, S.T = 9); enter('heat'); { const p = lit ? nearest(ROCKS.map(r => [r[0], r[1] + 6.4]), o) : null; p ? S.mark(p[0], p[1], .9) : S.mark(); } HELLO.heat(); if (lit) urgent('lit', 'You are in the light. Get behind something, now.'); };
S.fail = why => { if (S.over) return; S.over = why; S.deaths++; if (S.cp) { S.cp.deaths = S.deaths; save(); } LA.game.lost(why); };

// ---- things that happen in the world: 3 you are hurt, 30 something broke, 31 an animal has smelled you
const WHO = { 0: 'rex', 1: 'trike', 2: 'herd', 3: 'herd', 4: 'herd', 6: 'raptor', 7: 'herd', 20: 'blast', 21: 'heat', 22: 'tree' }; S.WHO = WHO;
S.hear = (t, x, y, z, a, b, c) => { if (S.over) return; if (t === 3) { S.hold = 0; S.hurtAt = S.T; } if (S.phase !== 'hunt') return; for (const id of ORDER) if (X[id].hear && !S.sites[id].took && (t === 30 ? !S.sites[id].open : S.here === id)) X[id].hear(S.sites[id], t, a, b, c); };

// ---- the scope: hold a sign in the middle for a moment and you may mark it
const sight = (o, dt) => {
  if (!S.scoping) { S.sight = null; return; } const cp = Math.cos(o[4]), f = [-Math.sin(o[3]) * cp, Math.sin(o[4]), -Math.cos(o[3]) * cp], e = [o[0], o[1], o[2]]; let best = null; for (const id of ORDER) { const q = S.sites[id]; if (q.seen || q.took) continue; const s = X.sign(id), d = [s[0] - e[0], s[1] - e[1], s[2] - e[2]], l = Math.hypot(...d); if (l < 30) continue; const a = Math.acos(clamp((d[0] * f[0] + d[1] * f[1] + d[2] * f[2]) / l, -1, 1)); if (a < .024 + 2 / l && (!best || a < best[1])) best = [id, a, s]; }
  if (best && !X.clear(e, best[2])) best = null; if (best) { if (S.sight && S.sight.id === best[0]) S.sight.t += dt; else S.sight = { id: best[0], t: 0 }; S.sight.at = best[2]; } else S.sight = null;
};
/** The spot on the ground in the middle of the picture. */
S.aim = o => { const cp = Math.cos(o[4]), f = [-Math.sin(o[3]) * cp, Math.sin(o[4]), -Math.cos(o[3]) * cp]; for (let t = 4, st = 3; t < 1500; t += st, st = 3 + t * .02) { const x = o[0] + f[0] * t, y = o[1] + f[1] * t, z = o[2] + f[2] * t; if (Math.max(C.h(x, z), 10) > y) return [x, z, t]; } return null; };
const spotted = id => { const q = S.sites[id]; if (q.seen) return; q.seen = true; S.moved(); A.ui('pencil'); LA.ui.toast(id); const n = ORDER.filter(k => S.sites[k].seen).length; if (n === 1) once('first', LA.phone ? 'Good. It is on your map now. See what else is out there.' : 'Good. It is on your map now, on M. See what else is out there.'); if (n === 3) once('third', 'That is three. You choose which, and in what order.'); if (n === 5) once('fifth', 'All five. You have good eyes.'); keep(); };
const cross = o => { const p = S.aim(o); if (!p || Math.abs(p[0]) > 330 || p[1] < -590 || p[1] > 480) { A.ui('empty'); return; } S.cross.push([p[0], p[1]]); if (S.cross.length > 3) S.cross.shift(); A.ui('pencil'); LA.ui.toast(null); };
/** Everything that is on your map now. */
S.paper = () => [{ kind: 'camp', x: AT.camp[0], z: AT.camp[1], lines: ['Camp'] }, { kind: 'gate', x: AT.gate[0], z: AT.gate[1], lines: ['The gate'] }, ...S.cross.map(([x, z]) => ({ kind: 'x', x, z })), ...ORDER.filter(id => S.sites[id].seen || S.sites[id].found).map(id => { const [x, z] = X.at(id); return { site: 1, kind: id, x, z, lines: X[id].map, feet: X[id].feet, teeth: X[id].teeth, done: !!S.sites[id].took }; })];

// ---- help, in three steps: a nudge, where to look, and what to do. Then, if you like, a light that shows the way
const stuck = () => {
  const o = C.out(), x = o[8], z = o[10], r = nearest([...ROCKS], o);
  if (S.phase === 'wait') return { key: 'wait', at: [r[0], r[1] + 5], lines: ['The light will come from the north, not from where the sun is.', 'The big rocks along the terrace are solid. So is a steep bank.', 'Stand close behind a big rock, on its south side. The words at the bottom tell you when you are safe.'] };
  if (S.phase === 'heat') return { key: 'heat', at: AT.mast, lines: ['Look west along the rocks for a red light that blinks.', 'Every rock has a shadow on its south side. Wait there when it burns.', 'Go west from rock to rock. At the mast, hold E to reset the breaker.'] };
  if (S.phase === 'rocks') return { key: 'rocks', at: AT.gate, lines: S.late ? ['You can see and hear each rock before it lands. A red mark at the edge of the screen points to one you cannot see.', 'If a rock seems to hang still in the sky, it is coming at you. Run to the side.', 'The big rocks stop flying soil, but not a boulder. When the gate opens, go through the ring.'] : ['The gate is at the east end of the rocks.', 'When the ground shakes, keep away from trees.', 'Walk back east along the rocks to the stone ring.'] };
  if (S.here && !S.sites[S.here].took) { const q = S.sites[S.here], c = X.cell(S.here); return q.open ? { key: S.here + 'o', at: c, lines: ['It is open. The cell is lying there.', 'Look for the blue glow.', 'Walk up to the blue glow and hold E.'] } : { key: S.here, at: S.here === 'drop' ? X.at('drop') : c, lines: X[S.here].hints }; }
  if (S.got.length >= NEED) return { key: 'gate', at: AT.desk, lines: ['You have enough cells to go home.', 'The gate is a stone ring on the terrace, all the way north.', 'Walk north to the ring and hold E at the red sockets beside it.'] };
  const seen = ORDER.filter(id => (S.sites[id].seen || S.sites[id].found) && !S.sites[id].took); if (seen.length) { const id = seen.sort((a, b) => far(x, z, X.at(a)) - far(x, z, X.at(b)))[0], p = X.at(id), d = way(p[0] - x, p[1] - z); return { key: 'go' + id, at: p, lines: ['Open your map with M. Boots mean a long walk, teeth mean risk.', `The nearest place you marked is to the ${d}.`, `Walk ${d} for about ${Math.round(far(x, z, p) / 10) * 10} metres, to ${X[id].name.toLowerCase()}.`] }; }
  const id = ORDER.find(k => !S.sites[k].took), p = X.at(id), d = way(p[0] - x, p[1] - z); return { key: 'look', at: p, lines: ['Stand at the edge of the bluff and look over the valley through your scope.', 'Look for a wind sock, a parachute, smoke, wings that circle, orange cloth.', `Look ${d}. ${X[id].sign}. Put it in the middle of the scope and hold E.`] };
};
/** H: the next hint. After the third, H turns the light on and off. */
S.help = auto => { if (S.over || S.busy) return; const q = stuck(); if (!S.hint || S.hint.key !== q.key) S.hint = { key: q.key, n: 0 }; const h = S.hint; if (h.n >= 3) { if (auto) return; S.beam = S.beam ? null : { at: q.at, until: S.T + 45 }; A.ui('lamp'); } else { h.n++; h.text = LA.ui.plain(q.lines[h.n - 1]); h.at = q.at; h.born = S.T; A.ui('radio'); S.helped = (S.helped || 0) + 1; } S.idle = 30; S.slow = 90; };

// ---- every frame
S.tick = (dt, o, use) => {
  S.T = o[17]; for (let i = S.timers.length - 1; i >= 0; i--) if ((S.timers[i][0] -= dt) <= 0) S.timers.splice(i, 1)[0][1](); const T = S.T, x = o[8], z = o[10], near = p => far(x, z, p); if (S.over) return; if (!use) S.free = true;
  if (o[53] < 9.5) S.flareAt = [o[50], o[52], T, o[51] - C.h(o[50], o[52]) < .5]; { const r = S.route, p = r[r.length - 1]; if (!p || far(x, z, p) > 6) { r.push([Math.round(x), Math.round(z)]); if (r.length > 900) r.splice(0, 100); } }
  S.near = null; let v; if (S.phase === 'hunt') v = hunt(dt, o, near); else if (S.phase === 'wait') v = wait(dt, o); else if (S.phase === 'heat') v = heat(o, near); else if (S.phase === 'rocks') v = rocks(o, near); else return; if (S.over) return; S.view = v;
  // hold E. Being hit makes you start again, and one press does one thing
  const u = S.near; if (u && !u.info && use && S.free) { S.hold += dt / u.time; if (u.step) u.step(S.hold); if (S.hold >= 1) { S.hold = 0; S.near = null; S.free = false; u.done(); return; } } else S.hold = Math.max(0, S.hold - dt * 2.5);
  // nothing new for a while: offer help without being asked
  if (far(x, z, S.anchor) > 55) { S.anchor = [x, z]; S.idle = Math.min(S.idle, 20); } if (!S.busy) { S.idle += dt; S.slow += dt; if (S.phase === 'hunt' && (S.idle > 90 || S.slow > 240) && !(o[35] > .5 || o[36])) S.help(true); } if (S.beam && T > S.beam.until) S.beam = null; if (S.hint && (S.peek = (S.peek || 0) - dt) < 0) { S.peek = .8; if (stuck().key !== S.hint.key || S.hint.n === 3 && T - S.hint.born > 60 && !S.beam) S.hint = S.beam = null; }
  const on = S.phase === 'rocks' && T > S.open; R.portal.on = LA.damp(R.portal.on, on ? 1 : 0, 1.2, dt); P.gate.glow[3] = (S.phase === 'hunt' ? S.plugging ? 1 + 4 * S.hum : .5 : S.phase === 'heat' ? .15 : 1 + 4 * S.hum) * (on ? 1.4 : 1); P.mast.glow[3] = S.phase === 'heat' ? 9 * (.5 + .5 * Math.sin(o[7] * 7)) ** 2 : S.phase === 'rocks' ? 1 : 0;
};
const hunt = (dt, o, near) => {
  const T = S.T, n = S.got.length; if (T > -300 && !S.busy) urgent('five', n < NEED ? 'Five minutes to impact. Choose the quickest one.' : 'Five minutes to impact. Get to the gate.'); if (T > -120 && !S.busy) urgent('two', 'Two minutes. Run.'); if (T > 1.5 && !S.busy) { S.fail('late'); return S.view; }
  // which place are you at?
  let here = null; for (const id of ORDER) { const q = S.sites[id], d = Math.min(near(X.at(id)), near(X.cell(id)) + 8); if (q.took) continue; if (d < X[id].r && (!here || d < here[1])) here = [id, d]; } here = here && here[0]; if (here !== S.here) { S.here = here; if (here) { const q = S.sites[here]; if (!q.found) { q.found = true; if (!q.seen) { q.seen = true; A.ui('pencil'); LA.ui.toast(here); } S.moved(); S.tell(X[here].ask); } if (o[35] < .3 && !o[36]) S.mark(); } }
  for (const id of ORDER) if (X[id].tick && id === here) X[id].tick(S.sites[id], o); sight(o, dt);
  if (!S.busy) {
    if (S.scoping) { if (S.sight && S.sight.t > .3) { const id = S.sight.id; S.near = { label: 'Mark it on the map', lens: X[id].sign, time: .5, done: () => spotted(id) }; } else if (!S.sight) S.near = { label: 'Draw a cross', lens: '', soft: true, time: .5, done: () => cross(C.out()) }; }
    else { S.near = X.act(near); if (!S.near && near(AT.desk) < 3.4) S.near = n < NEED ? { info: true, label: `The gate needs three cells. You have ${NUM[n]}.` } : { label: `Plug in the ${NUM[n]} cells`, time: 1.8, step(k) { const i = Math.floor(k * 3); if (i > (S.pl || 0) && i < 3) A.ui('plug'); S.pl = i; S.plugging = k; S.dress(); }, done: plug }; if (S.plugging && !S.busy && !(S.near && S.near.step)) { S.plugging = 0; S.dress(); } }
  }
  const q = here && S.sites[here], marked = ORDER.filter(id => S.sites[id].seen && !S.sites[id].took).length; let title = n >= NEED ? 'Bring the cells to the gate' : 'Find three power cells', sub;
  if (q) { title = X[here].name; sub = q.open ? 'It is open. Take the cell.' : X[here].now && X[here].now(q) || X[here].goal; } else if (S.busy) { title = 'The gate is charging'; sub = 'It can only open minutes after the impact.'; } else if (n >= NEED) sub = near(AT.gate) < 45 ? 'Plug them in at the red sockets beside the ring.' : 'It is the stone ring on the terrace, far to the north.' + (n < 5 && T < -420 ? ' Or risk one more cell first.' : ''); else sub = marked ? `${marked === 1 ? 'One place' : NUM[marked][0].toUpperCase() + NUM[marked].slice(1) + ' places'} marked. Open the map and choose where to go.` : 'Five fell in the valley. Look for their signs through your scope.'; return { title, sub };
};
/** Would the light from the north reach you here? Two points, head and body, as the real thing will do. */
const shaded = o => { const d = [0, .19, -.982], p = [o[8], o[9], o[10]]; return 1 - (C.lit([p[0], p[1] + 1.5, p[2]], d) ? .6 : 0) - (C.lit([p[0], p[1] + .9, p[2]], d) ? .4 : 0); };
const wait = (dt, o) => {
  const T = S.T; if (o[12] < 60) cmd(8, 60); if ((S.look = (S.look || 0) - dt) < 0) { S.look = .12; S.shade = shaded(o); } const ok = S.shade > .9; if (ok) once('ok', 'Good. The light will not find you there. Now you can watch the sky.'); if (T > -58) urgent('one', 'One minute. It is still 1,200 kilometres away.'); if (T > -30 && !ok) urgent('see', 'You are in the open. Put rock or earth between you and the north.'); if (T > -8) urgent('here', 'Here it comes.'); if (T > 0) { hit(); return S.view; }
  return { title: ok ? 'You are in the shade' : 'Find shade from the north', sub: ok ? 'Stay close to it. The asteroid is the pale dot, in the north-east.' : 'The light will come from the north. Stand behind something solid.' };
};
const heat = (o, near) => {
  const T = S.T, hot = o[26]; S.shade = 1 - o[34]; quake(o, T); if (near(AT.mast) < 3.2) S.near = { label: 'Reset the breaker', time: 1.6, done: breaker };
  return { title: 'Reset the breaker on the mast', sub: hot > .06 ? S.shade < .9 ? 'You are burning. Get behind a rock.' : hot > .3 ? 'Too hot to cross yet. Wait in the shade.' : 'Cooler now. Run to the next rock.' : 'The heat has passed. Run to the red light in the west.' };
};
const rocks = (o, near) => {
  const T = S.T, g = near(AT.gate); quake(o, T); if (!S.late) {
    if (g < 15 && T > 128 && !S.busy) { S.busy = true; const run = S.run, left = 228 - T, on = () => { if (S.run !== run) return; S.late = true; S.busy = false; if (S.T < 228) { S.T = 228; cmd(1, 228); } S.told = new Set(); S.mark(10, -489, 0); LA.ui.flash(); say('The first of the rock it threw into space is coming down.', S.extra.includes('warn') ? 'The gate draws a circle where each one will land. Stay out of the circles.' : 'Look up, and keep moving. If one seems to hang still in the sky, it is coming at you.', 'The rest arrives a minute and a half from now. Be gone by then.'); }; if (left > 25) LA.ui.curtain(left > 80 ? 'A minute and a half later' : 'A little later', () => { if (S.run !== run) return; cmd(12, 228, S.T); S.T = 228; cmd(1, 228); cmd(2, 10, -489, 0); R.cut(); LA.ui.hush(); }).then(on); else on(); }
    return { title: 'Get back to the gate', sub: T < 128 && T > 93 ? 'The ground is shaking. Keep clear of trees.' : 'It is the glowing ring, east along the rocks.' };
  }
  const left = S.open - T; if (left > 0) { S.hum = lerp(1, .5, clamp(left / 70, 0, 1)); return { title: 'Stay alive until the gate opens', sub: `It opens in ${clock(left)}. Watch the sky, and stay close.` }; }
  S.hum = 1; urgent('open', 'It is open! Go!'); if (Math.abs(o[8] - AT.gate[0]) < 1.9 && Math.abs(o[10] - AT.gate[1]) < 1.1) { S.over = 'home'; finish(); LA.game.home(); } return { title: 'Go home', sub: 'The gate is open. Walk into the ring.' };
};
const quake = (o, T) => { if (T > 84 && T < 94) urgent('q1', 'The ground wave arrives in ten seconds. Keep away from the trees.'); if (T > 132 && T < 200) once('q2', 'That was a magnitude 10 earthquake, from 475 kilometres away.'); };
/** Home. Write down what was won, and what it earned. */
const finish = () => { const w = S.won(), was = LA.suits.filter(s => S.owns(s)).map(s => s.id), n = { runs: w.runs + 1, most: Math.max(w.most, S.got.length), sites: [...new Set([...w.sites, ...S.got])] }; try { localStorage.setItem('last-afternoon-won', JSON.stringify(n)); localStorage.removeItem(KEY); } catch { } S.cp = null; S.earned = LA.suits.filter(s => S.owns(s) && !was.includes(s.id)); };
/** Most costumes are free. A few have to be earned: `earn` in suits.js says how. The one you already wear stays yours. */
S.owns = s => { const w = S.won(), e = s.earn; return !e || (e.runs || 0) <= w.runs && (e.cells || 0) <= w.most && (e.sites || 0) <= w.sites.length || LA.ui && LA.ui.kept === s.id; };
})();
