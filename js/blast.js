// The cloud of the impact, worked out from the published laws and not drawn by eye. One set of rules for the film and for
// the sky over the valley. Kilometres, seconds, thousands of kelvin. Sources and results: IMPACT-NUMBERS.md.
//   thrown rock   How fast rock leaves the ground at x km from the middle, and when: Housen & Holsapple 2011, their law for
//                 big holes in loose ground. From then on it only falls, so where it all is after T seconds is one curve
//                 turned round the middle: the curtain.
//   hot cloud     Rock and sea turned to gas shoot out at up to about 10 km/s. After the first seconds every piece keeps the
//                 speed it has, so the cloud grows without changing its shape. It is boxed in by the curtain.
//   glow          3,000 K when the first ball of fire goes clear, at 7.8 s. After that only the skin shows, and it cools fast.
(() => {
const S = LA.glsl, G = LA.gl, { clamp, lerp, smooth } = LA, B = LA.blast = {};
const RC = 39, MU = .41, TC = 45, N2 = 1.3, VC = .39424, RE = 6371, g = .00981, N = 256, TOP = 10.5;
/** Speed (km/s) of rock thrown out x km from the middle, and the second it leaves, when the edge of the growing hole gets there. */
B.speed = x => VC * Math.pow(x / RC, -1 / MU) * Math.pow(Math.max(1 - x / (N2 * RC), 0), .3);
B.leaves = x => TC * Math.pow(x / RC, (1 + MU) / MU);
B.hole = T => RC * Math.pow(clamp(T / TC, 0, 1), MU / (1 + MU));
/** Skin of the cloud, thousands of kelvin. */
B.skin = T => T < 7.8 ? lerp(9, 3, Math.pow(T / 7.8, .6)) : 1.28 + 1.72 * Math.exp(-(T - 7.8) / 13);
/** Where rock launched at x km is after T seconds: km out along the ground's tangent, km up from it. Gravity points at the middle of the Earth. */
B.where = (x, T) => { const t = Math.max(T - B.leaves(x), 0), v = B.speed(x) * Math.SQRT1_2; let gx = 0, gy = -g, X = x, Y = 0; for (let k = 0; k < 3; k++) { X = x + v * t + .5 * gx * t * t; Y = v * t + .5 * gy * t * t; const a = x + (X - x) / 3, b = Y / 3 + RE, l = Math.hypot(a, b), q = g * RE * RE / (l * l * l); gx = -q * a; gy = -q * b; } return [X, Y]; };
const buf = B.table = new Float32Array(N * 4), M = 220, sx = new Float32Array(M + 1), sa = new Float32Array(M + 1), sv = new Float32Array(M + 1); let tex = null, at = -1;
B.now = { top: 1, foot: 0, hole: 0 };
/** The curtain after T seconds as a table by height: distance from the middle, slope, log of the speed it was thrown at. */
B.curve = T => {
  T = Math.max(T, .25); const R = Math.max(B.hole(T), 7.2), x0 = Math.min(9.6, R * .93); let n = 0, foot = R;
  for (let i = 0; i < M; i++) { const x = x0 * Math.pow(R * 1.0001 / x0, i / (M - 1)), [X, Y] = B.where(x, T), a = Math.hypot(X, Y + RE) - RE; if (n && a > sa[n - 1] - 1e-4) continue; sx[n] = X; sa[n] = a; sv[n] = Math.log(Math.max(B.speed(x), .05)); n++; if (a < -2.2) break; }
  if (sa[n - 1] > -2.2) { sx[n] = sx[n - 1] - .6; sa[n] = -2.3; sv[n] = sv[n - 1]; n++; }
  const top = sa[0] + 2; let k = n - 1; for (let i = 0; i < N; i++) { const a = top * (i / (N - 1)) ** 2 - 2; while (k > 0 && sa[k - 1] < a) k--; const j = Math.max(k - 1, 0), f = j === k ? 0 : clamp((a - sa[k]) / (sa[j] - sa[k] + 1e-6), 0, 1); const X = lerp(sx[k], sx[j], f), dx = (sx[j] - sx[k]) || 1, da = (sa[j] - sa[k]) || 1; buf[i * 4] = X; buf[i * 4 + 1] = Math.abs(da) / Math.hypot(da, dx); buf[i * 4 + 2] = lerp(sv[k], sv[j], f); buf[i * 4 + 3] = 0; if (a <= 0) foot = X; }
  B.now = { top, foot, hole: B.hole(T) }; return buf;
};
/** Put the curve for this moment on the graphics card and hand it to a shader. */
B.set = (P, u, T) => { const gl = G.gl; if (!tex) tex = G.texture(N, 1, gl.RGBA32F, 0, 0, { near: true }); if (at !== T) { B.curve(T); G.sub(tex, 0, 0, N, 1, gl.RGBA, gl.FLOAT, buf); at = T; } G.tex(P, 'tCurve', tex); u.uC && gl.uniform4f(u.uC, B.now.top, B.now.foot, B.now.hole, B.skin(T)); };
B.forget = () => { at = -1; };

S.thrown = `
uniform highp sampler2D tCurve; uniform vec4 uC;     // height the table reaches to, where the curtain meets the ground, half the width of the hole, heat of the skin
const float GG=.00981;
vec4 curve(float a){ float u=sqrt(clamp((a+2.)/uC.x,0.,1.))*255.; int i=int(u); return mix(texelFetch(tCurve,ivec2(i,0),0),texelFetch(tCurve,ivec2(min(i+1,255),0),0),u-float(i)); }
float smax(float a,float b,float k){ float h=max(k-abs(a-b),0.)/k; return max(a,b)+h*h*k*.25; }
// light of something k thousand kelvin hot, on the scale where a sunlit cloud is about 1.5: 3000 K is some 30 times that, 1600 K a third of it
vec3 burning(float k){ return kelvin(k)*min(40.*pow(max(k,0.)/3.,7.),2500.); }
const float UM=9.2;                                   // km/s, how fast the edge you can see of the hot cloud flies
const vec3 LEAN=vec3(-.95,0.,.95);                    // the asteroid came down from the north-east, so the cloud leans to the south-west
struct Cloud { float f, side, n, lv; vec3 u; };       // f: km outside its skin (negative: inside). side: 1 curtain, 0 hot cloud
// p: place, a: height above the sea, T: seconds, ld: how coarse to read the noise (from the size of a dot), full: with fine detail
Cloud cloudAt9(vec3 p,float a,float T,float ld,bool full){
  Cloud c; float r=length(p.xz)+1e-3, up=max(a,0.); vec2 h=p.xz/r; vec4 q=curve(a); float dc=(r-q.x)*q.y, t1=T+.6; vec3 U=vec3(p.x,a+.5*GG*T*T,p.z)/t1-LEAN*.5; float sp=length(U), dp=(sp-UM)*t1, w=.9+.060*up, big=UM*t1*.17; c.lv=q.z; c.u=U; c.n=.5; float f0=smax(dc-w*1.9,dp-big*1.6,w+2.); if(f0>w+big*.3){ c.f=f0; c.side=step(dp,dc); return c; }
  // the curtain: rock thrown together stays together, so its folds run up and out along the way it flew
  vec4 A=vol(vec3(h*1.7,q.z*.50+.1),max(ld-2.5,0.)), D=vol(vec3(h*5.3+A.gb*.10,q.z*1.45),max(ld-1.,0.)); float dc2=dc-w*((A.g-.5)*3.0+(D.r-.52)*2.3+(A.r-.55)*1.2);
  // the hot cloud: lumps that keep their place in the cloud while it all grows
  vec4 E=vol(U*.085+vec3(.2,.1,.4),max(ld-2.,0.)), F=vol(U*.27+E.gba*.12,max(ld-.6,0.)); float dp2=dp-big*((E.r-.56)*2.3+(F.r-.5)*1.0);
  c.n=mix(F.r*.6+E.r*.4,D.r*.6+A.g*.4,step(dp,dc));
  if(full){ vec4 H=vol(vec3(h*17.+D.gb*.06,q.z*4.3),ld+.6), I=vol(U*.92+F.gba*.10,ld+1.); dc2-=w*(H.b-.45)*1.05; dp2-=big*(I.b-.45)*.42; c.n+=mix(I.b-.5,H.b-.5,step(dp,dc))*.35; }
  c.side=smoothstep(-w*1.5,w*1.5,dc2-dp2); c.f=smax(dc2,dp2,w*1.2); return c; }
`;
})();
