// The Last Afternoon. Everything hangs off one object, LA. Plain scripts, no build step: read them in the order
// index.html loads them. The simulation (land, animals, plants, physics) is Rust compiled to WebAssembly, see rust/.
'use strict';
window.LA = {
  packs: {}, glsl: {}, wasm: null,
  /** Each file in data/ calls this once: a name, a small description, and its binary parts as base64. */
  pack(name, head, bufs) { LA.packs[name] = { head, bufs }; },
};
LA.clamp = (v, a, b) => v < a ? a : v > b ? b : v;
LA.lerp = (a, b, t) => a + (b - a) * t;
LA.smooth = (a, b, v) => { const t = LA.clamp((v - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); };
LA.damp = (a, b, k, dt) => LA.lerp(b, a, Math.exp(-k * dt));
LA.bytes = s => {
  if (Uint8Array.fromBase64) return Uint8Array.fromBase64(s);
  const t = atob(s), a = new Uint8Array(t.length); for (let i = 0; i < t.length; i++) a[i] = t.charCodeAt(i); return a;
};
LA.phone = matchMedia('(pointer: coarse)').matches && Math.min(screen.width, screen.height) < 900;
