// Shaders for solid things. They do not light anything: they write colour, normal, roughness and motion for each
// pixel (a "G-buffer"), and shaders-screen.js lights the whole picture once afterwards.
(() => {
const S = LA.glsl;
S.head = `
precision highp float; precision highp int; precision highp sampler2D; precision highp sampler2DArray; precision highp sampler2DArrayShadow;
layout(std140) uniform Frame {
  mat4 VP, VPc, VPp;          // with this frame's sub-pixel shift, without it, and last frame's
  vec4 cam, camR, camU, camF; // w: time, tan(half width), tan(half height), near plane
  vec4 view, jit;             // width, height, 1/width, 1/height | shift x, y, frame number, far plane
  vec4 sunD, sunE;            // direction to the main light, its light | w: softness of its shadows, size of its highlight
  vec4 wind, env;             // wind x, z, strength, 0 | sky turn cos, sin, sky brightness, dark
  vec4 fogA, fogC;            // thickness, fall-off with height, base height, sun shafts | extra haze colour, amount
  vec4 SH[9];                 // light from the whole sky, as nine smooth shapes
  vec4 bounce;                // light coming back off the ground
  vec4 casc[3]; mat4 SM[3];   // shadow maps
  vec4 lamp[16];              // eight small lights: position and size, colour
  vec4 imp[10];               // the impact, see story of the sky in shaders-screen.js
  vec4 air[8];                // clouds and haze, see sky.js
};
const float PI=3.14159265;
float ign(vec2 p){ return fract(52.9829189*fract(dot(p,vec2(.06711056,.00583715)))); }
float hash1(vec2 p){ vec3 q=fract(vec3(p.xyx)*.1031); q+=dot(q,q.yzx+33.33); return fract((q.x+q.y)*q.z); }
vec2 octE(vec3 n){ n/=abs(n.x)+abs(n.y)+abs(n.z); vec2 s=vec2(n.x>=0.?1.:-1.,n.y>=0.?1.:-1.); return n.z<0.?(1.-abs(n.yx))*s:n.xy; }
vec3 octD(vec2 e){ vec3 n=vec3(e,1.-abs(e.x)-abs(e.y)); if(n.z<0.) n.xy=(1.-abs(n.yx))*vec2(n.x>=0.?1.:-1.,n.y>=0.?1.:-1.); return normalize(n); }
// The flash dries out and browns everything that grows, over the first twenty seconds. v: differs from plant to plant.
vec3 sear(vec3 c, float v, float k){ return mix(c,dot(c,vec3(.3,.55,.15))*mix(vec3(1.32,.88,.47),vec3(.62,.46,.34),v),smoothstep(2.,20.+8.*v,imp[3].z)*k); }
`;
S.land = `
uniform sampler2D tHeight, tFar;
float bil(sampler2D t, vec2 u, ivec2 n){ vec2 f=floor(u), w=u-f; ivec2 i=ivec2(f), a=clamp(i,ivec2(0),n-1), b=clamp(i+1,ivec2(0),n-1); return mix(mix(texelFetch(t,a,0).r,texelFetch(t,ivec2(b.x,a.y),0).r,w.x),mix(texelFetch(t,ivec2(a.x,b.y),0).r,texelFetch(t,b,0).r,w.x),w.y); }
float farH(vec2 p){ return bil(tFar,(p+8192.)/16.-.5,ivec2(1024)); }
float nearH(vec2 p){ return bil(tHeight,(p+768.)/.75-.5,ivec2(2048)); }
float landH(vec2 p){ vec2 q=abs(p); float e=smoothstep(690.,764.,max(q.x,q.y)); return e<=0.?nearH(p):e>=1.?farH(p):mix(nearH(p),farH(p),e); }
`;
S.gout = `
layout(location=0) out vec4 o0; layout(location=1) out vec4 o1; layout(location=2) out vec2 o2;
void put(vec3 alb,float ao,vec3 n,float rough,float mat){ o0=vec4(sqrt(clamp(alb,0.,1.)),ao); o1=vec4(octE(n)*.5+.5,clamp(rough,0.,1.),mat/3.); o2=vec2(9.); }
float frameNoise(){ return fract(ign(gl_FragCoord.xy)+jit.z*.61803399); }
`;
S.bump = `
// tilt a normal by a normal map without stored tangents
vec3 tilt(vec3 n, vec3 p, vec2 u, vec3 m){ vec3 a=dFdx(p), b=dFdy(p); vec2 c=dFdx(u), d=dFdy(u); vec3 q=cross(b,n), r=cross(n,a), T=q*c.x+r*d.x, B=q*c.y+r*d.y; float k=inversesqrt(max(max(dot(T,T),dot(B,B)),1e-20)); return normalize(T*(m.x*k)+B*(m.y*k)+n*m.z); }
`;
// The valley's stone lies in beds, so the same bands run level through every cliff, arch and tower.
S.beds = `vec3 beds(sampler2D t, vec3 p){ float y=p.y+p.x*.021-p.z*.013; vec4 a=texture(t,vec2(.37,y*.0117)), b=texture(t,vec2(.71,y*.047)); vec3 c=mix(vec3(1.16,1.08,.94),vec3(1.10,.80,.56),smoothstep(.46,.60,a.r)); c=mix(c,vec3(.80,.82,.82),smoothstep(.52,.64,a.g)*.8); return c*mix(1.,.50,smoothstep(.60,.70,b.b)*.8)*mix(.86,1.14,b.r); }
`;
// ------------------------------------------------------------------ ground
S.groundV = S.head + S.land + `
layout(location=0) in vec2 aG; layout(location=1) in vec4 iN;   // corner x, z, size, distance where it blends into the next size up
uniform mat4 uVP; uniform vec4 uEye; out vec3 vW; out vec3 vN;
void main(){ vec2 g=aG, p=iN.xy+g*iN.z; float d=distance(vec3(p.x,uEye.y,p.y),uEye.xyz), k=clamp((d/iN.w-.62)/.3,0.,1.); g-=fract(g*16.)/16.*k; p=iN.xy+g*iN.z; float h=landH(p); vW=vec3(p.x,h,p.y);
  vec2 q=abs(p); vN=vec3(0,1,0); if(max(q.x,q.y)>680.){ float e=32.; vN=normalize(vec3(farH(p-vec2(e,0))-farH(p+vec2(e,0)),2.*e,farH(p-vec2(0,e))-farH(p+vec2(0,e)))); } gl_Position=uVP*vec4(vW,1); }`;
S.groundF = S.head + S.gout + `
in vec3 vW; in vec3 vN; uniform sampler2D tCtrl,tAux,tNoise; uniform sampler2DArray tGA,tGN;` + S.beds + `
` + S.hill + `
vec3 cA=vec3(0),cN=vec3(0); float cW=0.; float dist;
void lay(float l,float w,vec2 p,float s,vec3 tint,float rough){ if(w<.02) return; float s0=s; vec2 gx=dFdx(p), gy=dFdy(p); if(dist>110.) s*=.083; vec3 u=vec3(p*s,l); vec4 n=textureGrad(tGN,u,gx*s,gy*s); vec3 a=textureGrad(tGA,u,gx*s,gy*s).rgb; s=s0; if(dist>110.){ float e=smoothstep(110.,240.,dist); a=mix(textureLod(tGA,vec3(.5,.5,l),9.).rgb,a,e); n.rg=mix(vec2(.5),n.rg,e); } if(dist>14.){ vec3 a2=texture(tGA,vec3(mat2(.8,-.6,.6,.8)*p*s*.23,l)).rgb; a=mix(a,a*.45+a2*.55,smoothstep(14.,60.,dist)); }
  float k=w*pow(n.b+.12+w,4.); cA+=a*tint*k; cN+=vec3((n.rg*2.-1.)*vec2(1,-1),rough)*k; cW+=k; }
void main(){
  dist=distance(vW,cam.xyz); vec2 q=abs(vW.xz); float inner=1.-smoothstep(690.,764.,max(q.x,q.y)); vec4 c=texture(tCtrl,(vW.xz+768.)/1536.), x=texture(tAux,(vW.xz+768.)/1536.); vec2 nx=c.rg*2.-1.; vec3 n=normalize(mix(vN,vec3(nx.x,sqrt(max(.02,1.-dot(nx,nx))),nx.y),inner));
  vec3 hA=vec3(0.),hN=vec3(0.,1.,0.); float hO=1.; if(inner<1.){ hill(vW,dist,hA,hN,hO); if(inner<=0.){ put(hA,hO,hN,.95,0.); return; } }
  vec4 r1=texture(tNoise,vW.xz*.0041), r2=texture(tNoise,vW.xz*.031+.37), r3=texture(tNoise,vW.xz*.19); float forest=mix(smoothstep(.40,.56,r1.r)*.9,c.b,inner), wet=c.a*inner, trail=x.a*inner, soil=x.b*inner, burn=x.g*inner;
  float slope=1.-n.y, rock=smoothstep(.10,.24,slope+(r2.r-.5)*.10)*(1.-forest*.35), hi=smoothstep(42.,44.5,vW.y)*smoothstep(-440.,-462.,vW.z)*inner; rock=max(rock,hi*(.55+.45*r2.g)*smoothstep(.30,.62,r2.b+r3.r*.3)); float steep=smoothstep(.20,.36,slope+(r2.r-.5)*.12); rock=max(rock,steep);
  float dry=smoothstep(.42,.70,r1.g*.6+r2.r*.45), base=1.-max(max(rock,wet),max(trail,soil)); base=max(base,0.); float open=base*(1.-forest), wood=base*forest; vec2 p=vW.xz;
  vec3 gr=mix(vec3(.62,.80,.50),vec3(1.02,.92,.62),dry)*mix(.82,1.18,r2.b);
  lay(1.,open*(1.-dry*.45),p,.31,gr,.93); lay(5.,open*dry*.62,p,.27,vec3(.95,.86,.72),.9); lay(2.,wood*(.35+.65*r2.g),p,.36,vec3(.86,.84,.78),.86); lay(3.,wood*(1.-r2.g*.7),p,.33,vec3(.92),.9);
  lay(4.,max(wet,soil*.95)*(1.-rock*.6),p,.29,mix(vec3(.80,.74,.66),vec3(.62,.50,.40),soil),mix(.88,.34,wet*(1.-soil))); lay(7.,wet*smoothstep(.45,.7,r2.r+r3.g*.25)*.9,p,.42,vec3(.85),.55); lay(5.,trail*(1.-soil)*.95,p,.33,vec3(.92,.82,.68),.92);
  if(rock>.02){ vec3 b=pow(abs(n),vec3(4.)); vec2 w=b.y>b.x&&b.y>b.z?p:b.x>b.z?vec2(vW.z,-vW.y):vec2(vW.x,-vW.y); lay(0.,rock*(.4+.6*r2.r)*(1.-steep),w,.21,vec3(.86,.83,.78),.82); lay(6.,rock*mix(1.-r2.r*.8,1.2,steep),w,.19,mix(vec3(.95),beds(tNoise,vW+vec3(0,(r2.g-.5)*4.,0))*mix(1.,.62,smoothstep(.5,.7,r2.b)),steep),.86); }
  vec3 a=cA/max(cW,1e-4), m=cN/max(cW,1e-4); float rough=m.z; a*=mix(.80,1.16,r1.b); vec2 t=m.xy*mix(1.15,.35,smoothstep(20.,160.,dist)); vec3 N=normalize(n+vec3(t.x,0,-t.y)*(1.-smoothstep(300.,900.,dist)*.8));
  a=mix(a,a*vec3(.42,.36,.33),wet*.55*(1.-soil)); a=mix(a,vec3(.022,.020,.019)*(.6+r3.r),burn*(1.-soil*.5)*.93); float far=(smoothstep(40.,80.,dist)*.45+smoothstep(140.,232.,dist)*.55)*(1.-rock)*(1.-wet)*(1.-soil)*(1.-trail)*(1.-burn); vec3 leafy=mix(vec3(.052,.080,.024),vec3(.118,.104,.040),dry*.8)*mix(.50,1.32,smoothstep(.25,.75,texture(tNoise,vW.xz*.083).g*.65+r2.g*.35))*mix(.85,1.15,r3.r)*mix(1.,.62,forest); a=mix(a,leafy,far*mix(.55,.88,r2.b)); a=sear(a,r2.r,.62*(1.-rock*.7));
  float open2=smoothstep(130.,320.,dist)*(1.-rock)*(1.-wet)*(1.-soil)*(1.-trail)*(1.-burn)*(1.-forest*.55); vec2 X=dFdx(p), Y=dFdy(p); if(open2>.01) a=mix(a,sear(meadow(p,X,Y,wet,forest*.5),r2.r,.62),open2*.9);   // far off, the same open country as beyond the map: see horizon.js
  put(mix(hA,a,inner),mix(hO,mix(1.,.72,forest*.5),inner),normalize(mix(hN,N,inner)),rough,0.);
}`;
// ------------------------------------------------------------------ plants and rocks
S.standV = S.head + `
layout(location=0) in vec4 aP; layout(location=1) in vec4 aN; layout(location=2) in vec2 aU; layout(location=3) in vec4 aX; layout(location=4) in vec4 iA; layout(location=5) in vec4 iB;
uniform mat4 uVP; uniform vec3 uLo,uHi; uniform vec2 uKind;      // height that bends fully, how much it bends
out vec3 vW,vN; out vec2 vU; out vec4 vM; out float vDist; flat out mat3 vR;
mat3 place(vec4 b){ float c=cos(b.x),s=sin(b.x); mat3 Y=mat3(c,0,-s, 0,1,0, s,0,c); vec3 k=vec3(cos(b.z),0,-sin(b.z)); float ct=cos(b.y),st=sin(b.y),v=1.-ct; mat3 T=mat3(ct+k.x*k.x*v,k.z*st,k.x*k.z*v, -k.z*st,ct,k.x*st, k.x*k.z*v,-k.x*st,ct+k.z*k.z*v); return T*Y; }
void main(){
  float pk=iB.w, md=floor(pk/4096.); pk-=md*4096.; float bn=floor(pk/16.), tint=(pk-bn*16.)/15.; bn/=255.; vec3 q=mix(uLo,uHi,aP.xyz); vR=place(iB); vec3 w=vR*(q*iA.w)+iA.xyz; vDist=distance(iA.xz,cam.xz)/(uKind.y>0.?1.:max(1.,iA.w*.5));
  if(uKind.y>0.){ float up=clamp(q.y/uKind.x,0.,1.3), t=cam.w, g=.35+.65*(.5+.5*sin(dot(iA.xz,wind.xy)*.05-t*1.1+sin(dot(iA.zx,wind.xy)*.023+t*.3)*1.7)), st=step(iB.y,.7)*wind.z; vec2 b=wind.xy*(up*up*uKind.y*(.4+g+.35*sin(t*1.7+iA.x*3.+iA.z*5.)*g)); w.xz+=b*st;
#ifdef LEAF
    float f=aX.z*3.14159; w+=vec3(sin(t*4.3+f*3.+q.y),.6*sin(t*5.1+f*5.),cos(t*3.7+f*4.))*(.012+.030*g)*st*min(uKind.x*.12,1.);
#endif
  }
  vW=w; vN=vR*aN.xyz; vU=aU*(65535./4096.); vM=vec4(aP.w,bn,tint,md);
  gl_Position=uVP*vec4(w,1);
}`;
S.fadeF = `uniform vec4 uFade; // appears between x and y metres, leaves between z and w
void near(float nz,vec3 w,vec2 r){ if(nz*.94+.03>smoothstep(r.x,r.y,distance(cam.xyz,w))) discard; } // melt what is between the camera and the person
void lodFade(float d,float nz){ if(nz<smoothstep(uFade.z,uFade.w,d)||nz>=smoothstep(uFade.x-.001,uFade.y,d)) discard; }`;
S.leafF = S.head + S.gout + S.fadeF + `
in vec3 vW,vN; in vec2 vU; in vec4 vM; in float vDist; flat in mat3 vR; in vec4 vF; uniform sampler2D tA,tN; uniform vec3 uTint;
void main(){
  float nz=frameNoise(); lodFade(vDist,nz); near(nz,vW,vec2(2.,4.)); vec4 a=texture(tA,vU); vec2 s=vec2(2048), dx=dFdx(vU*s), dy=dFdy(vU*s); float l=max(0.,.5*log2(max(dot(dx,dx),dot(dy,dy)))); float al=a.a*(1.+l*.30); vec3 V=normalize(cam.xyz-vW); float ed=abs(dot(V,normalize(vN))); al*=smoothstep(.04,.30,ed); float bn=vM.y; float ch=hash1(floor(vU*170.)); al*=1.-smoothstep(ch*.62+.14,ch*.62+.26,bn); if(al<mix(.42,.12+.76*nz,clamp(l*.35+.25,0.,1.))) discard;
  vec3 m=octD(texture(tN,vU).rg*2.-1.); vec3 f=vec3(vF.x,0,vF.y), sd=vec3(-vF.y,0,vF.x); vec3 N=normalize(vR*(f*m.x+vec3(0,1,0)*m.y+sd*m.z)); vec3 c=a.rgb*uTint*mix(vec3(.80,.90,.78),vec3(1.16,1.05,.92),vM.z); c=sear(c,vM.z,.62); c=mix(c,vec3(.035,.024,.016),smoothstep(0.,.13,bn)*.93); float hot=smoothstep(.0,.02,bn)*(1.-smoothstep(.45,.8,bn)); 
  float e=hot*step(.90,fract(ch*7.+cam.w*.55)); if(e>0.){ put(vec3(1.,.30,.05),e*.55,N,1.,3.); return; } put(c,vM.x,N,.58,1.);
}`;
// leaf cards carry their own little frame, so they need one more value than rocks do
S.leafV = S.standV.replace('flat out mat3 vR;', 'flat out mat3 vR; out vec4 vF;').replace('gl_Position=', 'vF=aX; gl_Position=');
S.woodF = S.head + S.gout + S.fadeF + S.bump + `
in vec3 vW,vN; in vec2 vU; in vec4 vM; in float vDist; flat in mat3 vR; uniform sampler2D tA,tN; uniform vec3 uTint; uniform vec2 uSurf; // moss on top, 0
void main(){
  float fz=frameNoise(); lodFade(vDist,fz); near(fz,vW,vec2(1.,2.4)); vec4 a=texture(tA,vU), n=texture(tN,vU); vec3 N=normalize(vN); if(!gl_FrontFacing) N=-N; N=tilt(N,vW,vU,vec3(n.r*2.-1.,(n.g*2.-1.),1.)); vec3 c=a.rgb*uTint*mix(.82,1.15,vM.z); float bn=vM.y, r=n.b; if(uSurf.y>0.){ float k=texture(tA,vU*vec2(.37,.11)).g, j=texture(tA,vU*vec2(1.3,.35)+.4).g; c*=mix(.55,1.5,smoothstep(.10,.24,k*.55+j*.45)); }   // long streaks on the old tree
 
  float ms=uSurf.x*smoothstep(.35,.9,N.y)*smoothstep(.25,.6,a.g*2.2); c=mix(c,vec3(.075,.105,.025)*(.5+a.g*2.),ms*.75); r=mix(r,.95,ms); c=mix(c,vec3(.020,.018,.017),smoothstep(.02,.4,bn)*.94); float ck=smoothstep(.02,.1,bn)*(1.-smoothstep(.55,1.,bn))*smoothstep(.62,.30,dot(a.rgb,vec3(1.)))*step(.45,hash1(floor(vU*60.)+floor(cam.w*1.3))); if(ck>.5){ put(vec3(1.,.22,.03),.35,N,1.,3.); return; }
  put(c,vM.x,N,r,0.);
}`;
S.fernF = S.head + S.gout + S.fadeF + S.bump + `
in vec3 vW,vN; in vec2 vU; in vec4 vM; in float vDist; flat in mat3 vR; uniform sampler2D tA,tN; uniform vec3 uTint;
void main(){ float fz=frameNoise(); lodFade(vDist,fz); near(fz,vW,vec2(.8,1.9)); vec4 a=texture(tA,vU); if(a.a<.42) discard; vec3 n=texture(tN,vU).rgb*2.-1.; vec3 N=normalize(vN); if(!gl_FrontFacing) N=-N; N=tilt(N,vW,vU,vec3(n.xy,1.)); if(N.y<0.) N.y*=-.6; N=normalize(N+vec3(0,.35,0)); vec3 c=a.rgb*uTint*mix(vec3(.82,.92,.74),vec3(1.18,1.04,.86),vM.z); c=sear(c,vM.z,.92); put(mix(c,vec3(.02),smoothstep(0.,.3,vM.y)),vM.x,N,.52,1.); }`;
// ------------------------------------------------------------------ great rocks: no picture of their own, but the same rock laid on from three sides
S.cragF = S.head + S.gout + S.fadeF + S.beds + `
in vec3 vW,vN; in vec2 vU; in vec4 vM; in float vDist; flat in mat3 vR; uniform sampler2D tNoise; uniform sampler2DArray tGA,tGN;
void main(){ float nz=frameNoise(); lodFade(vDist,nz); near(nz,vW,vec2(1.,2.6)); vec3 n=normalize(vN); if(!gl_FrontFacing) n=-n; float d=distance(cam.xyz,vW); vec3 b=pow(abs(n),vec3(7.)); b/=b.x+b.y+b.z; float k=fract(nz*7.77+.31); int s=k<b.x?0:k<b.x+b.y?1:2; float L=s==1?0.:6.;
  vec3 q=vec3(vW.x,-vW.y,vW.z), X=dFdx(q), Y=dFdy(q); vec2 u=s==0?q.zy:s==1?q.xz:q.xy, gx=s==0?X.zy:s==1?X.xz:X.xy, gy=s==0?Y.zy:s==1?Y.xz:Y.xy; float s1=.19, s2=.043, f=smoothstep(12.,90.,d)*.62+.18;
  vec3 a1=textureGrad(tGA,vec3(u*s1,L),gx*s1,gy*s1).rgb, a2=textureGrad(tGA,vec3(u*s2+.31,L),gx*s2,gy*s2).rgb; vec2 m=(textureGrad(tGN,vec3(u*s1,L),gx*s1,gy*s1).rg*2.-1.)*(1.-f*.6)+(textureGrad(tGN,vec3(u*s2+.31,L),gx*s2,gy*s2).rg*2.-1.)*(.35+f);
  vec3 a=mix(a1,a2,f)*1.18; a=mix(vec3(dot(a,vec3(.3,.55,.15))),a,.72); vec4 r1=texture(tNoise,vW.xz*.013+vW.y*.009), r2=texture(tNoise,vec2(vW.x+vW.z*.7,vW.y*.07)*.063); vec3 w=vW+vec3(0,(r1.r-.5)*5.,0); a*=beds(tNoise,w);
  float wall=1.-smoothstep(.35,.75,abs(n.y)); a*=1.-.46*smoothstep(.50,.72,r2.r)*wall; n=normalize(n+(s==0?vec3(0,m.y,m.x):s==1?vec3(m.x,0,-m.y):vec3(m.x,m.y,0))*1.15);
  float top=smoothstep(.52,.80,n.y+(r1.g-.5)*.7); vec3 soil=mix(vec3(.105,.098,.040),vec3(.21,.165,.10),r1.b)*(.7+.6*a1.g*2.); a=mix(a,sear(soil,r1.b,.7),top*.72); put(a,vM.x*vM.x*.35+vM.x*.65,n,mix(.84,.95,top),0.); }`;
// shadow versions: depth only
S.leafD = S.head + `in vec2 vU; uniform sampler2D tA; void main(){ if(texture(tA,vU).a<.40) discard; }`;
S.solidD = `precision mediump float; void main(){}`;
// ------------------------------------------------------------------ ground cover drawn as four crossed pictures
S.cardV = S.head + S.land + `
layout(location=0) in vec4 iC; uniform mat4 uVP; uniform vec4 uSz[3]; uniform vec4 uNear; uniform float uBig; out vec3 vW; out vec2 vU; out vec4 vM; flat out vec2 vT;
void main(){ int id=gl_VertexID, q=id/6, c=id-q*6; vec2 e=vec2(c==1||c==2||c==4?1.:0.,c==2||c==4||c==5?1.:0.); float k=floor(iC.w), s=(iC.w-k)*2.; vec4 sz=uSz[int(k)/2]; vec2 rh=int(k)%2==0?sz.xy:sz.zw; float d=distance(iC.xy,cam.xz); s*=uBig*(1.-smoothstep(uNear.z,uNear.w,d+hash1(iC.xy)*8.*uBig)); vec3 p; float cell=k*4.+float(q);
  if(q==0){ p=vec3((e.x*2.-1.)*rh.x,rh.y*.52,(e.y*2.-1.)*rh.x); } else { float a=float(q-1)*PI/3.; p=vec3(cos(a)*(e.x*2.-1.)*rh.x,(1.-e.y)*rh.y,sin(a)*(e.x*2.-1.)*rh.x); }
  float cy=cos(iC.z),sy=sin(iC.z); p*=s; float up=p.y; p=vec3(cy*p.x+sy*p.z,p.y,-sy*p.x+cy*p.z); float g=.35+.65*(.5+.5*sin(dot(iC.xy,wind.xy)*.22-cam.w*1.6+sin(iC.x*.13)*2.)); p.xz+=wind.xy*(up*up*.10*g*wind.z+up*.03*sin(cam.w*3.+iC.x*4.+iC.y*7.)*wind.z);
  vW=vec3(iC.x,nearH(iC.xy)-.02,iC.y)+p; vU=(vec2(mod(cell,8.),floor(cell/8.))+(e*250.+3.)/256.)*vec2(.125,.25); vM=vec4(clamp(.30+.9*up/max(rh.y*s,.05),0.,1.),d,hash1(iC.yx),float(q)); vT=vec2(cy,sy); gl_Position=uVP*vec4(vW,s<.02?0./0.:1.); }`.replace('s<.02?0./0.:1.', '1.');
S.cardF = S.head + S.gout + `
in vec3 vW; in vec2 vU; in vec4 vM; flat in vec2 vT; uniform sampler2D tA,tN,tAux; uniform vec4 uNear; uniform vec3 uTint;
void main(){ float nz=frameNoise(); if(nz>=smoothstep(uNear.x,uNear.y,vM.y)) discard; vec4 a=texture(tA,vU); vec2 s=vec2(2048,1024), dx=dFdx(vU*s), dy=dFdy(vU*s); float l=max(0.,.5*log2(max(dot(dx,dx),dot(dy,dy)))); vec3 V=normalize(cam.xyz-vW); float al=a.a*(1.+l*.32)*(vM.w<.5?smoothstep(.06,.34,V.y):smoothstep(.98,.55,V.y)); if(al<mix(.42,.12+.76*nz,clamp(l*.35+.3,0.,1.))) discard;
  vec3 m=octD(texture(tN,vU).rg*2.-1.); vec3 N=normalize(vec3(vT.x*m.x+vT.y*m.z,m.y,-vT.y*m.x+vT.x*m.z)+vec3(0,.35,0)); vec4 x=texture(tAux,(vW.xz+768.)/1536.); vec3 c=a.rgb*uTint*mix(vec3(.80,.92,.72),vec3(1.20,1.04,.84),vM.z); c=sear(c,vM.z,.92); c=mix(c,vec3(.022,.018,.015),clamp(x.g*1.3,0.,.96)); if(x.b>.55+.3*vM.z||x.g>.72+.2*vM.z) discard; put(c,vM.x,N,.6,1.); }`;
// ------------------------------------------------------------------ distant trees: one picture each, from eight sides
S.farV = S.head + `
layout(location=4) in vec4 iA; layout(location=5) in vec4 iB; uniform mat4 uVP; uniform float uSize[8]; uniform vec4 uFade; out vec3 vW; out vec2 vU,vU2; out vec4 vM; flat out float vYaw;
void main(){ int c=gl_VertexID; vec2 e=vec2(c==1||c==2||c==4?1.:0.,c==2||c==4||c==5?1.:0.); float pk=iB.w, md=floor(pk/4096.); pk-=md*4096.; float bn=floor(pk/16.), tint=(pk-bn*16.)/15.; bn/=255.; float sz=uSize[int(md)]*iA.w; vec3 d=cam.xyz-iA.xyz; vec2 f=normalize(d.xz); vec3 r=vec3(f.y,0,-f.x), up=vec3(0,1,0); if(iB.y>.7){ vec3 t=vec3(sin(iB.z),0,cos(iB.z)); up=normalize(t*sin(iB.y)+vec3(0,cos(iB.y),0)); r=normalize(cross(up,normalize(d))); }
  float a=atan(f.x,f.y)-iB.x, v=a/(PI*.25); float v0=floor(v), k=v-v0; vW=iA.xyz+r*((e.x-.5)*sz)+up*(e.y*sz); vec2 u=vec2((e.x*250.+3.)/256.,((1.-e.y)*250.+3.)/256.); vU=(vec2(mod(v0+64.,8.),md)+u)/8.; vU2=(vec2(mod(v0+65.,8.),md)+u)/8.; vM=vec4(k,bn,tint,distance(iA.xz,cam.xz)); vYaw=iB.x; gl_Position=uVP*vec4(vW,1); }`;
S.farF = S.head + S.gout + `
in vec3 vW; in vec2 vU,vU2; in vec4 vM; flat in float vYaw; uniform sampler2D tA,tN; uniform vec4 uFade; uniform vec3 uTint;
void main(){ float nz=frameNoise(); if(nz>=smoothstep(uFade.x,uFade.y,vM.w)) discard; bool b=fract(nz*7.31)<smoothstep(.2,.8,vM.x); vec2 u=b?vU2:vU, gx=dFdx(vU), gy=dFdy(vU); vec4 a=textureGrad(tA,u,gx,gy); vec2 dx=gx*2048., dy=gy*2048.; float l=max(0.,.5*log2(max(dot(dx,dx),dot(dy,dy)))); float al=a.a*(1.+l*.22); float ch=hash1(floor(vU*2048.)); al*=1.-smoothstep(ch*.62+.14,ch*.62+.30,vM.y)*.92; if(al<.15+.7*nz) discard;
  vec3 m=octD(textureGrad(tN,u,gx,gy).rg*2.-1.); float c=cos(vYaw),s=sin(vYaw); vec3 N=vec3(c*m.x+s*m.z,m.y,-s*m.x+c*m.z); vec3 k=a.rgb*uTint*mix(vec3(.78,.88,.78),vec3(1.16,1.05,.9),vM.z); k=sear(k,vM.z,.62); k=mix(k,vec3(.03,.022,.016),smoothstep(0.,.13,vM.y)*.95); if(vM.y>.01&&vM.y<.7&&ch>.93+.06*sin(cam.w*3.+ch*90.)){ put(vec3(1.,.26,.035),.32,N,1.,3.); return; } put(k,1.,N,.7,1.); }`;
// ------------------------------------------------------------------ animals
S.beastV = S.head + `
layout(location=0) in vec4 aP; layout(location=1) in vec4 aN; layout(location=2) in vec2 aU; layout(location=3) in vec4 aJ; layout(location=6) in vec4 aW; layout(location=4) in vec4 iA; layout(location=5) in vec4 iB;
uniform mat4 uVP; uniform vec3 uLo,uHi; uniform sampler2D tB,tBp; out vec3 vW,vQ,vR0,vR1,vR2; out vec2 vU; out vec4 vC,vP; flat out vec4 vT; flat out vec4 vS;
void main(){ vec3 q=mix(uLo,uHi,aP.xyz); int r=int(iA.x); vec4 a=vec4(0),b=vec4(0),c=vec4(0),d=vec4(0),e=vec4(0),f=vec4(0); for(int i=0;i<4;i++){ float w=aW[i]; if(w<=0.) continue; int j=int(aJ[i])*3; a+=w*texelFetch(tB,ivec2(j,r),0); b+=w*texelFetch(tB,ivec2(j+1,r),0); c+=w*texelFetch(tB,ivec2(j+2,r),0);
#ifndef DEPTH
  d+=w*texelFetch(tBp,ivec2(j,r),0); e+=w*texelFetch(tBp,ivec2(j+1,r),0); f+=w*texelFetch(tBp,ivec2(j+2,r),0);
#endif
  } vec4 h=vec4(q,1); vW=vec3(dot(a,h),dot(b,h),dot(c,h)); gl_Position=uVP*vec4(vW,1);
#ifndef DEPTH
  vec3 pv=vec3(dot(d,h),dot(e,h),dot(f,h)); if(distance(pv,vW)>3.) pv=vW; vC=VPc*vec4(vW,1); vP=VPp*vec4(pv,1); vR0=a.xyz; vR1=b.xyz; vR2=c.xyz; vQ=q; vU=aU; vT=iA; vS=iB;
#endif
}`;
S.beastF = S.head + S.gout + `
in vec3 vW,vQ,vR0,vR1,vR2; in vec2 vU; in vec4 vC,vP; flat in vec4 vT,vS; uniform sampler2D tA,tN,tHide,tBump; uniform vec4 uSkin; // hide scale, hide depth, bumps depth, shine
float bh(vec3 p){ p=fract(p*.3183+vec3(.11,.17,.13))*17.; return fract(p.x*p.y*p.z*(p.x+p.y+p.z)); }
float bn(vec3 x){ vec3 i=floor(x),f=fract(x); f=f*f*(3.-2.*f); vec2 o=vec2(0,1); return mix(mix(mix(bh(i),bh(i+o.yxx),f.x),mix(bh(i+o.xyx),bh(i+o.yyx),f.x),f.y),mix(mix(bh(i+o.xxy),bh(i+o.yxy),f.x),mix(bh(i+o.xyy),bh(i+o.yyy),f.x),f.y),f.z); }
void main(){ vec4 a=texture(tA,vU), n=texture(tN,vU); vec3 m=normalize(n.rgb*2.-1.); float d=distance(vW,cam.xyz), k=(1.-smoothstep(9.,26.,d))*smoothstep(.34,.55,n.a); vec3 al=a.rgb; { float y=dot(al,vec3(.2126,.7152,.0722)); al*=pow(max(y,.004)/.125,.30)*.86; al=max(mix(vec3(dot(al,vec3(.3,.6,.1))),al,1.22),0.); } float ro=n.a, ao=.22+.78*a.a;
  if(k>.01){ vec3 w=pow(abs(m),vec3(5.)); w/=w.x+w.y+w.z; vec3 g=vec3(0); float h=0.; float s=uSkin.x; vec3 hx=texture(tHide,vQ.zy*s).rgb, hy=texture(tHide,vQ.xz*s).rgb, hz=texture(tHide,vQ.xy*s).rgb; vec2 X=(hx.rg*2.-1.)*w.x,Y=(hy.rg*2.-1.)*w.y,Z=(hz.rg*2.-1.)*w.z; g=vec3(Y.x+Z.x,-X.y-Z.y,X.x-Y.y)*vec3(1,1,1); h=dot(vec3(hx.b,hy.b,hz.b),w); vec3 g2=vec3(0);
    if(uSkin.z>0.){ float s2=s*2.6; vec3 bx=texture(tBump,vQ.zy*s2).rgb, by=texture(tBump,vQ.xz*s2).rgb, bz=texture(tBump,vQ.xy*s2).rgb; X=(bx.rg*2.-1.)*w.x; Y=(by.rg*2.-1.)*w.y; Z=(bz.rg*2.-1.)*w.z; g2=vec3(Y.x+Z.x,-X.y-Z.y,X.x-Y.y); h=mix(h,dot(vec3(bx.b,by.b,bz.b),w),.4); }
    m=normalize(m-(g*uSkin.y+g2*uSkin.z)*k); al*=mix(1.,.62+.62*h,k*.8); ao*=mix(1.,.72+.34*h,k*.7); ro=mix(ro,ro+(.5-h)*.22,k); }
  vec3 N=normalize(vec3(dot(vR0,m),dot(vR1,m),dot(vR2,m))); al*=(1.+vT.y)*vec3(1.+vT.z,1.,1.-vT.z); al=max(mix(vec3(dot(al,vec3(.3,.6,.1))),al,1.+vT.w),0.); o2=(vC.xy/vC.w-vP.xy/vP.w)*.5; float b=vS.x; vec2 mv=o2;
  // burnt: singed first on the sides that face the sky, then charred, with embers creeping along the edge of the char
  if(b>.002){ vec3 p=vQ*1.5; float q=bn(p)*.52+bn(p*3.3)*.30+bn(p*10.)*.18-.10*m.y, x=b*1.32-q-.06, s=smoothstep(-.30,.04,x), c=smoothstep(0.,.14,x), f=bn(p*22.); al=mix(al,dot(al,vec3(.4,.5,.1))*vec3(.62,.44,.30),s*.8); al=mix(al,vec3(.013,.011,.010)+vec3(.075,.070,.066)*smoothstep(.45,.95,bn(p*5.+7.))*smoothstep(.35,.7,f),c); ro=mix(ro,.95,c); ao*=mix(1.,.6+.5*f,c);
    float e=smoothstep(.006,.02,x)*(1.-smoothstep(.022,.045+.05*f,x))+.7*smoothstep(.06,.12,x)*(1.-smoothstep(.2,.45,x))*step(.86,f); e*=(.35+.65*bn(p*13.+vec3(0.,cam.w*.7,0.)))*smoothstep(.42,.62,bn(p*1.6+vec3(3.,cam.w*.07,0.)))*smoothstep(.30,.62,bn(p*38.)); if(e*(1.-smoothstep(.9,1.,b))>.36){ put(vec3(1.,.17+.16*f,.022),.035+.13*(e-.36),N,1.,3.); o2=mv; return; } }
  put(al,ao,N,clamp(ro*mix(uSkin.w,1.,smoothstep(0.,.5,b)),.22,1.),0.); o2=mv; }`;
// ------------------------------------------------------------------ you: painted metal, cloth and glowing parts
S.heroV = S.beastV.replace('out vec2 vU;', 'out vec2 vU; out vec3 vN;').replace('vU=aU;', 'vU=aU; vN=vec3(dot(a.xyz,aN.xyz),dot(b.xyz,aN.xyz),dot(c.xyz,aN.xyz));');
S.heroF = S.head + S.gout + S.bump + `
in vec3 vW,vN; in vec2 vU; in vec4 vC,vP; uniform sampler2D tA,tN,tM; uniform vec4 uSuit; // lift, colour strength, roughness, 0
void main(){ vec3 a=texture(tA,vU).rgb, n=texture(tN,vU).rgb, m=texture(tM,vU).rgb; vec3 N=normalize(vN); if(!gl_FrontFacing) N=-N; vec2 t=n.rg*2.-1.; N=tilt(N,vW,vU,vec3(t,sqrt(max(1.-dot(t,t),.05)))); a*=uSuit.x; a=max(mix(vec3(dot(a,vec3(.3,.6,.1))),a,uSuit.y),0.);
  if(m.b>.25) put(a/max(max(a.r,a.g),max(a.b,.05)),clamp(m.b*.16,.03,1.),N,.3,3.); else put(a,.15+.85*n.b,N,clamp(m.r*uSuit.z,.16,1.),m.g>.5?2.:0.); o2=(vC.xy/vC.w-vP.xy/vP.w)*.5; }`;
// ------------------------------------------------------------------ eyes: a wet ball with a slit or round pupil and a lid
S.eyeV = S.head + `
layout(location=4) in vec4 iA; layout(location=5) in vec4 iB; layout(location=6) in vec4 iC; layout(location=0) in vec3 aP; uniform mat4 uVP; out vec3 vL,vW; flat out vec4 vI; flat out vec4 vQ;
vec3 qr(vec4 q,vec3 v){ return v+2.*cross(q.xyz,cross(q.xyz,v)+q.w*v); }
void main(){ vL=aP; vQ=iB; vW=iA.xyz+qr(iB,aP)*iA.w; vI=iC; gl_Position=uVP*vec4(vW,1); }`;
S.eyeF = S.head + S.gout + `
in vec3 vL,vW; flat in vec4 vI,vQ; vec3 qr(vec4 q,vec3 v){ return v+2.*cross(q.xyz,cross(q.xyz,v)+q.w*v); }
void main(){ vec3 l=normalize(vL); float r=length(l.xy), a=atan(l.y,l.x); vec3 c=vI.rgb*vI.rgb*(.55+.75*hash1(floor(vec2(a*14.,r*9.)))); c*=mix(.35,1.15,smoothstep(.15,.5,r)); float slit=length(l.xy*vec2(2.1,1.)); if(l.z>0.){ c=mix(c,vec3(.004),smoothstep(.30,.25,slit)); c=mix(c,c*.18,smoothstep(.50,.62,r)); } else c=vec3(.05,.03,.02); c=mix(c,vec3(.10,.07,.05),smoothstep(.62,.72,r));
  float lid=mix(.62,-1.05,vI.w); float ro=.06; if(l.y>lid+.18*l.x*l.x||l.y<-.66){ c=vec3(.085,.062,.045); ro=.6; } put(c,.8,normalize(qr(vQ,l)),ro,0.); }`;
// ------------------------------------------------------------------ things people brought
S.propV = S.head + `
layout(location=0) in vec4 aP; layout(location=1) in vec4 aN; layout(location=2) in vec4 aC; layout(location=3) in vec4 aX; uniform mat4 uVP,uM; uniform vec3 uLo,uHi; out vec3 vW,vN,vQ,vO; out vec4 vC,vX; out vec2 vU; out float vA;
void main(){ vQ=mix(uLo,uHi,aP.xyz); vO=aN.xyz; vec4 w=uM*vec4(vQ,1); vW=w.xyz; vN=mat3(uM)*aN.xyz; vC=aC; vX=aX; vU=aC.xy*(65535./4096.); vA=aP.w; gl_Position=uVP*w; }`;
S.propF = S.head + S.gout + S.bump + `
in vec3 vW,vN,vQ,vO; in vec4 vC,vX; in vec2 vU; in float vA; uniform sampler2D tNoise,tA,tN; uniform sampler2DArray tKit; uniform vec4 uGlow; uniform vec3 uTint;
void main(){ vec3 N=normalize(vN); if(!gl_FrontFacing) N=-N;
#ifdef TEXTURED
  vec4 a=texture(tA,vU), n=texture(tN,vU); N=tilt(N,vW,vU,vec3(n.rg*2.-1.,1.)); put(a.rgb*uTint,vA,N,n.b,0.);
#else
  vec3 c=pow(vC.rgb,vec3(2.2)); float g=texture(tNoise,vW.xz*.7+vW.y*.9).r, g2=texture(tNoise,vW.zy*2.3+vW.x).g; if(vX.y>.5){ float cy=vC.b>vC.r?1.:0.; vec3 e=cy>.5?uGlow.rgb*uGlow.w:vec3(1.,.55,.18)*.6; put(clamp(e,0.,1.),clamp(max(max(e.r,e.g),e.b)*.5,.02,1.),N,.3,3.); return; }
  int kd=int(vX.z*255./32.+.5); if(kd==7){ if(frameNoise()>vC.a*(.55+.9*g2)) discard; put(c*(.75+.5*g2),vA,N,.94,0.); return; }
  float grain=0.; if(kd>0){ vec3 an=abs(vO); vec2 w=(an.x>an.y&&an.x>an.z?vQ.zy:an.y>an.z?vQ.xz:vQ.xy)*(kd==2?2.6:kd==5?1.1:kd==6?1.7:1.3); vec3 t=texture(tKit,vec3(w,float(kd-1))).rgb; grain=t.b*2.-1.; c*=1.+grain*(kd==1?.55:kd==2?.35:kd==6?1.1:.8); N=tilt(N,vW,w,vec3((t.rg*2.-1.)*(kd==2?.6:1.),1.)); }
  float dirt=smoothstep(.45,.8,g*.7+g2*.35+(1.-vA)*.35); c=mix(c,vec3(.13,.095,.06),dirt*.55); float r=mix(vC.a,.92,dirt*.7)+(g2-.5)*.14-grain*.10; put(c*mix(.85,1.1,g2),vA,N,r,vX.x>.5&&dirt<.6?2.:kd==2?1.:0.);   // cloth lets the sun through, like a leaf
#endif
}`;
// ------------------------------------------------------------------ thrown rocks
S.chunkV = S.head + `
layout(location=0) in vec4 aP; layout(location=1) in vec4 aN; layout(location=2) in vec2 aU; layout(location=4) in vec4 iA; layout(location=5) in vec4 iB; uniform mat4 uVP; uniform vec3 uLo,uHi; out vec3 vW,vN; out vec2 vU; flat out float vH;
vec3 qr(vec4 q,vec3 v){ return v+2.*cross(q.xyz,cross(q.xyz,v)+q.w*v); }
void main(){ vec4 q=iB; vH=0.; if(q.w>2.){ q.w-=4.; vH=1.; } vec3 c=(uLo+uHi)*.5, p=(mix(uLo,uHi,aP.xyz)-c)/length(uHi-uLo)*2.; vW=iA.xyz+qr(q,p)*iA.w; vN=qr(q,aN.xyz); vU=aU*(65535./4096.); gl_Position=uVP*vec4(vW,1); }`;
S.chunkF = S.head + S.gout + S.bump + `in vec3 vW,vN; in vec2 vU; flat in float vH; uniform sampler2D tA,tN; void main(){ vec3 a=texture(tA,vU).rgb; vec4 n=texture(tN,vU); vec3 N=tilt(normalize(vN),vW,vU,vec3(n.rg*2.-1.,1.)); if(vH>.5&&dot(a,vec3(1.))<.62){ put(vec3(1.,.20,.03),.6,N,1.,3.); return; } put(a*vec3(.62,.52,.42),1.,N,n.b,0.); }`;
})();
