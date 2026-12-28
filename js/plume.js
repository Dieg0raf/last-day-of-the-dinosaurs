// The impact as you see it from the valley: the ball of fire, then the cloud of thrown rock, 475 km away and hundreds of km
// high. The same laws as the film (js/blast.js). It is far too heavy to draw afresh for every dot of every frame, so it is
// painted into a picture of the whole sky, a few small squares per frame, a moment ahead of time. The game shows a blend of the
// last two pictures. rgb: its light, already dimmed by the air in between. a: how much it hides of the sky behind it.
(() => {
const S = LA.glsl, G = LA.gl, { clamp, lerp } = LA, B = LA.blast, K = LA.plume = { now: [0, 0, 0, 0] }; let gl, W = 2048, H = 768, tex, fb, P;
S.plumeUV = `
// more of the picture is spent on the north and near the horizon
vec2 plumeUV(vec3 d){ float a=atan(d.x,-d.z)/3.1415927; return vec2(.5+.5*sign(a)*pow(abs(a),.70),sqrt(asin(clamp(d.y,0.,1.))/1.5707963)); }
vec3 plumeDir(vec2 u){ float s=u.x*2.-1., a=sign(s)*pow(abs(s),1./.70)*3.1415927, e=u.y*u.y*1.5707963; return vec3(sin(a)*cos(e),sin(e),-cos(a)*cos(e)); }`;
/** For the sky: what the cloud does to the light behind it. air[2..5].w: older picture, newer picture (4 x its number, plus how much to
    shrink it towards the crater, so that it shows the cloud at this very moment and not at its own), blend, on or off */
S.plume = S.plumeUV + `
uniform highp sampler2DArray tPlume; float plumeA=0.;
vec4 plumePic(vec3 d,float q9){ float k=floor(q9*.25), z=q9-4.*k; vec3 e=d/max(-d.z,.35); d=normalize(mix(d,normalize(vec3(e.x*z,(e.y+.035)*z-.035,-1.)),smoothstep(.35,.6,-d.z))); vec2 u=plumeUV(d), s=vec2(${W}.,${H}.), p=u*s-.5, i=floor(p), f=p-i; f=f*f*(3.-2.*f); return textureLod(tPlume,vec3((i+f+.5)/s,k),0.); }
vec3 plume(vec3 c,vec3 d){ plumeA=0.; if(air[5].w<=0.||d.y<-.02) return c; vec4 q=mix(plumePic(d,air[2].w),plumePic(d,air[3].w),air[4].w); plumeA=q.a; return c*(1.-q.a)+q.rgb*env.z; }`;
const PAINT = () => S.head + `in vec2 uv; layout(location=0) out vec4 o;
uniform highp sampler3D tVol; uniform vec4 uT,uS,uZ;   // seconds, picture size, turn of the noise | sun as the valley sees it | sun as seen at the crater
${S.air}${S.plumeUV}
const float RE=6371.; vec4 vol(vec3 p,float l){ return textureLod(tVol,p,max(l,0.)); } float cl(float x){ return clamp(x,0.,1.); }
vec3 kelvin(float k){ k=max(k,.6); vec3 c=vec3(36.7,54.9,115.7)/(exp(vec3(23.587,26.16,30.942)/k)-1.); c=vec3(1.,pow(c.g/c.r,1.7),pow(c.b/c.r,1.45)); return c/max(1.,max(c.g*.8,c.b*.7)); }
float alt(vec3 p){ float c=dot(p,p)+2.*RE*p.y; return c/(sqrt(max(c+RE*RE,1.))+RE); }
${S.thrown}
vec3 hot(float k){ return kelvin(k)*min(40.*pow(max(k,0.)/3.,7.),70.); }
vec3 sunAt(vec3 p){ float h=max(alt(p),0.), mu=(dot(p,uZ.xyz)+RE*uZ.y)/(RE+h), dip=-sqrt(2.*h/RE); return E0*(h>99.?vec3(1.):through(RE+h,max(mu,dip+.004)))*smoothstep(dip-.012,dip+.02,mu); }
float shade9(vec3 p,float r9){ float s=1., H=uC.x; for(int i=0;i<6;i++){ float l=(float(i)+r9)/6.; l=l*l*H*3.6+2.; vec3 q=p+uZ.xyz*l; float a=alt(q); if(a>H) break; vec4 k=curve(a); float r=length(q.xz), w=2.+.06*a, n=smoothstep(w,-w,(r-k.x)*k.y); vec3 U=vec3(q.x,a+.5*GG*uT.x*uT.x,q.z)/(uT.x+.6)-LEAN*.5; n*=smoothstep(1.05,.92,length(U)/UM); s=min(s,1.-n); } return s; }
uvec3 pcg3(uvec3 v){ v=v*1664525u+1013904223u; v.x+=v.y*v.z; v.y+=v.z*v.x; v.z+=v.x*v.y; v^=v>>16u; v.x+=v.y*v.z; v.y+=v.z*v.x; v.z+=v.x*v.y; return v; }
void main(){
  vec2 px=gl_FragCoord.xy; vec3 v=plumeDir(px/uT.yz), rnd=vec3(pcg3(uvec3(uvec2(px),uint(uT.w)))>>8u)/16777216.; float T=uT.x, skin=uC.w, inner=T<7.8?skin:max(skin,3.05*exp(-(T-7.8)/96.4));   // inside, it cools as slowly as Collins and others give for the whole pulse of heat
  // the valley stands 475 km south of the crater, on a round Earth: turn its up and north into the crater's
  const float A=475./6371.; float ca=cos(A), sa=sin(A); vec3 d=vec3(v.x,v.y*ca-v.z*sa,v.y*sa+v.z*ca), P0=vec3(0.,RE*(ca-1.)+.06,RE*sa);
  vec3 vc=vec3(0); float tr=1., ft=-1., dot9=3.2/uT.z;
  // the cloud
  float H=uC.x*1.02+20., R9=max(H*1.04,uC.y+40.)*1.08; vec3 so=P0-vec3(0,H*.45,0); float b=dot(so,d), hh=b*b-dot(so,so)+R9*R9;
  if(T>.8&&hh>0.){ hh=sqrt(hh); float t=max(-b-hh,0.), end=-b+hh; t+=rnd.x*1.5; for(int i=0;i<100;i++){ if(t>end||tr<.015) break; vec3 p=P0+d*t; float a=alt(p), ld=log2(max(t*.02*128.*dot9,.01))-.6; if(a<-1.5) break; float up=max(a,0.); Cloud c=cloudAt9(p,a,T,ld,true); float w=.9+.060*up, st=max(max(c.f*.62,w*.22),t*.0020);
      if(c.f<0.){ float dn=cl(-c.f/(w*.45)); vec4 q=curve(a); vec2 q2=p.xz/max(length(p.xz),.1); float ts=0., l=w*(.35+.3*rnd.z), at=0.; for(int k=0;k<3;k++){ vec3 g=p+uZ.xyz*(at+l*.6); Cloud s=cloudAt9(g,alt(g),T,ld+float(k)*.8,k<1); ts+=cl(-s.f/(w*.5)+.02)*l/w; at+=l; l*=2.3; if(ts>4.) break; }
        float far9=shade9(p+uZ.xyz*w*9.,rnd.y), lit=(.80*exp(-ts*2.6)+.15*exp(-ts*.75)+.03*exp(-ts*.2))*mix(.05,1.,far9); vec3 Nc=vec3(q2.x*q.y,-sqrt(max(1.-q.y*q.y,0.)),q2.y*q.y), Np=normalize(c.u+vec3(0,.8,0)), N9=normalize(mix(Np,Nc,c.side)); vec3 g9=p+N9*w*1.3; float open=cl(.30+(cloudAt9(g9,alt(g9),T,ld+.5,false).f-c.f)/(w*1.7)*.70);
        vec3 al=mix(vec3(.085,.056,.036),mix(vec3(.300,.212,.138),vec3(.47,.43,.38),smoothstep(16.,1.,a)),cl(.05+1.7*(c.n-.20))); al=mix(vec3(.270,.200,.150)*(.45+1.1*c.n),al,c.side); float deep=cl(-c.f/(w*3.2)), k=skin*(.68+.85*deep+.95*(.50-c.n)+.45*(1.-open))*mix(1.,.72+.30*exp(-up/30.),c.side); k+=(inner-skin)*smoothstep(.62,.12,open)*mix(1.,.55*exp(-up/70.),c.side)*(.55+.9*(1.-c.n)); vec3 sl=sunAt(p);
        vec3 e=al*(sl*lit*.66+mix(vec3(.20,.18,.16),vec3(.165,.150,.140),smoothstep(0.,30.,a))*3.6*open*(.35+.65*cl(.5-N9.y*.5)))+hot(k)*(.30+.70*deep); float q9=1.-exp(-dn*st/(w*.26)); if(ft<0.&&tr*(1.-q9)<.6) ft=t; vc+=tr*q9*e; tr*=1.-q9; st=max(w*.22,t*.0020); }
      t+=st*(.78+.44*fract(rnd.x+float(i)*.618)); } }
  // the first ball of fire, 156 km from middle to edge when it goes clear at 7.8 s
  float Rf=156.*pow(cl(T/7.8),.8)*(1.+.010*max(T-7.8,0.)), clear=smoothstep(6.6,12.5,T); b=dot(P0,d); hh=b*b-dot(P0,P0)+Rf*Rf*1.35;
  if(T>0.&&T<14.&&hh>0.){ hh=sqrt(hh); float a0=max(-b-hh,0.), z=-b+hh, s2=(z-a0)/34., t=a0+rnd.y*s2, tr2=1., fd=-1.; vec3 f=vec3(0); for(int i=0;i<34;i++){ vec3 p=P0+d*t; if(alt(p)<-.5) break; vec3 u=p/Rf; float r=length(u); vec3 o3=u/max(r,.2); vec4 n=vol(u*.36-o3*T*.005+.1,0.); float s=1.-r+(n.r-.62)*.16; if(s>-.12){ vec4 m=vol(u*1.35+n.gba*.10-o3*T*.018,0.), m2=vol(u*4.6+m.gba*.10,0.); s+=(m.r-.55)*.085+(m2.r-.5)*.035; float dn=smoothstep(0.,.045,s), sk=(m.r-.55)*1.0+(m2.b-.42)*.85, k=skin*(.93+.52*sk+.16*cl(1.-r))*mix(.80,1.05,pow(cl(dot(o3,-d)),.6)); float q=1.-exp(-dn*s2/Rf*mix(60.,.9,clear)*(1.-smoothstep(10.5,14.,T))*mix(1.,smoothstep(.2,1.,r),clear)); f+=tr2*q*hot(k)*2.2; tr2*=1.-q; if(tr2<.6&&fd<0.) fd=t; if(tr2<.01) break; } t+=s2; } vc=vc*tr2+f; tr*=tr2; if(fd>0.&&(ft<0.||fd<ft)) ft=fd; }
  // the air between: it dims the cloud, reddens it low down, and adds its own blue
  if(tr>.998){ o=vec4(0); return; } if(ft<0.) ft=400.; vec3 T1, L=airLine(vec3(0.,RG+.06,0.),v,uS.xyz,ft,14,T1); o=vec4(vc*T1+(1.-tr)*L,1.-tr); }`;
K.programs = (add, v) => { P = add('plume', v, PAINT()); };
K.setup = (vol, air, low) => { gl = G.gl; K.vol = vol; K.air = air; tex = K.tex = G.texture(W, H, gl.RGBA16F, 0, 0, { layers: 3, linear: true }); fb = [0, 1, 2].map(i => { const b = gl.createFramebuffer(); gl.bindFramebuffer(gl.FRAMEBUFFER, b); gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, tex, 0, i); return b; }); K.low = low; K.reset(); };
let a = null, b = null, c = null, turn = 0; K.reset = () => { a = b = c = null; K.now[3] = 0; };
const TW = 128, TH = 64, every = T => T < 12 ? .4 : T < 40 ? .8 : 1.6, looks = T => T < 12 ? 1 : T < 40 ? 2 : 3;
/** Which squares can hold any of it at T seconds. */
const squares = T => {
  B.curve(Math.max(T, .25)); let R = T < 14 ? 158 * Math.pow(Math.min(T / 7.8, 1), .8) * 1.12 + 6 : 0, top = R; for (let i = 0; i < 256; i++) { const x = B.table[i * 4] * 1.10 + 12, h = B.now.top * (i / 255) ** 2; if (x > R) R = x; } if (B.now.top > top) top = B.now.top * 1.05 + 10;
  const near = 475 - R, az = near > 12 ? Math.asin(Math.min(R / 475, 1)) + .06 : Math.PI, el = near > 12 ? Math.min(Math.atan2(top, near) + .05, 1.571) : 1.571, u = .5 * Math.pow(Math.min(az / Math.PI, 1), .7), v = Math.sqrt(el / 1.5708), r = [];
  for (let y = 0; y < H && y / H < v; y += TH) for (let x = 0; x < W; x += TW) if ((x + TW) / W > .5 - u && x / W < .5 + u) r.push([x, y]); return r;
};
const start = (T, k) => { gl.bindFramebuffer(gl.FRAMEBUFFER, fb[k]); gl.viewport(0, 0, W, H); gl.clearColor(0, 0, 0, 0); gl.clear(gl.COLOR_BUFFER_BIT); return { T, k, list: squares(T), n: 0 }; };
const draw = (p, n, sun) => {
  if (p.n >= p.list.length) return; const A = 475 / 6371, ca = Math.cos(A), sa = Math.sin(A), u = G.use(P); G.tex(P, 'tVol', K.vol); G.tex(P, 'tAir', K.air); B.set(P, u, p.T);  gl.uniform4f(u.uS, ...sun, 0); gl.uniform4f(u.uZ, sun[0], sun[1] * ca - sun[2] * sa, sun[1] * sa + sun[2] * ca, 0); gl.bindFramebuffer(gl.FRAMEBUFFER, fb[p.k]); gl.viewport(0, 0, W, H); gl.enable(gl.SCISSOR_TEST);
  for (let i = 0; i < n && p.n < p.list.length; i++) { const [x, y] = p.list[p.n++]; gl.scissor(x, y, TW, TH); for (let j = 0; j < looks(p.T); j++) { gl.uniform4f(u.uT, p.T, W, H, turn * 3 + j); if (j) { gl.enable(gl.BLEND); gl.blendColor(0, 0, 0, 1 / (j + 1)); gl.blendFunc(gl.CONSTANT_ALPHA, gl.ONE_MINUS_CONSTANT_ALPHA); } G.full(); } gl.disable(gl.BLEND); } gl.disable(gl.SCISSOR_TEST);
};
/** Once a frame. T: seconds from the impact, dark: how much of the sky the dust has shut. */
K.tick = (T, dt, sun, dark) => {
  if (T <= 0 || T > 330 || dark > .985) { if (a) K.reset(); return; } gl.disable(gl.DEPTH_TEST); gl.disable(gl.BLEND); const P9 = every(T);
  if (!a || T < a.T - .02 || T > b.T + P9 * 1.5) { a = start(T, 0); draw(a, 1e9, sun); b = start(T + P9, 1); draw(b, 1e9, sun); c = start(T + 2 * P9, 2); turn++; }
  draw(c, Math.max(1, Math.ceil(c.list.length * Math.min(dt, .1) / P9 * 1.15)), sun);
  if (T >= b.T && c.n >= c.list.length) { const k = a.k; a = b; b = c; c = start(Math.max(b.T, T) + every(T), k); turn++; }
  const size = t => Math.pow(t + .6, .9), z = p => clamp(size(p.T) / size(T), .3, 3); K.now = [a.k * 4 + z(a), b.k * 4 + z(b), clamp((T - a.T) / (b.T - a.T), 0, 1), 1];
};
})();
