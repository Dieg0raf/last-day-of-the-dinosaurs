// node render.cjs <game folder> <folder for the parts> <shot> : draws a whole shot, two seconds a part, so that an interrupted
// run carries on where it stopped. W, H, FPS, N (looks at each picture). Needs ffmpeg; set FFMPEG if it is not on your path.
const { launch } = require('../browser.cjs'), http = require('http'), fs = require('fs'), path = require('path'), { spawn } = require('child_process');
const [root, dir, shot] = process.argv.slice(2), W = +process.env.W || 2560, H = +process.env.H || 1440, FPS = +process.env.FPS || 60, N = +process.env.N || 4, PART = 2 * FPS;
(async () => {
  fs.mkdirSync(dir, { recursive: true }); let ff = null; const err = [];
  const s = await new Promise(r => { const h = http.createServer((q, a) => { if (q.method === 'POST') { q.on('data', d => { if (!ff.stdin.write(d)) { q.pause(); ff.stdin.once('drain', () => q.resume()); } }); q.on('end', () => a.end('ok')); return; } fs.readFile(path.join(root, q.url.split('?')[0]), (e, b) => { a.writeHead(e ? 404 : 200, { 'content-type': q.url.endsWith('html') ? 'text/html' : 'text/javascript' }); a.end(b || ''); }); }).listen(0, () => r(h)); });
  const b = await launch(), p = await (await b.newContext({ viewport: { width: 640, height: 360 } })).newPage(); p.on('pageerror', e => err.push(e.message)); await p.goto(`http://localhost:${s.address().port}/tools/film/page.html`); const total = Math.round(await p.evaluate(([w, h, n]) => { LA.film.init(w, h); return LA.shots[n].D; }, [W, H, shot]) * FPS), t0 = Date.now(); let drawn = 0;
  for (let k = 0; k * PART < total; k++) {
    const out = path.join(dir, `${shot}-${String(k).padStart(2, '0')}.mov`); if (fs.existsSync(out)) continue; const tmp = out + '.part.mov';
    ff = spawn(process.env.FFMPEG || 'ffmpeg', ['-y', '-loglevel', 'error', '-f', 'rawvideo', '-pix_fmt', 'x2bgr10le', '-s', `${W}x${H}`, '-r', FPS, '-i', '-', '-vf', 'vflip,scale=out_color_matrix=bt709:out_range=tv', '-c:v', 'prores_ks', '-profile:v', '3', '-pix_fmt', 'yuv422p10le', '-colorspace', 'bt709', '-color_primaries', 'bt709', '-color_trc', 'bt709', tmp], { stdio: ['pipe', 'inherit', 'inherit'] }); const done = new Promise((r, no) => ff.on('close', c => c ? no(Error('ffmpeg ' + c)) : r()));
    for (let f = k * PART; f < Math.min(total, (k + 1) * PART); f++) { await p.evaluate(async ([n, t, N, f, open]) => { LA.film.frame(n, t, { n: N, open, number: f, tiles: 6 }); await LA.film.send('/frame'); }, [shot, (f + .5) / FPS, N, f, .5 / FPS]); drawn++; }
    ff.stdin.end(); await done; fs.renameSync(tmp, out); console.log(shot, 'part', k, 'of', Math.ceil(total / PART), ((Date.now() - t0) / drawn / 1000).toFixed(2), 's a picture', err.length ? err[0] : '');
  }
  await b.close(); s.close();
})().catch(e => { console.error(String(e.stack || e).slice(0, 2000)); process.exit(1); });
