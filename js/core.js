// The doorway to the Rust simulation. Arrays are read straight out of its memory, without copying.
(() => {
const C = LA.core = { ready: false }; let x, mem;
C.start = async () => {
  if (typeof WebAssembly !== 'object') throw new Error('This browser has WebAssembly switched off, and the game needs it.');
  const { instance } = await WebAssembly.instantiate(LA.bytes(LA.wasm), {}); LA.wasm = null; x = instance.exports; mem = x.memory; x.init(); C.ready = true;
};
/** Views go stale when the memory grows, so make a new one each time; it costs next to nothing. */
const f32 = (p, n) => new Float32Array(mem.buffer, p, n), u8 = (p, n) => new Uint8Array(mem.buffer, p, n), u32 = (p, n) => new Uint32Array(mem.buffer, p, n);
C.input = () => f32(x.input(), 32); C.out = () => f32(x.out(), 128); C.frame = () => x.frame();
C.height = () => f32(x.ptr(0), 2048 * 2048); C.ctrl = () => u8(x.ptr(1), 2048 * 2048 * 4); C.aux = () => u8(x.ptr(2), 1024 * 1024 * 4); C.far = () => f32(x.ptr(3), 512 * 512);
C.ANIMALS = 137;   // the last row is you
 C.bones = () => f32(x.ptr(4), C.ANIMALS * 32 * 12); C.inst = () => f32(x.ptr(5), x.len(5)); C.TABS = 142; C.tab = () => u32(x.ptr(6), C.TABS * 2);
C.events = n => f32(x.ptr(7), n * 8); C.particles = n => f32(x.ptr(8), n * 8); C.chunks = n => f32(x.ptr(9), n * 8); C.eyes = n => f32(x.ptr(10), n * 12); C.lights = n => f32(x.ptr(11), n * 4); C.rocks = n => f32(x.ptr(12), n * 16); C.hits = n => f32(x.ptr(16), n * 8); C.trails = n => f32(x.ptr(17), n * 12); C.heard = n => f32(x.ptr(18), n * 8);
C.cover = (bx, bz) => { const n = x.cover_block(bx, bz); return f32(x.ptr(14), n * 4); };
C.coverWide = (bx, bz) => { const n = x.cover_wide_block(bx, bz); return f32(x.ptr(14), n * 4); };
C.casters = (c, r, ru, right, up, reach, lod, flags) => x.casters(c[0], c[1], c[2], r, ru, right[0], right[1], right[2], up[0], up[1], up[2], reach, lod, flags);
C.dirty = () => { const n = x.dirty(); return n ? Array.from(u32(x.ptr(13), n * 4)) : null; };
/** Put on a suit: where its joints are, and how its own rest pose differs from the clips' one. */
C.wear = (rest, turn) => { const r = f32(x.ptr(15), 26 * 7); r.set(rest, 0); r.set(turn, 78); x.command(13, 0, 0, 0); };
C.animal = i => Array.from(f32(x.animal(i), 6)); C.h = (px, pz) => x.height(px, pz); C.lit = (p, d) => x.lit(p[0], p[1], p[2], d[0], d[1], d[2]); C.command = (k, a = 0, b = 0, c = 0) => x.command(k, a, b, c);
})();
