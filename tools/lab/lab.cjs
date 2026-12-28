// Animal lab: photographs animals on a plain floor, many poses to a sheet, in a few seconds.
//   node lab.cjs <game folder> <out.jpg> '<json or file>'    (first: cd rust && cargo build --release --example lab)
//   json = {cols, w, h, cells:[{k:'rex', v:1.7, turn, s, warm, n:8 (frames), every, az, up, aim, d, fov, clay:1, lod, bind:1, want:{neck:.2,…}, label}]}
//   az 90 = its left side, 0 = from the front; floor squares are 1 m; the post is 1.8 m tall
const fs = require('fs'), path = require('path'), { execFileSync } = require('child_process');
const { launch } = require('../browser.cjs'); const [root, out, raw] = process.argv.slice(2), J = JSON.parse(fs.existsSync(raw) ? fs.readFileSync(raw, 'utf8') : raw);
const D = { rex: [12.5, 1.9], trike: [9, 1.4], edmo: [12, 1.9], alamo: [25, 3.6], raptor: [4.6, .85], stru: [5, 1.15], pachy: [4.8, .85], quet: [13, 0] };
(async () => {
  const cells = J.cells, spec = cells.map(c => [(c.bind ? 'bind:' : '') + c.k, c.s || 1, c.v || 0, c.turn || 0, c.warm ?? 6, c.n || 1, c.every || .1, ...Object.entries(c.want || {}).map(([a, b]) => a + '=' + b)].join(' ')).join('\n');
  const tmp = path.join(require('os').tmpdir(), 'lab' + process.pid); fs.writeFileSync(tmp + '.txt', spec); execFileSync(process.env.LAB || path.join(root, 'rust/target/release/examples/lab'), [tmp + '.txt', tmp + '.bin']); const bin = fs.readFileSync(tmp + '.bin'); fs.rmSync(tmp + '.txt'); fs.rmSync(tmp + '.bin');
  const kinds = [...new Set(cells.map(c => c.k))], W = J.w || 420, H = J.h || 260, cols = J.cols || 8, tot = cells.reduce((s, c) => s + (c.n || 1), 0), rows = Math.ceil(tot / cols);
  const b = await launch(), p = await (await b.newContext({ viewport: { width: W * cols, height: H * rows } })).newPage(); p.on('pageerror', e => console.log('ERR', e.message)); p.on('console', m => console.log(m.text()));
  await p.setContent(`<body style="margin:0;background:#888"><canvas id=c width=${W * cols} height=${H * rows} style="display:block"></canvas><div id=l></div>`); await p.evaluate(() => { window.LA = { packs: {}, pack(n, h, b) { LA.packs[n] = { head: h, bufs: b }; } }; }); for (const k of kinds.concat(['kin'].map(() => null).filter(Boolean))) await p.addScriptTag({ path: path.join(root, 'data/a_' + k + '.js') }); await p.addScriptTag({ path: path.join(root, 'data/skin.js') });
  await p.addScriptTag({ path: path.join(__dirname, 'page.js') }); await p.evaluate(a => window.draw(a), { cells: cells.map(c => ({ ...c, d: c.d || D[c.k][0], aim: c.aim ?? D[c.k][1] })), W, H, cols, rows, bones: bin.toString('base64') }); fs.mkdirSync(path.dirname(out), { recursive: true }); await p.screenshot({ path: out, type: out.endsWith('png') ? 'png' : 'jpeg', ...(out.endsWith('png') ? {} : { quality: 88 }) }); await b.close(); console.log('saved', out, W * cols + 'x' + H * rows);
})().catch(e => { console.error(e); process.exit(1); });
