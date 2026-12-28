// Small helpers over WebGL2: programs, textures, targets, and packing two or three pictures into one texture.
(() => {
const { bytes } = LA, G = LA.gl = {}; let gl;
G.start = canvas => {
  const o = { alpha: false, depth: false, stencil: false, antialias: false, powerPreference: 'high-performance', preserveDrawingBuffer: false };
  gl = G.gl = canvas.getContext('webgl2', o); if (!gl) throw new Error('This browser has no WebGL 2, which the game needs to draw anything.');
  G.floatRT = !!gl.getExtension('EXT_color_buffer_float'); G.halfRT = G.floatRT || !!gl.getExtension('EXT_color_buffer_half_float'); if (!G.halfRT) throw new Error('This graphics card cannot draw into high-range pictures, which the game needs.');
  gl.getExtension('OES_texture_float_linear'); G.aniso = gl.getExtension('EXT_texture_filter_anisotropic'); G.par = gl.getExtension('KHR_parallel_shader_compile'); G.timer = gl.getExtension('EXT_disjoint_timer_query_webgl2');
  G.maxTex = gl.getParameter(gl.MAX_TEXTURE_SIZE); G.HDR = G.floatRT ? gl.R11F_G11F_B10F : gl.RGBA16F; G.HDRf = G.floatRT ? gl.RGB : gl.RGBA;
  gl.pixelStorei(gl.UNPACK_COLORSPACE_CONVERSION_WEBGL, gl.NONE); G.empty = gl.createVertexArray(); G.zero(G.empty); return gl;
};
// ---- programs: all are started first and checked later, so the driver can compile them side by side
const progs = [];
G.program = (name, vs, fs, def = '') => {
  const H = '#version 300 es\n' + def.split(' ').filter(Boolean).map(d => '#define ' + d.replace('=', ' ') + '\n').join('');
  const mk = (t, s) => { const h = gl.createShader(t); gl.shaderSource(h, H + s); gl.compileShader(h); return h; };
  const p = gl.createProgram(), a = mk(gl.VERTEX_SHADER, vs), b = mk(gl.FRAGMENT_SHADER, fs); gl.attachShader(p, a); gl.attachShader(p, b); gl.linkProgram(p); const P = { name, p, a, b, u: {}, ok: false }; progs.push(P); return P;
};
G.compiled = () => { if (!G.par) return progs.length; let n = 0; for (const P of progs) if (gl.getProgramParameter(P.p, G.par.COMPLETION_STATUS_KHR)) n++; return n; };
G.programs = () => progs.length;
G.check = P => {
  if (!gl.getProgramParameter(P.p, gl.LINK_STATUS)) { const l = [gl.getShaderInfoLog(P.a), gl.getShaderInfoLog(P.b), gl.getProgramInfoLog(P.p)].filter(Boolean).join('\n'); throw new Error('Shader "' + P.name + '" failed: ' + l.slice(0, 900)); }
  const n = gl.getProgramParameter(P.p, gl.ACTIVE_UNIFORMS); gl.useProgram(P.p); let unit = 0;
  for (let i = 0; i < n; i++) { const a = gl.getActiveUniform(P.p, i), nm = a.name.replace('[0]', ''), l = gl.getUniformLocation(P.p, a.name); if (!l) continue; P.u[nm] = l; if ([gl.SAMPLER_2D, gl.SAMPLER_2D_ARRAY, gl.SAMPLER_2D_ARRAY_SHADOW, gl.UNSIGNED_INT_SAMPLER_2D, gl.SAMPLER_3D].includes(a.type)) { P.u[nm] = { unit, kind: a.type === gl.SAMPLER_2D ? gl.TEXTURE_2D : a.type === gl.SAMPLER_3D ? gl.TEXTURE_3D : gl.TEXTURE_2D_ARRAY }; gl.uniform1i(l, unit++); } }
  const b = gl.getUniformBlockIndex(P.p, 'Frame'); if (b !== gl.INVALID_INDEX) gl.uniformBlockBinding(P.p, b, 0); P.ok = true;
};
G.finish = () => progs.forEach(G.check);
let cur = null; const bound = new Array(32).fill(null);
G.use = P => { if (cur !== P) { gl.useProgram(P.p); cur = P; } return P.u; };
G.tex = (P, name, t) => { const s = P.u[name]; if (!s) return; if (bound[s.unit] !== t) { gl.activeTexture(gl.TEXTURE0 + s.unit); gl.bindTexture(s.kind, t); bound[s.unit] = t; } };
G.forget = () => { bound.fill(null); cur = null; };
// ---- textures
G.texture = (w, h, ifmt, fmt, type, o = {}) => {
  const t = gl.createTexture(), T = o.depth ? gl.TEXTURE_3D : o.layers ? gl.TEXTURE_2D_ARRAY : gl.TEXTURE_2D; gl.activeTexture(gl.TEXTURE0 + 31 % 16); bound[15] = null; gl.bindTexture(T, t); const lv = o.mips ? Math.floor(Math.log2(Math.max(w, h))) + 1 : 1;
  if (o.layers || o.depth) gl.texStorage3D(T, lv, ifmt, w, h, o.layers || o.depth); else gl.texStorage2D(T, lv, ifmt, w, h);
  const f = o.near ? gl.NEAREST : gl.LINEAR; gl.texParameteri(T, gl.TEXTURE_MAG_FILTER, f); gl.texParameteri(T, gl.TEXTURE_MIN_FILTER, o.mips ? gl.LINEAR_MIPMAP_LINEAR : f); const wr = o.wrap ? gl.REPEAT : gl.CLAMP_TO_EDGE; gl.texParameteri(T, gl.TEXTURE_WRAP_S, o.wrapS ? gl.REPEAT : wr); gl.texParameteri(T, gl.TEXTURE_WRAP_T, wr); if (o.depth) gl.texParameteri(T, gl.TEXTURE_WRAP_R, wr);
  if (o.aniso && G.aniso) gl.texParameterf(T, G.aniso.TEXTURE_MAX_ANISOTROPY_EXT, Math.min(o.aniso, gl.getParameter(G.aniso.MAX_TEXTURE_MAX_ANISOTROPY_EXT))); if (o.compare) { gl.texParameteri(T, gl.TEXTURE_COMPARE_MODE, gl.COMPARE_REF_TO_TEXTURE); gl.texParameteri(T, gl.TEXTURE_COMPARE_FUNC, gl.LEQUAL); }
  if (o.data) gl.texSubImage2D(T, 0, 0, 0, w, h, fmt, type, o.data); return t;
};
G.sub = (t, x, y, w, h, fmt, type, data) => { gl.activeTexture(gl.TEXTURE15); bound[15] = null; gl.bindTexture(gl.TEXTURE_2D, t); gl.texSubImage2D(gl.TEXTURE_2D, 0, x, y, w, h, fmt, type, data); };
G.target = (colors, depth, layer) => {
  const f = gl.createFramebuffer(); gl.bindFramebuffer(gl.FRAMEBUFFER, f); colors.forEach((t, i) => gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0 + i, gl.TEXTURE_2D, t, 0));
  if (depth) { if (layer !== undefined) gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, depth, 0, layer); else gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.DEPTH_ATTACHMENT, gl.TEXTURE_2D, depth, 0); }
  gl.drawBuffers(colors.length ? colors.map((_, i) => gl.COLOR_ATTACHMENT0 + i) : [gl.NONE]); if (!colors.length) gl.readBuffer(gl.NONE); const s = gl.checkFramebufferStatus(gl.FRAMEBUFFER); if (s !== gl.FRAMEBUFFER_COMPLETE) throw new Error('Drawing target refused (' + s.toString(16) + ')'); return f;
};
// Draws that make up their own corners still get a small buffer in slot 0. Without one, desktop OpenGL browsers such as Firefox on a Mac do slow emulation work for every draw.
let zeros; G.zero = v => { gl.bindVertexArray(v); if (!zeros) { zeros = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, zeros); gl.bufferData(gl.ARRAY_BUFFER, new Float32Array(32), gl.STATIC_DRAW); } else gl.bindBuffer(gl.ARRAY_BUFFER, zeros); gl.enableVertexAttribArray(0); gl.vertexAttribPointer(0, 1, gl.FLOAT, false, 4, 0); gl.bindVertexArray(null); };
G.full = () => { gl.bindVertexArray(G.empty); gl.drawArrays(gl.TRIANGLES, 0, 3); };
// ---- pictures
/** Decode a packed picture off the main thread, optionally smaller than it was saved. */
G.image = async (pack, key, max = 8192) => {
  const s = LA.packs[pack].bufs[key]; LA.packs[pack].bufs[key] = null; const u = bytes(s), b = new Blob([u], { type: 'image/webp' }), o = { premultiplyAlpha: 'none', colorSpaceConversion: 'none' }; let im = await createImageBitmap(b, o); const m = Math.max(im.width, im.height);
  if (m > max) { const k = max / m, j = await createImageBitmap(im, { ...o, resizeWidth: Math.round(im.width * k), resizeHeight: Math.round(im.height * k), resizeQuality: 'high' }); im.close(); im = j; } return im;
};
const FULLV = `in vec2 x; out vec2 uv; void main(){ vec2 p=vec2(gl_VertexID==1?3.:-1.,gl_VertexID==2?3.:-1.); uv=p*.5+.5; gl_Position=vec4(p,0,1); }`.replace('in vec2 x;', '');
let mix = {};
/** Join pictures on the graphics card: `body` works out the pixel `o` from samples of A, B and C at `uv`. */
G.join = (ims, w, h, body, o = {}) => {
  const P = mix[body] || (mix[body] = G.program('join', 'precision highp float;' + FULLV, `precision highp float; in vec2 uv; uniform sampler2D A,B,C; out vec4 o; vec3 lin(vec3 c){ return mix(c/12.92,pow((c+.055)/1.055,vec3(2.4)),step(.04045,c)); } void main(){ ${body} }`)); if (!P.ok) G.check(P);
  const src = ims.map(im => { const t = gl.createTexture(); gl.activeTexture(gl.TEXTURE15); bound[15] = null; gl.bindTexture(gl.TEXTURE_2D, t); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, im); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, gl.CLAMP_TO_EDGE); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, gl.CLAMP_TO_EDGE); im.close && im.close(); return t; });
  const t = o.into || G.texture(w, h, o.srgb ? gl.SRGB8_ALPHA8 : gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, { mips: true, aniso: o.aniso || 8, wrap: o.wrap }), f = gl.createFramebuffer(); gl.bindFramebuffer(gl.FRAMEBUFFER, f);
  if (o.layer !== undefined) gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, t, 0, o.layer); else gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, t, 0);
  gl.viewport(0, 0, w, h); gl.disable(gl.DEPTH_TEST); gl.disable(gl.BLEND); gl.disable(gl.CULL_FACE); G.use(P); ['A', 'B', 'C'].forEach((n, i) => src[i] && G.tex(P, n, src[i])); G.full(); gl.bindFramebuffer(gl.FRAMEBUFFER, null); gl.deleteFramebuffer(f); src.forEach(q => { const i = bound.indexOf(q); if (i >= 0) bound[i] = null; gl.deleteTexture(q); });
  if (o.layer === undefined) G.mips(t); return t;
};
G.mips = (t, kind) => { kind = kind || gl.TEXTURE_2D; gl.activeTexture(gl.TEXTURE15); bound[15] = null; gl.bindTexture(kind, t); gl.generateMipmap(kind); };
// ---- meshes
G.buffer = (data, kind, use) => { const b = gl.createBuffer(); gl.bindBuffer(kind || gl.ARRAY_BUFFER, b); gl.bufferData(kind || gl.ARRAY_BUFFER, data, use || gl.STATIC_DRAW); return b; };
/** `attrs`: [location, size, type, normalised, stride, byte offset] */
G.vao = (vb, ib, attrs, inst) => { const v = gl.createVertexArray(); gl.bindVertexArray(v); gl.bindBuffer(gl.ARRAY_BUFFER, vb); for (const [l, n, t, nm, st, o] of attrs) { gl.enableVertexAttribArray(l); gl.vertexAttribPointer(l, n, t, nm, st, o); } for (const l of inst || []) { gl.enableVertexAttribArray(l); gl.vertexAttribDivisor(l, 1); } if (ib) gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, ib); gl.bindVertexArray(null); return v; };
G.FULLV = FULLV;
})();
