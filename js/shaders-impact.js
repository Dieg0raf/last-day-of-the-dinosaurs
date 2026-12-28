// The impact as you see it from the valley: the asteroid coming down, its trail, the beads of rock that fall back, and what
// all of it does to the solid things around you. The fire and the thrown rock are in plume.js. Distances here are kilometres,
// measured from the middle of the crater. x is east, y up, z south. IMPACT-NUMBERS.md says where each number is from.
(() => {
const S = LA.glsl;
// A block of tiling 3D noise, drawn once when the game loads. r: heaped clouds, g: smooth, b and a: finer cells.
S.volF = `precision highp float; precision highp int; in vec2 uv; uniform float uZ; out vec4 o;
uvec3 pcg(uvec3 v){ v=v*1664525u+1013904223u; v.x+=v.y*v.z; v.y+=v.z*v.x; v.z+=v.x*v.y; v^=v>>16u; v.x+=v.y*v.z; v.y+=v.z*v.x; v.z+=v.x*v.y; return v; }
vec3 h3(ivec3 c,int n){ c=((c%n)+n)%n; return vec3(pcg(uvec3(c)+uint(n)*131u)>>8u)/16777216.; }
float grad(vec3 p,int n){ ivec3 i=ivec3(floor(p)); vec3 f=fract(p), u=f*f*f*(f*(f*6.-15.)+10.); float r[8]; for(int k=0;k<8;k++){ ivec3 c=ivec3(k&1,(k>>1)&1,k>>2); r[k]=dot(h3(i+c,n)*2.-1.,f-vec3(c)); } return mix(mix(mix(r[0],r[1],u.x),mix(r[2],r[3],u.x),u.y),mix(mix(r[4],r[5],u.x),mix(r[6],r[7],u.x),u.y),u.z); }
float cell(vec3 p,int n){ ivec3 i=ivec3(floor(p)); vec3 f=fract(p); float m=1.; for(int z=-1;z<=1;z++) for(int y=-1;y<=1;y++) for(int x=-1;x<=1;x++){ ivec3 c=ivec3(x,y,z); vec3 d=vec3(c)+h3(i+c,n)-f; m=min(m,dot(d,d)); } return 1.-sqrt(m); }
float gf(vec3 p,int n){ float s=0.,a=1.; for(int i=0;i<5;i++){ s+=a*grad(p*float(n),n); n*=2; a*=.52; } return s; }
void main(){ vec3 p=vec3(uv,uZ); float g=gf(p,4), w=cell(p*4.,4)*.62+cell(p*8.,8)*.26+cell(p*16.,16)*.12, w2=cell(p*8.,8)*.6+cell(p*16.,16)*.28+cell(p*32.,32)*.12; o=clamp(vec4(w*.80+g*.42+.06,g*.72+.5,w2,cell(p*16.,16)*.65+cell(p*32.,32)*.35),0.,1.); }`;

S.glow = `
// The colour of something glowing at k thousand kelvin (Planck's law at three wavelengths), as bright as its red part is 1.
vec3 kelvin(float k){ k=max(k,.6); vec3 c=vec3(36.7,54.9,115.7)/(exp(vec3(23.587,26.16,30.942)/k)-1.); c=vec3(1.,pow(c.g/c.r,1.7),pow(c.b/c.r,1.45)); return c/max(1.,max(c.g*.8,c.b*.7)); }
// Brightness really falls with the fourth power and more. The picture uses a gentler curve, so you can see both ends at once.
vec3 glowing(float k){ return kelvin(k)*pow(max(k,0.)/3.,4.2); }
`;
// ------------------------------------------------------------------ the sky over the valley. imp[] is described in shaders-screen.js
const old = s => S.skyline ? '' : s; // sky.js draws the lit air and the dark dust itself; without it they are drawn here
S.impactSky = `
float cl(float x){ return clamp(x,0.,1.); }
vec4 vol(vec3 p,float l){ return textureLod(tNoise,p.xy*.5+p.z*vec2(.37,.71),0.); }      // flat noise is enough here
${S.glow}` + `
// The tube of white-hot air it leaves, from the top of the atmosphere to its head. It wrinkles, spreads and cools as it ages.
vec3 wake(vec3 d,float T,vec3 rt){ const vec3 U=vec3(.3536,.8660,-.3536); vec3 F=vec3(0.,-DROP,-RANGE); float l0=max(0.,-20.*T); vec3 a0=normalize(F+U*l0), b0=normalize(F+U*150.), ab=b0-a0; float t=cl(dot(d-a0,ab)/dot(ab,ab)); float l=l0+(150.-l0)*t, age=max(T,0.)+(l-l0)/20.; vec3 off=d-a0-ab*t; float x=length(off); if(x>.4) return vec3(0); float sd=dot(off,rt), n=vol(vec3(l*.012,sd*5.,T*.012),0.).r, m=vol(vec3(l*.045,sd*17.,T*.03),0.).b; x=abs(sd+(n-.5)*.006*min(age,8.))+abs(length(off)-abs(sd))*.6;
  float wd=.0125*(.55+.45*exp(-age*3.)+.16*age)*(.45+.85*n+.35*m), air=smoothstep(118.,60.,l*.866); float hot=air*exp(-age*.34); return (glowing(mix(7.5,2.0,pow(cl(age*.16),.6))*(.75+.5*m))*smoothstep(wd,wd*.2,x)*1.6*exp(age*.05)+vec3(1.,.70,.42)*exp(-x/wd*.9)*2.2)*hot; }
// The asteroid on its way down, T below zero: a lump of rock, then a second sun with a wake.
vec3 comingDown(vec3 c,vec3 d,vec3 sd){
  float T=imp[3].z, r=imp[0].w, e=imp[1].x; vec3 to=imp[0].xyz; const vec3 U=vec3(.3536,.8660,-.3536); float dg=step(-.004,d.y); vec3 F=vec3(0.,-DROP,-RANGE), rt=normalize(cross(vec3(0,1,0),to)), up=cross(to,rt); float a=acos(clamp(dot(d,to),-1.,1.));
  if(e>0.) c+=wake(d,T,rt)*dg;
  if(a<r*3.+.03){ vec2 q=vec2(dot(d,rt),dot(d,up))/r; float bump=1.+.16*(vol(vec3(normalize(q+1e-4)*.21,.3),0.).g-.5)*2.; float k=smoothstep(r*bump+.0006,r*bump-.0006,a); float z=sqrt(max(0.,1.-dot(q,q))); vec3 n=normalize(rt*q.x+up*q.y-to*z); vec4 g=vol(n*.33+.2,0.), g1=vol(n*.33+.2+sd*.018,0.); float l=cl(dot(n,sd)*1.15+.06+(g.g-g1.g)*7.); vec3 rock=vec3(.60,.56,.52)*l*(.45+.8*g.g); c=mix(c,c*.70+rock*.55,k*dg*(1.-cl(e*1.6)));
    if(e>0.){ vec2 fw=normalize(vec2(dot(-U,rt),dot(-U,up))); float nose=dot(q,fw); // the shock wave wraps its front, and hides the rock behind light
      float s=length(q-fw*.12)/1.28; float shell=exp(-pow(max(abs(s-1.)-.02,0.)/.13,2.))*smoothstep(-1.2,.9,nose); float body=smoothstep(1.35,.75,s); c=mix(c,vec3(.030,.018,.012),k*dg*cl(e*1.6)*smoothstep(.45,-.9,nose)); c+=(glowing(9.)*body*smoothstep(-.9,.9,nose)*2.4+vec3(1.,.86,.66)*shell*46.)*e*e*dg; } }
  if(e>0.) c+=vec3(1.,.84,.64)*e*e*(1.3*exp(-a*3.0)+7.*exp(-a*15.)+30.*exp(-a*70.)); return c; }
// Beads and pebbles of rock coming back into the air 50 to 70 km up, all on the same slanted path from the north, so they seem to spread from one point in the sky.
// At 2.1 km/s and that far away they creep: about one degree a second. Each glows for a few seconds while the air stops it.
// Seen from that point, the sky is cut into squares that all drift the same way; every square holds at most one bead
vec3 beads(vec3 d,float T){
  const vec3 A=vec3(0.,.62,-.7846); const vec3 X=vec3(1.,0.,0.), Y=vec3(0.,.7846,.62); float ca=dot(d,A), sn=sqrt(max(1.-ca*ca,1e-6)), a=atan(dot(d,Y),dot(d,X)), w=.5*log((1.-ca)/(1.+ca+1e-5)), px=view.w*camU.w*1.15; vec3 g=vec3(0);
  for(int i=0;i<4;i++){ float N=i==0?70.:i==1?150.:i==2?290.:430., s=6.2831853/N, v=i==0?.036:i==1?.030:i==2?.025:.021, big=i==0?1.:i==1?.62:i==2?.40:.27, W=(w-v*T)/s, r0=floor(W); vec2 c0=vec2(floor(a/s),r0);
    for(int j=0;j<2;j++){ vec2 id=c0+vec2(0.,float(j)); float h=hash1(id*vec2(1.,1.37)+float(i)*31.7), h2=hash1(id.yx*1.13+float(i)*17.3+5.), life=2.2+4.*h2, ph=T/life+h*7., k=floor(ph), f=ph-k, h3=hash1(id+k*3.1+float(i)*7.); if(h3>.80*min(1.,sn*sn*1.35)) continue;
      vec2 at=vec2(.2+.6*h,.15+.7*h2); float x=(a/s-id.x-at.x)*s*sn, y=(W-id.y-at.y)*s*sn, wd=max(px,.00042*(.5+big)), len=(.0035+.020*h2*h2)*(.35+big); float tail=y<0.?exp(y/len):smoothstep(wd*1.6,0.,y); float glow=smoothstep(0.,.18,f)*pow(1.-f,1.4)*1.5, hotk=1.25+1.05*h2*h2+.35*glow*big;
      g+=glowing(hotk)*exp(-x*x/(wd*wd))*tail*glow*big*(.00042*(.5+big)/wd)*(y<0.?mix(.35,1.,exp(y/(len*.25))):1.); } }
  return g*38.; }
vec3 impactSky(vec3 c,vec3 d){
  float T=imp[3].z, up=step(-.004,d.y), el=max(d.y,0.), nth=-d.z/max(length(d.xz),1e-4), nz=fract(ign(gl_FragCoord.xy)+jit.z*.61803399), dark=imp[3].x; vec3 sd=imp[4].xyz, red=vec3(.42,.085,.020);
${old(`  c+=vec3(1.,.55,.26)*imp[2].x*(9.*exp(-el*5.)*exp((nth-1.)*3.2)+1.6*exp(-el*1.8))*smoothstep(-.08,.02,d.y);
`)}  if(T<16.) c+=wake(d,T,vec3(.94,.10,.33))*up;
${old(`  c=mix(c,vec3(.050,.034,.028)*(1.+2.*exp(-el*7.))+red*.16*exp(-el*5.),dark*.93);
`)}
  if(imp[3].y>0.&&d.y>-.01) c+=beads(d,T)*imp[3].y*smoothstep(-.01,.10,d.y)*mix(1.,.10,deck*smoothstep(0.,.6,dustAt(d,.5)));
  return c; }
`;
// ------------------------------------------------------------------ the valley while it happens
// Small additions to the shaders of solid things and of the screen, put in at named places.
// imp[6]: heat you have soaked up, line of the ground wave | imp[7]: a stain on the ground: x, z, radius, amount
// imp[8]: you: charred, blown away, heat left in the burnt shadow, how much of that shadow shows
// imp[9]: a wall of dust: z of its front, height, depth, kind (1 the ground wave, 2 the air blast)
S.hook = (name, from, to) => { if (!S[name] || !S[name].includes(from)) { console.error('A shader changed: no place in ' + name + ' for ' + to.slice(0, 60)); return; } S[name] = S[name].replace(from, () => to); };
const N3 = `
float h31(vec3 p){ p=fract(p*.1031); p+=dot(p,p.zyx+31.32); return fract((p.x+p.y)*p.z); }
float n31(vec3 x){ vec3 i=floor(x),f=fract(x); f=f*f*(3.-2.*f); return mix(mix(mix(h31(i),h31(i+vec3(1,0,0)),f.x),mix(h31(i+vec3(0,1,0)),h31(i+vec3(1,1,0)),f.x),f.y),mix(mix(h31(i+vec3(0,0,1)),h31(i+vec3(1,0,1)),f.x),mix(h31(i+vec3(0,1,1)),h31(i+vec3(1,1,1)),f.x),f.y),f.z); }
`, RIP = `
// The ground wave lifts everything as it passes. The same lines as ripple() in rust/src/impact.rs.
float ripple(float s){ return s<-20.||s>1500.?0.:1.05*smoothstep(-20.,26.,s)*(.75*exp(-s/95.)*cos(s*.0785)+.10*exp(-s/520.)*sin(s*.121)); }
vec3 rip(vec3 p){ p.y+=ripple(imp[6].y-p.z); return p; }
vec3 whip(vec3 p,float foot){ float s=imp[6].y-p.z; if(s<-20.||s>1500.) return p; float up=max(p.y-foot,0.), k=(ripple(s+2.)-ripple(s-2.))*.25; p.z+=up*up/(up+5.)*k*2.8; p.x+=up*up/(up+8.)*.030*sin(cam.w*13.+foot*7.+p.z*.05)*exp(-s/420.); p.y+=ripple(s); return p; }
void main(){`;
for (const k of ['groundV', 'standV', 'leafV', 'cardV', 'farV', 'beastV', 'heroV', 'eyeV', 'propV', 'chunkV']) { S.hook(k, 'void main(){', RIP); if (k === 'standV' || k === 'leafV') S.hook(k, 'uVP*vec4(w,1)', 'uVP*vec4(whip(w,iA.y),1)'); else if (k === 'propV') S.hook(k, 'uVP*w', 'uVP*vec4(rip(w.xyz),1)'); else S.hook(k, 'uVP*vec4(vW,1', 'uVP*vec4(rip(vW),1'); }
// dry leaves near the ground flash into flame where the fireball can see them, and leave black stalks
S.hook('cardF', 'put(c,vM.x,N,.6,1.); }', `float lt=imp[3].z-1.9-6.*vM.z-5.*smoothstep(.25,.7,x.r); if(imp[3].z>0.&&lt>0.&&x.r<.62+.2*vM.z){ float ch=hash1(floor(vU*420.)); if(lt<1.7&&ch>.30+lt*.35){ float fl=.5+.5*sin(cam.w*17.+ch*60.+vM.z*30.); put(mix(vec3(1.,.20,.03),vec3(1.,.50,.12),fl),(.10+.30*fl)*smoothstep(0.,.25,lt),N,1.,3.); return; } if(ch<smoothstep(.6,3.5,lt)*.55) discard; c=mix(c,vec3(.020,.016,.013),smoothstep(0.,1.6,lt)*.94); } put(c,vM.x,N,.6,1.); }`);
S.hook('fernF', 'put(mix(c,vec3(.02),smoothstep(0.,.3,vM.y)),vM.x,N,.52,1.);', 'float bn=vM.y, ch=hash1(floor(vU*260.)); if(bn>0.&&bn<.42&&ch>.35+bn*1.2){ float fl=.5+.5*sin(cam.w*19.+ch*50.+vM.z*20.); put(mix(vec3(1.,.20,.03),vec3(1.,.50,.12),fl),(.10+.28*fl)*smoothstep(0.,.08,bn),N,1.,3.); return; } if(ch<smoothstep(.2,.75,bn)*.5) discard; put(mix(c,vec3(.02,.017,.015),smoothstep(0.,.3,bn)),vM.x,N,.52,1.);');
// a stain on the ground: wet and dark red
const PUT = ['put(mix(hA,a,inner),mix(hO,mix(1.,.72,forest*.5),inner),normalize(mix(hN,N,inner)),rough,0.);', 'put(a,mix(1.,.72,forest*.5),N,rough,0.);'].find(s => S.groundF.includes(s)) || 'the last line of groundF';   // with hills beyond the map, and without
S.hook('groundF', PUT, `float wet9=0.; if(imp[7].w>0.){ vec2 q9=vW.xz-imp[7].xy; float r9=length(q9)/imp[7].z; if(r9<3.2){ float an=atan(q9.y,q9.x), n1=texture(tNoise,vec2(an*.55,r9*.06)+imp[7].xy*.01).r, n2=texture(tNoise,vW.xz*.83).g, n4=texture(tNoise,vW.xz*3.1).b; float pool=smoothstep(.62,.42,r9*(1.25-.6*imp[7].w)+(n2-.5)*.7), drops=smoothstep(.70,.80,n4*.75+n1*.55-r9*.16)*smoothstep(3.1,.5,r9)*step(.25,imp[7].w), st=clamp(max(pool,drops)*imp[7].w*1.15,0.,1.); a=mix(a,vec3(.105,.0020,.0010)*(.6+n4),st*.95); rough=mix(rough,.62,st*.85); wet9=st; N=normalize(mix(N,vec3(0,1,0),st*.7)); } }
  ${PUT.replace('.72,forest*.5)', '.72,forest*.5)*(1.-.55*wet9)')}`);
// you, burning: the edges glow, the plates blacken, and then it all comes away from the side that faces the fire
S.hook('heroF', 'void main(){', N3 + 'in vec3 vQ; void main(){'); S.hook('heroF', 'if(m.b>.25) put(', `if(imp[7].w>0.){ float b9=n31(vQ*4.3+1.7)*.58+n31(vQ*17.)*.30+n31(vQ*61.)*.12, w9=smoothstep(.60,.66,b9+.10*imp[7].w)*min(1.,imp[7].w*3.); a=mix(a,vec3(.115,.0022,.0012),w9*.94); m.r=mix(m.r,.34,w9); m.g*=1.-w9; m.b*=1.-w9; }
  float bq=imp[8].x, gq=imp[8].y; if(bq>0.){ float nz=frameNoise(), n1=n31(vQ*7.), n2=n31(vQ*23.+3.), n3=n31(vQ*70.); float nn=n1*.55+n2*.32+n3*.13; vec3 V=normalize(cam.xyz-vW); float fr=pow(1.-abs(dot(N,V)),2.), hot=clamp(.45-.75*N.z,0.,1.), crack=smoothstep(.075,.0,abs(n2*.6+n1*.4-.5));
    if(gq>0.){ float w=nn*.62+.23*(.5+.5*N.z), cut=gq*1.05-.08; if(w<cut-.07) discard; float rim=smoothstep(cut+.09,cut,w); if(rim>nz*1.02){ if(w<cut&&n3<.5) discard; put(mix(vec3(1.,.16,.02),vec3(1.,.62,.22),rim*n3*1.1),.04+.22*rim,N,1.,3.); return; } }
    float ch=smoothstep(.25,1.,bq*1.35+nn*.7-.35); a=mix(a,vec3(.016,.013,.011)*(.5+n3),ch*.96); m.r=mix(m.r,.95,ch); m.g*=1.-ch; m.b*=1.-ch; float e=bq*1.25*(fr*(.55+.9*hot)*1.25+hot*hot*.30*bq+crack*ch*(.35+.75*hot)*(.55+.45*sin(cam.w*6.+n1*20.))); if(e*(.55+.8*n2)>.12+nz*.88){ put(mix(vec3(1.,.13,.012),vec3(1.,.50,.14),clamp(e*1.1-.3,0.,1.)),.05+.30*clamp(e,0.,1.),N,1.,3.); return; } }
  if(m.b>.25) put(`);
// what is left of you on the ground: your shadow, burned in. Drawn twice: the glowing edge, then the black inside it over the top.
S.scorchV = S.heroV; S.hook('scorchV', 'void main(){', S.land + 'uniform vec4 uL; void main(){'); S.hook('scorchV', 'gl_Position=uVP*vec4(rip(vW),1);', `vec3 L=uL.xyz, nn=vec3(dot(a.xyz,aN.xyz),dot(b.xyz,aN.xyz),dot(c.xyz,aN.xyz)), w0=vW+nn*uL.w; vec2 g0=w0.xz; float hh=nearH(g0); for(int i=0;i<3;i++){ g0=w0.xz-L.xz/L.y*max(w0.y-hh,0.); hh=nearH(g0); } vW=vec3(g0.x,hh+(uL.w>0.?.018:.030),g0.y); gl_Position=uVP*vec4(vW,1);`);
S.scorchF = S.head + S.gout + N3 + `in vec3 vW; uniform vec4 uL; void main(){ float nz=frameNoise(), n1=n31(vW*5.), n2=n31(vW*27.); float show=imp[8].w, heat=imp[8].z; if(n1*.6+n2*.4>show*1.3) discard; if(uL.w>0.){ float e=heat*(.35+.9*n1)*(.75+.25*sin(cam.w*5.+n1*30.)); if(e<nz*.6) discard; put(mix(vec3(1.,.14,.015),vec3(1.,.50,.14),e),.03+.16*e*e,vec3(0,1,0),1.,3.); } else { if(heat*n2*n2>.30+nz*.8){ put(vec3(1.,.22,.03),.14,vec3(0,1,0),1.,3.); return; } put(vec3(.005,.004,.004)*(1.+n2),.3,vec3(0,1,0),1.,0.); } }`;
/** The same for the shaders of the screen, which are written after this file. show.js calls it. */
S.late = () => {
  S.hook('lightF', 'void main(){', `
float cl9(float x){ return clamp(x,0.,1.); }
vec4 dustAt(vec3 p,float gy,float F,float H,float D,float kind){ float y=(p.y-gy)/H, u=(F-p.z)/D; if(u<0.||u>1.||y>1.7||y<-.1) return vec4(0); vec3 q=vec3(p.x,p.y,p.z-F)/H; float n=vol(q*.21+vec3(.1,-cam.w*.012*kind,cam.w*.035),0.).r, m=vol(q*.83+vec3(.3,cam.w*.03,cam.w*.05),0.).r; float hd=step(1.5,kind), top=(.52+1.2*(n-.35))*(1.-pow(1.-min(u*5.,1.),2.)*.55), body=smoothstep(top,top-mix(.30,.09,hd),y+(m-.5)*mix(.34,.50,hd))*smoothstep(0.,.05+.10*m,u)*smoothstep(1.,.45,u); return vec4(body*(.45+1.1*m*n),y,n,m); }
vec3 dustWall(vec3 c,vec3 d,float t,float nz){ float F=imp[9].x,H=imp[9].y,D=imp[9].z,kind=imp[9].w, iz=1./(abs(d.z)<1e-4?1e-4:d.z), a=(F-cam.z)*iz, b=(F-D-cam.z)*iz; if(a>b){ float s=a; a=b; b=s; } a=max(a,0.); b=min(b,min(t,9000.)); if(b<=a) return c; if(d.y>0.) b=min(b,max((max(cam.y,45.)+H*1.8-cam.y)/d.y,0.)); if(b<=a) return c; b=min(b,a+D*2.5);
  int N=kind>1.5?22:11; float st=(b-a)/float(N), T=1.; vec3 g9; for(int i=0;i<3;i++) g9[i]=nearH(cam.xz+d.xz*mix(a,b,float(i)*.5));   // the ground under the line of sight, at three places
  vec3 L=vec3(0), am=amb(vec3(0,1,0))/PI, al=kind>1.5?vec3(.36,.30,.25):vec3(.40,.31,.22); for(int i=0;i<N;i++){ float u9=(float(i)+nz)/float(N)*2.; vec3 p=cam.xyz+d*(a+(float(i)+nz)*st); float gy=u9<1.?mix(g9.x,g9.y,u9):mix(g9.y,g9.z,u9-1.); vec4 q=dustAt(p,gy,F,H,D,kind); if(q.x<.004) continue; float k=1.-exp(-q.x*st*((kind>1.5?22.:5.)/H)), lit=smoothstep(-.15,1.1,q.y)*.75+.25; vec3 e=al*(sunE.rgb/PI*(.18+.55*q.w)*lit+am*(1.6*lit)); if(kind>1.5) e*=.25+2.6*pow(cl9(.5+(q.w-dustAt(p+vec3(0.,H*.09,H*.05),gy,F,H,D,kind).w)*2.6),1.6); if(kind>1.5) e=e*vec3(1.05,.95,.85)+vec3(1.,.30,.07)*.035*pow(q.z,3.)*(1.-lit)+am*vec3(1.1,1.05,1.)*1.5*smoothstep(.75,1.25,q.y); L+=T*k*e; T*=1.-k; if(T<.02) break; }
  float far=1.-exp(-a*fogA.x*1.2); return c*T+mix(L,airColor(d)*(1.-T),far*(kind>1.5?.35:.75)); }
void main(){`); S.hook('lightF', 'o=vec4(min(c,vec3(9000.)),1.); }', 'if(imp[9].w>0.) c=dustWall(c,d,t,nz); o=vec4(min(c,vec3(9000.)),1.); }');
  S.hook('partV', 'if(k>5.5&&k<6.5)', 'if(k>7.5&&s<.1) s=max(s,z*view.w*camU.w*1.3); if(k>8.5){ float t9=iB.w*(4.+7.*sd)+sd*40.; q.x*=.25+.75*abs(cos(t9)); q.y*=.5+.5*abs(sin(t9*.7)); } if(k>5.5&&k<6.5)');
  S.hook('partF', '// the flash where a rock lands', `if(k>7.5&&k<8.5){ float a; if(s>.1){ float id=floor(sd*7.99); a=texture(tPuff,(vec2(mod(id,4.),floor(id/4.))+vU*.96+.02)*vec2(.25,.5)).a*.55*(1.-age)*vC.a*soft; } else a=smoothstep(1.,.55,r)*soft; float sp=pow(sat01(1.-length(q-vec2(-.3,.35))*1.6),3.); o=vec4((vec3(.052,.0010,.0006)*(sunE.rgb*vL*.55+amb*1.3)+(sunE.rgb*vL*.05+amb*.12)*sp*step(s,.1))*a,a); return; }
  if(k>8.5){ float an=atan(q.y,q.x), rr=r*(1.35+.34*sin(an*2.+sd*50.)+.26*sin(an*5.+sd*91.)+.16*sin(an*9.+sd*170.)); if(rr>1.) discard; float hot=smoothstep(.62,.0,age+.35*sd)*(.25+.75*smoothstep(.35,.95,rr)); o=vec4((vec3(.0045,.0035,.003)*(sunE.rgb*vL+amb*2.)+heat(.35+.55*hot)*hot*7.)*soft,soft); return; }
  // the flash where a rock lands`);
  // heat you can see: the edges of the picture swim and turn orange
  S.hook('postF', 'void main(){', `vec2 uvH; vec2 swim(vec2 u){ float k=uR.w, e=smoothstep(.20,.80,length((u-.5)*vec2(1.15,1.25))*1.2), t=uP.w; return clamp(u+k*(.25*k+e)*vec2(sin(u.y*63.+t*17.)+.6*sin(u.y*141.-t*29.),cos(u.x*52.+t*21.)+.6*cos(u.x*117.-t*33.))*.0026,0.,1.); }
void main(){ uvH=uR.w>0.?swim(uv):uv;
#define uv uvH
`); S.hook('postF', 'float g=h(gl_FragCoord.xy', 'if(uR.w>0.){ float e9=smoothstep(.10,.62,dot(q,q)*1.9); c=mix(c,1.-(1.-c)*(1.-vec3(1.,.36,.07)*(.02+.26*uR.w)),uR.w*e9*e9); } float g=h(gl_FragCoord.xy');
};
})();
