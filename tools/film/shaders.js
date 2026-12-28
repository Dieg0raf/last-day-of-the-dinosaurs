// The impact film, drawn frame by frame ahead of time (tools/film/render.cjs) because it is far too heavy to draw while you play.
// Kilometres, seconds. x east, y up, z south, measured from the middle of the crater. The laws are in js/blast.js.
(() => {
const S = LA.glsl, F = LA.filmShaders = {};
F.base = `precision highp float; precision highp int; precision highp sampler2D; precision highp sampler3D;
in vec2 uv; layout(location=0) out vec4 o;
uniform vec4 uV[4];       // the camera: place, right, up, ahead (right and up already hold the width and height of the view)
uniform vec4 uT;          // seconds from impact, seconds into the shot, how far the blast in the air has got (km), free
uniform vec4 uA;          // the asteroid: place, radius
uniform vec4 uS;          // direction of the sun, width of a dot seen from 1 km (km)
uniform vec4 uB;          // light of the fire, already multiplied by its size, and the height it comes from
const float PI=3.14159265, RE=6371.; const vec3 BR=vec3(5.8e-3,13.5e-3,33.1e-3), SUN=vec3(5.4,5.1,4.7); const float BM=4e-3;
float cl(float x){ return clamp(x,0.,1.); }
uvec3 pcg3(uvec3 v){ v=v*1664525u+1013904223u; v.x+=v.y*v.z; v.y+=v.z*v.x; v.z+=v.x*v.y; v^=v>>16u; v.x+=v.y*v.z; v.y+=v.z*v.x; v.z+=v.x*v.y; return v; }
uniform vec4 uJ;          // where in the dot this sample looks (x, y, in parts of the picture), number of the sample, number of the picture
vec3 rnd; vec3 dice(float k){ return fract(vec3(pcg3(uvec3(uvec2(gl_FragCoord.xy),uint(uJ.w*8.+k)))>>8u)/16777216.+uJ.z*vec3(.7548776662,.5698402910,.8191725134)); }
uniform highp sampler3D tVol; vec4 vol(vec3 p,float l){ return textureLod(tVol,p,max(l,0.)); }
float finest(float t,float size){ return log2(max(t*size*256.*uS.w,.01)); }       // which copy of the noise to read t km away, for a pattern of this size
vec3 kelvin(float k){ k=max(k,.6); vec3 c=vec3(36.7,54.9,115.7)/(exp(vec3(23.587,26.16,30.942)/k)-1.); c=vec3(1.,pow(c.g/c.r,1.7),pow(c.b/c.r,1.45)); return c/max(1.,max(c.g*.8,c.b*.7)); }   // Planck's law at three wavelengths, turned into the red, green and blue of a screen (within a few percent of the full sum over all wavelengths from 1500 to 10000 K)
float alt(vec3 p){ float c=dot(p,p)+2.*RE*p.y; return c/(sqrt(max(c+RE*RE,1.))+RE); }
vec2 ball(vec3 p,vec3 d,float h){ float b=dot(p,d)+RE*d.y, c=dot(p,p)+2.*RE*p.y-h*(2.*RE+h), q=b*b-c; if(q<0.) return vec2(-1); q=sqrt(q); return b<0.?vec2(c/(-b+q),-b+q):vec2(-b-q,-c/(b+q)); }
float macroShadow(vec3 p); float burnt(vec2 g); float smokeTop(vec2 g,float t); vec3 burning(float k);
// ---- air
vec3 sunAt(vec3 p){ float h=max(alt(p),0.), mu=(dot(p,uS.xyz)+RE*uS.y)/(RE+h), dip=-sqrt(2.*h/RE), z=degrees(acos(clamp(mu,0.,1.))); float m=1./(max(mu,0.)+.15*pow(max(93.885-z,1.),-1.253)); return SUN*exp(-(BR*8.*exp(-h/8.)+BM*1.2*exp(-h/1.2))*m*.62)*smoothstep(dip-.012,dip+.02,mu); }
#ifdef ENTRY
#define FIREPOS uA.xyz
#else
#define FIREPOS vec3(0,uB.w,0)
#endif
vec3 firelight(vec3 p){ vec3 q=p-FIREPOS; return uB.rgb/(dot(q,q)+uB.w*uB.w*.5+uT.w); }
vec3 air(vec3 p0,vec3 d,float t1,out vec3 T1){
  vec3 L=vec3(0); T1=vec3(1); vec2 e=ball(p0,d,90.); if(e.y<=0.) return L; float a=max(e.x,0.), b=min(e.y,t1); if(b<=a) return L;
  float mu=dot(d,uS.xyz), pr=.0597*(1.+mu*mu), pm=.0796*.5776/pow(1.5776-1.52*mu,1.5)*1.7+.012; bool low=alt(p0)<25.; const float N=20.;
  for(float i=0.;i<N;i++){ float u0=i/N,u1=(i+1.)/N,u=(i+rnd.y)/N; if(low){ u0*=u0; u1*=u1; u*=u; } else if(t1<9e4){ u0=1.-(1.-u0)*(1.-u0); u1=1.-(1.-u1)*(1.-u1); u=1.-(1.-u)*(1.-u); }
    float t=a+(b-a)*u, s=(b-a)*(u1-u0); vec3 p=p0+d*t; float h=max(alt(p),0.), dr=exp(-h/8.)*s, dm=exp(-h/1.2)*s; vec3 tr=exp(-(BR*dr+BM*dm*1.1)), sl=sunAt(p); vec3 s1=sl*(BR*pr*dr+BM*pm*dm)+firelight(p)*(BR*.08*dr+BM*.08*dm)+sl*BR*dr*.030; L+=T1*s1*.5*(1.+tr); T1*=tr; }
  return L; }
`;
// ------------------------------------------------------------------ sea, coast, land and weather, from above. g: km east and south of the crater
F.earth = `
float coast(vec2 g){ vec2 w=(vol(vec3(g*.0019,.33),0.).gr-.5)*70.; g+=w; return (g.y-205.)/95.+(vol(vec3(g*.0008+.2,.62),0.).g-.5)*2.2+(vol(vec3(g*.0047,.25),0.).g-.5)*.85+(vol(vec3(g*.026,.75),0.).g-.5)*.30+(vol(vec3(g*.11,.15),0.).g-.5)*.06; }
float hills(vec2 g){ return vol(vec3(g*.0052,.11),0.).g*.50+vol(vec3(g*.021,.37),0.).r*.30+vol(vec3(g*.085,.71),0.).r*.14+vol(vec3(g*.33,.21),0.).r*.06; }
// The noise repeats like a tile. Cut through it at a slant, never the same slant twice, and no pattern ever comes round again
vec3 slant(vec2 g){ return g.x*vec3(.3803,.5207,.7643)+g.y*vec3(-.8076,.5898,0.); } vec3 slant2(vec2 g){ return g.x*vec3(-.4166,.7124,.5646)+g.y*vec3(-.8632,-.5048,0.); }
// how thick the weather is: storms hundreds of km wide, broken into banks, then into heaps a few km across
float weather(vec2 g,float t){
  vec2 w0=(vol(vec3(g*.00045+.6,.13),0.).gr-.5); vec2 q=g+w0*420.; vec4 a=vol(vec3(q*.00060+.37,.9),0.); vec2 w=(vol(vec3(q*.0019+.1,.44),0.).gb-.5); q=g+w0*240.+w*90.;
  vec4 b=vol(vec3(q*.0029+a.gb*.10,.2),finest(t,.0029)), c=vol(slant(q)*.0117+b.grb*.09+.55,finest(t,.0117)), e=vol(slant2(g+w*22.)*.043+c.gbr*.11+.3,finest(t,.043)), f=vol(slant(g+c.gr*6.)*.161+e.gbr*.12+.8,finest(t,.161));
  float big=a.g*.95+b.g*.42-.18; float s=big+(c.r-.5)*.24+(c.g-.5)*.16+(e.r-.5)*.15+(e.g-.5)*.08+(f.r-.5)*.085+(f.b-.45)*.03;
  float cells=smoothstep(.36,.50,big)*smoothstep(.62,.50,big); s+=cells*((e.b*.45+f.b*.30+c.b*.25)-.42)*.24; return s-.02; }
const float SKYLID=5.;    // height of the weather, km
vec3 sea(vec3 p,vec3 d,float t,float shade,float rough){
  vec2 g=p.xz; float L=coast(g); vec3 up=normalize(p+vec3(0,RE,0)), sl=sunAt(p)*shade, fl=firelight(p); float mu=max(dot(up,uS.xyz),0.), dp=cl(-L*1.7-.06+(vol(vec3(g*.0062,.8),0.).g-.5)*.9+(vol(vec3(g*.031,.4),0.).g-.5)*.25);
  vec3 body=mix(vec3(.030,.105,.105),vec3(.0022,.0105,.026),smoothstep(0.,.34,dp)); body=mix(body,vec3(.10,.15,.13),smoothstep(-.05,.0,L)*.6);
  // the wind roughens it in patches. What is too small to see goes into how wide the glitter spreads
  float wind=.55+.9*vol(vec3(g*.0079+.3,.7),0.).r*vol(vec3(g*.041,.2),0.).g*2., s2=.020*wind+.004; vec2 sl2=vec2(0); for(int i=0;i<4;i++){ float f=i==0?.35:i==1?1.3:i==2?4.7:17.; float l=finest(t,f), k=smoothstep(5.5,2.,l); if(k<=0.) break; vec4 n=vol(vec3(g*f+vec2(.13,.07)*float(i)+uT.x*.004*f*vec2(.3,.1),.37*float(i)),l); sl2+=(n.gb-vec2(.5,.47))*k*(i==0?.10:i==1?.16:i==2?.22:.24)*sqrt(wind); }
  s2=mix(s2,.10,rough); vec3 N=normalize(up+vec3(sl2.x,0.,sl2.y)), V=-d; float nv=max(dot(N,V),.02), F=.02+.98*pow(1.-nv,5.)*mix(1.,.35,rough); 
  vec3 c=body*(sl*mu*.95+fl*max(uB.w,1.)/max(length(p-FIREPOS),1.)*.8+vec3(.05,.08,.13)*(sl*.5+.05)); vec3 H=normalize(uS.xyz+V); float ch=max(dot(N,H),.05), t2=(1.-ch*ch)/(ch*ch); c+=sl*(.02+.98*pow(1.-max(dot(V,H),0.),5.))*exp(-t2/s2)/(PI*s2*ch*ch*ch*ch)/(4.*max(nv,.10))*mix(1.,.3,rough);
  vec3 q=FIREPOS-p; float ql=length(q); vec3 Q=q/ql; H=normalize(Q+V); ch=max(dot(N,H),.05); t2=(1.-ch*ch)/(ch*ch); float s3=s2+pow(uB.w*.55/ql,2.); c+=fl*(.02+.98*pow(1.-max(dot(V,H),0.),5.))*exp(-t2/s3)/(PI*s3*ch*ch*ch*ch)/(4.*max(nv,.10));
  vec3 R=reflect(d,N); vec3 skyc=mix(vec3(.30,.42,.55),vec3(.055,.12,.26),cl(R.y*1.6)); c+=skyc*F*(sl*.12+.03);
  c=mix(c,(sl*mu+fl*.5+vec3(.03,.045,.06))*vec3(.60,.64,.66)/PI*(.55+.9*vol(vec3(g*.37,.6),finest(t,.37)).r),rough*(.30+.45*vol(vec3(g*.09,.1),finest(t,.09)).r)); return c; }
float wv=0., dust=0.; vec3 fires=vec3(0);
vec3 land(vec3 p,float t,float shade){ vec2 g=p.xz; float L=coast(g), h=hills(g), hs=hills(g+uS.xz*1.6), hs2=hills(g+uS.xz*.45); vec3 up=normalize(p+vec3(0,RE,0)), sl=sunAt(p)*shade, fl=firelight(p); float mu=max(dot(up,uS.xyz),0.), wet=smoothstep(.36,.62,vol(vec3(g*.0034,.52),0.).g+(h-.5)*.4), fine=vol(vec3(g*.61,.3),finest(t,.61)).r;
  vec3 al=mix(vec3(.016,.034,.013),vec3(.062,.066,.030),1.-wet)*(.62+.6*h)*(.75+.5*fine); al=mix(al,vec3(.115,.098,.066),smoothstep(.56,.72,h+(1.-wet)*.10)*.55);
  { float rv=0.; vec2 q=g+(vol(vec3(g*.013,.6),0.).gr-.5)*26.; float n1=vol(vec3(q*.0072,.31),finest(t,.0072)).g-.5, n2=vol(vec3(q*.021+.4,.83),finest(t,.021)).g-.5; float w1=max(.0011,t*uS.w*.0072*.5); rv=smoothstep(w1*2.6,w1*.6,abs(n1))*min(.0011/w1*2.,1.); float w2=max(.0012,t*uS.w*.021*.5); rv=max(rv,smoothstep(w2*2.2,w2*.5,abs(n2))*min(.0012/w2*1.6,1.)*.7); al=mix(al,vec3(.020,.040,.042),rv*.75*smoothstep(.70,.5,h)); } al=mix(al,vec3(.30,.27,.21),smoothstep(.020,.0,L)*.7); 
#ifdef TRAVEL
  { float cr=vol(vec3(g*4.3,.21),finest(t,4.3)).b, cr2=vol(vec3((g+uS.xz*.012)*4.3,.21),finest(t,4.3)).b, bn=burnt(g); al=mix(al,vec3(.024,.020,.017)*(.6+.9*fine),bn*.88); al*=clamp(.75+(cr-.45)*1.3+(cr-cr2)*5.,.3,1.8); fires=burning(1.32)*2.2*bn*smoothstep(.63,.80,vol(vec3(g*.55,.77),finest(t,.55)).b*.6+vol(vec3(g*3.1,.17),finest(t,3.1)).b*.4)*smoothstep(.45,.60,vol(vec3(g*.017,.5),0.).r); float w=uT.x*5.-length(g), e=exp(-max(w,0.)/7.)*smoothstep(-1.2,.8,w); wv=sin(w*1.15)*e; dust=e*(.35+.9*fine); }
#endif
  float rel=clamp(1.+(h-hs)*7.+(h-hs2)*8.,.25,2.2); rel*=1.+wv*.55; al=mix(al,vec3(.25,.205,.155),cl(dust*.42)); return al*(sl*mu*rel+fl*.35+vec3(.05,.08,.13)*(sl*.45+.05))/1.6+fires; }
#ifdef TRAVEL
// Forest within sight of the fireball caught fire in its first seconds. Slopes that face away were spared.
float burnt(vec2 g){ vec2 c=normalize(-g); float n=hills(g+c*2.5)-hills(g); return smoothstep(-.07,.03,-n+(vol(vec3(g*.03,.7),0.).r-.5)*.12)*smoothstep(.0,.03,coast(g)); }
float smokeTop(vec2 g,float t){ vec4 a=vol(vec3(g*.0105+.2,.35+uT.x*.0002),finest(t,.0105)), b=vol(vec3(g*.047+a.gb*.10,.6-uT.x*.0010),finest(t,.047)); float s=a.r*.50+b.r*.50; float w=uT.x*5.-length(g)+(b.g-.5)*2.2, on=smoothstep(-.1,.25,(g.y-222.)/95.+(a.g-.5)*1.4); return ((s-.475)*8.*min(uT.x/60.,1.3)+0.)*on+on*1.7*smoothstep(-.4,1.6,w)*exp(-max(w,0.)/6.)*(.45+1.1*b.b); }
float heaps(vec2 g,float t){ vec2 w0=(vol(vec3(g*.00045+.6,.13),0.).gr-.5); vec2 q=g+w0*420.; vec4 a=vol(vec3(q*.00060+.37,.9),0.); vec2 w=(vol(vec3(q*.0019+.1,.44),0.).gb-.5); q=g+w0*240.+w*90.; float s=a.g*.95-.20; if(s<.12) return 0.; vec4 b=vol(vec3(q*.0029+a.gb*.10,.2),0.); s+=b.g*.42; if(s<.36) return 0.; vec4 c=vol(slant(q)*.0117+b.grb*.09+.55,finest(t,.0117)), e=vol(slant2(g+w*22.)*.043+c.gbr*.11+.3,finest(t,.043)); return s+(c.r-.5)*.30+(c.g-.5)*.16+(e.r-.5)*.20; }
// how much cloud (x) and smoke (y) there is at a place
vec2 thick(vec3 p,float a,float t,int fine){ vec2 g=p.xz; float hp=heaps(g,t), ct=(hp-.535)*21., sm=smokeTop(g,t); vec2 r=vec2(0); float w0=uT.x*5.-length(g); if(ct<=0.&&sm<=0.&&(w0<-3.||w0>18.)) return r; vec3 q=vec3(g.x,a,g.y); vec4 n=vol(q*.15+.3,finest(t,.15)); float f=n.r, m=.5; if(fine>0){ vec4 k=vol(q*.56+n.gba*.10,finest(t,.56)); m=k.r; if(fine>1){ vec4 z=vol(q*1.9+k.gba*.08,finest(t,1.9)); m=m*.7+z.r*.3; } }
  if(ct>0.&&a>.9){ float h=a-1., roof=min(ct,4.4), d=1.-h/roof; r.x=cl((d*1.15-(1.-f)*1.05-(1.-m)*.55+.16)*3.2)*smoothstep(-.05,.12,h); }
  if(sm>0.) r.y=cl((1.-a/sm-(1.-f)*.55-(1.-m)*.65+.26)*2.4); { float w=uT.x*5.-length(g)+(f-.6)*2.4; if(w>-1.&&w<16.&&g.y>215.){ float top=.35+1.15*smoothstep(0.,3.,w); r.y=max(r.y,cl(smoothstep(-.3,.6,w)*exp(-max(w,0.)/4.5)*smoothstep(top,top*.25,a)*(.35+1.5*(m-.35)))); } } return r; }
// walk down through the layer that holds clouds and smoke
void lowAir(vec3 P0,vec3 d,float far,inout vec3 vc,inout float tr,inout float ft){
  vec2 k=ball(P0,d,5.6); if(k.y<=0.) return; float a0=max(k.x,0.), b0=min(k.y,min(far,330.)); if(b0<=a0) return; const float N=96.; float e0=log(a0+3.), e1=log(b0+3.);
  vec2 sd=normalize(uS.xz); float up=uS.y/length(uS.xz); vec3 L=vec3(0); float K=1., f2=-1.;
  for(float i=0.;i<N;i++){ float t=exp(mix(e0,e1,(i+rnd.x)/N))-3., st=(t+3.)*(e1-e0)/N; vec3 p=P0+d*t; float a=alt(p); if(a>5.6) continue; if(a<0.) break; vec2 D=thick(p,a,t,2); if(D.x+D.y<=.004) continue;
    float o1=0., l=.10+.12*rnd.z, at=0.; vec3 S9=uS.xyz; for(int j=0;j<4;j++){ vec3 q=p+S9*(at+l*.6); vec2 D2=thick(q,alt(q),t,j<1?1:0); o1+=(D2.x*5.+D2.y*1.7)*l; at+=l; l*=2.4; }
    vec3 sl=sunAt(p)*macroShadow(p); float s1=.72*exp(-o1*1.0)+.24*exp(-o1*.26)+.05*exp(-o1*.06), hz=cl(a/3.); vec3 am=vec3(.06,.085,.125)*(.45+.75*hz); vec3 cc=vec3(.83,.84,.86)*(sl*s1*.36+am*(sl*.17+.03)*1.2), cs=mix(mix(vec3(.33,.29,.255),vec3(.20,.172,.150),D.y),vec3(.52,.44,.34),smoothstep(-1.5,1.,uT.x*5.-length(p.xz))*smoothstep(13.,5.,uT.x*5.-length(p.xz)))*(sl*s1*.40+am*(sl*.17+.03)*1.4)+burning(1.22)*1.1*smoothstep(.8,.0,a)*D.y*smoothstep(.50,.72,vol(vec3(p.xz*.9,.4),finest(t,.9)).b);
    float op=D.x*5.+D.y*1.7, q=1.-exp(-op*st); if(f2<0.&&K*(1.-q)<.55) f2=t; L+=K*q*(cc*D.x*5.+cs*D.y*1.7)/op; K*=1.-q; if(K<.012) break; }
  vc=vc*K+L; if(ft>0.&&K<.5&&f2>0.) ft=f2; else if(ft<0.&&K<.98) ft=f2>0.?f2:b0*.6; tr*=K; }
#endif
// everything on the ground and the weather over it. t: how far away
vec3 ground(vec3 P0,vec3 d,float t){
  vec3 p=P0+d*t; float T=uT.x, sweep=uT.z, rho=length(p.xz); vec2 k=ball(P0,d,SKYLID); float under=0.; { vec2 g=p.xz+uS.xz/max(uS.y,.12)*SKYLID*.9; under=smoothstep(.52,.66,weather(g,t))*smoothstep(sweep*.93,sweep*1.02+.01,length(g)); } float sh=(1.-.78*under)*macroShadow(p);
  float L=coast(p.xz), lm=smoothstep(-.006,.006,L), beat=0.; if(T>0.){ float w=T*5.-rho; beat=.35*exp(-max(w,0.)/9.)*smoothstep(-1.5,.5,w)*smoothstep(20.,70.,rho); } float torn=T>0.?smoothstep(sweep*1.005,sweep*.93,rho):0.; if(torn>0.){ vec2 h2=p.xz/max(rho,1.); float n1=vol(vec3(h2*2.1,rho*.0021-T*.004),0.).r, n2=vol(vec3(h2*7.+n1*.2,rho*.0075-T*.010),finest(t,.05)).r, n3=vol(vec3(h2*23.+n2*.15,rho*.024-T*.02),finest(t,.16)).r; torn*=cl(.12+1.9*(n1*.5+n2*.33+n3*.17-.36)+.35*smoothstep(sweep*.80,sweep,rho)); }
  vec3 c=lm<1.?sea(p,d,t,sh,max(torn,beat)):vec3(0.); if(lm>0.){ vec3 l=land(p,t,sh); l=mix(l,(sunAt(p)*sh*max(uS.y,.1)+firelight(p)*.5+.03)*vec3(.10,.08,.06),torn*.8); c=mix(c,l,lm); }
  
#ifdef TRAVEL
  if(k.x<330.) k.x=-1.;
#endif
  if(k.x>0.&&k.x<t){ vec3 q=P0+d*k.x; float cr=length(q.xz), gap=smoothstep(sweep*.955,sweep*1.01+.01,cr+(vol(vec3(q.xz*.03,.3),0.).g-.5)*6.); float c0=weather(q.xz,k.x), cv=smoothstep(.53,.68,c0)*gap; if(cv>.003){ vec2 s=uS.xz; float c1=weather(q.xz+s*1.6,k.x), c2=weather(q.xz+s*5.,k.x), c3=weather(q.xz+s*15.,k.x); float lit=exp(-max(c1-c0+.010,0.)*17.)*.55+.45*exp(-(max(c2-.52,0.)*5.+max(c3-.55,0.)*3.)); lit*=mix(.6,1.,smoothstep(.0,.05,c0-c1+.02)); vec2 fd=normalize(-q.xz+1e-3); float f1=weather(q.xz+fd*4.,k.x); float fr=cl(.55+(c0-f1)*7.);
      vec3 cc=vec3(.80,.81,.83)*(sunAt(q)*macroShadow(q)*lit*.34+firelight(q)*.32*fr*(.5+.5*cl(uB.w/max(length(q.xz),1.)*3.))+vec3(.045,.066,.10)*(.35+.65*lit)*(sunAt(q)*.2+.02)); c=mix(c,cc,cv*.97); } }
  return c; }
`;
// ------------------------------------------------------------------ the cloud of the impact
F.cloud = S.thrown + `
// is the sun hidden from here by the great cloud? Five looks along the way are enough for something this big
float macroShadow(vec3 p){ if(uT.x<.5||uC.x<8.) return 1.; float s=1., H=uC.x; for(int i=0;i<7;i++){ float l=(float(i)+rnd.z)/7.; l=l*l*H*3.6+2.; vec3 q=p+uS.xyz*l; float a=alt(q); if(a>H) break; vec4 k=curve(a); float r=length(q.xz), w=2.+.06*a, in1=smoothstep(w,-w,(r-k.x)*k.y); vec3 U=vec3(q.x,a+.5*GG*uT.x*uT.x,q.z)/(uT.x+.6)-LEAN*.5; in1*=smoothstep(1.05,.92,length(U)/UM); s=min(s,1.-in1); } return s; }
float lum(vec3 c){ return dot(c,vec3(.25,.6,.15)); }
void blastCloud(vec3 P0,vec3 d,float far,inout vec3 vc,inout float tr,inout float ft){
  float T=uT.x, skin=uC.w, foot=uC.y; vec3 S0=uS.xyz; if(T<.3) return;
  float H=uC.x*1.02+20., br=max(H*1.04,foot+40.)*1.08; vec3 bc=vec3(0,H*.45,0), so=P0-bc; float b=dot(so,d), hh=b*b-dot(so,so)+br*br; if(hh<=0.) return; hh=sqrt(hh); float t=max(-b-hh,0.), end=min(-b+hh,far); t+=rnd.x*1.5;
  for(int i=0;i<150;i++){ if(t>end||tr<.012) break; vec3 p=P0+d*t; float a=alt(p), ld=finest(t,.02)-1.; if(a<-1.) break; float up=max(a,0.); Cloud c=cloudAt9(p,a,T,ld,true); float w=.9+.060*up, st=max(max(c.f*.55,w*.15),t*.0011), rr=length(p.xz); vec2 q2=p.xz/max(rr,.1);
    // steam and spray: the falling foot of the curtain drives it out over the sea
    float hs=2.4+.15*T, wd=7.+.62*T, su=(rr-foot)/wd; if(su>-1.1&&su<1.1&&a<hs*1.5){ st=min(st,max(hs*.09,t*.0011)); vec3 v=vec3(q2*(rr*.05-T*.03),a*.12-T*.010); float l1=finest(t,.05); vec4 m=vol(v+.3,l1), m2=vol(v*3.1+m.gba*.12,l1+1.6), m3=vol(v*9.+m2.gba*.1,l1+3.2); float body=m.r*.55+m2.r*.30+m3.b*.15, sg=cl((body-.26-.40*a/hs*(1.+max(su,0.))-.34*abs(su+.15))*6.)*smoothstep(.4,2.5,T);
      if(sg>0.){ vec3 g=p+S0*hs*.30; float r9=length(g.xz); vec4 n=vol(vec3(g.xz/r9*(r9*.05-T*.03),alt(g)*.12-T*.010)+.3,l1); float l=cl(.52+(m.r-n.r)*2.4+(m2.r-.5)*1.1); vec3 e=vec3(.78,.79,.80)*(sunAt(p)*macroShadow(p)*(.05+.95*l*l)*.32+vec3(.09,.13,.20)*.30*(.5+.5*l)+firelight(p)*.25*cl(.6-su*.4)); float k=1.-exp(-sg*st*1.8); if(ft<0.&&tr*(1.-k)<.6) ft=t; vc+=tr*k*e; tr*=1.-k; } }
    else if(a<40.) st=min(st,max(max(a-hs*1.5,(abs(su)-1.1)*wd)*.6,hs*.10));
    if(c.f<0.){ float dn=cl(-c.f/(w*.45)); vec4 q=curve(a);
      // towards the sun: how much cloud is in the way, in four steps that grow
      float ts=0., l=w*(.35+.3*rnd.z), at=0.; for(int k=0;k<4;k++){ vec3 g=p+S0*(at+l*.6); Cloud s=cloudAt9(g,alt(g),T,ld+float(k)*.7,k<2); ts+=cl(-s.f/(w*.5)+.02)*l/w; at+=l; l*=2.1; if(ts>4.) break; }
      vec3 big=p+S0*w*9.; float far9=macroShadow(big); float lit=(.80*exp(-ts*2.6)+.15*exp(-ts*.75)+.03*exp(-ts*.2))*mix(.05,1.,far9);
      vec3 Nc=vec3(q2.x*q.y,-sqrt(max(1.-q.y*q.y,0.)),q2.y*q.y), Np=normalize(c.u+vec3(0,.8,0)), N9=normalize(mix(Np,Nc,c.side)); Cloud o9=cloudAt9(p+N9*w*1.3,alt(p+N9*w*1.3),T,ld+.5,false); float open=cl(.30+(o9.f-c.f)/(w*1.7)*.70);
      vec3 pale=mix(vec3(.385,.310,.232),vec3(.60,.575,.54),smoothstep(16.,1.,a)), rock=vec3(.112,.082,.058), al=mix(rock,pale,cl(.05+1.7*(c.n-.20))); al=mix(vec3(.300,.236,.180)*(.45+1.1*c.n),al,c.side);
      float deep=cl(-c.f/(w*3.2)), k=skin*(.68+.85*deep+.95*(.50-c.n)+.45*(1.-open))*mix(1.,.72+.30*exp(-up/30.),c.side); vec3 below=mix(vec3(.16,.20,.27),vec3(.10,.15,.24),smoothstep(0.,30.,a))*lum(sunAt(vec3(p.x,0.,p.z)))*.30;
      vec3 e=al*(sunAt(p)*lit*.34*2.15+below*open*(.35+.65*cl(.5-N9.y*.5))+firelight(p+N9*30.)*.02)+burning(k)*(.30+.70*deep);
      float q9=1.-exp(-dn*st/(w*.26)); if(ft<0.&&tr*(1.-q9)<.6) ft=t; vc+=tr*q9*e; tr*=1.-q9; st=max(w*.17,t*.0011); }
    t+=st*(.75+.5*fract(rnd.x+float(i)*.618)); } }
// The first ball of fire. Above 3000 K it hides everything; at 7.8 s, 156 km from middle to edge, it goes clear. Its skin is mottled, as in films of bomb tests
void fireball(vec3 P0,vec3 d,float far,inout vec3 vc,inout float tr,inout float ft){
  float T=uT.x; if(T<=0.||T>=14.) return; float skin=uC.w, Rf=156.*pow(cl(T/7.8),.8)*(1.+.010*max(T-7.8,0.)), clear=smoothstep(6.6,12.5,T), b=dot(P0,d), h=b*b-dot(P0,P0)+Rf*Rf*1.35; if(h<=0.) return; h=sqrt(h); float a=max(-b-h,0.), z=min(-b+h,far); if(z<=a) return; const float N=44.; float s2=(z-a)/N, t=a+rnd.y*s2, tr2=1., fd=-1.; vec3 f=vec3(0);
  for(float i=0.;i<N;i++){ vec3 p=P0+d*t, u=p/Rf; float r=length(u); vec3 o3=u/max(r,.2); vec4 n=vol(u*.36-o3*T*.005+.1,0.); float s=1.-r+(n.r-.62)*.16; if(s>-.12){ vec4 m=vol(u*1.35+n.gba*.10-o3*T*.018,0.), m2=vol(u*4.6+m.gba*.10,0.), m3=vol(u*15.+m2.gba*.08,1.); s+=(m.r-.55)*.085+(m2.r-.5)*.035+(m3.b-.5)*.012; float dn=smoothstep(0.,.035,s), sk=(m.r-.55)*1.1+(m2.r-.5)*.62+(m2.b-.42)*.22+(m3.r-.5)*.20; float k=skin*(.93+.52*sk+.16*cl(1.-r))*mix(.80,1.05,pow(cl(dot(o3,-d)),.6)); k*=mix(1.,.80+.25*(.6-n.r),clear); float q=1.-exp(-dn*s2/Rf*mix(60.,.9,clear)*(1.-smoothstep(10.5,14.,T))*mix(1.,smoothstep(.2,1.,r),clear)); f+=tr2*q*burning(k); tr2*=1.-q; if(tr2<.6&&fd<0.) fd=t; if(tr2<.008) break; } t+=s2; }
  vc=vc*tr2+f; tr*=tr2; if(fd>0.&&(ft<0.||fd<ft)) ft=fd; }
// The blast in the air. Behind its front the damp air over the sea thins, cools and turns to mist for a moment, as it does round a bomb test at sea
void shockMist(vec3 P0,vec3 d,float far,inout vec3 vc,inout float tr,inout float ft,int N){
  float T=uT.x, R=uT.z; if(T<7.) return; const float HT=15.; vec2 lid=ball(P0,d,HT); if(lid.y<=0.) return; float a=max(lid.x,0.), b=min(lid.y,far); float A=dot(d.xz,d.xz), B=dot(P0.xz,d.xz), C=dot(P0.xz,P0.xz)-(R+2.)*(R+2.), q=B*B-A*C; if(q<=0.) return; q=sqrt(q); a=max(a,(-B-q)/A); b=min(b,(-B+q)/A); if(b<=a) return;
  vec3 L=vec3(0); float K=1.; float wd=5.+.10*T; for(int g=0;g<2;g++){ float C2=dot(P0.xz,P0.xz)-(R-wd)*(R-wd), q2=B*B-A*C2, x0=a, x1=b; if(q2>0.){ q2=sqrt(q2); if(g==0) x1=min(b,(-B-q2)/A); else x0=max(a,(-B+q2)/A); } else if(g==1) break; if(x1<=x0) continue; float st=(x1-x0)/float(N); for(int i=0;i<N;i++){ float t=x0+(float(i)+rnd.x)*st; vec3 p=P0+d*t; float al=max(alt(p),0.), r=length(p.xz), u=(R+(vol(vec3(p.xz/r*3.,al*.05),0.).g-.5)*9.+(vol(vec3(p.xz/r*14.,al*.2),0.).r-.5)*3.-al*al*.012-r)/wd; if(u<0.||u>1.) continue; vec4 m=vol(vec3(p.xz*.042,al*.10-T*.02),finest(t,.042)), m2=vol(vec3(p.xz*.17,al*.32)+m.gba*.1,finest(t,.17)); float dn=smoothstep(0.,.06,u)*smoothstep(1.,.25,u)*smoothstep(HT,2.,al)*cl((m.r*.6+m2.r*.4-.30-.02*al)*3.2); dn+=smoothstep(1.2,0.,al)*smoothstep(0.,.03,u)*smoothstep(1.,.3,u)*1.4*m2.r; if(dn<=0.) continue; float k=1.-exp(-dn*st*.16); vec3 e=vec3(.82,.83,.85)*(sunAt(p)*macroShadow(p)*(.10+.24*m2.r)+vec3(.09,.13,.20)*.22+firelight(p)*.22); if(ft<0.&&K*(1.-k)<.5) ft=t; L+=K*k*e; K*=1.-k; } }
  vc=vc*K+L; tr*=K; }
`;
F.end = `
#ifdef ENTRY
// ------------------------------------------------------------------ the asteroid: 12 km of dark rubble, like Ryugu and Bennu, at 20 km a second
const vec3 UP=vec3(.3536,.8660,-.3536);      // the way it came from: north-east, 60 degrees up
mat3 spin(){ float a=.6+uT.x*.035, c=cos(a), s=sin(a); return mat3(c,0.,-s,0.,1.,0.,s,0.,c)*mat3(1.,0.,0.,0.,.8,.6,0.,-.6,.8); }
float shape(vec3 q,float l){ vec3 e=q/vec3(1.10,.93,1.)/uA.w; float r=length(e); vec3 n=e/max(r,.01); vec4 a=vol(n*.115+.31,0.), b=vol(q*.055+.2,0.), c=vol(q*.19+b.gba*.06,max(l,0.)), d=vol(q*.62+c.gba*.05,max(l+1.7,0.)), f=vol(q*1.9,max(l+3.3,0.)); float h=(a.g-.5)*2.6+(b.g-.5)*1.5+(c.b-.45)*.62+(d.b-.45)*.26+(f.b-.45)*.09;
  for(int i=0;i<5;i++){ vec3 k=normalize(vec3(pcg3(uvec3(i,7,3))>>8u)/8388608.-1.); float R=.16+.17*fract(float(i)*.618+.2), x=acos(clamp(dot(n,k),-1.,1.))/R; h+=uA.w*R*(-.20*(1.-x*x)*step(x,1.)+.055*exp(-pow((x-1.)*3.6,2.))); }
  return (r-1.)*uA.w*.95-h*.75; }
// how dense the air is, against 80 km up where the front becomes as bright as it can get
float thickAir(float a){ return clamp(exp(-(a-78.)/7.),0.,1.); }
void asteroid(vec3 P0,vec3 d,inout float far,inout vec3 bg,inout vec3 vc,inout float tr,inout float ft){
  vec3 C=uA.xyz, so=P0-C; float R=uA.w, b=dot(so,d), c0=dot(so,so); mat3 M=spin(); float rk=-1.; { float q=b*b-c0+R*R*1.75; if(q>0.){ q=sqrt(q); float t=max(-b-q,0.), e=-b+q; for(int i=0;i<110;i++){ vec3 p=(so+d*t)*M; float l=finest(t,.19), s=shape(p,l); if(s<t*uS.w*.5){ rk=t; break; } t+=s*.62; if(t>e) break; } } }
  float hc=max(alt(C),0.), on=thickAir(alt(C-UP*R));
  if(rk>0.&&rk<far){ vec3 p=(so+d*rk), q=p*M; float l=finest(rk,.19), e=max(rk*uS.w*.8,.004); vec3 n=normalize(vec3(shape(q+vec3(e,0,0),l)-shape(q-vec3(e,0,0),l),shape(q+vec3(0,e,0),l)-shape(q-vec3(0,e,0),l),shape(q+vec3(0,0,e),l)-shape(q-vec3(0,0,e),l))), sd=uS.xyz*M; float sh=1., t=.05; for(int i=0;i<26;i++){ float s=shape(q+sd*t,l); sh=min(sh,s*14./t); if(sh<0.||t>7.) break; t+=max(s*.8,.04); } sh=smoothstep(0.,1.,sh); float mu=max(dot(n,sd),0.); vec4 a=vol(q*.21,0.), f=vol(q*1.4,finest(rk,1.4)); vec3 al=vec3(.112,.103,.094)*(.55+.9*a.r)*(.7+.6*f.b); vec3 L=SUN*mu*sh; vec3 dn=normalize(-(P0+d*rk)-vec3(0,RE,0))*M; L+=vec3(.42,.62,1.)*.50*(.5+.5*dot(n,dn))*smoothstep(500.,40.,hc+20.);
    // light from the glowing air in front of it creeps round its edge
    vec3 fw=-UP*M; float nf=dot(n,fw), ax=dot(p,-UP)/R; L+=kelvin(6.)*46.*on*cl(nf*.8+.2)*pow(smoothstep(-.1,1.,ax),2.)*.8; float hk=mix(.9,4.4,smoothstep(-.30,1.05,ax+(a.r-.5)*.5+(f.b-.45)*.30+nf*.25)); vec3 glow9=kelvin(hk)*min(40.*pow(hk/3.,6.),46.)*pow(on,.8)*(.55+.9*f.b); bg=al*L+glow9; far=rk; }
  // the air in front cannot get out of the way: it is squeezed until it glows like the face of the sun, and streams back round the rock
  float ax0=dot(so,-UP), axd=dot(d,-UP); vec3 rs=so+UP*ax0, rd=d+UP*axd; float A=dot(rd,rd), B=dot(rs,rd), RW=R*3.1, q=B*B-A*(dot(rs,rs)-RW*RW); if(q<=0.||on<.0004) return; q=sqrt(q); float a=max((-B-q)/A,0.), z=min((-B+q)/A,far); { float u=(R*1.35-ax0)/axd, v=(-150.-ax0)/axd; a=max(a,min(u,v)); z=min(z,max(u,v)); } if(z<=a) return;
  float t=a; float t0=dot(-so,d); for(int i=0;i<170;i++){ float g=abs(t-t0); float st=max(.16,min(g*.045,1.6))*(1.+.0*rnd.x); float tj=t+st*fract(rnd.x+float(i)*.618); if(tj>z||tr<.01) break; t+=st; vec3 p=P0+d*tj-C; float x=dot(p,-UP)/R, y=length(p+UP*dot(p,-UP))/R, al=alt(P0+d*tj); if(al<0.) break; float ta=thickAir(al); if(ta<.0005) continue; 
    float back=max(.25-x,0.), age=back*R/20.; vec3 sp=p/R; vec3 an=vec3(dot(p,normalize(vec3(UP.z,0.,-UP.x))),dot(p,-UP),0.); 
    // the front: a cap a tenth of its size thick, opening out and thinning behind
    vec4 m9=vol((P0+d*tj)*.16,0.);
    float xs=1.085-y*y*.52+(m9.r-.5)*.10*y, cap=smoothstep(.0,.05+.20*y*y,xs-x)*pow(smoothstep(-.35,1.0,x),2.2)*pow(cl(1.55-y*1.05),1.6);
    // the trail: hot, torn air that widens slowly and cools
    vec3 w=(P0+d*tj); float stretch=.35; vec3 wn=w+UP*dot(w,UP)*(stretch-1.); vec4 n=vol(wn*.036,0.), m=vol(wn*.115+n.gba*.10+vec3(0.,age*.03,0.),0.), m2=vol(wn*.37+m.gba*.10,1.); float edge=(1.02+.16*sqrt(age*6.)+.13*age)*(1.+(n.r-.55)*.9+(m.r-.5)*.55+(m2.b-.45)*.22), wk=smoothstep(edge,edge-.30,y)*smoothstep(-.10,-1.0,x), hollow=mix(smoothstep(.55,.95,y),1.,smoothstep(.0,.55,age));
    float k=mix(6.4,3.6,smoothstep(.0,.5,age)); k=mix(k,1.75,smoothstep(.4,5.,age)); k*=.86+.42*(m.r-.45)+.25*(m2.b-.45)-.16*smoothstep(.55,1.,y/edge); float kc=6.8*(.55+.45*sqrt(cl(1.-y*y*.72)));
    float dw=wk*hollow*pow(ta,.95)*mix(.75,.17,smoothstep(.2,4.,age)), dc=cap*pow(ta,1.25)*5.5; float dn=dw+dc; if(dn<=1e-5) continue; vec3 e=(min(40.*pow(k/3.,6.),46.)*kelvin(k)*dw+min(40.*pow(kc/3.,6.),46.)*kelvin(kc)*dc)/dn; float o9=1.-exp(-dn*st); if(ft<0.&&tr*(1.-o9)<.6) ft=tj; vc+=tr*o9*e; tr*=1.-o9; } }
#endif
vec4 finish(vec3 P0,vec3 d,float far,vec3 bg,vec3 vc,float tr,float ft){ vec3 T1,T2; vec3 L2=air(P0,d,far,T2); vec3 c; if(tr<.999&&ft>0.){ vec3 L1=air(P0,d,ft,T1); c=L1+T1*vc+tr*((L2-L1)+T2*bg); } else c=L2+T2*(vc+tr*bg); return vec4(min(max(c,vec3(0.)),vec3(9000.)),1.); }
vec3 space(vec3 d){ float s=dot(d,uS.xyz); vec3 c=SUN*(smoothstep(.999975,.999990,s)*900.+pow(max(s,0.),1400.)*.8); return c; }
`;
F.shots = {
ENTRY: `void main(){ rnd=dice(0.); vec2 q=(uv+uJ.xy)*2.-1.; vec3 P0=uV[0].xyz, d=normalize(uV[3].xyz+uV[1].xyz*q.x+uV[2].xyz*q.y), bg, vc=vec3(0); float far=1e5, tr=1., ft=-1.; vec2 e=ball(P0,d,0.);
  if(e.x>0.){ far=e.x; bg=ground(P0,d,far); } else bg=space(d); asteroid(P0,d,far,bg,vc,tr,ft); o=finish(P0,d,far,bg,vc,tr,ft); }`,
TRAVEL: `void main(){ rnd=dice(0.); vec2 q=(uv+uJ.xy)*2.-1.; vec3 P0=uV[0].xyz, d=normalize(uV[3].xyz+uV[1].xyz*q.x+uV[2].xyz*q.y), bg, vc=vec3(0); float far=1e5, tr=1., ft=-1.; vec2 e=ball(P0,d,0.);
  if(e.x>0.){ far=e.x; bg=ground(P0,d,far); } else bg=space(d);
  blastCloud(P0,d,far,vc,tr,ft); { vec3 v2=vec3(0); float t2=1., f2=-1.; shockMist(P0,d,ft>0.&&tr<.5?min(ft,far):far,v2,t2,f2,14); vc=v2+t2*vc; tr*=t2; if(f2>0.&&t2<.5) ft=f2; }
  lowAir(P0,d,far,vc,tr,ft); o=finish(P0,d,far,bg,vc,tr,ft); }`,
CONTACT: `void main(){ rnd=dice(0.); vec2 q=(uv+uJ.xy)*2.-1.; vec3 P0=uV[0].xyz, d=normalize(uV[3].xyz+uV[1].xyz*q.x+uV[2].xyz*q.y), bg, vc=vec3(0); float far=1e5, tr=1., ft=-1.; vec2 e=ball(P0,d,0.);
  if(e.x>0.){ far=e.x; bg=ground(P0,d,far); } else bg=space(d);
  blastCloud(P0,d,far,vc,tr,ft); { vec3 v2=vec3(0); float t2=1., f2=-1.; shockMist(P0,d,ft>0.&&tr<.5?min(ft,far):far,v2,t2,f2,14); vc=v2+t2*vc; tr*=t2; if(f2>0.&&t2<.5) ft=f2; } fireball(P0,d,far,vc,tr,ft); o=finish(P0,d,far,bg,vc,tr,ft); }`,
};
F.make = shot => '#version 300 es\n#define ' + shot + '\n' + (F.cut || '') + F.base + F.earth + F.cloud + F.end + F.shots[shot];
})();
