// The land beyond the map: hills out to eight kilometres, then mountains out to seventy. The shapes are real ground,
// measured by the US Geological Survey (see CREDITS.md): the windward side of O'ahu for the hills, the Rocky Mountain
// front for the ranges behind them. data/sky.js holds them.
(() => {
const S = LA.glsl, G = LA.gl, { clamp, lerp, smooth } = LA, K = LA.horizon = {}; let gl;
const N = 1024, C = 16, HALF = N * C / 2, STEEP = 1.35, SEA = 4;     // squares each way, metres each, height stretch, sea floor
let H = null, wood = null;
// ---- one wide picture holds everything: mountains (colour, then light) in the bottom half; hills (slope and shade, then what grows there) in the top half, each cut in two
S.landMap = `uniform sampler2D tLand;
vec4 landMap(vec2 p,float k){ vec2 u=(p+${HALF}.)/${C}.; float b=step(${N / 2}.,u.y); u=clamp(vec2(u.x,u.y-b*${N / 2}.),vec2(.5),vec2(${N}.-.5,${N / 2}.-.5)); return textureLod(tLand,(u+vec2(${N}.*(b+2.*k),512.))/vec2(textureSize(tLand,0)),0.); }
`;
// how open country and hillsides look from far off
S.hill = S.landMap + `
// the noise picture without its repeat: slid about by a slow second noise, so the eye never finds a grid. X, Y: how fast u changes from dot to dot
vec4 loose(vec2 u,vec2 X,vec2 Y){ float k=textureLod(tNoise,u*.041+.17,0.).r*11., i=floor(k), f=k-i; vec4 a=textureGrad(tNoise,u+sin(vec2(3.1,7.3)*i)*.7,X,Y), b=textureGrad(tNoise,u+sin(vec2(3.1,7.3)*(i+1.))*.7,X,Y); return mix(a,b,smoothstep(.2,.8,f-.1*dot(a-b,vec4(1.)))); }
// grass in every state from river green to straw, with bushes and their shadows, and stone showing through. wet, wood: 0 to 1
vec3 meadow(vec2 p,vec2 X,vec2 Y,float wet,float wood){
  vec4 r1=textureLod(tNoise,p*.00071+.3,0.)*.6+textureLod(tNoise,p.yx*.0019,0.)*.4, r2=loose(p*.0083,X*.0083,Y*.0083), r3=loose(p*.047,X*.047,Y*.047); float px=max(length(X),length(Y)), dry=clamp(smoothstep(.36,.74,r1.g*.50+r2.r*.38+r3.r*.12)-wet,0.,1.);
  vec3 c=mix(vec3(.040,.078,.018),vec3(.084,.114,.026),smoothstep(0.,.50,dry)); c=mix(c,vec3(.178,.152,.042),smoothstep(.50,1.,dry)*.80); c=mix(c,vec3(.232,.192,.074),smoothstep(.55,.80,r2.b)*smoothstep(.6,1.,dry)*.6)*mix(.68,1.28,r3.b);
  c=mix(c,vec3(.120,.082,.048)*mix(.8,1.2,r3.g),smoothstep(.66,.84,r2.g*.7+r3.a*.3)*.45); float stone=smoothstep(.74,.84,r2.a*.72+r3.g*.28); c=mix(c,vec3(.168,.156,.128)*mix(.5,1.35,r3.r),stone*.7);
  float many=smoothstep(.40,.66,r2.g*.6+r1.r*.4+wood*.5)*.62+.05; vec2 g=p/11., i0=floor(g-.5), away=-normalize(imp[4].xz); float bush=0., dark=0.; for(int k=0;k<4;k++){ vec2 id=i0+vec2(k&1,k>>1); float h=hash1(id+7.), s=hash1(id+31.); if(h>many) continue; vec2 q=p-(id+.5+(vec2(hash1(id+3.),hash1(id+17.))-.5)*.8)*11.; float r=mix(.9,2.7,s*s), w=px*.6+.25; bush=max(bush,smoothstep(r+w,r-w,length(q))*min(1.,r/w)); vec2 z=q-away*r*1.6; float al=dot(z,away); z-=away*al*.55; dark=max(dark,smoothstep(r+w,r-w,length(z))*min(1.,r/w)); }
  c*=1.-dark*.55*imp[4].w; return mix(c,vec3(.036,.056,.017)*mix(.7,1.4,r3.r),bush*.9); }
void hill(vec3 w,float dist,out vec3 a,out vec3 n,out float ao){
  vec2 X=dFdx(w.xz), Y=dFdy(w.xz); vec4 m=landMap(w.xz,0.), c=landMap(w.xz,1.); vec2 t=m.rg*2.-1.; n=vec3(t.x,sqrt(max(.02,1.-dot(t,t))),t.y); vec4 r1=loose(w.xz*.0023,X*.0023,Y*.0023), r2=loose(w.xz*.013+.4,X*.013,Y*.013), k=loose(w.xz*.029+.17,X*.029,Y*.029), k2=loose(w.xz*.0085+.6,X*.0085,Y*.0085);   // k: crowns, k2: groups of crowns
  float f=smoothstep(.40,.56,c.r+(r2.r-.5)*.55+(k.g-.5)*.22), rock=smoothstep(.40,.58,c.g+(r2.g-.5)*.55+(k.r-.5)*.26);
  vec3 grass=meadow(w.xz,X,Y,c.b,c.r), tree=mix(vec3(.028,.048,.018),vec3(.062,.080,.028),smoothstep(.3,.75,r2.g*.5+k.b*.5))*mix(.7,1.25,k.r);
  grass=mix(grass,vec3(.050,.066,.022)*mix(.7,1.25,k.b),smoothstep(.22,.46,c.r+(r2.r-.5)*.55)*(1.-f)*.6);      // scrub along the edge of the trees
  float band=.5+.5*sin(w.y*.21+r2.r*7.+r1.r*9.); vec3 stone=mix(vec3(.112,.090,.070),vec3(.225,.188,.145),band*.6+k.g*.5)*mix(.7,1.2,k.b);
  a=mix(mix(grass,tree,f),stone,rock); float fine=1.-smoothstep(2500.,6000.,dist); vec2 e=(vec2(k.g-k.b,k.r-k.a)*.9*fine+vec2(k2.g-k2.b,k2.r-k2.a)*.5)*f*(1.-rock)+vec2(k.r-k.b,k.g-k.a)*rock*.6*fine+vec2(r2.r-r2.b,r2.g-r2.a)*(rock*.5+.10); n=normalize(n+vec3(e.x,0.,e.y)); ao=m.a*mix(1.,mix(.55,1.,k.r*.6+k.g*.4),f*fine);
  a=sear(a,r2.r,.5*(1.-rock)); }
`;
// the mountains, for a pixel that would otherwise be sky. Needs amb() and haze()
S.ridge = `
vec3 ridge(vec3 c,vec3 d,float shaft){ float el=asin(clamp(d.y,-1.,1.))*57.29578; if(el>10.2||el<-3.) return c; vec2 sz=vec2(textureSize(tLand,0)), u=vec2(.5+atan(d.x,-d.z)/6.2831853,clamp((10.25-el)/11.25*256.,.5,255.5)); vec4 a=textureLod(tLand,vec2(u.x,u.y/sz.y),0.); if(a.a<.004) return c;
  vec4 b=textureLod(tLand,vec2(u.x,(u.y+256.)/sz.y),0.); vec3 al=a.rgb*a.rgb, e=(imp[5].rgb*imp[4].w*b.r+air[3].rgb*b.g)/PI+amb(vec3(0.,1.,0.))*b.b; return mix(c,haze(al*e,d,9000.*exp2(3.*b.a),1.),a.a); }
`;
const at = (i, j) => H[clamp(j, 0, N - 1) * N + clamp(i, 0, N - 1)];
/** Height of the far land. */
K.h = (x, z) => { const u = (x + HALF) / C - .5, v = (z + HALF) / C - .5, i = Math.floor(u), j = Math.floor(v); return lerp(lerp(at(i, j), at(i + 1, j), u - i), lerp(at(i, j + 1), at(i + 1, j + 1), u - i), v - j); };
// ---- plain noise, for where trees grow
const hash = (i, j, s) => { let h = Math.imul(i, 374761393) + Math.imul(j, 668265263) + Math.imul(s, 1274126177) | 0; h = Math.imul(h ^ h >>> 13, 1274126177); return ((h ^ h >>> 16) >>> 0) / 4294967296; }, noise = (x, z, s) => { const i = Math.floor(x), j = Math.floor(z); let u = x - i, v = z - j; u *= u * (3 - 2 * u); v *= v * (3 - 2 * v); return lerp(lerp(hash(i, j, s), hash(i + 1, j, s), u), lerp(hash(i, j + 1, s), hash(i + 1, j + 1, s), u), v); }, fbm = (x, z, s) => noise(x, z, s) * .55 + noise(x * 2.1, z * 2.1, s + 1) * .28 + noise(x * 4.3, z * 4.3, s + 2) * .17;
/** Mean height within r squares, for hollows and crests. */
const blur = (h, r) => { let a = h; for (const [s, t] of [[1, N], [N, 1]]) { const o = new Float32Array(N * N); for (let j = 0; j < N; j++) { let q = 0; for (let i = -r; i <= r; i++) q += a[j * t + clamp(i, 0, N - 1) * s]; for (let i = 0; i < N; i++) { o[j * t + i * s] = q / (2 * r + 1); q += a[j * t + Math.min(i + r + 1, N - 1) * s] - a[j * t + Math.max(i - r, 0) * s]; } } a = o; } return a; };
/** Twice as many heights along x, on a smooth curve through the four nearest. Turns the result on its side, so doing it twice does both ways. */
const finer = (a, w, h) => { const o = new Float32Array(w * 2 * h), cl = v => clamp(v, 0, w - 1); for (let i = 0; i < w * 2; i++) { const m = (i >> 1) - (i & 1 ? 0 : 1), c = [-.0703125, .8671875, .2265625, -.0234375]; if (!(i & 1)) c.reverse(); const [p, q, r, s] = [m - 1, m, m + 1, m + 2].map(cl); for (let j = 0; j < h; j++) o[i * h + j] = a[j * w + p] * c[0] + a[j * w + q] * c[1] + a[j * w + r] * c[2] + a[j * w + s] * c[3]; } return o; };
/** Join the survey to the game's own land, which runs out about a kilometre beyond the map. `far`: 512 by 512 heights, 32 m apart. */
function join(far, mid) {
  const n = N * N, q = new Int32Array(n), own = finer(finer(far, N / 2, N / 2), N / 2, N); H = new Float32Array(n);
  for (let k = 0; k < n; k++) { const v = mid[k] << 8 | mid[k + n], i = k % N; q[k] = (v >>> 1 ^ -(v & 1)) + (i ? q[k - 1] : 0) + (k >= N ? q[k - N] : 0) - (i && k >= N ? q[k - N - 1] : 0); }     // each height was stored as its difference from its neighbours
  for (let j = 0; j < N; j++) for (let i = 0; i < N; i++) { const k = j * N + i, x = (i + .5) * C - HALF, z = (j + .5) * C - HALF, r = Math.pow(x * x * x * x + z * z * z * z, .25), e = q[k] * .5; H[k] = lerp(own[k], e < .25 ? SEA : 10.4 + e * STEEP, smooth(1150, 2300, r)); }
}
/** Slope, shade and plant cover for every square. `sun`: direction to the sun. */
function dress(sun) {
  const n = N * N, L = new Uint8Array(n * 4), M = new Uint8Array(n * 4), dz = -sun[2] / sun[0], drop = C * Math.hypot(1, dz) * sun[1] / Math.hypot(sun[0], sun[2]), S0 = new Float32Array(n), b1 = blur(H, 5), b2 = blur(H, 26), low = new Float32Array(n); wood = new Float32Array(n);
  for (let i = 0; i < N; i++) for (let j = 0; j < N; j++) { // walk away from the sun, carrying the top edge of the shadow along; it sinks as fast as the sun is low
    const k = j * N + i, h = H[k]; let s = h; if (i) { const v = clamp(j - dz, 0, N - 1.001), a = v | 0; s = Math.max(h, lerp(S0[a * N + i - 1], S0[(a + 1) * N + i - 1], v - a) - drop); } S0[k] = s; low[k] = s - h; }
  const soft = blur(low, 1);
  for (let i = 0; i < N; i++) for (let j = 0; j < N; j++) {
    const k = j * N + i, h = H[k];
    const gx = (at(i + 1, j) - at(i - 1, j)) / (2 * C), gz = (at(i, j + 1) - at(i, j - 1)) / (2 * C), l = 1 / Math.hypot(1, gx, gz), open = clamp(1 - Math.max(0, b1[k] - h) / 70 * .55 - Math.max(0, b2[k] - h) / 260 * .55, .3, 1);
    L[k * 4] = -gx * l * 127.5 + 127.5; L[k * 4 + 1] = -gz * l * 127.5 + 127.5; L[k * 4 + 2] = Math.sqrt(clamp(soft[k] / 300, 0, 1)) * 255; L[k * 4 + 3] = open * 255;
    const x = (i + .5) * C - HALF, z = (j + .5) * C - HALF, r = Math.max(Math.abs(x), Math.abs(z)), f = fbm(x / 620, z / 620, 5), slope = 1 - l, wet = smooth(6, .5, h - 10);
    let t = smooth(.40, .56, f + smooth(.02, .16, slope) * .35 + (b1[k] - h) * .004); t = lerp(smooth(.30, .46, f), t, smooth(1000, 1900, r)) * (1 - wet * .72); const rock = smooth(.30, .56, slope + (f - .5) * .12); t *= 1 - rock * .8; wood[k] = t; M[k * 4] = t * 255; M[k * 4 + 1] = rock * 255; M[k * 4 + 2] = wet * 255; M[k * 4 + 3] = 255;
  } return [L, M];
}
/** Once, while loading. Gives back the picture of heights the ground is drawn from. */
K.setup = (far, sun) => {
  const A = LA.assets; gl = G.gl; const { mid, a, b } = A.sky, t0 = performance.now(); join(far, mid); const maps = dress(sun), W = a.width; K.map = G.texture(W, 1024, gl.RGBA8, 0, 0, { wrapS: true }); gl.activeTexture(gl.TEXTURE15); gl.bindTexture(gl.TEXTURE_2D, K.map); [a, b].forEach((p, i) => { gl.texSubImage2D(gl.TEXTURE_2D, 0, 0, i * 256, gl.RGBA, gl.UNSIGNED_BYTE, p); p.close(); });
  maps.forEach((m, k) => { for (let h = 0; h < 2; h++) gl.texSubImage2D(gl.TEXTURE_2D, 0, N * (h + 2 * k), 512, N, N / 2, gl.RGBA, gl.UNSIGNED_BYTE, m.subarray(h * N * N * 2, (h + 1) * N * N * 2)); }); A.sky.mid = A.sky.a = A.sky.b = null; trees(); G.forget(); K.took = performance.now() - t0; return G.texture(N, N, gl.R32F, gl.RED, gl.FLOAT, { near: true, data: H });
};
// ---- trees on the hills, each a single picture that turns to face you, kept on the graphics card in squares
const SQ = 768, REACH = 3072, groups = [];
function trees() {
  let sd = 77; const rnd = () => (sd = Math.imul(sd, 1103515245) + 12345 & 0x7fffffff) / 0x7fffffff, all = []; let at0 = 0;
  for (let gz = -REACH; gz < REACH; gz += SQ) for (let gx = -REACH; gx < REACH; gx += SQ) {
    const v = [], step = 21; let lo = 1e9, hi = 0; for (let z = gz; z < gz + SQ; z += step) for (let x = gx; x < gx + SQ; x += step) {
      const px = x + rnd() * step, pz = z + rnd() * step, u = rnd(), kd = rnd(), sc = rnd(), a = rnd(), t = rnd(), r = Math.hypot(px, pz); if (Math.max(Math.abs(px), Math.abs(pz)) < 770 || r > REACH) continue;
      const i = (px + HALF) / C | 0, j = (pz + HALF) / C | 0, f = wood[j * N + i]; const tree = u < .035 + .92 * smooth(.25, .75, f), edge = smooth(.02, .3, f) * (1 - smooth(.45, .8, f)); if (!tree && u > .16 + .5 * edge) continue; const y = K.h(px, pz); if (y < 10.6) continue; const s = (tree ? lerp(.85, 1.9, sc * sc) * (f < .3 ? 1.1 : 1) : lerp(.16, .42, sc)) * lerp(1, .35, smooth(2550, 3050, r)), high = smooth(60, 220, y), m = kd < .25 + .4 * high ? (kd * 40 & 1) + 1 : [0, 3, 4, 5][kd * 97 % 4 | 0];
      v.push(px, y - .7, pz, s, a * 6.283, 0, 0, Math.floor(t * 15) + m * 4096); lo = Math.min(lo, y); hi = Math.max(hi, y);
    } if (v.length) { groups.push({ at: at0, n: v.length / 8, x: gx + SQ / 2, y: (lo + hi) / 2 + 10, z: gz + SQ / 2, r: Math.hypot(SQ * .71, (hi - lo) / 2 + 15) }); at0 += v.length * 4; all.push(new Float32Array(v)); }
  } K.buf = gl.createBuffer(); gl.bindBuffer(gl.ARRAY_BUFFER, K.buf); gl.bufferData(gl.ARRAY_BUFFER, at0, gl.STATIC_DRAW); groups.forEach((g, i) => gl.bufferSubData(gl.ARRAY_BUFFER, g.at, all[i]));
}
/** Draw them with the far-tree program, which the caller has set up. */
K.trees = (seen, stats) => { gl.bindBuffer(gl.ARRAY_BUFFER, K.buf); for (const g of groups) { if (!seen(g.x, g.y, g.z, g.r)) continue; gl.vertexAttribPointer(4, 4, gl.FLOAT, false, 32, g.at); gl.vertexAttribPointer(5, 4, gl.FLOAT, false, 32, g.at + 16); gl.drawArraysInstanced(gl.TRIANGLES, 0, 6, g.n); stats.tris += 2 * g.n; stats.calls++; } };
})();
