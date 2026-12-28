// The five places where a power cell came down. Each is one small problem, and something in nature is the tool.
// Every place answers the same questions: what you see from far away, what is in the way, what helps when you are stuck,
// and how we can tell you solved it. Any three, in any order.
(() => {
const C = LA.core, A = LA.audio; const X = LA.sites = {}; let S;
const far = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1]), P = id => LA.places.list[id] || {}, set = (id, st, o) => LA.places.set(id, st, o);
const animals = f => { const n = C.out()[49]; let best = null; for (let i = 0; i < n; i++) { const a = C.animal(i), v = f(a, i); if (v !== null && (!best || v < best[0])) best = [v, i, a]; } return best; };
/** Has a flare been burning near here a moment ago? */
const flared = (at, r = 45, ago = 30) => S.flareAt && S.T - S.flareAt[2] < ago && far(S.flareAt, at) < r;

X.box = { feet: 1, teeth: 2, r: 34, name: 'The bent box', sign: 'A striped wind sock on the plain', map: ['Striped wind sock', 'Horned herd all round it'],
  goal: 'The lid is bent shut. Find something stronger than you.', ask: 'That lid is bent. You will not shift it. Something heavier might.',
  hints: ['Look at the other box, the smashed one. What left those marks?', 'An angry Triceratops runs straight at the place where you stand.', 'Stand with the box between you and a Triceratops. Go close until it lowers its horns. When it runs, step aside.'],
  arm() { const p = P('box'); C.command(30, 0, p.x, p.z); C.command(31, 0, p.r || .9, 0); },
  act(q, near) { const p = P('box'); if (q.open || near([p.x, p.z]) > 2.8) return null; return { label: 'Try the lid', time: .8, done() { q.tried = (q.tried || 0) + 1; A.clack(p.x, C.h(p.x, p.z) + .5, p.z, 1); const t = animals(a => a[5] === 1 ? far([a[0], a[2]], [p.x, p.z]) : null); if (t && t[0] < 30) C.command(34, t[1], .6); S.once('lid', q.tried > 1 ? 'It will not move. Not by hand.' : 'Bent shut. And the noise has them looking at you.'); } }; },
  hear(q, t, a, b, sp) { if (t === 30 && a === 0) { const p = P('box'); q.open = true; q.how = b === 1 ? flared([p.x, p.z], 60, 25) ? 'A frightened herd ran over it' : 'A Triceratops charged it open' : 'Something heavy broke it open'; set('box', 'broken', { how: 'rammed' }); A.treeFall(p.x, C.h(p.x, p.z), p.z, 9); A.clack(p.x, C.h(p.x, p.z), p.z, 1.3); S.moved(); S.keep(); S.tell('That did it. Take the cell and go, before it turns round.'); } if (t === 3 && b === 1 && !q.open) S.once('gored', 'It aims at the place where you stand, and it cannot turn fast. Use that.'); } };

X.kill = { feet: 3, teeth: 3, r: 62, name: 'The kill', sign: 'Wings circling over the forest', map: ['Wings circling', 'Something big is eating'],
  goal: 'The cell lies beside what the tyrannosaur is eating.', ask: 'It has not smelled you yet. Which way is the wind blowing?',
  hints: ['It smells you long before it sees you. Watch the wind sock at the top.', 'Walk round until the wind blows in your face. Then your smell goes the other way.', 'Come in against the wind, crouched, and take the cell while it eats. Or throw a flare far to one side, and go in when it leaves.'],
  time: 1.3, reach: 3, tick(q, o) { q.worst = Math.max(q.worst || 0, o[35]); }, took(q) { q.how = flared(X.cell('kill'), 60, 16) ? 'A flare drew the tyrannosaur away' : (q.worst || 0) < .75 ? 'You crept in against the wind' : 'You snatched it and ran'; },
  hear(q, t, a, b) { if (t === 31 && !q.took) S.once('smelt', 'It has your scent. Get the wind in your face.'); if (t === 3 && b === 0 && !q.took) S.once('bitten', 'You cannot outrun it for long. Make it look somewhere else.'); } };

X.den = { feet: 3, teeth: 3, r: 46, name: 'The den', sign: 'Thin smoke high in the rocks', map: ['Thin smoke', 'High in the rocks'],
  goal: 'The cell is in the raptors’ den, under the stone.', ask: 'They dragged it in there. I count two ways in. So, two ways out.',
  hints: ['They will not leave while it is quiet in there.', 'Raptors run from fire, and the den has two openings.', 'Throw a flare into one opening. When they run out of the other, go in and take the cell before the flare dies.'],
  time: 1.1, tick(q, o) { q.worst = Math.max(q.worst || 0, o[36]); const m = P('den').doors || [X.cell('den')]; if (!q.took && S.flareAt && S.flareAt[3] && S.T - S.flareAt[2] < 8 && m.some(p => far(S.flareAt, p) < 7)) { if (!q.flushed || S.T - q.flushed > 30) { q.flushed = S.T; S.moved(); S.tell('They are running. Go in, now.'); } } },
  took(q) { q.how = q.flushed && S.T - q.flushed < 40 ? 'A flare drove the raptors out' : q.worst ? 'You ran in between them' : 'You slipped in unseen'; },
  hear(q, t, a, b) { if (t === 3 && b === 6 && !q.took) S.once('nipped', 'Not while they are home. What do raptors run from?'); } };

