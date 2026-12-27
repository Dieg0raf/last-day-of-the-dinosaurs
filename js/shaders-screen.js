// Shaders that work on the whole picture: light, sky, the impact, haze, water, smoke, and the camera.
(() => {
const S = LA.glsl, V = LA.gl.FULLV;
S.fullV = V;
S.pos = `
float linZ(float z){ float n=camF.w,f=jit.w; return n*f/(f-z*(f-n)); }
vec3 ray(vec2 u){ vec2 q=(u-jit.xy)*2.-1.; return camF.xyz+camR.xyz*(q.x*camR.w)+camU.xyz*(q.y*camU.w); }   // one metre deep, not one metre long
`;
S.shadow = `
uniform sampler2DArrayShadow tShadow;
float one(int i,vec3 q){ return texture(tShadow,vec4(q.xy,float(i),q.z)); }
float shadowAt(vec3 p,vec3 n,float nz,int taps){
  float a=nz*6.2832; for(int i=0;i<3;i++){ vec3 q=(SM[i]*vec4(p+n*casc[i].y*2.2,1)).xyz; vec3 e=abs(q*2.-1.); float m=max(max(e.x,e.y),e.z); if(m>=1.-nz*.06) continue; float s=0.; float r=casc[i].z*(1.+sunD.w); for(int k=0;k<taps;k++){ float f=(float(k)+.5)/float(taps), t=a+float(k)*2.39996; vec2 o=vec2(cos(t),sin(t))*sqrt(f)*r*vec2(1.,casc[i].w); s+=one(i,vec3(q.xy+o,q.z)); } return s/float(taps); }
  return 1.; }
`;
S.sky = `
uniform sampler2D tSky, tNoise;
float sat(float x){ return clamp(x,0.,1.); }
vec3 skyTex(vec3 d,float l){ vec3 s=vec3(d.x*env.x+d.z*env.y,d.y,d.z*env.x-d.x*env.y); vec2 u=vec2(.5+atan(s.x,-s.z)/6.2831853,1.-asin(clamp(d.y,0.,1.))*.63661977); vec3 c=pow(textureLod(tSky,vec2(u.x,min(u.y,.997)),l).rgb,vec3(2.2))*4.2; return c*env.z; }
vec3 heat(float t){ return vec3(1.,.62*t+.10,.55*t*t*t+.012)*(t*t*t*(t*(1.+t)+.1)); }     // glowing colour: 0 dull red, 1 white hot
// imp: 0 rock direction, angular radius | 1 entry glow, fireball km, heat, elevation | 2 glow, ring km, wall km, wall | 3 darkness, falling glow, seconds, flash | 4 sun direction, sun shown | 5 sunlight
const float RANGE=475., DROP=17.7;
float fbm2(vec2 p){ return texture(tNoise,p).r*.55+texture(tNoise,p*2.03+.3).g*.28+texture(tNoise,p*4.1+.7).b*.17; }
// the sheet of rock thrown out of the crater: a widening cone, its rim racing towards you. Returns cover, and where on the sheet we look.
float curtain(vec3 d,out float edge,out vec2 on){
  edge=0.; on=vec2(0); if(imp[2].w<=0.) return 0.; vec2 h=normalize(d.xz+1e-5); float cs=-h.y, sn=h.x, rho=imp[2].y, el=asin(clamp(d.y,-1.,1.)), az=atan(sn,cs); float T=imp[3].z, q=rho*rho-RANGE*RANGE*sn*sn; float c=0.;
  float foot=.17+.0009*T, side=rho<RANGE?asin(rho/RANGE):3.2, D=rho<RANGE?RANGE-rho:1.; float top=rho<RANGE?atan(imp[2].z*1.05,D):1.57; float ry=az/(foot+.55*clamp(el/max(top,.05),0.,1.4)); // which ray of the cone
  float n=fbm2(vec2(ry*.42,.30+T*.0004)), n2=fbm2(vec2(ry*1.9+3.,el*.30-T*.0016)), n3=fbm2(vec2(az*.9+el*.4,el*1.3-T*.0022)); on=vec2(n*.55+n2*.45,n3);
  if(rho<RANGE){ float ph=clamp(az/side,-1.,1.); float round=sqrt(max(0.,1.-ph*ph*.93)); edge=top*round*(.66+.46*n+.22*(n2-.5)); float w=mix(foot*1.05,side,smoothstep(0.,.85,el/max(top,.02)))*(.92+.22*(n3-.5)); c=smoothstep(edge*1.10+.012,edge*.72-.012,el)*smoothstep(w*1.06+.01,w*.80-.01,abs(az)); }
  else { edge=1.57; float D2=RANGE*cs+sqrt(max(q,0.)); float e2=atan(imp[2].z*(.75+.4*n),max(D2,1.)); c=max(cs>0.?1.:0.,smoothstep(e2-.12,e2+.18,el)); c=mix(c,1.,smoothstep(RANGE,RANGE*1.35,rho)); }
  return c*imp[2].w*(.90+.10*smoothstep(.25,.6,on.x)); }
vec3 sky(vec3 d,bool disc){
  vec3 c=skyTex(d,0.); vec3 sd=imp[4].xyz; float sm=dot(d,sd); 
  if(imp[3].z<0.&&imp[0].w>0.){ float a=acos(clamp(dot(d,imp[0].xyz),-1.,1.)), r=imp[0].w; float aa=.0007; if(a<r*3.+.02){
      vec3 rt=normalize(cross(vec3(0,1,0),imp[0].xyz)), up=cross(imp[0].xyz,rt); vec2 q=vec2(dot(d,rt),dot(d,up))/r; float bump=1.+.10*(texture(tNoise,vec2(atan(q.y,q.x)*.16,.5)).r-.5); float k=smoothstep(r*bump+aa,r*bump-aa,a); vec3 n=normalize(rt*q.x+up*q.y-imp[0].xyz*sqrt(max(0.,1.-dot(q,q)))); float l=sat(dot(n,sd)*1.1+.08); float t=fbm2(q*.11+.2); vec3 rock=vec3(.62,.58,.54)*l*(.55+.9*t); c=mix(c,c*.72+rock*.52,k*step(-.004,d.y));
      float e=imp[1].x; if(e>0.){ c+=heat(1.15)*e*e*(900.*k+60.*exp(-a/r*.9))*step(-.004,d.y); } }
      float e=imp[1].x; c+=vec3(1.,.82,.62)*e*e*(1.4*exp(-a*3.2)+9.*exp(-a*22.)); }
  // its wake: a tube of white-hot air from the top of the atmosphere to the ground, which it crosses in about six seconds
  if(imp[3].z>-6.7&&imp[3].z<26.){ const vec3 U=vec3(.3536,.8660,-.3536); float T=imp[3].z, l0=max(0.,-20.*T); vec3 F=vec3(0.,-DROP,-RANGE), a0=normalize(F+U*l0), b0=normalize(F+U*133.), ab=b0-a0; float t=clamp(dot(d-a0,ab)/dot(ab,ab),0.,1.), l=l0+(133.-l0)*t, age=max(0.,T+l/20.), x=length(d-a0-ab*t), wd=.0118*(1.+.16*age)*(.86+.34*fbm2(vec2(l*.021,T*.012))); float hot=smoothstep(115.,55.,l*.866)*exp(-age*.30); float core=smoothstep(wd,wd*.35,x); c+=(heat(clamp(1.30-age*.085,.35,1.3))*core*170.+vec3(1.,.72,.45)*exp(-x/wd*.75)*7.)*hot*step(-.004,d.y); }
  if(disc){ c+=imp[5].rgb*imp[4].w*(smoothstep(.99998,.999992,sm)*5200.+pow(sat(sm),900.)*.85+pow(sat(sm),90.)*.06); }
  if(imp[3].z>=0.){ float T=imp[3].z; vec3 red=vec3(.42,.085,.020); float el=max(d.y,0.); float nth=-d.z/max(length(d.xz),1e-4);
    c+=vec3(1.,.55,.26)*imp[2].x*(16.*exp(-el*6.)*exp((nth-1.)*3.5)+2.2*exp(-el*2.))*smoothstep(-.08,.02,d.y);
    c=mix(c,vec3(.050,.034,.028)*(1.+2.*exp(-el*7.))+red*.16*exp(-el*5.),imp[3].x*.93); 
    // the fireball: a half-dome 156 km across sitting on the horizon
    vec3 cc=vec3(0.,-DROP,-RANGE); float R=imp[1].y; if(R>1.&&d.z<0.){ float b=dot(d,cc), D=b*b-(dot(cc,cc)-R*R); float rim=sqrt(max(0.,dot(cc,cc)-b*b))-R; vec3 n=normalize(d*(D>0.?b-sqrt(D):b)-cc); vec2 u=vec2(atan(n.x,-n.z+1.2)*.55,n.y*.5); float f=fbm2(u*.9+vec2(0.,-T*.0035)), g=fbm2(u*2.6+vec2(.3,-T*.006)+f*.12); float k=smoothstep(7.,-9.,rim+(f-.5)*26.); float age=sat(T/90.); float t=clamp(1.25-age*1.05+(g-.5)*(.45+1.1*age)-(1.-n.y)*.10*age,.08,1.4); vec3 fire=heat(t)*mix(230.,26.,smoothstep(0.,60.,T))*(.45+.9*g); fire*=mix(1.,smoothstep(.62,.36,f+age*.12)*.85+.15,age); fire*=exp(-max(0.,T-60.)*.022); float old=1.-smoothstep(105.,215.,T); k*=old; c=mix(c,fire+vec3(.02,.014,.012),k*step(-.004,d.y)); c+=heat(.75)*imp[2].x*14.*old*exp(-max(rim,0.)*.035)*step(-.004,d.y)*(1.-k); }
    float edge; vec2 on; float w=curtain(d,edge,on); if(w>0.){ float el2=asin(clamp(d.y,0.,1.)); vec2 h=normalize(d.xz+1e-5); float az=atan(h.x,-h.y), lit=clamp(.55-az*.9+(on.x-.5)*1.6+(on.y-.5)*.9,.05,1.4); // the low sun still catches its western side
      vec3 dust=mix(vec3(.016,.012,.010),vec3(.100,.070,.050),smoothstep(.25,.75,on.x*.6+on.y*.5)); dust+=imp[5].rgb*vec3(.052,.043,.036)*lit*imp[4].w*(1.-smoothstep(120.,260.,T)*.8); dust+=red*(2.4*exp(-el2*9.)*smoothstep(.3,.7,on.x)+.30*smoothstep(.55,.85,on.y))*mix(1.,.40,smoothstep(150.,330.,T)); dust+=heat(.62)*smoothstep(.62,.88,on.x)*exp(-el2*7.)*3.2*exp(-T*.007); c=mix(c,dust,w); }
    if(imp[3].y>0.){ // glowing beads of rock coming back into the air, thousands at a time, all from the north
      vec3 rd=normalize(vec3(0.,.62,-.78)), x=vec3(1,0,0), y=cross(rd,x); vec2 q=vec2(dot(d,x),dot(d,y))/(1.25+dot(d,rd)); float r=length(q), a=atan(q.y,q.x)/6.2832+.5; vec3 g=vec3(0); for(int i=0;i<4;i++){ float fi=float(i), N=420.+260.*fi; float id=floor(a*N), fa=abs(fract(a*N)-.5); float h=hash1(vec2(id,fi*17.+3.)), h2=hash1(vec2(id+9.,fi*5.)), sp=.10+.13*h2, p=r*(.9+.8*h)-T*sp+h*13., cyc=hash1(vec2(id,floor(p)+fi)); float ph=fract(p), len=.035+.07*h; float wd=.00055+.0006*h2; float dd=fa/N*6.2832*r; float core=smoothstep(wd,wd*.25,dd); float tail=smoothstep(1.-len,1.,ph)*smoothstep(1.,.992,ph); g+=heat(.42+.42*h)*core*tail*step(.62,cyc)*(.7+2.6*h2)*smoothstep(1.9,.5,r); } c+=g*imp[3].y*1.5*smoothstep(-.02,.1,d.y)*smoothstep(.02,.22,r); float hz2=exp(-max(d.y,0.)*2.6), cl=fbm2(vec2(atan(d.x,-d.z)*.35,d.y*.4-T*.0011)); c+=vec3(.62,.115,.024)*imp[3].y*(.10+.34*hz2)*(.45+1.1*cl); } }
  if(d.y<0.) c*=mix(1.,.55,smoothstep(0.,-.25,d.y)); return c; }
// light scattered into the view by the air itself
vec3 airColor(vec3 d){ vec3 h=normalize(vec3(d.x,max(d.y,0.)*.35+.035,d.z)); vec3 c=skyTex(h,5.)*.92; if(imp[3].z>=0.){ float nth=-h.z; c=mix(c,vec3(.060,.036,.027)+vec3(.30,.06,.014)*imp[3].y,imp[3].x*.9); c+=vec3(1.,.50,.22)*imp[2].x*(3.6*exp((nth-1.)*3.)+.5); } return c; }
`;
// ------------------------------------------------------------------ half-size helpers: depth, corner darkening, contact shadow, sun shafts
S.downF = S.head + S.pos + `uniform sampler2D tDepth; out vec4 o; void main(){ ivec2 p=ivec2(gl_FragCoord.xy)*2+ivec2(int(jit.z)&1,(int(jit.z)>>1)&1); p=min(p,ivec2(view.xy)-1); o=vec4(linZ(texelFetch(tDepth,p,0).r)); }`;
S.halfF = S.head + S.pos + S.shadow + `
in vec2 uv; uniform sampler2D tLow,tG1; uniform vec4 uFx; out vec4 o;   // darkening samples, contact steps, shaft steps, half pixel
float L(vec2 u){ return textureLod(tLow,u,0.).r; }
void main(){ vec2 u=uv; float z=L(u), nz=fract(ign(gl_FragCoord.xy)+jit.z*.61803399), n2=fract(ign(gl_FragCoord.yx+31.7)+jit.z*.7548777); vec3 r=ray(u); o=vec4(1.); float far=min(z*length(r),fogA.w);
  if(z<jit.w*.98){ vec3 p=cam.xyz+r*z; vec3 N=octD(textureLod(tG1,u,0.).rg*2.-1.); if(z<220.&&uFx.x>0.){ float R=mix(.55,2.4,smoothstep(3.,60.,z)), pr=min(R/(z*camU.w)*.5,.16); float s=0.; vec2 asp=vec2(view.y*view.z,1.); int K=int(uFx.x); for(int i=0;i<K;i++){ float f=(float(i)+n2)/float(K), a=nz*6.2832+float(i)*2.39996; vec2 q=u+vec2(cos(a),sin(a))*asp*pr*(f*f*.85+.02); float zz=L(q); vec3 v=cam.xyz+ray(q)*zz-p; float d2=dot(v,v); s+=max(0.,dot(v,N)-.012*z*.12-.01)/(d2+.02*R)*smoothstep(R*R*2.2,R*R*.4,d2); } o.r=clamp(1.-s*R*1.15/float(K)*1.9,0.,1.); }
    if(z<70.&&uFx.y>0.&&dot(N,sunD.xyz)>0.){ float len=mix(.16,1.4,smoothstep(1.,45.,z)); vec3 q=p+N*(.004+z*.0011); int K=int(uFx.y); float hit=0.; for(int i=0;i<K;i++){ vec3 w=q+sunD.xyz*len*((float(i)+nz)/float(K)); vec4 c=VP*vec4(w,1); vec2 h=c.xy/c.w*.5+.5; if(h.x<0.||h.y<0.||h.x>1.||h.y>1.) break; float d=c.w-L(h); if(d>.006*z*.25+.004&&d<len*.55+.05){ hit=1.-float(i)/float(K)*.45; break; } } o.g=1.-hit*smoothstep(70.,45.,z); } }
  if(uFx.z>0.){ int K=int(uFx.z); float s=0.; for(int i=0;i<K;i++){ float t=(float(i)+nz)/float(K); t*=t; vec3 p=cam.xyz+r/length(r)*far*t; float l=1.; for(int k=1;k<3;k++){ vec3 q=(SM[k]*vec4(p,1)).xyz; vec3 e=abs(q*2.-1.); if(max(max(e.x,e.y),e.z)<1.){ l=textureLod(tShadow,vec4(q.xy,float(k),q.z),0.); break; } } s+=l; } o.b=s/float(K); } }`.replace('textureLod(tShadow,vec4(q.xy,float(k),q.z),0.)', 'textureGrad(tShadow,vec4(q.xy,float(k),q.z),vec2(0),vec2(0))');
// ------------------------------------------------------------------ light
S.lightF = S.head + S.land + S.pos + S.shadow + S.sky + `
in vec2 uv; uniform sampler2D tDepth,tG0,tG1,tHalf,tLow,tAux,tWave,tHist; uniform vec4 uOpt; out vec4 o; // shadow taps, water reflections, history ready, 0
vec4 halfRes(float z,vec2 u){ vec2 hs=vec2(textureSize(tLow,0)), p=u*hs-.5, f=fract(p); ivec2 b=ivec2(floor(p)), m=ivec2(hs)-1; vec4 s=vec4(0); float w=1e-5; for(int k=0;k<4;k++){ ivec2 q=ivec2(k&1,k>>1), c=clamp(b+q,ivec2(0),m); float d=texelFetch(tLow,c,0).r; vec2 g=mix(1.-f,f,vec2(q)); float g2=(g.x*g.y+.02)/(.02+abs(d-z)/z*12.); s+=texelFetch(tHalf,c,0)*g2; w+=g2; } return s/w; }
float ggx(float nh,float a){ float d=(nh*a-nh)*nh+1.; return a/(PI*d*d); }
float vis(float nl,float nv,float a){ return .5/max(nl*sqrt((nv-a*nv)*nv+a)+nv*sqrt((nl-a*nl)*nl+a),1e-4); }
vec3 amb(vec3 n){ vec3 s=vec3(n.x*env.x+n.z*env.y,n.y,n.z*env.x-n.x*env.y); vec3 c=SH[0].rgb+SH[1].rgb*s.y+SH[2].rgb*s.z+SH[3].rgb*s.x+SH[4].rgb*(s.x*s.y)+SH[5].rgb*(s.y*s.z)+SH[6].rgb*(3.*s.z*s.z-1.)+SH[7].rgb*(s.x*s.z)+SH[8].rgb*(s.x*s.x-s.y*s.y); return max(c,vec3(0.))+bounce.rgb*(.5-.5*n.y); }
vec3 lamps(vec3 p,vec3 n,vec3 alb,float fol){ vec3 c=vec3(0); for(int i=0;i<8;i++){ vec4 a=lamp[i*2], b=lamp[i*2+1]; if(a.w<=0.) continue; vec3 d=a.xyz-p; float r2=dot(d,d); float k=sat(1.-r2/(a.w*a.w)); if(k<=0.) continue; c+=b.rgb*k*k/(r2+1.)*mix(sat(dot(n,d)*inversesqrt(r2+1e-3)),.55,fol*.7); } return c*alb; }
vec3 haze(vec3 c,vec3 d,float t,float shaft){ // thicker near the ground
  float hb=fogA.y, y0=cam.y-fogA.z; float k=hb*d.y; float od=fogA.x*exp(-max(y0,-20.)*hb)*(abs(k*t)<1e-3?t:(1.-exp(-clamp(k*t,-30.,30.)))/k); od=min(od,30.); float T=exp(-od); vec3 a=airColor(d); float mu=dot(d,imp[4].xyz), m2=dot(d,sunD.xyz); float ph=.05+.16*pow(sat(mu*.5+.5),5.)+.75*pow(sat(mu),26.); vec3 sunin=imp[5].rgb*imp[4].w*ph; float near=1.-exp(-fogA.x*3.5*min(t,fogA.w)); a=a*mix(.72,1.,shaft)+sunin*mix(shaft,.7,smoothstep(fogA.w,fogA.w*4.,t)); if(imp[3].z>=0.) a+=sunE.rgb*(.03+.10*pow(sat(m2),8.))*step(.5,imp[2].x+.6)*shaft*.5; c=c*T+a*(1.-T); c+=sunin*near*shaft*.55*(1.-smoothstep(200.,900.,t)); return mix(c,fogC.rgb,fogC.w*(1.-exp(-t*.02))); }
void main(){
  float zb=texelFetch(tDepth,ivec2(gl_FragCoord.xy),0).r; vec3 r=ray(uv); float rl=length(r); vec3 d=r/rl; float nz=fract(ign(gl_FragCoord.xy)+jit.z*.61803399); vec3 c; float z=linZ(zb), t=z*rl; vec4 hf=vec4(1); bool skyp=zb>=1.; vec3 P=cam.xyz+r*z; float shade=0.;
  if(skyp){ c=sky(d,true); t=1e5; hf.b=halfRes(jit.w,uv).b; }
  else { vec4 g0=texelFetch(tG0,ivec2(gl_FragCoord.xy),0), g1=texelFetch(tG1,ivec2(gl_FragCoord.xy),0); vec3 alb=g0.rgb*g0.rgb; int mat=int(g1.a*3.+.5); hf=halfRes(z,uv);
    if(mat==3){ c=alb*g0.a*46.; }
    else { vec3 N=octD(g1.rg*2.-1.), VV=-d, L=sunD.xyz; float ro=max(g1.b,.045), a2=ro*ro; a2*=a2; float ao=min(g0.a,hf.r); float nl=dot(N,L), nv=max(dot(N,VV),.03); vec2 q=abs(P.xz); if(max(q.x,q.y)<764.){ float gy=texelFetch(tHeight,ivec2((P.xz+768.)/.75),0).r; shade=texture(tAux,(P.xz+768.)/1536.).r*smoothstep(9.,1.5,P.y-gy); }
      float fol=mat==1?1.:0., sh=0.; if(nl>-.35*fol-.02||fol>0.) sh=shadowAt(P,N*(nl<0.?-1.:1.),nz,int(uOpt.x)); sh*=mix(1.,hf.g,mat==1?.75:1.);
      float met=mat==2?1.:0.; vec3 F0=mix(vec3(mat==1?.030:.040),alb,met), dif=alb*(1.-met); vec3 H=normalize(L+VV); float nh=sat(dot(N,H)), lh=sat(dot(L,H)); vec3 F=F0+(1.-F0)*pow(1.-lh,5.);
      float wrap=mat==1?sat((nl+.25)/1.25)*.86:sat(nl); vec3 E=sunE.rgb*sh; c=dif/PI*E*wrap; c+=E*sat(nl)*min(ggx(nh,a2)*vis(sat(nl),nv,a2),60./(1.+imp[2].x*8.))*F*(mat==1?.55:1.);
      if(mat==1){ float back=sat(-nl*.75+.25), fw=pow(sat(dot(d,L)),6.); c+=pow(alb,vec3(.80))*vec3(1.08,1.02,.50)*E/PI*(back*.62+fw*1.25)*mix(.35,1.,ao); }
      float open=mix(1.,.34,shade); vec3 am=amb(N); vec3 multi=max(vec3(ao),((ao*(2.0404*alb-.3324)+(-4.7951*alb+.6417))*ao+(2.7552*alb+.6903))*ao); c+=dif*am*multi*open*(mat==1?1.12:1.);
      vec3 R=reflect(d,N); vec4 kr=ro*vec4(-1.,-.0275,-.572,.022)+vec4(1.,.0425,1.04,-.04); float a004=min(kr.x*kr.x,exp2(-9.28*nv))*kr.x+kr.y; vec2 ab=vec2(-1.04,1.04)*a004+kr.zw; float so=sat(pow(nv+ao,exp2(-16.*ro-1.))-1.+ao); vec3 er=R.y>0.?skyTex(R,2.+ro*6.5):bounce.rgb*1.2; if(R.y<.25) er=mix(bounce.rgb*1.2,er,smoothstep(-.12,.25,R.y)); er=mix(er,am,sat(ro*1.2-.2)); c+=er*(F0*ab.x+ab.y)*so*open*open;
      c+=lamps(P,N,dif+.02,fol)/PI; } }
  // ---- the river: worked out on the way, not drawn as a surface
  if(cam.y>10.02&&d.y<-1e-4){ float tw=(10.-cam.y)/d.y; if(tw<t&&tw<2600.){ vec3 W=cam.xyz+d*tw; float dp=t-tw, tm=cam.w; vec2 fl=vec2(1.,.12)*tm*.035; float fd=1./(1.+tw*.012); vec2 w=(texture(tWave,W.xz*.23+fl).rg+texture(tWave,W.xz*.11-fl*.6+.4).rg+texture(tWave,W.xz*.61+fl.yx*2.3).rg*.7-1.35)*fd; float qk=imp[3].w; w*=1.+qk*3.; vec3 N=normalize(vec3(w.x*.16,1.,w.y*.16)); vec3 R=reflect(d,N); R.y=abs(R.y); float nv=sat(-dot(d,N)), F=.02+.98*pow(1.-nv,5.); vec3 rf=skyTex(R,1.5); if(imp[3].z>=0.) rf=sky(R,false);
      if(uOpt.y>0.&&uOpt.z>0.&&tw<420.){ float s=.35+tw*.012, h=0.; vec3 q=W; float st=s*(1.+nz); for(int i=0;i<18;i++){ q+=R*st; st*=1.24; vec4 k=VP*vec4(q,1); vec2 u=k.xy/k.w*.5+.5; if(k.w<0.||u.x<0.||u.y<0.||u.x>1.||u.y>1.) break; float zz=linZ(textureLod(tDepth,u,0.).r); if(k.w>zz&&k.w-zz<st*2.2+.4){ vec4 pp=VPp*vec4(q,1); vec2 pu=pp.xy/pp.w*.5+.5; vec2 ed=smoothstep(vec2(0.),vec2(.08),min(u,1.-u)); h=ed.x*ed.y; rf=mix(rf,min(textureLod(tHist,pu,0.).rgb,vec3(30.)),h*step(abs(pu.x-.5),.5)*step(abs(pu.y-.5),.5)); break; } } }
      float sh=shadowAt(W,vec3(0,1,0),nz,2); vec3 ab=exp(-vec3(1.05,.72,.95)*max(dp,0.)*1.15); vec3 mud=vec3(.085,.075,.042)*(sunE.rgb*sh*max(sunD.y,.05)+amb(vec3(0,1,0))*2.6)*.62; vec3 H=normalize(sunD.xyz-d); float a=.0075; vec3 sp=sunE.rgb*sh*min(ggx(sat(dot(N,H)),a)*.25/max(nv,.08),220.)*.045; vec3 body=skyp?mud:mix(mud,c,ab); float foam=smoothstep(.10,.0,dp*-d.y)*smoothstep(.45,.62,texture(tNoise,W.xz*.9+fl*3.).r+.12*sin(tm*1.3+W.x*.8))*.30; c=mix(body,rf,F)+sp; c=mix(c,(sunE.rgb*sh*sunD.y+amb(vec3(0,1,0))*3.)*.22,foam); t=tw; } }
  if(!skyp||t<9e4) c=haze(c,d,t,hf.b); else { float mu=pow(sat(dot(d,imp[4].xyz)),26.)*.75+.05; c+=imp[5].rgb*imp[4].w*mu*(1.-exp(-fogA.x*3.5*fogA.w))*hf.b*.30; }
  o=vec4(min(c,vec3(9000.)),1.); }`;
// ------------------------------------------------------------------ smoke, dust, fire, sparks, leaves
S.partV = S.head + `
layout(location=4) in vec4 iA; layout(location=5) in vec4 iB; uniform sampler2DArrayShadow tShadow; out vec2 vU; out vec4 vC; out float vZ; flat out vec4 vK; out vec3 vL; out vec3 vWp;
float lit(vec3 p){ for(int k=1;k<3;k++){ vec3 q=(SM[k]*vec4(p,1)).xyz; vec3 e=abs(q*2.-1.); if(max(max(e.x,e.y),e.z)<1.) return textureGrad(tShadow,vec4(q.xy,float(k),q.z),vec2(0),vec2(0)); } return 1.; }
void main(){ int c=gl_VertexID; vec2 e=vec2(c==1||c==2||c==4?1.:-1.,c==2||c==4||c==5?1.:-1.); float k=floor(iB.x), sd=iB.x-k, age=iB.y; float s=iA.w; vec3 P=iA.xyz; float a=sd*6.283+iB.w*(sd-.5)*.5; vec2 q=vec2(cos(a)*e.x-sin(a)*e.y,sin(a)*e.x+cos(a)*e.y); vec3 R=camR.xyz,U=camU.xyz; float z=dot(P-cam.xyz,camF.xyz);
  if(k>1.5&&k<2.5) q=vec2(e.x*.62,e.y*1.3); if(k>2.5&&k<3.5){ s=max(s,z*view.w*camU.w*1.1); q=e; } if(k>3.5&&k<4.5){ float t=iB.w*(3.+4.*sd)+sd*30.; q.x*=.35+.65*abs(cos(t)); q.y*=.6; } if(k>5.5&&k<6.5) s=max(s,z*view.w*camU.w*.9);
  vec3 w=P+(R*q.x+U*q.y)*s; vU=e*.5+.5; vZ=z; vK=vec4(k,sd,age,s); vC=vec4(0,0,0,iB.z); vWp=w; vec4 h=VP*vec4(w,1); gl_Position=h; float l=lit(P+sunD.xyz*s*.6); vL=vec3(l); }`;
S.partF = S.head + S.pos + `
in vec2 vU; in vec4 vC; in float vZ; flat in vec4 vK; in vec3 vL,vWp; uniform sampler2D tLow,tPuff; out vec4 o;
vec3 heat(float t){ return vec3(1.,.62*t+.10,.55*t*t*t+.012)*(t*t*t*(t*(1.+t)+.1)); }
void main(){ float k=vK.x, sd=vK.y, age=vK.z, s=vK.w; vec2 q=vU*2.-1.; float r=length(q); if(r>1.) discard; float zz=textureLod(tLow,gl_FragCoord.xy*view.zw,0.).r; float soft=clamp((zz-vZ+s*.35)/(s*.8+.05),0.,1.)*smoothstep(.15,.6+s*.3,vZ); if(soft<=0.) discard; vec3 amb=(SH[0].rgb+bounce.rgb*.5); vec3 hz=vec3(0); float fg=1.-exp(-fogA.x*vZ);
  if(k<1.5){ float id=floor(sd*7.99); vec4 t=texture(tPuff,(vec2(mod(id,4.),floor(id/4.))+vU*.96+.02)*vec2(.25,.5)); float er=smoothstep(age*.72-.12,age*.72+.45,t.a); float a=t.a*er*vC.a*smoothstep(0.,.08,age)*(1.-smoothstep(.55,1.,age))*soft; if(a<.004) discard; vec3 n=normalize(camR.xyz*(t.r*2.-1.)+camU.xyz*(t.g*2.-1.)-camF.xyz*.75); float w=sat01(dot(n,sunD.xyz)*.5+.5); vec3 al=k<.5?vec3(.40,.31,.225):mix(vec3(.10,.095,.09),vec3(.035),sd*.5); float fw=pow(sat01(dot(normalize(vWp-cam.xyz),sunD.xyz)),8.); vec3 c=al*(sunE.rgb/PI*vL*(w*w*1.5+fw*1.1)+amb*1.05*(.55+.45*t.b)); 
#ifdef LAMPS
    for(int i=0;i<4;i++){ vec4 b=lamp[i*2]; if(b.w<=0.) continue; vec3 d=b.xyz-vWp; float r2=dot(d,d); float m=sat01(1.-r2/(b.w*b.w)); c+=al*lamp[i*2+1].rgb*m*m/(r2+2.)*.055; }
#endif
    c=mix(c,amb*.9,fg*.6); o=vec4(c*a,a); return; }
  if(k<2.5){ // one tongue of flame: wide at the foot, licking from side to side, torn apart as it rises
    float y=vU.y, x=q.x+(.30*sin(y*5.5-age*11.+sd*40.)+.12*sin(y*13.-age*23.+sd*90.))*y; float w=.92*pow(1.-y,.7)*smoothstep(-.06,.20,y)+.01; float id=floor(sd*7.99); float n=texture(tPuff,(vec2(mod(id,4.),floor(id/4.))+vU*.96+.02)*vec2(.25,.5)).a;
    float f=smoothstep(0.,.75,1.-abs(x)/w)*smoothstep(age*.95-.30,age*.95+.25,n+.12)*smoothstep(0.,.10,age)*soft; if(f<.01) discard; vec3 c=mix(vec3(1.,.10,.008),vec3(1.,.40,.055),smoothstep(.15,.8,f)); c+=vec3(1.,.72,.30)*.45*smoothstep(.65,1.,f)*(1.-y); o=vec4(c*f*5.5*(1.-age*.6),f*.42*(1.-age)); return; }
  if(k<3.5){ float f=smoothstep(1.,0.,r)*smoothstep(1.2,3.5,vZ); vec3 c=heat(1.0-age*.7)*f*26.*(1.-age); o=vec4(c*soft,0.); return; }
  if(k<4.5){ if(abs(q.y)>1.-abs(q.x)*.85) discard; vec3 al=mix(vec3(.10,.13,.03),vec3(.20,.15,.05),sd); o=vec4(al*(sunE.rgb*vL*.45+amb*1.6)*soft,soft); return; }
  if(k<5.5){ float a=(1.-r)*vC.a*.55*(1.-age)*soft; o=vec4((amb*1.4+sunE.rgb*vL*.10)*a,a*.7); return; }
  if(k<6.5){ float a=smoothstep(1.,.3,r)*.8*soft; vec3 c=amb*.45+(sd>.85?heat(.5)*3.:vec3(0)); o=vec4(c*a,a); return; }
  // the flash where a rock lands: a small white heart, torn orange fire around it, and a glow that has no edge
  float n=texture(tPuff,(vec2(mod(floor(sd*7.99),4.),0.)+vU*.96+.02)*vec2(.25,.5)).a, x=1.-r*r, d=1.-age, torn=smoothstep(.30,.85,n+.55-r*1.5-age*.5); vec3 c=vec3(1.,.93,.80)*150.*exp(-r*r*70.)*d*d+vec3(1.,.42,.09)*torn*16.*d+vec3(1.,.36,.10)*exp(-r*r*6.)*2.2*x*x*d; o=vec4(c*soft,0.); }`.replace('void main(){ float k=vK.x', 'float sat01(float x){ return clamp(x,0.,1.); }\nvoid main(){ float k=vK.x');
S.streakV = S.head + `layout(location=4) in vec4 iA; layout(location=5) in vec4 iB; out vec2 vU; out float vF,vZ; void main(){ int c=gl_VertexID; vec2 e=vec2(c==1||c==2||c==4?1.:-1.,c==2||c==4||c==5?1.:0.); vec3 a=iA.xyz,b=iB.xyz, m=mix(a,b,e.y); vec3 d=normalize(b-a), s=normalize(cross(d,m-cam.xyz)); float z=max(dot(m-cam.xyz,camF.xyz),.1); float w=max(iA.w*mix(2.2,.8,e.y),z*view.w*camU.w*2.3); vec3 p=m+s*e.x*w-d*(1.-e.y)*w; vU=vec2(e.x,e.y); vF=iB.w; vZ=z; gl_Position=VP*vec4(p,1); }`;
S.streakF = S.head + `in vec2 vU; in float vF,vZ; out vec4 o; vec3 heat(float t){ return vec3(1.,.62*t+.10,.55*t*t*t+.012)*(t*t*t*(t*(1.+t)+.1)); } void main(){ float s=1.-abs(vU.x), l=1.-vU.y; float f=s*s*(.55*pow(l,3.2)+3.5*smoothstep(.93,1.,l)); o=vec4(heat(.42+.80*l)*f*vF*30.,0.); }`;
// the gate, open: light pouring through from the other side
S.portalV = S.head + `uniform vec4 uC; out vec2 vU; out float vZ; void main(){ int c=gl_VertexID; vec2 e=vec2(c==1||c==2||c==4?1.:-1.,c==2||c==4||c==5?1.:-1.); vec3 p=uC.xyz+vec3(e.x,e.y,0)*uC.w; vU=e; vZ=dot(p-cam.xyz,camF.xyz); gl_Position=VP*vec4(p,1); }`;
S.portalF = S.head + `in vec2 vU; in float vZ; uniform float uOn; uniform sampler2D tNoise,tLow; out vec4 o; void main(){ float r=length(vU); if(r>1.) discard; float d=texture(tLow,gl_FragCoord.xy*view.zw).r; if(d<vZ-.05) discard; float a=atan(vU.y,vU.x), t=cam.w; vec2 q=vU*(.35+.10*sin(t*.7)); float n=texture(tNoise,q+vec2(t*.05,-t*.03)).r, m=texture(tNoise,q*1.9-vec2(t*.09,t*.02)+n*.25).g; float w=smoothstep(.35,.75,n*.55+m*.6), rim=pow(r,5.)*(.8+.6*sin(a*3.+t*2.+m*5.)); float on=smoothstep(1.15-1.3*uOn,1.35-1.3*uOn,1.-r+m*.25); vec3 c=mix(vec3(.55,.80,1.),vec3(1.,.97,.90),w); float e=(.9+2.6*w+3.5*rim)*uOn; float al=clamp(on*(.72+.28*w)*uOn,0.,1.); o=vec4(c*e*al*2.2,al); }`;
S.puffF = `precision highp float; in vec2 uv; out vec4 o; // eight clouds of smoke, made once
float h(vec3 p){ p=fract(p*.3183+vec3(.1,.17,.13)); p*=17.; return fract(p.x*p.y*p.z*(p.x+p.y+p.z)); } float n3(vec3 x){ vec3 i=floor(x),f=fract(x); f=f*f*(3.-2.*f); return mix(mix(mix(h(i),h(i+vec3(1,0,0)),f.x),mix(h(i+vec3(0,1,0)),h(i+vec3(1,1,0)),f.x),f.y),mix(mix(h(i+vec3(0,0,1)),h(i+vec3(1,0,1)),f.x),mix(h(i+vec3(0,1,1)),h(i+vec3(1,1,1)),f.x),f.y),f.z); }
float fb(vec3 p){ float s=0.,a=.5; for(int i=0;i<6;i++){ s+=a*n3(p); p=p*2.03+3.1; a*=.52; } return s; }
float den(vec3 p,float s){ float r=length(p); float b=fb(p*2.4+s*9.); return smoothstep(.0,.55,(1.-r)*1.25-(1.-b)*.85+.18); }
void main(){ vec2 c=floor(uv*vec2(4,2)); vec2 q=fract(uv*vec2(4,2))*2.-1.; float s=c.x+c.y*4.; float a=0.,t=1.; vec3 nn=vec3(0); float oc=0.; for(int i=0;i<40;i++){ vec3 p=vec3(q*1.04,1.-float(i)/20.); float d=den(p,s); if(d>.01){ float k=t*(1.-exp(-d*.42)); vec3 g=vec3(den(p+vec3(.06,0,0),s)-d,den(p+vec3(0,.06,0),s)-d,den(p+vec3(0,0,.06),s)-d); nn+=(normalize(p+1e-3)*.5-g*2.2)*k; oc+=den(p*.7+vec3(0,.25,0),s)*k; t*=exp(-d*.42); } } a=1.-t; nn=normalize(nn+vec3(0,0,.05)); o=vec4(nn.xy*.5+.5,1.-oc/max(a,.01)*.6,a*smoothstep(1.,.82,length(q))); }`;
// tiling noise and little waves, also made once
S.noiseF = `precision highp float; in vec2 uv; out vec4 o; uniform float uMode; float h(vec2 p){ vec3 q=fract(vec3(p.xyx)*.1031); q+=dot(q,q.yzx+33.33); return fract((q.x+q.y)*q.z); } float n(vec2 p,float w){ vec2 i=floor(p),f=fract(p); f=f*f*f*(f*(f*6.-15.)+10.); vec2 j=mod(i+1.,w); i=mod(i,w); return mix(mix(h(i),h(vec2(j.x,i.y)),f.x),mix(h(vec2(i.x,j.y)),h(j),f.x),f.y); }
float f(vec2 p,float w,float s){ float a=.5,r=0.; for(int i=0;i<6;i++){ r+=a*n(p*w+s,w); w*=2.; a*=.5; s+=0.; } return r*1.02; } float W(vec2 u){ return f(u,7.,0.)*.6+f(u+.31,13.,0.)*.4; }
void main(){ if(uMode<.5){ vec4 c=vec4(f(uv,5.,0.),f(uv+.37,6.,0.),f(uv+.71,7.,0.),f(uv+.13,4.,0.)); o=clamp((c-.5)*1.75+.5,0.,1.); } else { float e=1./512.; o=vec4(clamp((W(uv+vec2(e,0))-W(uv-vec2(e,0)))*14.+.5,0.,1.),clamp((W(uv+vec2(0,e))-W(uv-vec2(0,e)))*14.+.5,0.,1.),W(uv),1.); } }`;
// ------------------------------------------------------------------ steadying, enlarging, and the camera
S.taaF = S.head + S.pos + `
in vec2 uv; uniform sampler2D tCur,tDepth,tVel,tHist; uniform vec4 uT; out vec4 o; // output size, keep, history ready
vec3 yc(vec3 c){ return vec3(dot(c,vec3(.25,.5,.25)),dot(c,vec3(.5,0,-.5)),dot(c,vec3(-.25,.5,-.25))); } vec3 rgb(vec3 y){ return vec3(y.x+y.y-y.z,y.x+y.z,y.x-y.y-y.z); } vec3 tm(vec3 c){ return c/(1.+max(max(c.r,c.g),c.b)); } vec3 it(vec3 c){ return c/max(1.-max(max(c.r,c.g),c.b),1e-4); }
vec3 hist(vec2 u){ vec2 s=uT.xy, p=u*s, c=floor(p-.5)+.5, f=p-c; vec2 w0=f*(-.5+f*(1.-.5*f)), w1=1.+f*f*(-2.5+1.5*f), w2=f*(.5+f*(2.-1.5*f)), w3=f*f*(-.5+.5*f), w=w1+w2, t=(c+w2/w)/s, a=(c-1.)/s, b=(c+2.)/s; vec3 r=textureLod(tHist,vec2(t.x,a.y),0.).rgb*w.x*w0.y+textureLod(tHist,vec2(a.x,t.y),0.).rgb*w0.x*w.y+textureLod(tHist,t,0.).rgb*w.x*w.y+textureLod(tHist,vec2(b.x,t.y),0.).rgb*w3.x*w.y+textureLod(tHist,vec2(t.x,b.y),0.).rgb*w.x*w3.y; float k=w.x*w0.y+w0.x*w.y+w.x*w.y+w3.x*w.y+w.x*w3.y; return max(r/k,vec3(0.)); }
void main(){ vec2 q=(uv+jit.xy)*view.xy; ivec2 b=ivec2(q), m=ivec2(view.xy)-1; vec3 s=vec3(0),m1=vec3(0),m2=vec3(0); float w=0.,zm=2.,wm=0.; ivec2 zp=b; 
  for(int y=-1;y<=1;y++) for(int x=-1;x<=1;x++){ ivec2 p=clamp(b+ivec2(x,y),ivec2(0),m); vec3 c=yc(tm(texelFetch(tCur,p,0).rgb)); vec2 d=vec2(p)+.5-q; float g=exp(-2.4*dot(d,d)); s+=c*g; w+=g; wm=max(wm,g); m1+=c; m2+=c*c; float z=texelFetch(tDepth,p,0).r; if(z<zm){ zm=z; zp=p; } }
  vec3 cur=s/w; m1/=9.; m2/=9.; vec3 sd=sqrt(max(m2-m1*m1,vec3(0.))); vec2 v=texelFetch(tVel,zp,0).rg; bool mv=v.x<8.; if(!mv){ vec3 P=cam.xyz+ray((vec2(zp)+.5)*view.zw)*(zm>=1.?jit.w*4.:linZ(zm)); vec4 a=VPc*vec4(P,1), e=VPp*vec4(P,1); v=(a.xy/a.w-e.xy/e.w)*.5; }
  vec2 h=uv-v; if(uT.w<.5||h.x<0.||h.y<0.||h.x>1.||h.y>1.){ o=vec4(it(rgb(cur)),1.); return; } vec3 H=yc(tm(hist(h))); float sp=length(v*uT.xy); vec3 e=sd*mix(1.35,.9,clamp(sp*.05,0.,1.))+.0015; vec3 dl=H-m1; vec3 r=abs(dl/e); float k=max(max(r.x,r.y),r.z); if(k>1.) H=m1+dl/k; float a=clamp(uT.z*(.35+wm*1.1)+sp*.0012+(mv?.02:0.),.03,.35); o=vec4(it(max(rgb(mix(H,cur,a)),vec3(0.))),1.); }`;
S.bloomF = `precision highp float; in vec2 uv; uniform sampler2D tS; uniform vec4 uP; out vec4 o; void main(){ vec2 t=uP.xy; vec3 c; 
#ifdef UP
  c=texture(tS,uv).rgb*4.; for(int i=0;i<4;i++){ vec2 d=vec2(i<2?1.:-1.,(i&1)==0?1.:-1.); c+=texture(tS,uv+d*t).rgb; c+=texture(tS,uv+(i<2?vec2(d.y,0):vec2(0,d.y))*t).rgb*2.; } o=vec4(c/16.*uP.z,1.);
#else
  c=texture(tS,uv).rgb*.125; vec3 a=vec3(0),b=vec3(0),e=vec3(0); for(int i=0;i<4;i++){ vec2 d=vec2((i&1)==0?1.:-1.,i<2?1.:-1.); a+=texture(tS,uv+d*t).rgb; b+=texture(tS,uv+d*2.*t).rgb; e+=texture(tS,uv+((i&1)==0?vec2(d.y*2.,0.):vec2(0.,d.y*2.))*t).rgb; } c+=a*.125+b*.03125+e*.0625; o=vec4(min(c,vec3(600.)),1.);
#endif
}`;
S.expoF = `precision highp float; uniform sampler2D tS,tP; uniform vec4 uE; out vec4 o; void main(){ float s=0.,w=0.; for(int y=0;y<6;y++) for(int x=0;x<8;x++){ vec2 u=(vec2(x,y)+.5)/vec2(8,6); float l=dot(textureLod(tS,u,0.).rgb,vec3(.2126,.7152,.0722)); float k=(1.-.6*length(u-.5))*(u.y<.52?1.:.38); s+=log2(max(l,1e-4))*k; w+=k; } float a=exp2(s/w), p=texelFetch(tP,ivec2(0),0).r; float t=clamp(a,uE.y,uE.z); if(uE.w>.5||!(p>0.)) p=t; float r=t>p?uE.x*2.6:uE.x; o=vec4(p*exp2(log2(t/p)*(1.-exp(-r)))); }`;
S.postF = `precision highp float; precision highp int; in vec2 uv; uniform sampler2D tS,tBl,tEx; uniform vec4 uP,uQ,uR; out vec4 o; // sharpen, bloom, grain, time | exposure trim, warmth, edge darkening, saturation | hurt, fade, blur, 0
vec3 agx(vec3 v){ const mat3 A=mat3(.842479062253094,.0423282422610123,.0423756549057051,.0784335999999992,.878468636469772,.0784336,.0792237451477643,.0791661274605434,.879142973793104); v=A*max(v,vec3(1e-7)); v=clamp((log2(v)+12.47393)/16.5,0.,1.); vec3 x2=v*v,x4=x2*x2; return 15.5*x4*x2-40.14*x4*v+31.96*x4-6.868*x2*v+.4298*x2+.1191*v-.00232; }
vec3 look(vec3 c){ c=pow(max(c,vec3(0.)),vec3(1.34)); float l=dot(c,vec3(.2126,.7152,.0722)); return l+(c-l)*uQ.w; }
vec3 agxo(vec3 v){ const mat3 B=mat3(1.19687900512017,-.0528968517574562,-.0529716355144438,-.0980208811401368,1.15190312990417,-.0980434501171241,-.0990297440797205,-.0989611768448433,1.15107367264116); return B*v; }
float h(vec2 p){ vec3 q=fract(vec3(p.xyx)*.1031); q+=dot(q,q.yzx+33.33); return fract((q.x+q.y)*q.z); }
void main(){ vec2 t=1./vec2(textureSize(tS,0)); vec3 c=textureLod(tS,uv,0.).rgb; vec3 a=textureLod(tS,uv+vec2(t.x,0),0.).rgb,b=textureLod(tS,uv-vec2(t.x,0),0.).rgb,d=textureLod(tS,uv+vec2(0,t.y),0.).rgb,e=textureLod(tS,uv-vec2(0,t.y),0.).rgb; vec3 mn=min(c,min(min(a,b),min(d,e))),mx=max(c,max(max(a,b),max(d,e))); vec3 av=(a+b+d+e)*.25; c=clamp(c+(c-av)*uP.x/(1.+max(c.g,av.g)*0.),mn*.9,mx*1.1); if(uR.z>0.) c=mix(c,textureLod(tBl,uv,0.).rgb,uR.z);
  float ex=.31/max(texelFetch(tEx,ivec2(0),0).r,1e-4)*uQ.x; c=mix(c,textureLod(tBl,uv,0.).rgb,uP.y); c*=ex*vec3(1.+uQ.y,1.,1.-uQ.y); vec2 q=uv-.5; c*=1.-uQ.z*dot(q,q)*.9; c=agx(c); c=look(c); c=agxo(c); c=clamp(c,0.,1.); float l=dot(c,vec3(.3,.6,.1)); c=mix(c,vec3(l*.9+.04,l*.42,l*.36),uR.x*smoothstep(.12,.6,dot(q,q)*1.6+uR.x*.12)); float g=h(gl_FragCoord.xy+fract(uP.w)*vec2(917.,431.))-.5; c+=g*uP.z*(1.-l*.6); c*=1.-uR.y; o=vec4(c+(h(gl_FragCoord.yx)-.5)/255.,1.); }`;
S.copyF = `precision highp float; in vec2 uv; uniform sampler2D tS; out vec4 o; void main(){ o=texture(tS,uv); }`;
})();
