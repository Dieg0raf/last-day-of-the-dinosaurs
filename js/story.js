// The story, as a list of steps. One step is always active, and it always says what to do and where.
(() => {
const { clamp, smooth, lerp } = LA, C = LA.core, A = LA.audio, R = LA.render; const S = LA.story = { step: 0, T: -1170, flares: 5, deaths: 0, open: 1e9, reset: 0, cells: 0, near: null, hold: 0 };
const AT = S.AT = { camp: [-30, 426], s1: [48, 205], s2: [-118, -205], s3: [170, -312], gate: [10, -500], desk: [15.4, -494], mast: [-140, -503], rock: [12, -507.6], watch: [0, -508.4] };
const cmd = C.command, say = (...l) => LA.ui.say(l);
const clock = t => { t = Math.max(0, Math.ceil(t)); return (t / 60 | 0) + ':' + String(t % 60).padStart(2, '0'); }; S.clock = clock;
const take = n => ({ label: 'Take the power cell', time: 1.0, done() { S.cells = n; S.flares += 2; S.dress(); A.ui('plug'); S.go(n); } });
const STEPS = S.STEPS = [
  { title: 'Take the power cell from station 1', sub: 'In the open, among the Triceratops. Walk around them.', at: AT.s1, use: take(1), start: [...AT.camp, .16],
    enter() { say('Can you hear me? The gate home has no power, and the asteroid lands in nineteen minutes.', 'Your three research stations each run on a power cell. Collect all three and bring them to the gate.', 'Follow the white marker to station 1. The herds are calm. Give them room.'); },
    talk: [[70, 'That mast with the red light is station 1. If a Triceratops lowers its horns at you, back away.']] },
  { title: 'Take the power cell from station 2', sub: 'Across the river, next to a feeding tyrannosaur. Crouch with C.', at: AT.s2, use: take(2),
    enter() { say('That is one. Station 2 is north, across the river. You can wade it.'); },
    talk: [[150, 'A tyrannosaur is feeding right beside this station. Crouch, and come in from the side it is not facing.'], [60, 'If it sees you, throw a flare with F. It will go and look at the flare instead of you.']] },
  { title: 'Take the power cell from station 3', sub: 'On the rocky ridge to the east. Raptors live there. Flares scare them.', at: AT.s3, use: take(3),
    enter() { say('Two. Leave quietly. Station 3 is on the ridge to the east.'); },
    talk: [[95, 'Raptors up here. They wait until you look away, so keep facing them. A flare scatters the whole pack.']] },
  { title: 'Plug the cells into the gate', sub: 'North-west, on the stone terrace.', at: AT.desk, use: { label: 'Plug in the three cells', time: 2.2, done() { S.plugged(); } },
    enter() { say('That is all three. The gate is north-west, on the stone terrace. Go.'); }, talk: [[60, 'I see you. The desk with three sockets, right of the ring.']] },
  { title: 'Watch it land, then hide', sub: '', at: AT.watch, start: [10, -492, -.72], T: -150, enter() { S.sky(); say('Go to the marker beside the big rock, and look at the sky. The pale dot in the circle is the asteroid.', 'It is 12 kilometres wide and moves 20 kilometres every second. It hardly seems to move because it is coming towards you.'); } },
  { title: 'Reset the breaker on the mast', sub: '', at: AT.mast, use: { label: 'Reset the breaker', time: 1.6, done() { S.breaker(); } }, start: [12, -507.6, .9], T: 13,
    enter() { A.ui('trip'); say('The flash tripped the gate’s breaker. It is on the mast at the far end of the rocks.', 'Cross from shadow to shadow. The heat fades fast, so waiting a few seconds makes each dash safer.'); } },
  { title: 'Get back to the gate', sub: '', at: AT.gate, start: [-136, -500, -1.5], T: 100, enter() { say('Power is back. Return to the gate.'); } },
];
S.now = () => STEPS[S.step];

// ---- the things standing about in the world
const P = {}; const y = (x, z) => C.h(x, z); const put = (id, kind, x, z, yaw = 0, s = 1, o = {}) => { const h = y(x, z); P[id] = { kind, m: R.matrix(x, h + (o.up || 0), z, yaw, s), r: o.r || 1.2, glow: o.glow, hide: false }; R.props.push(P[id]); return P[id]; };
S.build = () => {
  R.props.length = 0; const blue = [.30, .72, 1, 3.2]; const [gx, gz] = AT.gate; put('gate', 'gate', gx, gz, 0, 1, { r: 5, glow: [.30, .70, 1, 0] }); put('desk', 'console', AT.desk[0], AT.desk[1] - 1.1, 0, 1, { r: 2, glow: [1, .2, .1, 2] });
  R.portal = { at: [gx, y(gx, gz) + 2.36, gz, 1.78], on: 0 };
  [[-.44, 0], [0, 0], [.44, 0]].forEach(([dx], i) => { const p = put('plug' + i, 'cell', AT.desk[0] + dx, AT.desk[1] - 1.1, 0, .8, { up: .93, glow: blue }); p.hide = true; });
  ['s1', 's2', 's3'].forEach((k, i) => { const [x, z] = AT[k], a = [.4, 2.4, -.8][i], c = Math.cos(a), s = Math.sin(a), at = (dx, dz) => [x + dx * c + dz * s, z - dx * s + dz * c]; const [bx, bz] = [x, z - .0]; put(k + 'box', 'crate', bx, bz, a, 1.15); put(k + 'cell', 'cell', bx, bz, a, 1.05, { up: .53, glow: blue }); put(k + 'gen', 'gen', ...at(1.7, -.7), a + 1.2); put(k + 'can', 'jerry', ...at(-1.5, -.5), a + .4); put(k + 'rad', 'radio', ...at(.38, .02), a - .2, 1, { up: .53 }); put(k + 'mast', 'mast', ...at(.8, -5.2), a, 1, { r: 9, glow: [1, .16, .06, 4] }); });
  put('mast', 'mast', ...AT.mast, 0, 1, { r: 9, glow: [1, .16, .06, 0] });
  const [cx, cz] = AT.camp; put('tent', 'tent', cx + 5.5, cz + .5, -1.9, 1, { r: 3 }); put('c1', 'crate', cx + 3.6, cz - 2.8, .5); put('c2', 'ammo', cx + 3.5, cz - 2.7, .9, 1, { up: .47 }); put('c3', 'gen', cx - 4.4, cz - 1.2, 1.1); put('c4', 'med', cx + 2.4, cz - 1.6, 2.1); put('c5', 'stool', cx - 2.7, cz - 2.6, .7); put('c6', 'jerry', cx - 5.2, cz - .4, .2); put('c7', 'cell', cx - 3.6, cz - 3, 0, 1, { glow: [1, .78, .45, 1.2] });
};
S.dress = () => { ['s1', 's2', 's3'].forEach((k, i) => { P[k + 'cell'].hide = S.cells > i; P[k + 'mast'].glow[3] = S.cells > i ? 0 : 4; }); for (let i = 0; i < 3; i++) P['plug' + i].hide = !(S.step > 3 || S.plugging > i / 3 + .15); };

// ---- moving between steps
const save = (step = S.step) => { try { localStorage.setItem('last-afternoon-v1', JSON.stringify({ step, done: S.done || 0, flares: S.flares })); } catch { } };
S.saved = () => { try { return JSON.parse(localStorage.getItem('last-afternoon-v1')) || {}; } catch { return {}; } };
S.mark = (x, z, yaw, T = S.T) => { S.cp = { step: S.step, T, x, z, yaw, flares: S.flares, cells: S.cells, open: S.open, reset: S.reset, late: S.late }; cmd(5); save(); };
S.go = (k, quiet) => { S.step = k; S.hold = 0; S.told = new Set(); S.dress(); const s = STEPS[k], o = C.out(); if (k && k < 7 && !quiet) { S.mark(o[8], o[10], o[18]); A.ui('step'); LA.ui.flash(); } LA.ui.drop(); s.enter && s.enter(); };
/** Begin at a step: a new game, a saved one, or trying again. */
S.begin = (k, cp) => {
  const s = STEPS[k], st = s.start || [AT['s' + k][0] + 3, AT['s' + k][1] + 5, 0]; cmd(6); const c = cp || { step: k, x: st[0], z: st[1], yaw: st[2] || 0, T: s.T === undefined ? [-1170, -960, -700, -520][k] : s.T, flares: 5 + k * (k < 4 ? 2 : 0), cells: Math.min(3, k), open: k > 5 ? 302 : 1e9, reset: 0 };
  S.step = k; S.cells = c.cells; S.flares = Math.max(3, c.flares); S.open = c.open; S.reset = c.reset; S.late = !!c.late; S.T = k < 4 ? Math.min(c.T, -480 - (3 - k) * 80) : c.T; S.plugging = 0; S.over = null; S.told = new Set(); S.hold = 0; S.wait = 0; S.fell = false; S.busy = false; S.hum = 0;
  cmd(1, S.T); if (k > 3 && k < 6) cmd(4); cmd(2, c.x, c.z, c.yaw); if (k > 4 && !cp) cmd(12, S.T, 0); S.dress(); R.reland(); R.cut(); LA.ui.hush(); if (!cp) { S.cp = { ...c, step: k, T: S.T }; cmd(5); save(); s.enter && s.enter(); } else if (k === 4) s.enter(); else say(k === 5 ? 'Shadow to shadow. The heat gets weaker every second.' : k === 6 && S.late ? 'Keep moving. They land where you stand still.' : 'I still have you. Carry on: the marker shows the way.');
};
S.plugged = async () => {
  S.busy = true; S.plugging = 1; S.dress(); A.ui('plug'); S.hum = .35; say('Charging. But the cells are half empty.', 'The gate will not open until five minutes after the impact. You have to live through it.');
  await S.pause(9.5); if (S.step !== 3) return; const left = -150 - S.T, n = Math.round(left / 60); if (left > 20) await LA.ui.curtain(n > 1 ? `${n} minutes later` : 'A minute later', () => { cmd(4); cmd(2, 10, -492, -.72); S.T = -150; cmd(1, S.T); R.cut(); LA.ui.hush(); }); S.busy = false; S.go(4);
};
S.breaker = () => { S.reset = S.T; S.open = Math.max(302, S.T + 62); A.ui('plug'); S.hum = .5; S.go(6); };
S.sky = () => { S.hum = .35; };
/** Seconds of play, not of the wall clock: a paused game waits too. */
S.pause = s => new Promise(r => S.timers.push([s, r])); S.timers = [];
S.fail = why => { if (S.over) return; S.over = why; S.deaths++; LA.game.lost(why); };

// ---- every frame
const WHO = { 0: 'rex', 1: 'trike', 2: 'herd', 3: 'herd', 4: 'herd', 6: 'raptor', 7: 'herd', 20: 'blast', 21: 'heat', 22: 'tree' }; S.WHO = WHO;
const once = (id, ...l) => { if (!S.told.has(id)) { S.told.add(id); say(...l); } }, urgent = (id, ...l) => { if (!S.told.has(id)) { LA.ui.drop(); once(id, ...l); } };
S.tick = (dt, o, use) => {
  S.T = o[17]; for (let i = S.timers.length - 1; i >= 0; i--) if ((S.timers[i][0] -= dt) <= 0) S.timers.splice(i, 1)[0][1](); const s = STEPS[S.step], x = o[8], z = o[10], d = Math.hypot(x - s.at[0], z - s.at[1]), T = S.T; S.dist = d; if (S.over) return;
  for (const [r, l] of s.talk || []) if (d < r) once(r, l);
  // hold E
  const u = s.use, can = u && d < (S.step === 5 ? 3 : 2.7) && !S.busy; S.near = can ? u : null; if (can && use) { S.hold += dt / u.time; if (S.step === 3) { const n = Math.floor(S.hold * 3); if (n > (S.pl || 0) && n < 3) A.ui('plug'); S.pl = n; S.plugging = S.hold; S.dress(); } if (S.hold >= 1) { S.hold = 0; S.near = null; u.done(); return; } } else S.hold = Math.max(0, S.hold - dt * 2);
  let sub = s.sub, goal = s.at, title = s.title;
  if (S.step < 4 && !S.busy) { if (T > -300) urgent('five', 'Five minutes to impact. Hurry.'); if (T > -120) urgent('two', 'Two minutes. Run.'); if (T > 3) S.fail('late'); }
  if (S.step === 4) {
    sub = T < -48 ? 'Find the pale dot in the circle, high in the north-east. Zoom with the right mouse button.' : 'Stand beside the big rock. The moment the sky turns white, step behind it.'; if (T > -72) urgent('one', 'One minute. It is still 1,200 kilometres away.'); if (T > -38) urgent('see', 'Know where the shade is: behind the big rock, on your right. The flash burns everything it can see.'); if (T > -9) urgent('here', 'Here it comes.'); if (T > .6) { goal = AT.rock; title = 'Get behind the big rock'; } if (T > 3.5) urgent('hush', 'No sound. It has to cross 475 kilometres of air. It will reach you in 24 minutes.'); if (T > 0) sub = o[34] > .1 ? 'You are in the light. Get behind the rock.' : T < 1 ? '' : 'Good. Stay in the shade.'; if (T > 13) { S.go(5); return; }
  }
  if (S.step === 5) { const hot = o[26]; sub = hot > .06 ? o[34] > .1 ? 'You are in the light. Get behind a rock.' : hot > .3 ? 'Too hot to cross yet. Wait in the shade.' : 'Cooler now. Dash to the next rock.' : 'The heat has passed. Run.'; quake(o, T); }
  if (S.step === 6) {
    quake(o, T); const g = Math.hypot(x - AT.gate[0], z - AT.gate[1]); if (!S.late) { sub = T < 128 && T > 93 ? 'The ground is shaking. Keep clear of trees.' : 'Follow the rocks back east.'; if (g < 15 && T > 128 && !S.busy) { S.busy = true; const left = 228 - T; const on = () => { S.late = true; S.busy = false; if (S.T < 228) { S.T = 228; cmd(1, 228); } S.mark(10, -489, 0); S.told = new Set(); say('The rock that the impact threw into the sky is coming back down.', 'Stay close to the gate, but keep moving. They land where you stand still.'); }; if (left > 25) LA.ui.curtain(left > 80 ? 'A minute and a half later' : 'A little later', () => { cmd(12, 228, S.T); S.T = 228; cmd(1, 228); cmd(2, 10, -489, 0); R.cut(); LA.ui.hush(); }).then(on); else on(); } }
    else { const left = S.open - T; if (left > 0) { title = 'Stay alive until the gate opens'; sub = `It opens in ${clock(left)}. Rocks are falling: do not stand still.`; S.hum = lerp(1, .5, clamp(left / 70, 0, 1)); } else { title = 'Run into the gate'; sub = 'It is open. Go home.'; urgent('open', 'It is open! Run!'); S.hum = 1; } }
    if (T > S.open && S.late && Math.abs(x - AT.gate[0]) < 1.9 && Math.abs(z - AT.gate[1]) < 1.1) { S.over = 'home'; S.done = 1; save(0); LA.game.home(); return; }
  }
  S.view = { title, sub, goal, n: S.step + 1 }; S.dist = Math.hypot(x - goal[0], z - goal[1]);
  const on = S.step === 6 && T > S.open; R.portal.on = LA.damp(R.portal.on, on ? 1 : 0, 1.2, dt); P.gate.glow[3] = (S.step < 3 ? 0 : S.step === 5 ? .15 : 1 + 4 * S.hum) * (on ? 1.4 : 1); P.desk.glow = S.step > 3 && S.step !== 5 ? [.2, 1, .4, 2.5] : [1, .2, .1, 2.5]; P.mast.glow[3] = S.step === 5 ? 6 * (.5 + .5 * Math.sin(o[7] * 7)) : S.step > 5 ? 1 : 0; const bl = .5 + .5 * Math.sin(o[7] * 3.4); ['s1', 's2', 's3'].forEach((k, i) => { if (S.cells <= i) P[k + 'mast'].glow[3] = 1 + 8 * bl * bl; });
};
const quake = (o, T) => { if (T > 84 && T < 94) urgent('q1', 'The ground wave arrives in ten seconds. Stay clear of the trees.'); if (T > 132 && T < 200) once('q2', 'That was a magnitude 10 earthquake, from 475 kilometres away.'); };
})();
