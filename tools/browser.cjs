// What every tool here shares: a small web server for a folder, and a browser with the graphics card switched on.
// BROWSER=firefox picks Firefox; anything else is Chromium.
const { chromium, firefox } = require('playwright-core'), http = require('http'), fs = require('fs'), path = require('path');
const TYPE = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.jpg': 'image/jpeg', '.png': 'image/png', '.mp4': 'video/mp4' };
exports.game = path.resolve(__dirname, '..');
exports.firefox = process.env.BROWSER === 'firefox';
exports.launch = (ff = exports.firefox) => ff ? firefox.launch({ headless: true }) : chromium.launch({ headless: true, channel: 'chromium', args: ['--enable-gpu', '--ignore-gpu-blocklist', '--mute-audio', ...(process.platform === 'darwin' ? ['--use-angle=metal'] : [])] });
/** Serves `root`. Answers part requests too, because browsers ask for films in parts. */
exports.serve = (root = exports.game) => new Promise(ready => {
  const s = http.createServer((q, a) => {
    const f = path.join(root, path.normalize(decodeURIComponent(q.url.split('?')[0])));
    fs.stat(f, (e, st) => {
      if (e || !st.isFile()) { a.writeHead(404); return a.end(); }
      const m = /bytes=(\d+)-(\d*)/.exec(q.headers.range || ''), i = m ? +m[1] : 0, j = m && m[2] ? +m[2] : st.size - 1;
      a.writeHead(m ? 206 : 200, { 'content-type': TYPE[path.extname(f)] || 'application/octet-stream', 'accept-ranges': 'bytes', 'content-length': j - i + 1, ...(m ? { 'content-range': `bytes ${i}-${j}/${st.size}` } : {}) });
      fs.createReadStream(f, { start: i, end: j }).on('error', () => a.destroy()).pipe(a).on('error', () => { });
    });
  }).listen(0, '127.0.0.1', () => ready(s));
});
