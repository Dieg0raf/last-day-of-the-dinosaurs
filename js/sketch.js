// The hand-drawn map. Everything on it is pen strokes made here: the lettering, the trees, the small drawings of what you
// found. The land comes from the real height map, so the paper always agrees with the valley.
(() => {
const { clamp, lerp, smooth } = LA, C = LA.core, K = LA.sketch = {}; const X0 = -330, X1 = 330, Z0 = -590, Z1 = 480, W = X1 - X0, H = Z1 - Z0; K.ratio = W / H;
const INK = '#2b2620', RED = '#b5301c', BLUE = '#1f4f9a', PAPER = '#eadfc4';
/** The same "random" numbers every time, so the drawing never shifts. */
const dice = seed => { let s = seed >>> 0 || 1; return () => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; return s / 4294967296; }; };

// ---- a pen: a line that is never quite straight and never quite the same width
const pen = (c, pts, w = 1, wob = .5, r = Math.random) => {
  if (pts.length < 2) return; const off = pts.map(() => [(r() - .5) * wob, (r() - .5) * wob]); c.lineCap = c.lineJoin = 'round'; let px = pts[0][0] + off[0][0], py = pts[0][1] + off[0][1], mx = px, my = py;
  for (let i = 1; i < pts.length; i++) { const x = pts[i][0] + off[i][0], y = pts[i][1] + off[i][1], nx = i === pts.length - 1 ? x : (px + x) / 2, ny = i === pts.length - 1 ? y : (py + y) / 2; c.beginPath(); c.moveTo(mx, my); c.quadraticCurveTo(px, py, nx, ny); c.lineWidth = w * (.78 + .44 * r()); c.stroke(); mx = nx; my = ny; px = x; py = y; }
}; K.pen = pen;
/** A smooth line through every point. */
const through = (p, n = 5) => { const o = []; for (let i = 0; i < p.length - 1; i++) { const a = p[Math.max(0, i - 1)], b = p[i], d = p[i + 1], e = p[Math.min(p.length - 1, i + 2)]; for (let k = 0; k < n; k++) { const t = k / n, t2 = t * t, t3 = t2 * t; o.push([0, 1].map(j => .5 * (2 * b[j] + (d[j] - a[j]) * t + (2 * a[j] - 5 * b[j] + 4 * d[j] - e[j]) * t2 + (3 * b[j] - a[j] - 3 * d[j] + e[j]) * t3))); } } o.push(p[p.length - 1]); return o; };

// ---- lettering: capitals ten units tall, drawn stroke by stroke. A stroke that starts with ~ is a curve.
const GLYPH = {
  A: '8 0,0 4,10 8,0|1.6,3.8 6.4,3.8', B: '6.6 0,0 0,10|~0,10 5,9.6 5.6,7.6 4.4,5.6 0,5.3|~0,5.3 5.6,5 6.6,2.7 5,.3 0,0', C: '7 ~7,8.4 4.6,10 1.6,8.6 .2,5 1.6,1.2 4.6,0 7,1.6', D: '7 0,0 0,10|~0,10 4.6,9.2 7,5 4.6,.7 0,0', E: '6 6,10 0,10 0,0 6,0|0,5.2 4.8,5.2', F: '5.8 6,10 0,10 0,0|0,5.2 4.6,5.2',
  G: '7.2 ~7,8.4 4.6,10 1.6,8.6 .2,5 1.6,1.2 4.6,0 7,1.6|7,1.4 7,4.6 4.4,4.6', H: '7 0,0 0,10|7,0 7,10|0,5.2 7,5.2', I: '.6 .3,0 .3,10', J: '5 5,10 5,3|~5,3 4.2,.6 2.4,0 0,1.8', K: '6.4 0,0 0,10|6,10 0,4.2|2,5.8 6.4,0', L: '5.4 0,10 0,0 5.6,0', M: '9.2 0,0 .8,10 4.6,3 8.4,10 9.2,0', N: '7 0,0 0,10 7,0 7,10',
  O: '8 ~4,10 1,8.4 0,5 1,1.6 4,0 7,1.6 8,5 7,8.4 3.6,10', P: '6.2 0,0 0,10|~0,10 5,9.7 6.2,7.4 5,5 0,4.7', Q: '8 ~4,10 1,8.4 0,5 1,1.6 4,0 7,1.6 8,5 7,8.4 3.6,10|5,2.6 8.2,-.8', R: '6.4 0,0 0,10|~0,10 5,9.7 6.2,7.4 5,5 0,4.7|2.8,4.8 6.6,0', S: '6 ~6,8.6 3.6,10 .8,8.8 .8,6.7 3.4,5.2 6,3.8 6,1.4 3.4,0 .2,1.4', T: '7.4 0,10 7.6,10|3.8,10 3.8,0',
  U: '7 0,10 0,3.6|~0,3.6 1,.8 3.5,0 6,.8 7,3.6|7,3.6 7,10', V: '7.4 0,10 3.7,0 7.4,10', W: '10.4 0,10 2.6,0 5.2,8 7.8,0 10.4,10', X: '7 0,0 7,10|0,10 7,0', Y: '7 0,10 3.6,5 7.2,10|3.6,5 3.6,0', Z: '6.8 0,10 6.8,10 0,0 7,0',
  0: '6.4 ~3.2,10 .6,8 0,5 .6,2 3.2,0 5.8,2 6.4,5 5.8,8 3,10', 1: '3 0,8 2.4,10 2.4,0', 2: '6 ~0,8 2.6,10 5.6,8.6 5,5.4 0,0|0,0 6.2,0', 3: '6 ~.2,8.8 3,10 5.6,8 4.4,5.6 2.4,5.2|~2.4,5.2 5.6,4.4 6,2 3.4,0 0,1.4', 4: '6.6 4.8,0 4.8,10 0,3 6.8,3', 5: '6 5.6,10 1,10 .6,5.6|~.6,5.6 3.6,6.4 6,3.8 4.6,.6 0,.8', 6: '6 ~5,9.8 1.6,7 .2,3 2,.1 5,.6 5.8,3.2 3.6,5.4 .6,3.6', 7: '6 0,10 6.2,10 2,0', 8: '6 ~3,5.4 .6,7.6 3,10 5.4,7.6 3,5.4 .2,2.6 3,0 5.8,2.6 3,5.4', 9: '6 ~5.6,6.4 3,4.6 .4,6.8 2.4,9.9 5.4,8.6 5.6,5 3.6,0',
  '.': '.6 .2,0 .5,.4', ',': '1 .8,.6 0,-1.8', "'": '.8 .6,10 .2,7.4', '?': '5.4 ~0,8.2 2.6,10 5.2,8.2 4.4,5.8 2.6,4.4 2.6,2.8|2.6,.1 2.9,.5', '!': '.8 .3,10 .3,2.8|.2,.1 .5,.5', '-': '4 0,4.6 4,4.6', ':': '.8 .2,.2 .5,.6|.2,5.6 .5,6', '/': '4.6 0,-1 4.6,10.6',
}; const LET = {}; for (const k in GLYPH) { const [, w, s] = GLYPH[k].match(/^(\S+) (.*)$/); LET[k] = { w: +w, s: s.split('|').map(q => { const p = q.replace('~', '').split(' ').map(v => v.split(',').map(Number)); return q[0] === '~' ? through(p, 4) : p; }) }; }
const GAP = 2.7, SPACE = 5.4; K.wide = (t, size) => { let n = 0; for (const ch of t.toUpperCase()) n += (LET[ch] ? LET[ch].w + GAP : SPACE); return (n - GAP) * size / 10; };
/** Write a line of capitals `size` tall with its foot on y. */
const write = K.write = (c, t, x, y, size, { al = 'left', ink = INK, w = 1, halo = null } = {}) => {
  const k = size / 10, n = K.wide(t, size); if (al === 'center') x -= n / 2; else if (al === 'right') x -= n; const go = (lw, col, wob) => { const r = dice(t.length * 977 + t.charCodeAt(0) * 31 + t.charCodeAt(t.length - 1)); let px = x; c.strokeStyle = col; for (const ch of t.toUpperCase()) { const g = LET[ch]; if (!g) { px += SPACE * k; continue; } const dy = (r() - .5) * size * .07, sl = .05 + (r() - .5) * .05, q = 1 + (r() - .5) * .07; for (const s of g.s) pen(c, s.map(([a, b]) => [px + (a + b * sl) * k, y + dy - b * k * q]), lw, wob, r); px += (g.w + GAP) * k; } }; if (halo) go(size * .52 + w, halo, 0); go(w * Math.max(.9, size * .115), ink, size * .035); return n;
};

// ---- small drawings, in a box from -10 to 10
const arc = (x, y, rx, ry, a, b, n = 12) => Array.from({ length: n + 1 }, (_, i) => { const t = a + (b - a) * i / n; return [x + Math.cos(t) * rx, y + Math.sin(t) * ry]; });
const DRAW = K.DRAW = {
  camp: [[[-9, 7], [0, -7], [9, 7], [-9, 7]], [[0, -7], [1.5, 7]], [[-1.6, 7], [0, -1], [3.6, 7]], [[0, -7], [-1.6, -10]], [[0, -7], [1.8, -10]]],
  box: [[[-5, 9], [-4.7, -8.4]], [[-7, 9], [-2.6, 9]], [[-4.8, -8.4], [6, -5.8], [6, -3.8], [-4.8, -2.8]], [[-1.6, -7.6], [-1.7, -3.1]], [[2, -6.7], [1.9, -3.5]], [[5, 9], [5, 4], [10, 4], [10, 9], [5, 9]], [[5, 4], [6.4, 2], [10.8, 3]]],
  kill: [arc(-5, -4, 3, 2, 3.5, 6, 6), arc(.4, -4.6, 3, 2, 3.4, 5.9, 6), arc(2, -8.6, 2.4, 1.5, 3.5, 6, 6), arc(6.4, -9, 2.4, 1.5, 3.4, 5.9, 6), arc(5, -1.4, 2.6, 1.6, 3.5, 6, 6), arc(9.8, -1.8, 2.6, 1.6, 3.4, 5.9, 6), [[-9, 8.6], [9, 8.6]], arc(-5, 8.6, 1.6, 6, 3.3, 5.6, 7), arc(-1.6, 8.6, 1.6, 6.6, 3.3, 5.6, 7), arc(1.8, 8.6, 1.6, 6, 3.3, 5.6, 7), arc(5, 8.6, 1.4, 4.6, 3.3, 5.6, 7)],
  den: [[[-10, 9], [-8, 3], [-3, 1], [4, .6], [9, 3.4], [10.4, 9]], arc(-3.4, 9, 2.6, 4.4, 3.2, 6.2, 8), arc(5.4, 9, 2, 3.4, 3.2, 6.2, 8), [[-2.2, 5.6], [-2.6, 8.8]], [[-4.4, 5.8], [-4.6, 8.8]], [[0, .4], [1.6, -2], [-.6, -4.4], [1.8, -7], [.4, -10]], [[3.2, .2], [4.2, -1.8], [2.8, -4], [4.6, -6.4]]],
  drop: [[[-1, 10], [-.6, 3], [-1.6, -1]], [[-.6, 3], [3, -1.6]], arc(1, -3.4, 7.4, 6.4, 3.14, 6.28, 14), arc(-3.9, -3.4, 2.4, 1.5, 0, 3.14, 6), arc(1, -3.4, 2.5, 1.5, 0, 3.14, 6), arc(5.9, -3.4, 2.4, 1.5, 0, 3.14, 6), arc(1, -3.4, 2.6, 6.4, 3.14, 6.28, 12), [[-6.2, -3], [2.4, 4]], [[8.2, -3], [4.4, 4]], [[1.6, 4], [5.4, 4], [5.4, 7.6], [1.6, 7.6], [1.6, 4]]],
  river: [[[-10, -7.4], [-6, -8], [-2.4, -7.6]], [[4.6, -7.6], [7, -8.2], [10, -7.4]], [[-2.4, -7.6], [-2.9, 3]], [[-.2, -7.4], [-.5, 2.4]], [[2.2, -7.4], [2.3, 2.8]], [[4.6, -7.6], [5.2, 3]], [[-3.6, -7.6], [-4, -2]], [[-10, 5], [-7, 3.8], [-4, 5], [-1, 3.8], [2, 5], [5, 3.8], [8, 5], [10, 4.2]], [[-10, 9.6], [-8.4, 6.8], [-6.6, 8], [-5, 6.6], [-3.6, 8.4], [-2, 9.8], [-10, 9.6]], [[-8.4, 6.8], [-7.6, 9.4]], [[-5, 6.6], [-5.4, 9.4]], [[2, 8.4], [5, 7.4], [8, 8.4]]],
  gate: [arc(0, -.5, 8.4, 8.4, 0, 6.3, 26), arc(0, -.5, 6, 6, 0, 6.3, 22), ...Array.from({ length: 10 }, (_, i) => { const a = i * .628; return [[Math.cos(a) * 8.4, -.5 + Math.sin(a) * 8.4], [Math.cos(a) * 10, -.5 + Math.sin(a) * 10]]; }), [[-7, 10], [7, 10]]],
  x: [[[-5, -5], [5, 5]], [[5, -5], [-5, 5]]],
  foot: [arc(0, 3.4, 3.4, 5.4, 0, 6.3, 12), [[-3, -3.6], [-4.4, -8]], [[0, -3.4], [0, -9.4]], [[3, -3.6], [4.4, -8]]],
  boot: [arc(-.4, -3.8, 3.6, 5.4, 0, 6.3, 12), arc(.2, 6.8, 2.6, 2.8, 0, 6.3, 10)],
  tooth: [[[-4, -8], [4, -8]], [[-4, -8], [-3, 0], [1.6, 9], [3.4, 0], [4, -8]]],
};
/** Draw one of them, `s` units to the box's tenth. */
const icon = K.icon = (c, id, x, y, s, ink = INK, w = 1, r = dice(id.length * 97 + id.charCodeAt(0))) => { c.strokeStyle = ink; for (const p of DRAW[id]) pen(c, p.map(([a, b]) => [x + a * s, y + b * s]), w, .35 * s, r); };

// ---- the paper with the land on it, made once while the game loads
let base = null, notes = null, noted = ''; const PX = 2, at = (x, z) => [(x - X0) * PX, (z - Z0) * PX];
const speck = (n, seed) => { const r = dice(seed), a = new Float32Array(n * n); for (let i = 0; i < a.length; i++) a[i] = r(); return (x, y) => { const i = Math.floor(x), j = Math.floor(y), u = x - i, v = y - j, s = t => t * t * (3 - 2 * t), q = (a1, b) => a[((a1 % n) + n) % n + n * (((b % n) + n) % n)]; return lerp(lerp(q(i, j), q(i + 1, j), s(u)), lerp(q(i, j + 1), q(i + 1, j + 1), s(u)), s(v)); }; };
K.make = () => {
  const w = W * PX, h = H * PX, HT = C.height(), CT = C.ctrl(), cv = document.createElement('canvas'); cv.width = w; cv.height = h; const c = cv.getContext('2d'), n1 = speck(64, 7), n2 = speck(64, 19); const cell = (x, z) => Math.min(2047, (x + 768) / .75 | 0) + 2048 * Math.min(2047, (z + 768) / .75 | 0), hy = (x, z) => HT[cell(x, z)], wood = (x, z) => CT[cell(x, z) * 4 + 2] / 255;
  // paper and watercolour, at a quarter of the size and then stretched: washes have soft edges anyway
  const q = 4, qw = w / q, qh = h / q, small = document.createElement('canvas'); small.width = qw; small.height = qh; const sc = small.getContext('2d'), im = sc.createImageData(qw, qh), d = im.data; const wash = (m, col, k, p) => { const e = 4 * m * (1 - m); const a = clamp(m * k + e * k * .75, 0, 1); for (let n = 0; n < 3; n++) p[n] = lerp(p[n], p[n] * col[n], a); };
  for (let j = 0; j < qh; j++) for (let i = 0; i < qw; i++) { const x = X0 + (i + .5) * q / PX, z = Z0 + (j + .5) * q / PX, g = n1(i * .021, j * .021), g2 = n2(i * .09, j * .09), g3 = n1(i * .43 + 9, j * .43), y = hy(x, z); const v = 1 + (g - .5) * .10 + (g2 - .5) * .05 + (g3 - .5) * .035, p = [234 * v, 222 * v, 194 * v]; const jx = (g2 - .5) * 10; wash(smooth(10.9, 9.5, hy(x + jx * .4, z + jx * .4)), [.60, .76, .84], .95, p); wash(smooth(.24, .62, wood(clamp(x + jx, X0, X1), clamp(z + jx, Z0, Z1)) + (g - .5) * .3), [.80, .87, .70], .62, p); wash(smooth(33, 46, y + (g - .5) * 8) * .8, [.90, .80, .66], .7, p); const ex = Math.min(i, qw - i) / qw, ey = Math.min(j, qh - j) / qh, edge = smooth(.05, 0, Math.min(ex, ey * 1.6) + (g2 - .5) * .025) * .26 + smooth(.5, 0, Math.hypot(ex, ey)) * .07; const fold = 1 - .10 * Math.exp(-(((i / qw - .5) * 150) ** 2)) + .05 * Math.exp(-(((i / qw - .508) * 150) ** 2)) - .09 * (Math.exp(-(((j / qh - .333) * 240) ** 2)) + Math.exp(-(((j / qh - .667) * 240) ** 2))), o = (j * qw + i) * 4; for (let n = 0; n < 3; n++) d[o + n] = p[n] * fold * (1 - edge * [.55, .72, 1][n]); d[o + 3] = 255; }
  sc.putImageData(im, 0, 0); c.imageSmoothingEnabled = true; c.imageSmoothingQuality = 'high'; c.drawImage(small, 0, 0, w, h); const r = dice(4711);
  // fibres in the paper
  c.globalAlpha = .10; for (let i = 0; i < 420; i++) { const x = r() * w, y = r() * h, a = r() * 6.3, l = 8 + r() * 26; c.strokeStyle = r() < .5 ? '#fffaf0' : '#7a6a4c'; c.lineWidth = .8; c.beginPath(); c.moveTo(x, y); c.quadraticCurveTo(x + Math.cos(a) * l * .5 + r() * 6, y + Math.sin(a) * l * .5, x + Math.cos(a) * l, y + Math.sin(a) * l); c.stroke(); } c.globalAlpha = 1; c.strokeStyle = INK;
  // everything drawn in ink stays inside the border
  c.save(); c.beginPath(); c.rect(31, 31, w - 62, h - 62); c.clip();
  // the river's two banks, then ripples
  const top = [], bot = []; for (let x = X0 + 2; x <= X1 - 2; x += 5) { let a = null, b = null, low = 99, lz = 0; for (let z = -130; z < 130; z += 2) { const y = hy(x, z); if (y < low) { low = y; lz = z; } } for (let z = lz; z > -150 && hy(x, z) < 10; z -= 1) a = z; for (let z = lz; z < 150 && hy(x, z) < 10; z += 1) b = z; if (a !== null && b !== null) { top.push(at(x, a)); bot.push(at(x, b)); } } pen(c, top, 2.6, 2.4, r); pen(c, bot, 3.2, 2.4, r); c.globalAlpha = .55; pen(c, bot.map(([x, y]) => [x, y + 6]), 1, 4, r);
  for (let i = 2; i < top.length - 3; i += 1) { const a = top[i][1], b = bot[i][1], n = Math.floor((b - a) / 17); for (let k = 1; k < n; k++) { if (r() < .60) continue; const x = top[i][0] + r() * 8, y = lerp(a, b, k / n) + (r() - .5) * 5, l = 12 + r() * 16; pen(c, [[x, y], [x + l * .3, y - 2], [x + l * .6, y + 1.4], [x + l, y]], 1.2, .8, r); } } c.globalAlpha = 1;
  // slopes: short strokes that run downhill, thicker where it is steep
  for (let z = Z0 + 8; z < Z1 - 6; z += 8) for (let x = X0 + 8; x < X1 - 6; x += 8) { const px = x + (r() - .5) * 7, pz = z + (r() - .5) * 7, gx = (hy(px + 3, pz) - hy(px - 3, pz)) / 6, gz = (hy(px, pz + 3) - hy(px, pz - 3)) / 6, s = Math.hypot(gx, gz); if (s < .27 || hy(px, pz) < 12 || wood(px, pz) > .5 && s < .55) continue; const l = clamp(s * 15, 4, 13), [a, b] = at(px, pz), ux = -gx / s, uz = -gz / s; c.globalAlpha = clamp(.25 + s * .7, 0, .8); pen(c, [[a, b], [a + ux * l + (r() - .5) * 3, b + uz * l], [a + ux * l * 2, b + uz * l * 2]], .8 + s * 1.7, 1.2, r); } c.globalAlpha = 1;
  // trees, back to front so the near ones cover the far ones
  for (let z = Z0 + 14; z < Z1 - 6; z += 15) for (let x = X0 + 10; x < X1 - 8; x += 17) { const px = x + (r() - .5) * 13 + (z % 2) * 4, pz = z + (r() - .5) * 9, f = wood(px, pz), k = r(); if (f < .34 || k > .35 + f * .75 || hy(px, pz) < 11) { if (f < .1 && k < .10 && hy(px, pz) > 11.4) { const [a, b] = at(px, pz); c.globalAlpha = .6; for (const u of [-1, 0, 1]) pen(c, [[a + u * 2, b], [a + u * 6, b - 9 - r() * 4]], 1.1, .8, r); c.globalAlpha = 1; } continue; }
    const [a, b] = at(px, pz), s = 11 + r() * 5, conifer = hy(px, pz) > 34 ? k < .5 : k < .22; c.fillStyle = conifer ? '#c3c79f' : '#cdd0a6'; c.strokeStyle = INK; if (conifer) { const p = [[a - s * .72, b + s * .4], [a - s * .18, b - s * .5], [a, b - s * 1.5], [a + s * .2, b - s * .5], [a + s * .72, b + s * .4]]; c.beginPath(); p.forEach(([u, v], i) => i ? c.lineTo(u, v) : c.moveTo(u, v)); c.fill(); pen(c, p, 1.5, 1.2, r); pen(c, [[a - s * .72, b + s * .4], [a + s * .72, b + s * .4]], 1.3, 1, r); pen(c, [[a, b + s * .4], [a, b + s * .9]], 1.8, .5, r); }
    else { const p = []; const m = 7; for (let i = 0; i <= m * 3; i++) { const t = 2.5 + i / (m * 3) * 4.45, q2 = 1 + .16 * Math.abs(Math.sin(i / 3 * Math.PI)); p.push([a + Math.cos(t) * s * q2, b - s * .5 + Math.sin(t) * s * .82 * q2]); } c.beginPath(); p.forEach(([u, v], i) => i ? c.lineTo(u, v) : c.moveTo(u, v)); c.closePath(); c.fill(); pen(c, p, 1.4, 1, r); pen(c, [[a - 1.5, b + s * .22], [a - 1, b + s * .9]], 1.7, .5, r); c.globalAlpha = .5; pen(c, [[a + s * .2, b - s * .1], [a + s * .62, b - s * .35]], 1, .8, r); pen(c, [[a + s * .1, b + s * .14], [a + s * .7, b - s * .08]], 1, .8, r); c.globalAlpha = 1; } }
  c.restore();
  // the border, ruled by hand
  c.strokeStyle = INK; const bx = (m, lw) => { const s = 40, e = (a, b) => Array.from({ length: s + 1 }, (_, i) => [lerp(a[0], b[0], i / s), lerp(a[1], b[1], i / s)]); for (const [a, b] of [[[m, m], [w - m, m]], [[w - m, m], [w - m, h - m]], [[w - m, h - m], [m, h - m]], [[m, h - m], [m, m]]]) pen(c, e(a, b), lw, 1.8, r); }; bx(20, 2.6); bx(29, 1.1);
  base = cv; noted = '';
};
/** Clear a soft patch of paper, so words and drawings can be read on top of the trees. */
const patch = (c, x, y, rx, ry, k = 1) => { c.save(); c.translate(x, y); c.scale(rx, ry); const g = c.createRadialGradient(0, 0, 0, 0, 0, 1); g.addColorStop(0, `rgba(234,223,196,${.96 * k})`); g.addColorStop(.62, `rgba(234,223,196,${.88 * k})`); g.addColorStop(1, 'rgba(234,223,196,0)'); c.fillStyle = g; c.beginPath(); c.arc(0, 0, 1, 0, 7); c.fill(); c.restore(); };
/** What you have written on it. `u` makes the writing bigger on a small screen. */
const jot = (list, u) => {
  if (!notes) { notes = document.createElement('canvas'); notes.width = W * PX; notes.height = H * PX; } const c = notes.getContext('2d'), w = notes.width, h = notes.height; c.clearRect(0, 0, w, h); const put = (x, z) => { const p = at(x, z); return p; };
  { const x = 122, y = h - 122; patch(c, x, y, 120, 112, .8); icon(c, 'x', x, y, 0, INK); c.strokeStyle = INK; const r = dice(3); pen(c, arc(x, y, 46, 46, 0, 6.29, 30), 1.8, 1.4, r); for (let i = 0; i < 4; i++) { const a = i * Math.PI / 2, s = i === 3 ? 62 : 46; pen(c, [[x + Math.cos(a + 1.57) * 8, y + Math.sin(a + 1.57) * 8], [x + Math.cos(a) * s, y + Math.sin(a) * s], [x + Math.cos(a - 1.57) * 8, y + Math.sin(a - 1.57) * 8]], 1.9, 1, r); } write(c, 'N', x, y - 72, 24, { al: 'center' }); }
  { const s = 15 * u, x = w - 58, y = h - 62; patch(c, x - 70 * u, y - 20 * u, 150 * u, 58 * u, .9); const a = write(c, 'a long walk', x, y - 30 * u, s, { al: 'right' }), b = write(c, 'a real risk', x, y, s, { al: 'right' }); icon(c, 'boot', x - Math.max(a, b) - 20 * u, y - 37 * u, 1.15 * u, INK, 2.1); icon(c, 'tooth', x - Math.max(a, b) - 20 * u, y - 7 * u, 1.15 * u, RED, 2.5); }
  const word = (p, t, dy, size, o = {}) => write(c, t, p[0], p[1] + dy, size, { al: 'center', halo: 'rgba(234,223,196,.9)', ...o });
  for (const m of list) {
    const p = put(m.x, m.z), S = m.big ? 1.25 : 1; const lines = (m.lines || []).filter(Boolean), sz = 17 * u, lw = Math.max(0, ...lines.map((t, i) => K.wide(t, i ? sz * .86 : sz))); const half = Math.max(lw / 2, 40), low = m.site ? 80 : 46, up = m.site ? 14 : 0; const cx = clamp(p[0], half + 44, w - half - 44); if (m.kind === 'x') { icon(c, 'x', p[0], p[1], 2.1, RED, 4.4); continue; }
    if (m.site) { patch(c, p[0], p[1] - up, 84, 80, 1); if (lines.length) patch(c, cx, p[1] + low + (lines.length + (m.feet && !m.done ? 1 : 0)) * 12 * u - 12, half + 40, 20 + lines.length * 20 * u, .9); } else patch(c, p[0], p[1], 52, 48, .9);
    icon(c, m.kind, p[0], p[1] - up, (m.site ? 4 : 2.5) * S, m.done ? '#9a8f77' : INK, m.site ? 2.7 : 2.3); if (m.site && !m.done) { c.strokeStyle = RED; c.globalAlpha = .85; pen(c, arc(p[0], p[1] - up, 61, 57, -1.9, 4.75, 28), 3.2, 3.6, dice(m.kind.charCodeAt(1))); c.globalAlpha = 1; }
    if (m.done) { c.strokeStyle = RED; pen(c, [[p[0] - 26, p[1] + 2], [p[0] - 6, p[1] + 26], [p[0] + 46, p[1] - 48]], 6, 2, dice(5)); }
    lines.forEach((t, i) => write(c, t, cx, p[1] + low + i * 25 * u + (u - 1) * 14, i ? sz * .86 : sz, { al: 'center', ink: m.done ? '#7d735d' : INK, halo: 'rgba(234,223,196,.85)' }));
    if (m.feet && !m.done) { const n = m.feet + m.teeth, s = 1.15 * u, g = 25 * u, y = p[1] + low + lines.length * 25 * u + (u - 1) * 14 + 2; let x = cx - (n - 1 + (m.teeth ? .5 : 0)) * g / 2; for (let i = 0; i < m.feet; i++, x += g) icon(c, 'boot', x, y, s, INK, 2.1); if (m.teeth) x += g * .5; for (let i = 0; i < m.teeth; i++, x += g) icon(c, 'tooth', x, y, s, RED, 2.5); }
  }
};
/** Draw the map into a canvas on the page. `v` = { marks, route, me: [x, z, yaw], ghost } */
K.show = (cv, v) => {
  const r = cv.getBoundingClientRect(), dpr = Math.min(devicePixelRatio || 1, 2), w = Math.round(r.width * dpr), h = Math.round(w * H / W); if (!w || !base) return; if (cv.width !== w || cv.height !== h) { cv.width = w; cv.height = h; } const u = clamp(800 / r.width, 1, 2.1), id = u.toFixed(2) + JSON.stringify(v.marks); if (id !== noted) { noted = id; jot(v.marks, u); }
  const c = cv.getContext('2d'), k = w / (W * PX); c.setTransform(1, 0, 0, 1, 0, 0); c.imageSmoothingEnabled = true; c.imageSmoothingQuality = 'high'; c.drawImage(base, 0, 0, w, h); c.setTransform(k, 0, 0, k, 0, 0); const P = p => at(p[0], p[1]);
  if (v.route && v.route.length > 1) { c.strokeStyle = BLUE; c.globalAlpha = .9; c.lineWidth = 5.6 * Math.max(.7, Math.min(u, 1.4)); c.lineCap = 'round'; c.lineJoin = 'round'; c.setLineDash([.1, 12 * Math.max(.7, Math.min(u, 1.4))]); c.beginPath(); v.route.forEach((p, i) => { const q = P(p); i && !p[2] ? c.lineTo(...q) : c.moveTo(...q); }); c.stroke(); c.setLineDash([]); c.globalAlpha = 1; }
  c.setTransform(1, 0, 0, 1, 0, 0); c.drawImage(notes, 0, 0, w, h); c.setTransform(k, 0, 0, k, 0, 0);
  if (v.me) { const [x, y] = P(v.me), s = 1.5 * u; c.save(); c.translate(x, y); c.rotate(-v.me[2]); c.fillStyle = BLUE; c.strokeStyle = '#f6efdc'; c.lineWidth = 5; c.lineJoin = 'round'; c.beginPath(); c.moveTo(0, -13 * s); c.lineTo(8.5 * s, 9 * s); c.lineTo(0, 4.5 * s); c.lineTo(-8.5 * s, 9 * s); c.closePath(); c.stroke(); c.fill(); c.restore(); }
};
})();