X.drop = { feet: 2, teeth: 1, r: 40, name: 'The hanging box', sign: 'A parachute in a tree', map: ['Parachute in a tree', 'A long-neck beside it'], bonus: 2,
  goal: 'The box hangs in a thin tree, too high to reach.', ask: 'Too high to reach, and you cannot fell a tree. What out here could?',
  hints: ['Watch the long-neck beside the tree. What does it do when something moves behind it?', 'It swings its tail at any noise close behind it. And the tree is thin.', 'Make a noise between its tail and the tree: run in and straight out again, or throw a flare there. Two good hits bring the tree down.'],
  arm() { const p = P('drop'), t = p.tree || [p.x, p.z]; C.command(30, 1, t[0], t[1]); C.command(31, 1, p.r || .6, 1); },
  act(q, near) { const p = P('drop'), t = p.tree || [p.x, p.z]; if (q.open || near(t) > 2.4) return null; return { label: 'Shake the tree', time: .9, done() { q.tried = (q.tried || 0) + 1; A.treeCrack(t[0], C.h(t[0], t[1]) + 2, t[1]); S.once('shook', 'It bends, but it holds. It needs a much bigger push.'); } }; },
  now: q => q.hits ? 'The tree is cracked. One more hit like that.' : 0,
  hear(q, t, a, b) { if (t === 30 && a === 1) { const p = P('drop'), r = p.tree || [p.x, p.z]; q.hits = (q.hits || 0) + 1; if (q.hits < 2) { A.treeCrack(r[0], C.h(r[0], r[1]) + 2, r[1]); X.drop.arm(); S.moved(); S.tell('It cracked! One more like that. But not with you in the way.'); return; } q.open = true; q.how = b === 7 ? flared(r, 22, 14) ? 'A flare made the long-neck swing its tail' : 'You made the long-neck swing its tail' : 'Something heavy hit the tree'; set('drop', 'fallen'); S.moved(); S.keep(); S.tell('Timber! The box is down.'); } if (t === 3 && b === 7 && !q.open) S.once('swept', 'So that is how hard it hits. Now think of the tree.'); } };

X.river = { feet: 3, teeth: 0, r: 40, name: 'The broken raft', sign: 'Orange cloth by the waterfall', map: ['Orange cloth', 'By the waterfall'],
  goal: 'The raft broke up. The cell has drifted away.', ask: 'It broke up under the falls, and the cell is not here. Where would the water take it?',
  hints: ['Watch the floats. Which way does the river carry them?', 'Whatever floats ends up where the river is blocked, further down.', 'Follow the floats to the pile of logs. Find the blue glow under the water, and pull it out from the side the water comes from.'],
  /** The river presses the cell against the logs, so it only comes free on the upstream side. */
  act(q, near) { const c = X.cell('river'), a = X.at('river'), l = far(c, a) || 1, f = [(c[0] - a[0]) / l, (c[1] - a[1]) / l], d = near(c); if (q.took || d > 3.6) return null; const o = C.out(), side = (o[8] - c[0]) * f[0] + (o[10] - c[1]) * f[1]; if (side > .5) return { label: 'Pull it free', time: 1.2, done() { S.once('pinned', 'The water holds it against the logs. Try from the other side.'); } }; return { label: 'Pull it free', time: 1.5, take: true }; },
  took(q) { q.how = 'You followed the floats downstream'; } };

const ORDER = X.ORDER = ['box', 'drop', 'river', 'kill', 'den'];
/** Is there open air between two points? Only the land is checked: trees let a sign show through. */
X.clear = (a, b) => { const d = Math.hypot(b[0] - a[0], b[1] - a[1], b[2] - a[2]), n = Math.ceil(d / 9); for (let i = 1; i < n; i++) { const t = i / n; if (C.h(a[0] + (b[0] - a[0]) * t, a[2] + (b[2] - a[2]) * t) > a[1] + (b[1] - a[1]) * t) return false; } return true; };
/** What you can see of each place from far away: where it stands, and how high above the land or the water. */
const SIGN = { box: [42.6, 4.6, 200.8], kill: [-108, 40, -199], den: [177, 14, -325], drop: [-208, 11, 76], river: [286, 1.5, -60] }; X.CLOTH = [286, -60];
X.sign = id => { const s = P(id).sign || SIGN[id]; return [s[0], Math.max(C.h(s[0], s[2]), 10) + s[1], s[2]]; };
/** Where you go first, and where the cell is. The raft is not where its cell ended up, and a cell that still hangs in a tree is nowhere yet. */
X.at = id => P(id).wreck || [P(id).x, P(id).z];
X.cell = id => { const c = P(id).cell; return c ? [c[0], c[c.length - 1]] : X.at(id); };
X.start = story => { S = story; };
X.arm = () => { C.command(32); for (const id of ORDER) if (X[id].arm && !S.sites[id].open) X[id].arm(); };
const SHUT = { box: 'shut', drop: 'hanging' }, OPEN = { box: 'broken', drop: 'fallen' };
X.dress = () => { for (const id of ORDER) { const q = S.sites[id], st = q.took ? 'taken' : q.open && OPEN[id] || SHUT[id] || 'there'; if (P(id).state !== st) set(id, st, { how: 'rammed' }); } };
/** What you can do where you stand: open it, or take the cell. */
X.act = near => { for (const id of ORDER) { const q = S.sites[id], s = X[id]; if (q.took) continue; let a = s.act && s.act(q, near); if ((!a && !s.act || q.open) && P(id).cell) a = near(X.cell(id)) < (s.reach || 2.5) ? { time: s.time || .9, take: true } : a; if (!a) continue; if (a.take) return { label: a.label || 'Take the power cell', time: a.time, done() { q.took = true; S.moved(); if (s.took) s.took(q); set(id, 'taken'); S.gotCell(id); } }; return a; } return null; };
})();
