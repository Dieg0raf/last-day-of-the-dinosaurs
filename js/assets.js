// Turns the packed files into textures and meshes on the graphics card.
(() => {
const G = LA.gl, A = LA.assets = { trees: [], solids: [], ferns: [], beasts: [], heroes: {}, gear: {}, props: {}, wild: [] };
A.files = ['skin', 'a_rex', 'a_trike', 'a_edmo', 'a_pachy', 'a_stru', 'a_quet', 'a_raptor', 'a_alamo', 't_jaca', 't_pine', 't_fir', 't_isl1', 't_isl2', 't_smal', 't_pach', 't_shru', 'far', 'solids', 'cover', 'ground', 'gear', 'props', 'sky', 'wild', 'found', 'kit'];
A.sizes = {};   // filled in by manifest.js, so the loading bar is honest
const TREE = ['jaca', 'pine', 'fir', 'isl1', 'isl2', 'smal', 'pach', 'shru'], KIND = ['rex', 'trike', 'edmo', 'pachy', 'stru', 'quet', 'raptor', 'alamo'];
const script = src => new Promise((ok, no) => { const s = document.createElement('script'); s.src = src; s.onload = () => ok(s.remove()); s.onerror = () => no(new Error('A game file did not arrive: ' + src)); document.head.append(s); });
/** Fetch a data file, trying again twice before giving up. */
const fetchPack = async n => { for (let k = 0; ; k++) { try { return await script('data/' + n + '.js'); } catch (e) { if (k === 2) throw e; await new Promise(r => setTimeout(r, 600 * (k + 1))); } } };
A.load = async (max, step) => {
  const gl = G.gl, small = max < 2048, SR = { srgb: true }, LINRGB = 'o=vec4(lin(texture(A,uv).rgb),texture(B,uv).r);', RAW = 'o=texture(A,uv);', SOLID = 'o=vec4(lin(texture(A,uv).rgb),1.);';
  const mesh = (vb, ib, h, attrs) => ({ lo: h.lo, hi: h.hi, make: e => ({ n: e.ni, vao: G.vao(vb, ib, attrs(e.off), [4, 5]), at: e.off[e.off.length - 1] }) });
  const stand = o => [[0, 4, gl.UNSIGNED_SHORT, true, 8, o[0]], [1, 4, gl.BYTE, true, 4, o[1]], [2, 2, gl.UNSIGNED_SHORT, true, 4, o[2]], [3, 4, gl.BYTE, true, 4, o[3]]];
  const buffers = b => { const u = LA.bytes(b); return [G.buffer(u), G.buffer(u, gl.ELEMENT_ARRAY_BUFFER)]; };
  const im = (p, k, m = max) => G.image(p, k, m), sz = q => [q.width, q.height];
  const build = {
    async skin() { for (const k of ['h', 'b']) { const a = await im('skin', k, small ? 512 : 1024); A['skin_' + k] = G.join([a], ...sz(a), RAW, { wrap: true }); } },
    async tree(n) {
      const P = LA.packs['t_' + n], h = P.head, [vb, ib] = buffers(P.bufs.bin); const [a, nn, m, ba, bn] = await Promise.all([im('t_' + n, 'a'), im('t_' + n, 'n', max / 2), im('t_' + n, 'm'), h.wood && im('t_' + n, 'ba'), h.wood && im('t_' + n, 'bn')]);
      const M = mesh(vb, ib, h, stand), T = { name: n, lo: h.lo, hi: h.hi, lods: h.lods.map(l => ({ leaf: M.make(l.leaf), wood: l.wood && M.make(l.wood) })) }; const s = sz(a); T.a = G.join([a, m], ...s, LINRGB, SR); T.n = G.join([nn], ...sz(nn), RAW); if (ba) { T.ba = G.join([ba], ...sz(ba), SOLID, { ...SR, wrap: true }); T.bn = G.join([bn], ...sz(bn), RAW, { wrap: true }); } A.trees[TREE.indexOf(n)] = T;
    },
    async far() { const [a, n, m] = await Promise.all([im('far', 'a'), im('far', 'n', max / 2), im('far', 'm')]); const s = sz(a); A.far = { size: new Float32Array(LA.packs.far.head.size), a: G.join([a, m], ...s, LINRGB, SR), n: G.join([n], ...sz(n), RAW) }; },
    async set(pack, out) {
      const P = LA.packs[pack], [vb, ib] = buffers(P.bufs.bin), tex = {}; const keys = [...new Set(P.head.items.map(i => i.tex))];
      await Promise.all(keys.map(async k => { const cut = !!P.bufs[k + '_m'], [a, n, m] = await Promise.all([im(pack, k + '_a'), im(pack, k + '_n'), cut && im(pack, k + '_m')]); const s = sz(a); tex[k] = { a: G.join(cut ? [a, m] : [a], ...s, cut ? LINRGB : SOLID, { ...SR, wrap: true }), n: G.join([n], ...sz(n), RAW, { wrap: true }) }; }));
      P.head.items.forEach((h, i) => { const M = mesh(vb, ib, h, stand), o = { name: h.name, lo: h.lo, hi: h.hi, ...tex[h.tex], lods: h.lods.map(M.make) }; if (Array.isArray(out)) out[i] = o; else out[h.name] = o; });
    },
    async beast(n) {
      const P = LA.packs['a_' + n], [vb, ib] = buffers(P.bufs.bin), [a, nn, m] = await Promise.all([im('a_' + n, 'a'), im('a_' + n, 'n'), im('a_' + n, 'm')]); const s = sz(a), s2 = sz(nn);
      const attrs = o => [[0, 4, gl.UNSIGNED_SHORT, true, 8, o[0]], [1, 4, gl.BYTE, true, 4, o[1]], [2, 2, gl.UNSIGNED_SHORT, true, 4, o[2]], [3, 4, gl.UNSIGNED_BYTE, false, 4, o[3]], [6, 4, gl.UNSIGNED_BYTE, true, 4, o[4]]];
      const M2 = m.close ? await createImageBitmap(m) : m, B = { name: n, lods: P.head.lods.map(h => { const e = mesh(vb, ib, h, attrs).make(h); e.lo = h.lo; e.hi = h.hi; return e; }) }; B.a = G.join([a, m], ...s, LINRGB, SR); B.n = G.join([nn, M2], ...s2, 'o=vec4(texture(A,uv).rgb,texture(B,uv).g);'); A.beasts[KIND.indexOf(n)] = B;
    },
    async hero(n) {
      const P = LA.packs['h_' + n], h = P.head, [vb, ib] = buffers(P.bufs.bin), [a, nn, m] = await Promise.all([im('h_' + n, 'a'), im('h_' + n, 'n'), im('h_' + n, 'm')]), o = h.off;
      const H = A.heroes[n] = { rest: h.rest, turn: h.turn, lo: h.lo, hi: h.hi, n: h.ni, at: o[5], vao: G.vao(vb, ib, [[0, 4, gl.UNSIGNED_SHORT, true, 8, o[0]], [1, 4, gl.BYTE, true, 4, o[1]], [2, 2, gl.UNSIGNED_SHORT, true, 4, o[2]], [3, 4, gl.UNSIGNED_BYTE, false, 4, o[3]], [6, 4, gl.UNSIGNED_BYTE, true, 4, o[4]]]) };
      H.a = G.join([a], ...sz(a), SOLID, SR); H.nm = G.join([nn], ...sz(nn), RAW); H.m = G.join([m], ...sz(m), RAW);
    },
    async wild() { const P = LA.packs.wild, [vb, ib] = buffers(P.bufs.bin), bare = o => [[0, 4, gl.UNSIGNED_SHORT, true, 8, o[0]], [1, 4, gl.BYTE, true, 4, o[1]]]; A.wild = P.head.items.map(h => ({ name: h.name, lo: h.lo, hi: h.hi, lods: h.lods.map(l => { const e = {}; for (const k in l) e[k] = mesh(vb, ib, h, k === 'rock' ? bare : stand).make(l[k]); return e; }) })); },
    async cover() { await build.set('cover', A.ferns); const [a, n, m] = await Promise.all([im('cover', 'ca'), im('cover', 'cn'), im('cover', 'cm')]); const s = sz(a), z = LA.packs.cover.head.size; A.cards = { size: new Float32Array(z.flat()), a: G.join([a, m], ...s, LINRGB, SR), n: G.join([n], ...sz(n), RAW) }; },
    async ground() {
      const s = small ? 512 : 1024, o = { mips: true, wrap: true, layers: 8, aniso: small ? 4 : 8 }; A.gA = G.texture(s, s, gl.SRGB8_ALPHA8, gl.RGBA, gl.UNSIGNED_BYTE, o); A.gN = G.texture(s, s, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, o);
      await Promise.all([...Array(8).keys()].map(async i => { const [a, n] = await Promise.all([im('ground', 'a' + i, s), im('ground', 'n' + i, s)]); G.join([a], s, s, SOLID, { into: A.gA, layer: i }); G.join([n], s, s, RAW, { into: A.gN, layer: i }); })); G.mips(A.gA, gl.TEXTURE_2D_ARRAY); G.mips(A.gN, gl.TEXTURE_2D_ARRAY);
    },
    async sky() { const [a, b] = await Promise.all([im('sky', 'a', G.maxTex), im('sky', 'b', G.maxTex)]), z = new Blob([LA.bytes(LA.packs.sky.bufs.mid)]).stream().pipeThrough(new DecompressionStream('gzip')); A.sky = { ...LA.packs.sky.head, a, b, mid: new Uint8Array(await new Response(z).arrayBuffer()) }; },
    async kit() { await build.props('kit'); const im8 = await Promise.all([0, 1, 2, 3, 4, 5].map(i => im('kit', 'd' + i))), s = im8[0].width; A.kitT = G.texture(s, s, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, { mips: true, wrap: true, layers: 6, aniso: 4 }); im8.forEach((d, i) => G.join([d], s, s, RAW, { into: A.kitT, layer: i })); G.mips(A.kitT, gl.TEXTURE_2D_ARRAY); },
    async props(pack = 'props') { const P = LA.packs[pack], [vb, ib] = buffers(P.bufs.bin), at = o => [[0, 4, gl.UNSIGNED_SHORT, true, 8, o[0]], [1, 4, gl.BYTE, true, 4, o[1]], [2, 4, gl.UNSIGNED_BYTE, true, 4, o[2]], [3, 4, gl.UNSIGNED_BYTE, true, 4, o[3]]]; const raw = pack === 'kit' && LA.bytes(P.bufs.bin); for (const h of P.head.items) { const e = h.lods[0]; A.props[h.name] = { raw: raw && { b: raw, ...e }, lo: h.lo, hi: h.hi, n: e.ni, at: e.off[4], vao: G.vao(vb, ib, at(e.off)) }; } },
  };
  const how = n => n === 'skin' ? build.skin() : n.startsWith('a_') ? build.beast(n.slice(2)) : n.startsWith('h_') ? build.hero(n.slice(2)) : n.startsWith('t_') ? build.tree(n.slice(2)) : n === 'solids' ? build.set('solids', A.solids) : n === 'gear' || n === 'found' ? build.set(n, A.gear) : build[n]();
  /** A suit that was not loaded at the start. */
  A.suit = async n => { if (!A.heroes[n]) { await fetchPack('h_' + n); await build.hero(n); delete LA.packs['h_' + n]; G.forget(); } return A.heroes[n]; };
  const total = A.files.reduce((s, n) => s + (A.sizes[n] || 1), 0); let done = 0; const todo = [...A.files];
  const one = async () => { while (todo.length) { const n = todo.shift(); await fetchPack(n); done += (A.sizes[n] || 1) * .8; step(done / total, n); await how(n); delete LA.packs[n]; done += (A.sizes[n] || 1) * .2; step(done / total, n); } };
  await Promise.all([one(), one(), one(), one()]);
};
})();
