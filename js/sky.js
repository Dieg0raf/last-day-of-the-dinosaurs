// The sky: air, clouds, and the light they give. Nothing here is a photograph.
//   air      three small tables worked out once (after Hillaire 2020): how much light gets through, how much is
//            scattered many times, and the clear sky as seen from the valley
//   clouds   solid shapes, walked through ray by ray into a wide picture of the whole sky. One small square of that
//            picture is redrawn per frame, so clouds drift all day and cost next to nothing. The picture keeps how much
//            sun, north light and open sky reaches each cloud, not its colour, so any light can be put on it afterwards
//   mood     a small copy of the finished sky, blurred in steps, for reflections and shade
(() => {
const S = LA.glsl, G = LA.gl, { clamp, lerp, smooth } = LA, K = LA.sky = { ready: 0 }; let gl;
const LOWER = .085, HAZE = 1.6, E0 = 7.4, AIRW = 512, AIRH = 256, MN = 448, MH = 48;       // the table sheet, and the cloud map: squares across, layers up

// ------------------------------------------------------------------ air
S.air = `
uniform sampler2D tAir;                       // left: the clear sky; right: light getting through, light scattered many times, cloud shadows on the land
const float RG=6371., RT=6471., HAZE=${HAZE.toFixed(3)}, E0=${E0.toFixed(3)}, LOWER=${LOWER.toFixed(3)};             // km; how dusty the air is; strength of the sun above the air; golden hour: the sky is coloured as if the sun stood about five degrees lower than it does
const vec3 RAYS=vec3(.005802,.013558,.0331), OZONE=vec3(.00065,.001881,.000085);
vec4 sheet(vec2 at,vec2 size,vec2 u){ return textureLod(tAir,(at+clamp(u*size,vec2(.5),size-.5))/vec2(512.,256.),0.); }
vec3 airExt(float h){ return RAYS*exp(-h/8.)+.00444*HAZE*exp(-h/1.2)+OZONE*max(0.,1.-abs(h-25.)/15.); }
vec3 through(float r,float mu){ float H=sqrt(RT*RT-RG*RG), rho=sqrt(max(r*r-RG*RG,0.)), d=max(0.,-r*mu+sqrt(max(r*r*(mu*mu-1.)+RT*RT,0.))), a=RT-r, b=rho+H; return sheet(vec2(256.,0.),vec2(256.,64.),vec2((d-a)/(b-a),rho/H)).rgb; }
vec3 many(float r,float mu){ return sheet(vec2(256.,64.),vec2(32.),vec2(mu*.5+.5,(r-RG)/(RT-RG))).rgb; }
float hitR(vec3 o,vec3 d,float R){ float b=dot(o,d), l=length(o), D=b*b-(l-R)*(l+R); if(D<0.) return -1.; D=sqrt(D); return -b-D>0.?-b-D:-b+D>0.?-b+D:-1.; }
float mieP(float m,float g){ float k=1.+g*g-2.*g*m; return .1193662*(1.-g*g)*(1.+m*m)/((2.+g*g)*k*sqrt(k)); }
// light scattered towards the eye along a line, in short steps where the air is thick, and in T what is left of anything behind it. o: km from the Earth's centre
vec3 airLine(vec3 o,vec3 d,vec3 sun,float far,int N,out vec3 T){
  T=vec3(1.); vec3 L=vec3(0.); float r0=length(o), q=dot(o,d), D=q*q-(r0-RT)*(r0+RT); if(D<0.||r0>RT&&q>0.) return L; D=sqrt(D); float t0=r0>RT?max(-q-D,0.):0., end=max(-q+D,0.); int w=r0<RG+15.?0:far<end?1:2; far=max(min(far,end),t0); float mu=dot(d,sun), pr=.0596831*(1.+mu*mu), pm=mieP(mu,.8); float a=t0;
  for(int i=0;i<N;i++){ float f=(float(i)+1.)/float(N), g=2.*f-1.; f=w==0?f*f:w==1?1.-(1.-f)*(1.-f):.5+.5*g*abs(g); float b=t0+(far-t0)*f, dt=b-a; vec3 p=o+d*(a+dt*.5); a=b; float r=length(p), h=r-RG, ms=dot(p,sun)/r; vec3 R=RAYS*exp(-h/8.); float m=.003996*HAZE*exp(-h/1.2); float day=ms<0.&&r*r*(ms*ms-1.)+RG*RG>=0.?0.:1.; vec3 s=(R*pr+m*pm)*through(r,ms-LOWER*(1.-smoothstep(20.,60.,h)))*day+(R+m)*many(r,ms); vec3 e=max(airExt(h),1e-7), st=exp(-e*dt); L+=T*(s-s*st)/e; T*=st; }
  return L*E0; }
float cloudShade(vec2 p,vec2 off){ return sheet(vec2(256.,128.),vec2(128.),(p/1000.+off)/32.+.5).r; }     // sun left on the land under the clouds. p in metres
vec3 skyClear(vec3 d){ vec2 h=normalize(d.xz+1e-6), s=normalize(imp[4].xz); float el=asin(clamp(d.y,0.,1.)), to=dot(h,s), gold=smoothstep(-.4,1.,to)*(.75*exp(-el*4.2)+.25*exp(-el*1.6)); return sheet(vec2(0.),vec2(256.,192.),vec2(acos(clamp(to,-1.,1.))/PI,sqrt(el/1.5707963))).rgb*mix(vec3(1.),vec3(1.20,.94,.56),gold); }   // gold: warmer low down on the sun's side than clean air alone would make it
`;

const TABLE = S.head + S.air + `in vec2 uv; out vec4 o; uniform float uK;
void main(){
  if(uK<.5){ float H=sqrt(RT*RT-RG*RG), rho=H*uv.y, r=sqrt(rho*rho+RG*RG), a=RT-r, b=rho+H, d=a+uv.x*(b-a), mu=d<=0.?1.:clamp((H*H-rho*rho-d*d)/(2.*r*d),-1.,1.); vec3 s=vec3(0.); for(int i=0;i<40;i++){ float t=(float(i)+.5)/40.*d; float h=sqrt(r*r+t*t+2.*r*mu*t)-RG; s+=airExt(max(h,0.))*d/40.; } o=vec4(exp(-s),1.); return; }
  if(uK<1.5){ // everything that has bounced twice or more, as if it came evenly from all round
    float mu=uv.x*2.-1., r=RG+.01+uv.y*(RT-RG-.02); vec3 sun=vec3(sqrt(1.-mu*mu),mu,0.), O=vec3(0.,r,0.), L=vec3(0.), F=vec3(0.); for(int i=0;i<64;i++){ float f=(float(i)+.5)/64., c=1.-2.*f, a=float(i)*2.399963, q=sqrt(1.-c*c); vec3 d=vec3(cos(a)*q,c,sin(a)*q); float g=hitR(O,d,RG), far=g>0.?g:hitR(O,d,RT); vec3 T=vec3(1.); for(int k=0;k<20;k++){ float dt=far/20.; vec3 p=O+d*dt*(float(k)+.5); float l=length(p), h=max(l-RG,0.), ms=dot(p,sun)/l; vec3 s=RAYS*exp(-h/8.)+.003996*HAZE*exp(-h/1.2), e=max(airExt(h),1e-7), st=exp(-e*dt); float day=ms<0.&&l*l*(ms*ms-1.)+RG*RG>=0.?0.:1.; L+=T*(s-s*st)/e*through(l,ms)*day*.0795775; F+=T*(s-s*st)/e; T*=st; }
      if(g>0.){ vec3 p=O+d*g; float ms=dot(normalize(p),sun); L+=T*through(RG+.01,ms)*max(ms,0.)*.12/PI; } } L/=64.; F/=64.; o=vec4(L/(1.-F),1.); return; }
  float el=uv.y*uv.y*1.5707963, az=uv.x*PI; vec3 s=imp[4].xyz; vec2 h=normalize(s.xz); h=vec2(h.x*cos(az)-h.y*sin(az),h.x*sin(az)+h.y*cos(az)); vec3 d=vec3(h.x*cos(el),sin(el),h.y*cos(el)), T; o=vec4(airLine(vec3(0.,RG+.06,0.),d,s,1e5,48,T),1.); }`;

// ------------------------------------------------------------------ the noise clouds are made of: one soft field and three sizes of round lumps, in a cube that repeats
const LUMPS = `precision highp float; precision highp int; in vec2 uv; out vec4 o; uniform float uZ;
uvec3 pcg(uvec3 v){ v=v*1664525u+1013904223u; v.x+=v.y*v.z; v.y+=v.z*v.x; v.z+=v.x*v.y; v^=v>>16u; v.x+=v.y*v.z; v.y+=v.z*v.x; v.z+=v.x*v.y; return v; }
vec3 h3(ivec3 p,int n,int s){ p=((p%n)+n)%n; return vec3(pcg(uvec3(p+s*37))>>8u)/16777216.; }
float lump(vec3 p,int n,int s){ p*=float(n); ivec3 i=ivec3(floor(p)); vec3 f=fract(p); float d=0.; for(int z=-1;z<=1;z++) for(int y=-1;y<=1;y++) for(int x=-1;x<=1;x++){ ivec3 g=ivec3(x,y,z); vec3 r=vec3(g)+h3(i+g,n,s)-f; d+=exp(-9.*dot(r,r)); } return clamp(1.02+log(d)*.105,0.,1.); }   // rounded at the seams
float grad(vec3 p,int n,int s){ p*=float(n); ivec3 i=ivec3(floor(p)); vec3 f=fract(p), u=f*f*f*(f*(f*6.-15.)+10.); float r=0.; for(int k=0;k<8;k++){ ivec3 g=ivec3(k&1,(k>>1)&1,k>>2); vec3 w=mix(1.-u,u,vec3(g)); r+=w.x*w.y*w.z*dot(normalize(h3(i+g,n,s)*2.-1.+1e-4),f-vec3(g)); } return r; }
void main(){ vec3 p=vec3(uv,uZ); float n=grad(p,4,1)+grad(p,8,2)*.5+grad(p,16,3)*.25+grad(p,32,4)*.12; o=vec4(clamp(n*.62+.5,0.,1.),lump(p,5,5),lump(p,12,6),lump(p,26,7)); }`;

// ------------------------------------------------------------------ clouds
// cloud map, a cube over the valley, finer in the middle and near the ground: how deep inside a cloud, and how big its lumps are
S.cubeP = `vec3 cubeU(vec3 p,float h){ return vec3(.5+.75*p.xz/(abs(p.xz)+40.),pow(clamp((h-.9)/11.,0.,1.),.6)); }
`;
S.cloudP = `float cloudP(float m){ float a=1.+.6084-1.56*m, b=1.+.0625+.5*m; return .0795775*(.62*.3916/(a*sqrt(a))+.38*.9375/(b*sqrt(b))); } // how cloud droplets pass light on: mostly forwards, a little back
const float SOFT=.31; // and what comes out after many bounces, the same in every direction
`;
S.pano = `const float ROWS=1.5; // more rows of the picture are spent near the horizon
vec2 panoU(vec3 d){ return vec2(.5+atan(d.x,-d.z)/6.2831853,pow(asin(clamp(d.y,0.,1.))/1.5707963,1./ROWS)); }
vec3 panoD(vec2 u){ float a=(u.x-.5)*6.2831853, e=pow(u.y,ROWS)*1.5707963; return vec3(sin(a)*cos(e),sin(e),-cos(a)*cos(e)); }
`;
const CLOUD = `precision highp float; precision highp int; precision highp sampler3D; in vec2 uv; const float PI=3.14159265;
#ifdef WALK
layout(location=0) out vec4 o; layout(location=1) out vec4 o2;
#else
out vec4 o;
#endif
uniform sampler3D tLump,tMap; uniform sampler2D tNoise,tA,tB; uniform vec4 uOff,uSun,uPix,uBox; // drift x, z and rise in km, 0 | sun, 0 | size of the picture, longest walk, 0 | corner of this square, stage, work allowed in one go
` + S.cloudP + S.pano + S.cubeP + `
float alt(vec3 p){ return p.y+dot(p.xz,p.xz)/12742.; }
vec2 map(vec3 p,float h){ vec2 m=textureLod(tMap,cubeU(p,h),0.).rg; return vec2(m.r*3.2-2.2,m.g); }
// how deep inside a cloud a point is, in km; below zero is open air. fine: with the small lumps
float seam=1.; // low in the creases between lumps
float inside(vec3 p,float h,float px,bool fine){
  if(h<.95||h>11.8) return -.5; vec2 m=map(p,h); vec2 w=p.xz; float base=1.12+.10*sin(w.x*.11)+.08*sin(w.y*.13+1.), z=max(m.g,.12); float f=m.r; if(f<-.95*z-.02) return fine?min(f+.90*z,-.02):f;
  vec3 q=vec3(p.x,h-uOff.z,p.z); float a=textureLod(tLump,q/21.+.13,max(0.,log2(px*128./21.))).r-.5; vec3 k=q+a*vec3(1.1,.5,-1.1); vec4 n=textureLod(tLump,k/10.7,max(0.,log2(px*128./10.7))); float up=smoothstep(0.,.5,h-base); f+=(((n.g-.70)*1.25+(n.b-.70)*.62)*mix(.25,1.,up)+a*.8)*z*(fine?1.:smoothstep(-.95,-.40,f/z));
  if(fine&&f>-.35*z){ vec4 e=textureLod(tLump,(k.zxy*mat3(.8,.6,0.,-.6,.8,0.,0.,0.,1.))/2.05+.31,max(0.,log2(px*128./2.05))); f+=((e.g-.70)*.42+(e.b-.70)*.22+(e.a-.70)*.08*smoothstep(.030,.012,px))*min(z*2.6,1.)*mix(.35,1.,up); seam=n.g*.35+n.b*.30+e.g*.35; if(px<.012&&f>-.12){ vec4 v=textureLod(tLump,(k.yzx+n.r*.4)/.47,max(0.,log2(px*128./.47))); f+=((v.g-.70)*.16+(v.b-.70)*.09*smoothstep(.007,.003,px)+(v.r-.5)*.15)*smoothstep(.012,.006,px); } }
  return min(f,(h-base)*.7+(n.b-.6)*.22+a*.25); }
// thin at the rim, solid further in. w: blur, for long steps
float thick(float f,float w){ return 7.*smoothstep(-.015-w,.05+w,f)+34.*smoothstep(.04-w,.22+w,f); }
float anvil(vec3 p,float h){ vec2 c=p.xz-vec2(__AX__,__AZ__); c=vec2(c.x*.88+c.y*.47,-c.x*.47+c.y*.88); float s=c.x>0.?c.x/27.:c.x/11.; float r=length(vec2(s,c.y/(9.+max(c.x,0.)*.28))); if(r>1.15) return 0.; float t=mix(1.5,.55,smoothstep(0.,1.,s)); float y=(h-(10.2+.35*max(s,0.)))/t; float e=1.-r; float n=textureLod(tLump,vec3(c.x*.020,h*.10,c.y*.060)+.4,0.).r-.5, n2=textureLod(tLump,vec3(c.x*.060,h*.2,c.y*.21),0.).r-.5; float under=y<0.?1.+.9*(textureLod(tLump,p/6.1,1.).g-.5):1.; return smoothstep(.0,.5,e+n*1.1+n2*.35)*smoothstep(1.,.25,abs(y)*under)*.75; }
// Ice falling out of small tufts and combed out by the wind into long hooked tails; streaks keep in company, with clear sky between; and here and there a faint veil. p in km, foot: km across one dot
vec4 h4(vec2 p){ uvec2 v=uvec2(ivec2(p)+4096); uint s=v.x*1973u+v.y*9277u; vec4 o; for(int i=0;i<4;i++){ s=s*1664525u+1013904223u; uint w=((s>>((s>>28u)+4u))^s)*277803737u; o[i]=float((w>>22u)^w)/4294967296.; } return o; }
vec2 cirrus(vec2 p,float foot){
  vec2 w=vec2(p.x*.86+p.y*.51,-p.x*.51+p.y*.86), g=vec2(26.,10.), c0=floor(w/g); float lo=log2(max(foot*512.*.05,1.)), s=0.;
  for(int j=-1;j<=1;j++) for(int i=0;i<=2;i++){ vec2 id=c0+vec2(i,j); vec4 h=h4(id); float on=smoothstep(.50,.70,textureLod(tNoise,id*vec2(.055,.034)+.21,0.).g+(h.x-.5)*.34); if(on<=0.) continue;
    vec2 q=w-(id+vec2(h.y*.9,h.z))*g; float len=mix(16.,42.,h.w), u=-q.x/len; if(u<-.06||u>1.) continue; float v=max(u,0.), side=fract(h.x*7.3)<.7?1.:-1.;
    float y=q.y-side*mix(1.2,3.4,h.y)*(1.-exp(-v*7.))-.7*sin(v*4.+h.z*6.), wd=mix(.22,1.9,sqrt(v))*(.55+.8*h.z);
    float n=textureLod(tNoise,vec2(u*len*.011+h.x*7.,y*.13+h.y*5.),lo).r, m=textureLod(tNoise,vec2(u*len*.026+h.z*3.,y*.47+h.w),lo+1.5).g, e=abs(y)/wd;
    float a=smoothstep(1.15,.10,e+(n-.5)*1.1)*smoothstep(.12,.92,n*.55+m*.45+.10)*smoothstep(-.06,.04,u)*pow(1.-v,1.3); a+=.30*exp(-dot(q*vec2(.7,2.2),q*vec2(.7,2.2)))*(.4+n); a*=smoothstep(-.06,-.01,u); s=1.-(1.-s)*(1.-min(a,1.)*on*mix(.5,1.,h.w)); }
  float big=textureLod(tNoise,w*vec2(.0021,.0052)+.37,lo*.5).b, b2=textureLod(tNoise,w*vec2(.0051,.0094)+.7,lo*.5).g, comb=textureLod(tNoise,w*vec2(.007,.043)+vec2(b2,big)*.35,lo+.5).r; return vec2(min(s*.44,.6),smoothstep(.80,1.20,big*.7+b2*.5)*mix(.6,1.,comb)*.12); }
#ifdef SHADE
// the shadows clouds throw on the land, 32 km across: how much sun is left at each spot
void main(){ vec3 p=vec3((uv-.5)*32.,0.).xzy; float T=0.; for(int i=0;i<30;i++){ float h=1.05+6.5*(float(i)+.5)/30.; vec3 q=p+uSun.xyz*(h/uSun.y); q.xz+=uOff.xy; q.y=h; T+=thick(inside(q,h,.12,false),.04)*min(6.5/30./uSun.y,.8); } o=vec4(.12+.88*exp(-T*.35)); }
#else
// one square of the picture. The walk through the clouds is done in a few goes, one per frame, so that no single frame has to wait for the longest of them:
// first light gathered and how much still shines through (tA), how far along, how far since open air and how many steps (tB)
void main(){
  ivec2 at=ivec2(gl_FragCoord.xy)-ivec2(uBox.z<0.?uBox.xy:vec2(0.)); vec3 d=panoD((uBox.xy+vec2(at)+.5)/uPix.xy); float cs=length(d.xz), a=cs*cs/12742., px1=6.2831853/uPix.x; o=vec4(0.); 
  #define AT(H) (2.*(H-.05)/(d.y+sqrt(d.y*d.y+4.*a*(H-.05))))
  #ifdef WALK
  float t=AT(.95), end=min(AT(12.4),uPix.z), mu=dot(d,uSun.xyz), T=1.; vec3 L=vec3(0.); float gone=0., n=0., work=0.; if(uBox.z>0.){ vec4 A=texelFetch(tA,at,0), B=texelFetch(tB,at,0); L=A.rgb; T=A.a; t=B.x; gone=B.y; n=B.z; } float Ps=cloudP(mu), Pn=cloudP(dot(d,vec3(0.,.0995,-.995))); vec3 N=normalize(vec3(0.,.10,-1.)), c=vec3(0.); int seenN=0;
  for(int i=0;i<260;i++){ if(t>end||T<.012||work>uBox.w) break; n++; work++; vec3 p=d*t; p.y+=.05; float h=alt(p), px=t*px1; vec3 q=p; q.xz+=uOff.xy; float f=inside(q,h,px,true), s=max(px*1.1,.012), an=0.;
    if(h>8.3&&h<12.3) an=anvil(q,h); float rim=mix(.28,1.,smoothstep(.002,.012,px)), den=thick(f/rim,0.)+an;   // close by, edges are crisp
    if(den<=.002){ float go=h>8.1?min(-f,.20):-f; gone=max(go*.85,s*(2.4+n*.03)); t+=gone; continue; }
    float ex=0.; if(gone>0.&&f<-.02){ ex=an*gone*.5; gone=0.; } if(gone>0.){ work+=5.; for(int k=0;k<4;k++){ gone*=.5; vec3 w=d*(t-gone); w.y+=.05; float hw=alt(w); w.xz+=uOff.xy; if(inside(w,hw,px,true)>-.01) t-=gone; } gone=0.; p=d*t; p.y+=.05; h=alt(p); q=p; q.xz+=uOff.xy; f=inside(q,h,px,true); den=thick(f/rim,0.)+an; }   // step back to the very edge
    float ds=max(s*(f<.20?1.:2.2)*(1.+(1.-T)*1.6),f>.3?.09:0.), cre=smoothstep(.50,.80,seam); if(f<-.02) ds=clamp(-f*.85,ds,.16+px); 
    // walk towards the sun, then towards the north, adding up the cloud in the way
    if(seenN==0||T>.92||seenN%(f>-.02&&T<.5?3:2)==0){ work+=9.; float ts=0., tn=0., l=.018+px*.6, at=0.; for(int k=0;k<8;k++){ vec3 w=q+uSun.xyz*(at+l*.5); float hw=alt(vec3(w.x-uOff.x,w.y,w.z-uOff.y)); if(hw>12.4) break; float g=thick(inside(w,hw,px+l*.30,k<3),l*.45); if(hw>8.3) g+=anvil(w,hw); ts+=g*l*mix(1.,.10,smoothstep(.7,3.2,at)); at+=l; l*=1.95; if(ts>40.) break; }
    l=.05+px; at=0.; for(int k=0;k<5;k++){ vec3 w=q+N*(at+l*.5); float hw=alt(vec3(w.x-uOff.x,w.y,w.z-uOff.y)); float g=thick(inside(w,hw,px+l*.30,k<2),l*.45); tn+=g*l; at+=l; l*=2.6; }
    // light that has bounced around inside: less direction, reaches deeper
    c.r=(Ps*exp(-ts)+.20*exp(-ts*.30)+.11*exp(-ts*.055))/(Ps+SOFT); c.g=(Pn*exp(-tn)+.20*exp(-tn*.30)+.11*exp(-tn*.055))/(Pn+SOFT);
    float u1=thick(inside(q+vec3(0.,.22,0.),h+.22,px+.05,false),.08), u2=thick(inside(q+vec3(0.,.8,0.),h+.8,px+.2,false),.25); c.b=.30*exp(-u1*.09)+.45*exp(-(u1*.22+u2*.8)*.10)+.25*smoothstep(1.,4.5,h);
    c*=mix(vec3(.62,.80,.62),vec3(1.05),cre); } seenN++; float k=1.-exp(-den*ds-ex); L+=c*k*T; T*=1.-k; t+=ds; }
  o=vec4(L,T); o2=vec4(t,gone,n,0.); }
#else
  float mu=dot(d,uSun.xyz); vec4 w=texelFetch(tA,at,0); vec3 L=w.rgb; float T=max((w.a-.012)/.988,0.), A=1.-T;
  // thin ice cloud, nine kilometres up
  if(T>.02){ float tc=AT(9.2); vec2 ci=cirrus(d.xz*tc+uOff.xy*1.6,tc*px1/max(sqrt(d.y+.02),.1)); ci*=smoothstep(170.,70.,tc); L+=(vec3(1.,1.,1.05)*ci.x+vec3(.45,1.,1.)*ci.y)*T; A+=(ci.x+ci.y)*T; }   // streaks, and a veil thin enough to stay white-blue
  // the sun is never fully covered, or the whole valley would go dull with it
  float gap=1.-.72*smoothstep(.9962,.9994,mu); L*=gap; A*=gap;
  vec3 e=L/max(A,1e-3); float nz=fract(52.9829189*fract(dot(gl_FragCoord.xy,vec2(.06711056,.00583715))))-.5; o=sqrt(clamp(vec4(e,A),0.,1.))+nz/255.; }
#endif
#endif`;

// what the lighting shader needs to show all this
S.skyline = S.cloudP + S.pano + `
uniform highp sampler2DArray tCloud; uniform sampler2D tNoise; // tCloud: sun reaching each cloud, north light, open sky, cover
// air: 0 drift since each picture was begun (km) | 1 picture a, picture b, blend, eye height km | 2 sun on clouds | 3 light from the north | 4 light from the sky | 5 light from the land | 6 what a metre of air takes, 1/height | 7 mist, 1/height, base, cloud shadow
vec4 cloudPic(vec3 d,vec2 off,float k){ float far=min(2.6/max(d.y,.02),26.); vec3 q=normalize(d*far+vec3(off.x,0.,off.y)); vec4 c=textureLod(tCloud,vec3(panoU(q),k),0.); c.a*=c.a; return c; }
vec4 cloudAt(vec3 d){ if(air[1].x<0.) return vec4(0.); vec4 a=cloudPic(d,air[0].xy,air[1].x), b=cloudPic(d,air[0].zw,air[1].y); return mix(a,b,air[1].z); }
vec3 cloudCol(vec4 c,vec3 d){ vec3 e=c.rgb*c.rgb; e.r*=mix(.42,1.,smoothstep(0.,.75,e.r)); float s=cloudP(dot(d,imp[4].xyz))+SOFT, n=cloudP(dot(d,vec3(0.,.0995,-.995)))+SOFT; return air[2].rgb*e.r*s+air[3].rgb*e.g*n+air[4].rgb*e.b+air[5].rgb*(1.-e.b)*.8; }
const vec3 EMBER=vec3(.42,.085,.020);
// after the impact. s: how far round the sky from the northern horizon, 0 to 1. n: two noises
float dustAt(vec3 d,float n){ return smoothstep(0.,.55,imp[3].x*1.62-acos(clamp(-d.z,-1.,1.))/PI+(n-.5)*.35); }
// light of the fireball in the air: strong around it, gone on the far side of the sky. mix from yellow-white to deep rose
vec3 flash(vec3 d){ float a=acos(clamp(dot(d,vec3(0.,.05,-.9987)),-1.,1.)); return mix(vec3(1.,.60,.30),vec3(.85,.30,.17),smoothstep(.15,1.5,a))*imp[2].x*mix(.42,.10,smoothstep(8.,26.,imp[3].z))*(15.*exp(-a*4.6)+3.2*exp(-a*1.9))*(.45+.55*exp(-max(d.y,0.)*2.)); }
// The dust from below: a ragged deck running to the horizon, its hanging lumps lit by the glow around the edge of the world, the falling rock shining through where it is thin, and now and then lightning far off
float deck=0.;   // how much the deck hides here, for the falling rock above it
vec3 dust(vec3 d,out float n){
  float T=imp[3].z, y=max(d.y,0.), far=1./(y+.085), l=log2(max(far*sqrt(far)*view.w*36.,1.)); vec2 o=normalize(d.xz+1e-5), p=d.xz*far, q=p*.085+vec2(.0004,.0017)*T;
  vec4 a=textureLod(tNoise,q,l), b=textureLod(tNoise,q*2.63+a.rg*.20+T*vec2(.0002,.0011),l+1.4), e=textureLod(tNoise,q*7.1+b.gr*.12+T*vec2(.0009,.002),l+2.8), a2=textureLod(tNoise,q+o*.022,l+.5), b2=textureLod(tNoise,(q+o*.022)*2.63+a2.rg*.20+T*vec2(.0002,.0011),l+1.9);
  float h=a.r*.54+b.g*.33+e.r*.13, turn=(a2.r*.54+b2.g*.33+.065-(h-e.r*.13+.065)); n=a.b;           // how low the deck hangs here, and which way it slopes
  float hang=smoothstep(.40,.72,h), thin=smoothstep(.46,.24,h+(e.g-.5)*.10), near=smoothstep(.5,-.6,d.z/max(length(d.xz),1e-4)), rim=exp(-y*3.6); deck=hang;
  vec3 c=mix(vec3(.040,.030,.027),vec3(.0105,.0085,.0085),hang)*(1.+rim);
  vec3 hot=vec3(.76,.170,.042)*(.06*imp[3].x+imp[3].y); c+=hot*(.05+.66*rim)*mix(.45,1.,near)*clamp(.40-turn*4.2,0.,1.4)*mix(1.,.34,hang*(1.-rim));      // slopes that face the glowing horizon
  float up=textureLod(tNoise,p*.21+a.ba*.10-T*vec2(.0007,.0040),l+1.).a; c+=vec3(1.,.33,.075)*imp[3].y*thin*(.10+1.15*up*up)*(.35+.65*rim);     // falling rock above, through the holes
  if(T>70.){ for(int i=0;i<2;i++){ float s=T*(.43+.16*float(i))+float(i)*.5, k=floor(s), f=fract(s), h1=hash1(vec2(k,3.+float(i)*11.)); if(h1>.42) continue; float az=hash1(vec2(k,7.+float(i)))*6.2832, el=.04+.16*hash1(vec2(k,19.)); vec3 g=vec3(sin(az)*cos(el),sin(el),-cos(az)*cos(el)); float w=acos(clamp(dot(d,g),-1.,1.)); c+=vec3(.55,.62,1.)*(exp(-f*7.)*(.35+.65*step(.5,fract(f*9.+h1*5.))))*exp(-w*w*26.)*(.05+.75*(1.-hang)+.5*clamp(-turn*5.,0.,1.))*.55*imp[3].x; } }
  return c; }
// Smoke. The flash set the whole land alight, so from a few seconds on columns of it climb from every horizon, lean with the wind, join into a brown bank and dull the sky. rgb, cover. Seconds since the impact: imp[3].z
float smokeOn(){ return smoothstep(40.,190.,imp[3].z); }
vec4 smoke(vec3 d){
  float T=imp[3].z, g=smokeOn(); if(g<=0.) return vec4(0.); float el=asin(clamp(d.y,0.,1.)), u=atan(d.x,-d.z)/6.2831853, l=log2(max(view.w*110.,1.)), up=el*1.9-T*.0016;
  vec4 a=textureLod(tNoise,vec2(u*4.,up*.5),l); float lit=dot(air[4].rgb,vec3(.3,.5,.2)), sl=dot(air[2].rgb,vec3(.3,.5,.2)), sun=.30+.70*max(dot(d,imp[4].xyz),0.), veil=g*(.46+.40*exp(-el*1.5))*(.82+.36*(a.b-.5)); vec3 v=vec3(.40,.315,.235)*lit+vec3(.060,.034,.017)*sl*sun;
  if(el>.66) return vec4(v,veil);                 // no column climbs higher than this
  vec4 b=textureLod(tNoise,vec2(u*11.+a.g*.10,up*1.4),l), e=textureLod(tNoise,vec2(u*31.+b.g*.06,up*3.7),l+1.); float n=a.r*.45+b.r*.35+e.g*.20, col=0., x=u*26.;
  for(int i=0;i<2;i++){ float k=floor(x-.5)+float(i), m=mod(k,26.), h=hash1(vec2(m,5.)), h2=hash1(vec2(m,17.)); if(h2<.22) continue;   // columns: some places burn harder
    float top=(.13+.44*h2*h2)*smoothstep(2.+22.*h,130.,T), lean=el*el*.5*sin(u*6.2831853+.4), w=.014+el*(.13+.16*h)+.05*(n-.5)*smoothstep(0.,.12,el), q=((x-(k+.2+.6*h))/26.)*6.2831853-lean-(a.b-.5)*.16*smoothstep(0.,.25,el);
    col=max(col,exp(-q*q/(w*w))*smoothstep(top,top*.45,el+(n-.5)*.16)*(.55+.45*h2)); }
  float sh=clamp(.5+(n-textureLod(tNoise,vec2(u*11.+a.g*.10+.012*imp[4].x,up*1.4+.03),l).r)*3.,0.,1.);
  // three layers, far to near: a dull brown veil over everything, the bank along the horizon, the columns
  float bank=smoothstep(.24*g+(n-.5)*.26,.02,el)*g*.92, pl=clamp(col*smoothstep(.16,.44,n+col*.40)*1.25,0.,1.)*.97;
  vec3 k=vec3(.250,.185,.140)*lit+vec3(.080,.043,.020)*sl*sh*sun, q2=vec3(.080,.066,.058)*lit+vec3(.095,.052,.026)*sl*sh*sh*sun;
  vec3 fire=vec3(1.,.24,.035)*g*(.8+.2*sin(T*1.7+u*70.)); k+=fire*exp(-el*15.)*(.10+.75*b.r*b.r); q2+=fire*exp(-el*9.)*(.20+.9*e.g*e.g);        // the fires under it light it from below
  vec3 r=v; float c=veil; r=mix(r*c,k,bank); c=c+bank-c*bank; r=mix(r,q2,pl); c=c+pl-c*pl; return vec4(r/max(c,1e-3),c); }
${S.plume}
float skyA;     // how much cloud covers what is behind it, where skyBase last looked
/** Everything behind the impact: clear air, clouds, and after it the flash in the air and the dust. */
vec3 skyBase(vec3 d){
  vec3 c0=skyClear(d)*env.z, c=plume(c0,d); float el=max(d.y,0.); vec4 k=cloudAt(d); skyA=max(k.a,plumeA); if(k.a>.0003){ vec3 cc=cloudCol(k,d), T=exp(-air[6].rgb*min(1050./max(d.y,.01),42000.)); cc=cc*T+c0*(1.-T); c=mix(c,cc,k.a); }
  if(imp[3].z>=0.){ if(imp[3].x<=0.||dustAt(d,.2)<.999){ vec4 f=smoke(d); c=mix(c,f.rgb,f.a); skyA=max(skyA,f.a*.8); } c+=flash(d)*smoothstep(-.08,.02,d.y); if(imp[3].x>0.){ float n; vec3 m=dust(d,n); float w=dustAt(d,n)*.97; c=mix(c,m,w); skyA=max(skyA,w); } }
  return c; }
`;
S.moodF = S.head + S.air + S.skyline + `in vec2 uv; out vec4 o; void main(){ vec3 s=vec3(0.); for(int i=0;i<6;i++){ vec2 u=uv+(vec2(fract(float(i)*.618+.3),(float(i)+.5)/6.)-.5)/vec2(512.,256.); float a=(u.x-.5)*6.2831853, e=clamp(u.y,0.,1.)*1.5707963; s+=min(skyBase(vec3(sin(a)*cos(e),sin(e),-cos(a)*cos(e))),vec3(40.)); } o=vec4(s/6.,1.); }`;

// ------------------------------------------------------------------ building it
const T = K.T = {}, F = {}; let P = {}, Q;
K.programs = (add, v) => { P.table = add('airtable', v, TABLE); P.lump = add('lumps', v, LUMPS); P.heap = add('heaps', HEAPV, HEAPF); P.cloud = add('clouds', v, K.tune(CLOUD)); P.walk = add('cloudwalk', v, K.tune(CLOUD), 'WALK'); P.shade = add('cloudshade', v, K.tune(CLOUD), 'SHADE'); P.mood = add('mood', v, S.moodF); P.copy = add('skycopy', v, S.copyF); };
K.tune = s => s.replace('__AX__', K.anvil[0].toFixed(2)).replace('__AZ__', K.anvil[1].toFixed(2));
const at = (deg, km) => [Math.sin(deg * Math.PI / 180) * km, -Math.cos(deg * Math.PI / 180) * km];      // compass direction and distance
K.anvil = at(40, 40);
// the big clouds, placed by hand so that every direction has something to look at: compass direction, km away, width, top, lumps, number of towers
const BIG = [[40, 36, 6.5, 11.4, 1.25, 10], [29, 44, 3.2, 6.0, .9, 6], [51, 33, 2.8, 5.2, .9, 6], [58, 45, 4, 4.6, .9, 5], [-34, 21, 2.7, 6.6, 1, 9], [-43, 24, 2.4, 3.9, .75, 5], [-25, 30, 2.2, 3.7, .8, 4], [-14, 60, 5.0, 5.6, 1, 7], [-3, 78, 4, 3.6, .9, 4], [12, 72, 5, 4.4, 1, 6], [21, 63, 3.4, 5.2, .9, 5], [77, 30, 2.6, 5.4, 1, 7], [86, 52, 5.0, 6.6, 1, 6], [99, 19, 1.7, 3.6, .8, 6], [112, 33, 3.0, 7.2, 1, 8], [126, 48, 4.6, 5.2, .9, 6], [141, 22, 1.8, 3.2, .8, 5], [160, 37, 3.6, 7.0, 1, 8], [174, 26, 2.2, 3.4, .48, 5], [199, 44, 4.2, 5.4, .95, 7], [214, 25, 1.9, 3.6, .8, 5], [232, 27, 2.7, 6.1, .95, 8], [241, 46, 4.6, 4.6, .95, 6], [259, 52, 4.6, 4.8, .9, 7], [271, 30, 2.2, 4.3, .8, 6], [289, 40, 3.6, 7.4, 1, 8], [304, 27, 1.9, 3.2, .75, 5],
[20, 6.2, .95, 1.90, .36, 7], [84, 5.0, .80, 1.80, .34, 6], [130, 6.8, 1.1, 2.05, .42, 8], [170, 5.6, .75, 1.75, .32, 6], [345, 9.0, 1.1, 2.0, .42, 7]];     // and a few small ones close by, high overhead
/** Every cloud is a heap of balls: middle x, height, z, half width, half height, size of its lumps. */
function heaps() {
  let sd = 20250; const rnd = () => (sd = (sd * 1103515245 + 12345) & 0x7fffffff) / 0x7fffffff, base = 1.15, v = [], ball = (x, y, z, r, q, s) => v.push(x, y, z, r, q, s), ring = (x, z, d) => { const a = rnd() * 6.283; return [x + Math.cos(a) * d, z + Math.sin(a) * d]; };
  for (const [deg, km, r, h, s, m] of BIG) {
    const [x, z] = at(deg, km), H = h - base, n = 8; for (let i = 0; i < n; i++) { const t = i / (n - 1), w = r * (.74 - .42 * t) * (.8 + .4 * rnd()), [cx, cz] = ring(x + t * r * .35, z + t * r * .15, r * .42 * (1 - .4 * t) * rnd()), q = w * (.8 + .2 * rnd()); ball(cx, Math.min(base + H * t, h - q * .9), cz, w, q, s); }
    for (let i = 0; i < m * 2; i++) { const d = r * (.45 + .75 * rnd()), [cx, cz] = ring(x, z, d), k = Math.pow(1 - d / r / 1.35, .7) * (.25 + .80 * rnd()), w = r * (.20 + .22 * rnd()); for (let y = 0; y <= H * k; y += w * .9) ball(cx + (rnd() - .5) * w * .5, base + y, cz + (rnd() - .5) * w * .5, w * (1 - .3 * y / H), w * .85, s * .75); }
    for (let i = 0; i < m * 2; i++) { const [cx, cz] = ring(x, z, r * (.9 + 1.0 * rnd())), w = r * (.08 + .14 * rnd()); ball(cx, base + w * .4 * rnd(), cz, w, w * .7, s * .45); }
  }
  // fair-weather clouds in loose streets between them
  for (let i = 0; i < 1100; i++) { const a = rnd() * 6.283, d = 3.4 + 78 * Math.sqrt(rnd()), x = Math.cos(a) * d, z = Math.sin(a) * d, g = Math.sin(x * .19 + z * .07 + 1) + Math.sin(z * .23 - x * .05) + .8 * Math.sin(x * .061 - z * .083 + 2); if (g < .45 + rnd() * .9) continue; const r = .40 + 1.1 * rnd() * rnd() + d * .007, m = 4 + (rnd() * 5 | 0); for (let k = 0; k < m; k++) { const e = rnd(), w = r * (.30 + .38 * rnd()) * (1 - .3 * e), c = rnd() * 6.283; ball(x + Math.cos(c) * r * e * 1.35, base + w * (.1 + .75 * rnd() * (1 - e)), z + Math.sin(c) * r * e * .9, w, w * .78, clamp(w * .75, .16, .7)); } }
  return new Float32Array(v);
}
const HEAPV = `layout(location=0) in vec4 iA; layout(location=1) in vec2 iB; uniform float uH; out vec2 vP; flat out vec4 vA; flat out vec2 vB; void main(){ int c=gl_VertexID; vec2 e=vec2(c==1||c==2||c==4?1.:-1.,c==2||c==4||c==5?1.:-1.); vP=iA.xz+e*(iA.w+2.2); vA=iA; vB=iB; float dy=max(abs(uH-iA.y)-iB.x-2.2,0.); vec2 u=.75*vP/(abs(vP)+40.); gl_Position=vec4(u*2.,0.,dy>0.?0.:1.); }`;
const HEAPF = `precision highp float; in vec2 vP; flat in vec4 vA; flat in vec2 vB; uniform float uH; uniform vec2 uN; out vec4 o; void main(){ vec2 u=(gl_FragCoord.xy/uN-.5)/.75, p=40.*u/(1.-abs(u)); vec3 q=vec3(p.x-vA.x,uH-vA.y,p.y-vA.z), r=vec3(vA.w,vB.x,vA.w); float a=length(q/r), b=length(q/(r*r)); float f=a<.02?min(r.x,r.y):a*(1.-a)/b; o=vec4(clamp((f+2.2)/3.2,0.,1.),vB.y*smoothstep(-2.2,-1.5,f),0.,1.); }`;
function cloudMap() {
  const v = heaps(), vb = G.buffer(v), va = G.vao(vb, null, [[0, 4, gl.FLOAT, false, 24, 0], [1, 2, gl.FLOAT, false, 24, 16]], [0, 1]); T.map = G.texture(MN, MN, gl.RG8, 0, 0, { depth: MH }); const f = gl.createFramebuffer(), u = G.use(P.heap); gl.bindFramebuffer(gl.FRAMEBUFFER, f); gl.viewport(0, 0, MN, MN); gl.enable(gl.BLEND); gl.blendEquation(gl.MAX); gl.blendFunc(gl.ONE, gl.ONE); gl.uniform2f(u.uN, MN, MN); gl.bindVertexArray(va); gl.clearColor(0, 0, 0, 0);
  for (let y = 0; y < MH; y++) { gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, T.map, 0, y); gl.clear(gl.COLOR_BUFFER_BIT); gl.uniform1f(u.uH, .9 + 11 * Math.pow((y + .5) / MH, 1 / .6)); gl.drawArraysInstanced(gl.TRIANGLES, 0, 6, v.length / 6); } gl.blendEquation(gl.FUNC_ADD); gl.disable(gl.BLEND); gl.bindVertexArray(null); gl.deleteFramebuffer(f); gl.deleteBuffer(vb); gl.deleteVertexArray(va);
}
const pass = (f, x, y, w, h, p, tex, set) => { gl.bindFramebuffer(gl.FRAMEBUFFER, f); gl.viewport(x, y, w, h); const u = G.use(p); for (const k in tex) G.tex(p, k, tex[k]); set && set(u); G.full(); };
/** Tables, noise and the cloud map: once, while loading. The shared numbers must already hold the sun's direction. */
K.setup = (q, noise) => {
  gl = G.gl; Q = q; T.noise = noise; const H = gl.RGBA16F; T.air = G.texture(AIRW, AIRH, H, gl.RGBA, gl.FLOAT, {}); const t = G.texture(256, 192, H, 0, 0, { near: true }), f = G.target([t]), a = F.air = G.target([T.air]); gl.disable(gl.DEPTH_TEST); gl.disable(gl.BLEND);
  [[0, 256, 64, 256, 0], [1, 32, 32, 256, 64], [2, 256, 192, 0, 0]].forEach(([k, w, h, x, y]) => { pass(f, 0, 0, w, h, P.table, { tAir: T.air }, u => gl.uniform1f(u.uK, k)); gl.bindFramebuffer(gl.READ_FRAMEBUFFER, f); gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, a); gl.blitFramebuffer(0, 0, w, h, x, y, x + w, y + h, gl.COLOR_BUFFER_BIT, gl.NEAREST); }); gl.deleteFramebuffer(f); gl.deleteTexture(t);
  const N = 128; T.lump = G.texture(N, N, gl.RGBA8, 0, 0, { mips: true, wrap: true, depth: N }); const l = gl.createFramebuffer(); for (let z = 0; z < N; z++) { gl.bindFramebuffer(gl.FRAMEBUFFER, l); gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, T.lump, 0, z); pass(l, 0, 0, N, N, P.lump, {}, u => gl.uniform1f(u.uZ, (z + .5) / N)); } gl.deleteFramebuffer(l); G.mips(T.lump, gl.TEXTURE_3D);
  cloudMap(); T.mood = G.texture(512, 256, H, 0, 0, { mips: true, wrapS: true }); F.mood = G.target([T.mood]);
  const [w, h] = Q.sky || [8192, 1024], m = gl.getParameter(gl.MAX_TEXTURE_SIZE); K.w = Math.min(w, m); K.h = h; T.cloud = G.texture(K.w, K.h, gl.RGBA8, 0, 0, { layers: 3, wrapS: true, linear: true }); F.cloud = [0, 1, 2].map(i => { const b = gl.createFramebuffer(); gl.bindFramebuffer(gl.FRAMEBUFFER, b); gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, T.cloud, 0, i); return b; }); T.walk = [0, 1, 2, 3].map(() => G.texture(K.w / 32, K.w / 64, gl.RGBA32F, 0, 0, { near: true })); F.walk = [0, 2].map(i => G.target([T.walk[i], T.walk[i + 1]])); G.forget();
};
// ---- a little per frame. Pictures a and b are on show, c is being drawn; when it is done, b becomes a and c becomes b
// each square takes GOES frames, so the slowest dots are never all paid for at once. The horizon is full of clouds, so its squares are smaller than those overhead
const LOW = .375, GOES = 6, WORK = 55; let list = [], a = null, b = null, c = { k: 2, off: null }, tile = 0, go = 0, rise = 0, blow = [.92, .39]; const drift = K.drift = [0, 0];
const cut = () => { const t = K.w / 64, h = K.h * LOW, w = K.w / 32, r = []; for (let y = 0; y < h; y += t / 2) for (let x = 0; x < K.w; x += t) r.push([x, y, t, t / 2]); for (let y = h; y < K.h; y += w / 2) for (let x = 0; x < K.w; x += w) r.push([x, y, w, w / 2]); return r; };
/** `loading`: how many squares to draw at once while nothing is on show yet. */
K.tick = (dt, o, sun, loading) => {
  const w = Math.hypot(o[80], o[81]) > .01 ? [o[80], o[81]] : [.92, .39], l = Math.hypot(...w), v = .0021; blow = blow.map((q, i) => lerp(q, w[i] / l, Math.min(1, dt * .02))); drift[0] -= blow[0] * dt * v; drift[1] -= blow[1] * dt * v; rise += dt * .0006;
  const all = list.length || (list = cut()).length, whole = !b, n = whole ? loading || all : 1; if (!c.off) c.off = [drift[0], drift[1], rise];
  gl.disable(gl.DEPTH_TEST); gl.disable(gl.BLEND); const set = (q, s, k) => u => { gl.uniform4f(u.uOff, ...c.off, 0); gl.uniform4f(u.uSun, ...sun, 0); gl.uniform4f(u.uPix, K.w, K.h, 118, 0); gl.uniform4f(u.uBox, q[0], q[1], s, k); }, noise = { tLump: T.lump, tMap: T.map, tNoise: T.noise };
  if (!tile && !go) pass(F.air, 256, 128, 128, 128, P.shade, noise, set([0, 0], 0, 0));
  for (let i = 0; i < n && tile < all; i++) { const q = list[tile], f = go & 1; pass(F.walk[f], 0, 0, q[2], q[3], P.walk, { ...noise, tA: T.walk[2 - f * 2], tB: T.walk[3 - f * 2] }, set(q, go, whole ? 1e9 : WORK)); if (++go >= (whole ? 1 : GOES)) { pass(F.cloud[c.k], ...q, P.cloud, { ...noise, tA: T.walk[f * 2] }, set(q, -1, 0)); go = 0; tile++; } }
  if (tile >= all) { tile = 0; a = b || c; b = c; c = { k: [0, 1, 2].find(k => k !== a.k && k !== b.k), off: null }; return whole; }
};
/** Drift and blend of the two pictures on show: the first eight numbers of "air" in the shaders. */
K.numbers = () => b ? [drift[0] - a.off[0], drift[1] - a.off[1], drift[0] - b.off[0], drift[1] - b.off[1], a.k, b.k, a === b ? 1 : (tile + go / GOES) / list.length, .05] : [0, 0, 0, 0, -1, -1, 0, .05];
/** Redraw the small blurred copy of the sky. */
K.mood = () => { gl.disable(gl.DEPTH_TEST); gl.disable(gl.BLEND); pass(F.mood, 0, 0, 512, 256, P.mood, { tAir: T.air, tCloud: T.cloud, tNoise: T.noise, tPlume: LA.plume.tex }); G.mips(T.mood); };
/** Light from the whole sky, as nine smooth shapes. The game uses the numbers kept in data/sky.js; this is how they are measured. */
K.shade = () => {
  const w = 64, h = 32, t = G.texture(w, h, gl.RGBA16F, 0, 0, { near: true }), f = G.target([t]), px = new Float32Array(w * h * 4); gl.bindFramebuffer(gl.READ_FRAMEBUFFER, F.mood); gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER, f); pass(f, 0, 0, w, h, P.copy, { tS: T.mood }); gl.bindFramebuffer(gl.FRAMEBUFFER, f); gl.readPixels(0, 0, w, h, gl.RGBA, gl.FLOAT, px); gl.deleteFramebuffer(f); gl.deleteTexture(t);
  const sh = [...Array(9)].map(() => [0, 0, 0]); let irr = 0; for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) { const az = ((i + .5) / w - .5) * 6.28318, el = (j + .5) / h * Math.PI / 2, x = Math.sin(az) * Math.cos(el), y = Math.sin(el), z = -Math.cos(az) * Math.cos(el), dw = 6.28318 / w * Math.PI / 2 / h * Math.cos(el), B = [.282095, .488603 * y, .488603 * z, .488603 * x, 1.092548 * x * y, 1.092548 * y * z, .315392 * (3 * z * z - 1), 1.092548 * x * z, .546274 * (x * x - y * y)], q = (j * w + i) * 4; for (let c = 0; c < 3; c++) { for (let k = 0; k < 9; k++) sh[k][c] += px[q + c] * B[k] * dw; irr += px[q + c] * [.2126, .7152, .0722][c] * y * dw; } } return { sh, irr };
};
/** Sunlight left at a height in km, for a sun this high (radians): the same air as in the shaders. */
K.sunlight = (el, km) => { const r = 6371 + km, mu = Math.sin(el), d = -r * mu + Math.sqrt(r * r * (mu * mu - 1) + 6471 * 6471), t = [0, 0, 0], n = 200; for (let i = 0; i < n; i++) { const s = (i + .5) / n * d, h = Math.sqrt(r * r + s * s + 2 * r * mu * s) - 6371; [.005802, .013558, .0331].forEach((q, c) => t[c] += (q * Math.exp(-h / 8) + .00444 * HAZE * Math.exp(-h / 1.2) + [.00065, .001881, .000085][c] * Math.max(0, 1 - Math.abs(h - 25) / 15)) * d / n); } return t.map(v => E0 * Math.exp(-v)); };
})();
