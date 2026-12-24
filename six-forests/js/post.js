// Screen passes: occlusion, water, volumetric light, depth of field, bloom, exposure and film response.
import {COMMON,NIGHT} from './glsl.js';
const H='varying vec2 vUv;\n';
const REL=/*glsl*/`uniform mat4 uInv,uVP;uniform sampler2D tD;uniform vec2 uPx;
vec3 rel(vec2 u,float z){vec4 q=uInv*vec4(vec3(u,z)*2.-1.,1.);return q.xyz/q.w;}`;
export const AO_F='precision highp float;'+H+REL+/*glsl*/`uniform float uP;uniform vec3 uFw;
float ign(vec2 p){return fract(52.9829189*fract(dot(p,vec2(.06711056,.00583715))));}
void main(){float z=texture(tD,vUv).r;if(z>=1.){gl_FragColor=vec4(1.,9e3,0.,1.);return;}vec3 p=rel(vUv,z);float d=length(p);
  vec3 a=rel(vUv+vec2(uPx.x,0.),texture(tD,vUv+vec2(uPx.x,0.)).r)-p,a2=p-rel(vUv-vec2(uPx.x,0.),texture(tD,vUv-vec2(uPx.x,0.)).r);float sx=length(a-a2)/(length(a)+length(a2)+1e-4);if(dot(a2,a2)<dot(a,a))a=a2;
  vec3 b=rel(vUv+vec2(0.,uPx.y),texture(tD,vUv+vec2(0.,uPx.y)).r)-p,b2=p-rel(vUv-vec2(0.,uPx.y),texture(tD,vUv-vec2(0.,uPx.y)).r);float sy=length(b-b2)/(length(b)+length(b2)+1e-4);if(dot(b2,b2)<dot(b,b))b=b2;
  vec3 n=normalize(cross(a,b));float R=clamp(d*.05,.35,1.6),rs=min(uP*R/max(dot(p,uFw),.1),.16);float o=0.,an=ign(gl_FragCoord.xy)*6.283;
  for(int i=0;i<10;i++){float f=(float(i)+.5)/10.;float t=an+float(i)*2.4;vec2 u=vUv+vec2(cos(t)*uPx.x/uPx.y,sin(t))*rs*sqrt(f);vec3 v=rel(u,texture(tD,u).r)-p;float vv=dot(v,v);o+=max(dot(v,n)-.012*d*.3-.02,0.)/(vv+.04)*smoothstep(R*R*2.5,0.,vv)*R;}
  float leafy=smoothstep(.25,.75,max(sx,sy)); // foliage carries its own shading; here it would only be noise
  gl_FragColor=vec4(mix(clamp(1.-o*.26,0.,1.),1.,leafy*.85),d,0.,1.);}`;
export const AOB_F='precision highp float;'+H+/*glsl*/`uniform sampler2D tA;uniform vec2 uPx;void main(){vec2 c=texture(tA,vUv).rg;float s=0.,w=0.;for(int y=-2;y<=1;y++)for(int x=-2;x<=1;x++){vec2 q=texture(tA,vUv+(vec2(x,y)+.5)*uPx).rg;float k=exp(-abs(q.g-c.g)*6./(1.+c.g*.12));s+=q.r*k;w+=k;}gl_FragColor=vec4(s/max(w,1e-4),c.g,0.,1.);}`;

export const WATER_F=COMMON+NIGHT+H+REL+/*glsl*/`uniform sampler2D tS,tA;uniform float uAOk;uniform vec4 uFog;uniform vec3 uFogA;
float wv(vec2 p){float a=texture(uNoise,vec3(p*.045+uTime*.007,uTime*.03)).r,b=texture(uNoise,vec3(p*.17-uTime*.012,uTime*.06+.3)).r;return a*1.2+b*.42;}
// what still water at W reflects along r: the picture already on screen if the ray meets it, otherwise sky between the trees
vec3 mirror(vec3 W,vec3 r,float tw){float tr=0.;vec2 h=normalize(r.xz+1e-5);float sl=r.y/max(length(r.xz),.01),j=ign(gl_FragCoord.yx);
  vec4 qi=uVP*vec4(r,0.);vec2 si=qi.xy/max(qi.w,1e-4)*.5+.5;float oi=max(-si.x,si.x-1.);if(oi>0.)si.x=si.x<0.?-si.x:2.-si.x;
  bool on=qi.w>0.&&oi<.45&&si.y>0.&&si.y<1.;float zi=on?texture(tD,si).r:1.; // what the camera itself sees in that direction
  if(!on||zi<1.)for(int i=0;i<8;i++){float q=6.*pow(1.7,float(i))*(.97+.06*j);vec2 b=bUV(W.xz+h*q);float top=max(hAt(W.xz+h*q),0.)+11.+38.*texture(uBA,b).r;tr=max(tr,smoothstep(.03,.25,texture(uBB,b).b)*smoothstep(1.15,.75,(W.y+sl*q)/top));}
  if(on&&zi<1.)tr=max(tr,.97*smoothstep(.45,.3,oi));
  vec3 air=uFogA+uSun*.07*(1.-.8*uCover);float fd=uFog.x+uFog.z*.35; // the reflected ray crosses the same fog
  vec3 sk=skyRefl(r);if(uDark>.03&&tr<.98)sk+=nightSky(r,1.7)*cloudAt(r).a;
  vec3 rc=mix(air,mix(sk,(uAmb[3]+(uAmb[0]+uAmb[1]+uAmb[4]+uAmb[5])*.03)*vec3(.6,.72,.45),tr*.92),exp(-fd*min(mix(uFog.y/max(r.y,.04),45.,tr),1500.)));
  if(on&&zi<1.){float ds=length(rel(si,zi));rc=mix(rc,mix(air,texture(tS,si).rgb,exp(-fd*ds)),smoothstep(.9,2.2,ds/max(tw,2.))*smoothstep(.45,.2,oi)*.95);} // far scenery looks the same from the water as from here
  float st=.35+tw*.02,t=st*ign(gl_FragCoord.xy+3.)+.05;
  for(int i=0;i<34;i++){vec3 p=W-uCam+r*t;vec4 q=uVP*vec4(p,1.);if(q.w<=0.)break;vec2 s=q.xy/q.w*.5+.5;float ov=max(-s.x,s.x-1.);if(ov>.45||s.y<0.||s.y>1.)break;if(ov>0.)s.x=s.x<0.?-s.x:2.-s.x; // just past the edge of the picture, the wood goes on much as it was
    float zs=texture(tD,s).r;
    if(zs<1.){float ds=length(rel(s,zs)),dp=length(p);if(ds<dp&&dp-ds<st*2.6+.6){float ta=max(t-st,0.),tb=t; // step back and forth to settle on the surface itself
      for(int k=0;k<4;k++){float tm=(ta+tb)*.5;vec3 p2=W-uCam+r*tm;vec4 q2=uVP*vec4(p2,1.);vec2 s2=q2.xy/q2.w*.5+.5;if(s2.x<0.)s2.x=-s2.x;else if(s2.x>1.)s2.x=2.-s2.x;float z3=texture(tD,s2).r;if(z3<1.&&length(rel(s2,z3))<length(p2)){tb=tm;s=s2;}else ta=tm;}
      return mix(rc,mix(air,texture(tS,s).rgb,exp(-fd*t)),smoothstep(.45,.2,ov)*smoothstep(0.,.05,s.y)*smoothstep(1.,.91,s.y));}}t+=st;st*=1.13;}
  return rc;}
void main(){
  float z=texture(tD,vUv).r;vec3 R=rel(vUv,z);float dist=z>=1.?9000.:length(R);vec3 d=normalize(R);vec4 ts=texture(tS,vUv);vec3 col=ts.rgb;float pud=sat(ts.a-1.),beat=0.;
  if(z<1.){vec2 a=texture(tA,vUv).rg;col*=mix(1.,a.r,uAOk*smoothstep(44.,12.,dist)*(1.-pud));}
  if(pud>.02&&z<1.&&dist<110.){ // puddles: the ground shader marks them in the alpha channel
    vec3 W=uCam+R,rg=uRain>.02&&dist<45.?rings(W.xz,uRain)*smoothstep(45.,18.,dist):vec3(0.);float n0=texture(uNoise,vec3(W.xz*.9+uTime*.05,uTime*.11)).r,n1=texture(uNoise,vec3(W.xz*.9+.37-uTime*.05,uTime*.09)).r;
    vec2 g=rg.xy*.6+(vec2(n0,n1)-.5)*(.03+.14*uWind.z*gust(W.xz))+(vec2(ign(gl_FragCoord.xy),ign(gl_FragCoord.yx+9.))-.5)*uRain*.05*smoothstep(28.,45.,dist);
    vec3 N=normalize(vec3(-g.x,1.,-g.y)),r=reflect(d,N);r.y=abs(r.y)+.002;float F=.02+.98*pow(1.-max(dot(-d,N),.02),5.);col=mix(col,mirror(W,normalize(r),dist),F*pud)+rg.z*pud*uAmb[2]*.6;beat=pud*step(dist,30.);}
  float tw=d.y<-1e-4?-uCam.y/d.y:1e9;vec3 W=uCam+d*tw;
  if(tw<dist&&max(abs(W.x),abs(W.z))<640.){
    vec4 bB=texture(uBB,bUV(W.xz));float sw=bB.r;
    float e=.12+tw*.006,h0=wv(W.xz);float amp=(.035+.16*uWind.z)*(1.-.75*sw)*(gust(W.xz)*.9+.35)*(1.-.86*uNight*smoothstep(.62,.32,uWind.z)); // the air falls still after dark, and the lake becomes a mirror
    vec2 g=vec2(wv(W.xz+vec2(e,0.))-h0,wv(W.xz+vec2(0.,e))-h0)/e*amp;g*=1./(1.+tw*.006);
    float fleck=0.;if(uRain>.02){if(tw<80.){vec3 rg=rings(W.xz,uRain)*smoothstep(80.,25.,tw);g+=rg.xy*.95;fleck=rg.z;}g+=(vec2(ign(gl_FragCoord.xy),ign(gl_FragCoord.yx+9.))-.5)*uRain*uRain*.22*smoothstep(38.,70.,tw)/(1.+tw*.012);} // beaten water loses its mirror
    vec3 N=normalize(vec3(-g.x,1.,-g.y));float nv=max(dot(-d,N),.001),F=.02+.98*pow(1.-nv,5.);
    vec2 off=g*.35/(1.+tw*.04);vec2 u=vUv+off;float z2=texture(tD,u).r;float d2=length(rel(u,z2));if(d2<tw){u=vUv;d2=dist;}
    float path=max(d2-tw,0.);vec3 sg=mix(vec3(.42,.13,.10),vec3(.75,.42,.62),sw)*.95;vec3 T=exp(-sg*path*1.15);
    float vis=cloudSh(W)*terrSh(W)*cascade(W+vec3(0.,.05,0.),.0014,.002,ign(gl_FragCoord.xy)*6.28);
    vec3 body=mix(mix(vec3(.010,.030,.029),vec3(.020,.028,.029),uCover*uCover),vec3(.030,.034,.012),sw)*(uAmb[2]*2.+uSun*max(uL.y,0.)*vis*.5+uFlash*.5);
    vec3 refr=texture(tS,u).rgb*T+body*(1.-T);
    vec3 r=reflect(d,N);r.y=abs(r.y)+.002;vec3 rc=mirror(W,normalize(r),tw);
    vec3 V=-d,HH=normalize(V+uL);float nh=max(dot(N,HH),0.),al=.02+.05*uWind.z+tw*.00012;float sp=ggx(nh,al)*.25*(.02+.98*pow(1.-max(dot(V,HH),0.),5.))/max(nv*max(uL.y,.05),.05)*max(uL.y,0.);
    vec3 wc=mix(refr,rc,F)+uSun*vis*min(sp,60.)+fleck*uAmb[2]*.7+uAmb[2]*uRain*uRain*.05*smoothstep(10.,80.,tw)*(.5+gust(W.xz));
    if(uLampOn>.01)for(int i=0;i<4;i++){vec3 l=uLamp[i].xyz-W;float q=length(l);vec3 hh=normalize(V+l/q);wc+=vec3(1.,.5,.2)*uLampOn*uLamp[i].w*ggx(max(dot(N,hh),0.),.09)*.02/(1.+q*.3)*smoothstep(26.,10.,q);}
    float dep=path*abs(d.y);float foam=smoothstep(.10,.0,dep)*smoothstep(60.,15.,tw)*smoothstep(.45,.6,texture(uNoise,vec3(W.xz*.6,uTime*.05)).g)*.22*(1.-sw)*smoothstep(.15,.75,uWind.z);wc+=foam*(uAmb[2]+uSun*vis*.15);
    col=mix(col,wc,smoothstep(0.,.05,dep+.012));dist=tw;beat=step(tw,45.);}
  gl_FragColor=vec4(min(col,vec3(600.)),beat*uRain>.03?-dist:dist);}`; // a negative distance marks water struck by rain, so the anti-aliasing pass keeps its rings sharp

const FOG=/*glsl*/`uniform vec4 uFog;uniform sampler2D tC;uniform vec3 uFogA;
float hgp(float c,float g){return (1.-g*g)/(4.*PI*pow(1.+g*g-2.*g*c,1.5));}
float phase(float c){return mix(hgp(c,.71),hgp(c,-.15),.42);}`;
export const VOL_F=COMMON+H+REL+FOG+/*glsl*/`uniform float uMax,uBlow;
float cano;float dns(vec3 P){vec4 A=textureLod(uBA,bUV(P.xz),0.),B=textureLod(uBB,bUV(P.xz),0.);float y=max(P.y,0.);cano=B.b*(1.-A.b*.3);
  float n=textureLod(uNoise,vec3(P.xz*.012-uGust.xz*.012,y*.03+uTime*.006),0.).r;n=smoothstep(.28,.7,n);float g=hAt(P.xz);float ab=max(P.y-max(g,0.),0.);
  float w=.35+B.r*1.3+A.r*1.15+B.a*.8,w0=uFog.x*exp(-y/uFog.y)+uFog.z*w*(.12+1.7*n)*exp(-ab/(5.+7.*A.r))*smoothstep(90.,30.,g)+uHaze*(A.r*.9+.25)*exp(-ab/38.);
  if(uRain>.02){float s=smoothstep(.36,.66,textureLod(uNoise,vec3(P.xz*.010-uGust.xz*.010,.13+P.y*.0005),0.).r);w0+=uRain*uRain*(.0030*s+.0055*exp(-ab*1.5));}
  if(uBlow>.01){float s=max(uSnow,A.a)*uBlow*smoothstep(.3,.75,textureLod(uNoise,vec3(P.xz*.035-uGust.xz*.05,y*.05),0.).r);w0+=s*(.004+.05*exp(-ab*1.3));}
  return w0;}
void main(){vec4 c=texture(tC,vUv);c.a=abs(c.a);vec3 d=normalize(rel(vUv,.5));float D=min(c.a,uMax),j=ign(gl_FragCoord.xy);const int N=STEPS;
  float T=1.;vec3 S=vec3(0.);float ph=phase(dot(d,uL));float pt=0.;
  for(int i=0;i<N;i++){float f=(float(i)+j)/float(N);float t=D*f*f*.85+D*f*.15,nx=(float(i)+1.+j)/float(N);nx=min(nx,1.);float dt=max(D*nx*nx*.85+D*nx*.15-t,0.);vec3 P=uCam+d*t;
    float k=dns(P);float v=cloudSh(P)*terrSh(P);if(uShadowOn>.5&&v>.01){vec3 a=(uM0*vec4(P,1.)).xyz,q=abs(a-.5);if(max(q.x,max(q.y,q.z))<.49)v*=texture(uS0,a);else{a=(uM1*vec4(P,1.)).xyz;q=abs(a-.5);if(max(q.x,max(q.y,q.z))<.49)v*=texture(uS1,a);else v*=.6;}}
    vec3 L=uSun*v*ph+uFogA*(1.-.72*cano*smoothstep(26.,3.,P.y-hAt(P.xz)))+uFlash*vec3(.5,.6,.9)*.35;float e=exp(-k*dt);S+=T*(1.-e)*L;T*=e;}
  if(uLampOn>.01)for(int i=0;i<4;i++){vec3 q=uCam-uLamp[i].xyz;float b=dot(d,q),cc=dot(q,q),s=1./sqrt(max(cc-b*b,.004));float l=s*(atan((min(c.a,60.)+b)*s)-atan(b*s));S+=vec3(1.,.5,.18)*uLampOn*uLamp[i].w*l*(uFog.x*1.3+uFog.z*.6+uHaze+.0012)*.13;}
  gl_FragColor=vec4(S,T);}`;
export const FOG_F=COMMON+H+REL+FOG+/*glsl*/`uniform sampler2D tV;uniform vec2 uHp;uniform float uMax,uBow,uFoc,uAp,uShine;uniform vec3 uS;
void main(){vec4 c=texture(tC,vUv);float dist=abs(c.a);vec3 d=normalize(rel(vUv,.5));
  vec4 v=vec4(0.);float w=0.;vec2 b=vUv/uHp-.5,f=fract(b);b=floor(b);
  for(int y=-1;y<=2;y++)for(int x=-1;x<=2;x++){vec2 u=(b+vec2(x,y)+.5)*uHp;float q=abs(texture(tC,u).a);vec2 o=abs(vec2(x,y)-f);float k=max(0.,2.-o.x)*max(0.,2.-o.y)*(1./(.04+abs(q-dist)/(dist*.08+.3)));v+=texture(tV,u)*k;w+=k;}v/=w;
  vec3 col=c.rgb;float far=max(dist-uMax,0.);
  if(far>0.){float y0=max(uCam.y+d.y*uMax,0.),dy=d.y;float H=uFog.y;float od=abs(dy)<1e-3?far*exp(-y0/H):H*(exp(-y0/H)-exp(-max(y0+dy*far,0.)/H))/dy;od=max(od,0.)*uFog.x;float cv=1.-.7*uCover;
    float Tm=exp(-od);vec3 fc=uSun*phase(dot(d,uL))*.75*cv*smoothstep(-.05,.08,uL.y)+uFogA+uFlash*.12;col=mix(fc,col,Tm);
    if(dist<8000.){vec3 T=exp(-far*vec3(5.8,12.,24.)*1.05e-5);vec3 s=skyLut(normalize(vec3(d.x,max(d.y,.02)+.02,d.z)));s=mix(s,uFogA*1.6,smoothstep(.3,.9,uCover));col=mix(s,col,T);}}
  col=col*v.a+v.rgb;
  if(uBow>.001){float a=degrees(acos(clamp(dot(d,-uS),-1.,1.)));float x=(a-40.4)/2.1;vec3 bx=(x-vec3(.92,.52,.14))*3.6,r=exp(-bx*bx);float y=(53.4-a)/3.2;vec3 by=(y-vec3(.92,.52,.14))*3.4;r+=.34*exp(-by*by);r+=.05*smoothstep(41.,20.,a);
    col+=r*uBow*uSun*.05*smoothstep(25.,220.,dist)*smoothstep(-.12,.03,d.y);}
  float coc=clamp(uAp*(dist-uFoc)/max(dist,.05),-1.,1.);
  gl_FragColor=vec4(min(max(col,0.),vec3(400.)),coc);}`;
// Temporal anti-aliasing: each frame is offset by a fraction of a pixel and merged with the last ones,
// so dithered shadows, fog and leaf edges settle into smooth gradients instead of shimmering.
export const TAA_F='precision highp float;'+H+/*glsl*/`uniform sampler2D tC,tP,tZ;uniform mat4 uInv,uCur,uPrev;uniform vec3 uMove;uniform vec2 uPx;uniform float uReset,uTone,uAge;
vec3 enc(vec3 c){c/=1.+max(c.r,max(c.g,c.b))*uTone;return vec3(dot(c,vec3(.25,.5,.25)),c.r-c.b,dot(c,vec3(-.5,1.,-.5)));}
vec3 dec(vec3 y){float t=y.x-y.z*.5;vec3 c=vec3(t+y.y*.5,y.x+y.z*.5,t-y.y*.5);return max(c,0.)/max(1.-max(c.r,max(c.g,c.b))*uTone,.002);}
vec4 hist(vec2 u){vec2 p=u/uPx,c=floor(p-.5)+.5,f=p-c;vec2 w0=f*(-.5+f*(1.-.5*f)),w1=1.+f*f*(-2.5+1.5*f),w2=f*(.5+f*(2.-1.5*f)),w3=f*f*(-.5+.5*f),w=w1+w2;vec2 a=(c-1.)*uPx,b=(c+w2/w)*uPx,d=(c+2.)*uPx;
  vec4 r=texture(tP,vec2(b.x,a.y))*w.x*w0.y+texture(tP,vec2(a.x,b.y))*w0.x*w.y+texture(tP,b)*w.x*w.y+texture(tP,vec2(d.x,b.y))*w3.x*w.y+texture(tP,vec2(b.x,d.y))*w.x*w3.y;
  return max(r/(w.x*w0.y+w0.x*w.y+w.x*w.y+w3.x*w.y+w.x*w3.y),vec4(0.,0.,0.,-1.));}
void main(){vec4 c=texture(tC,vUv);if(uReset>.5){gl_FragColor=c;return;}
  vec3 m=vec3(0.),s=vec3(0.);float z=1e9;vec2 zo=vec2(0.);for(int y=-1;y<=1;y++)for(int x=-1;x<=1;x++){vec2 o=vec2(x,y)*uPx;vec3 q=enc(texture(tC,vUv+o).rgb);m+=q;s+=q*q;float d=texture(tZ,vUv+o).a;if(abs(d)<z){z=abs(d);zo=o;}}
  m/=9.;s=sqrt(max(s/9.-m*m,0.));vec4 v=uInv*vec4((vUv+zo)*2.-1.,0.,1.);vec3 P=normalize(v.xyz/v.w)*z;vec4 a=uCur*vec4(P,1.),b=uPrev*vec4(P+uMove,1.);vec2 vel=(a.xy/a.w-b.xy/b.w)*.5,u=vUv-vel;
  if(b.w<=0.||u.x<0.||u.y<0.||u.x>1.||u.y>1.){gl_FragColor=c;return;}
  vec4 h=hist(u);vec3 hy=enc(h.rgb),e=s*1.45+1e-6,dl=hy-m;vec3 r=abs(dl/e);float k=max(r.x,max(r.y,r.z));if(k>1.)hy=m+dl/k;
  float sp=length(vel/uPx);float al=texture(tZ,vUv).a<0.?.28:max(max(mix(.045,.2,clamp(sp*.07,0.,1.)),.22*smoothstep(2.2,5.5,k)),1./(1.+uAge));gl_FragColor=vec4(dec(mix(hy,enc(c.rgb),al)),mix(h.a,c.a,.2));}`;
export const COPY_F='precision highp float;'+H+'uniform sampler2D tC;void main(){gl_FragColor=texture(tC,vUv);}';
export const DOF_F='precision highp float;'+H+/*glsl*/`uniform sampler2D tC;uniform vec2 uPx;uniform float uMaxC;
void main(){vec4 c=texture(tC,vUv);float cc=abs(c.a)*uMaxC;vec3 s=c.rgb;float w=1.;float j=fract(52.9829189*fract(dot(gl_FragCoord.xy,vec2(.06711056,.00583715))))*6.283;
  if(uMaxC>.6){const int N=42;for(int i=0;i<N;i++){float r=sqrt((float(i)+.5)/float(N));float a=float(i)*2.39996+j;vec2 o=vec2(cos(a),sin(a))*r;vec4 q=texture(tC,vUv+o*uMaxC*uPx);float qc=abs(q.a)*uMaxC;
      float need=r*uMaxC;float e=q.a>c.a?min(qc,cc):qc;float k=smoothstep(need-1.,need+1.,e)/(1.+e*e*.02);k*=1.+min(dot(q.rgb,vec3(.33)),30.)*.05;s+=q.rgb*k;w+=k;}}
  gl_FragColor=vec4(s/w,1.);}`;
export const DOWN_F='precision highp float;'+H+/*glsl*/`uniform sampler2D tC;uniform vec2 uPx;uniform float uKn;vec3 s(float x,float y){vec3 c=texture(tC,vUv+vec2(x,y)*uPx).rgb;return uKn>.5?c/(1.+max(c.r,max(c.g,c.b))*.02):c;}
void main(){vec3 c=s(0.,0.)*.125+(s(-2.,-2.)+s(2.,-2.)+s(-2.,2.)+s(2.,2.))*.03125+(s(0.,-2.)+s(0.,2.)+s(-2.,0.)+s(2.,0.))*.0625+(s(-1.,-1.)+s(1.,-1.)+s(-1.,1.)+s(1.,1.))*.125;gl_FragColor=vec4(c,1.);}`;
export const UP_F='precision highp float;'+H+/*glsl*/`uniform sampler2D tC,tB;uniform vec2 uPx;uniform float uK;vec3 s(float x,float y){return texture(tC,vUv+vec2(x,y)*uPx).rgb;}
void main(){vec3 c=s(0.,0.)*4.+(s(-1.,0.)+s(1.,0.)+s(0.,-1.)+s(0.,1.))*2.+s(-1.,-1.)+s(1.,-1.)+s(-1.,1.)+s(1.,1.);gl_FragColor=vec4(texture(tB,vUv).rgb+c/16.*uK,1.);}`;
export const METER_F='precision highp float;'+H+/*glsl*/`uniform sampler2D tC,tP;uniform float uK,uHint;
void main(){float s=0.,w=0.;for(int y=0;y<12;y++)for(int x=0;x<20;x++){vec2 u=(vec2(x,y)+.5)/vec2(20.,12.);float k=exp(-dot(u-.5,u-.5)*3.);s+=log(max(dot(texture(tC,u).rgb,vec3(.2126,.7152,.0722)),1e-5))*k;w+=k;}
  float l=clamp(exp(s/w),uHint*.3,uHint*6.);float p=texture(tP,vec2(.5)).r;gl_FragColor=vec4(p>0.&&p<1e4?exp(mix(log(p),log(l),uK)):l,0.,0.,1.);}`;
// Runs three times a frame: how much of the sun's disc shows between the leaves
export const FINAL_V=/*glsl*/`varying vec2 vUv;varying float vSun;uniform sampler2D tC;uniform vec3 uSunPx,uSunD;uniform float uAsp;
void main(){vUv=position.xy*.5+.5;gl_Position=vec4(position.xy,1.,1.);vSun=0.;
  if(uSunPx.z>.001){float full=dot(uSunD,vec3(.3333));for(int i=0;i<12;i++){float a=float(i)*2.4;vec2 o=vec2(cos(a),sin(a))*.0062*sqrt(float(i)/11.);vSun+=smoothstep(.03,.4,dot(textureLod(tC,uSunPx.xy+o/vec2(uAsp,1.),0.).rgb,vec3(.3333))/full)/12.;}}}`;
export const FINAL_F='precision highp float;'+H+/*glsl*/`uniform sampler2D tC,tB,tE;uniform float uT,uNight,uKey,uEV,uDrops,uAsp,uBlack,uGrain;uniform vec2 uPx;uniform vec3 uSunK,uSunPx,uSunC;varying float vSun;
float h(vec2 p){vec3 q=fract(vec3(p.xyx)*.1031);q+=dot(q,q.yzx+33.33);return fract((q.x+q.y)*q.z);}
vec3 agx(vec3 v){v=mat3(.842479062253094,.0423282422610123,.0423756549057051,.0784335999999992,.878468636469772,.0784336,.0792237451477643,.0791661274605434,.879142973793104)*v;
  v=clamp(log2(max(v,1e-10)),-12.47393,4.026069);v=(v+12.47393)/16.5;vec3 a=v*v,b=a*a;v=15.5*b*a-40.14*b*v+31.96*b-6.868*a*v+.4298*a+.1191*v-.00232;
  float l=dot(v,vec3(.2126,.7152,.0722));v=pow(max(v,0.),vec3(1.36));v=l+(v-l)*mix(1.34,1.0,uNight);
  v=mat3(1.19687900512017,-.0528968517574562,-.0529716355144438,-.0980208811401368,1.15190312990417,-.0980434501171241,-.0990297440797205,-.0989611768448433,1.15107367264116)*v;return clamp(v,0.,1.);}
// Water on the front of the lens, far out of focus: beads land, sit and shrink; now and then one is heavy enough to run down.
// xy bends the picture, z softens it.
vec3 wet(vec2 u){vec3 o=vec3(0.);vec2 p=vec2(u.x*uAsp,u.y);
  for(int k=0;k<2;k++){float s=k==0?7.:15.;vec2 q=p*s+float(k)*4.7,i=floor(q);float r2=h(i+9.7),c=uT*(.05+.06*r2)+h(i+float(k)*31.)*7.,n=mod(floor(c),97.),a=fract(c);if(h(i+n*1.3+2.)>uDrops*.22)continue;
    vec2 f=fract(q)-.5-(vec2(h(i+n*.7),h(i+n*.7+3.3))-.5)*.4;f.y*=.88;float R=(.16+.19*r2)*smoothstep(1.,.45,a)*smoothstep(0.,.015,a)+1e-4,m=smoothstep(R,0.,length(f));o+=vec3(-f/s*m*.9,smoothstep(0.,.35,m));}
  float i=floor(p.x*4.5),r=h(vec2(i,3.)),c=uT*(.07+.06*r)+r*9.,n=mod(floor(c),97.),a=fract(c);
  if(h(vec2(i,n))<uDrops*.3){float y=1.12-1.35*(a+.02*sin(a*44.)),dy=u.y-y;vec2 f=vec2(p.x-(i+.5+.22*sin(u.y*7.+r*20.)+.05*sin(u.y*23.))/4.5,dy);
    float m=smoothstep(.017,.004,length(f*vec2(1.,.72))),t=step(0.,dy)*smoothstep(.45,0.,dy)*smoothstep(.0075*(1.-dy*1.3),.0015,abs(f.x));o+=vec3(-f*m*2.4,m)+vec3(-f.x*t*2.,0.,t*.55);}
  return o;}
// A small aperture turns the sun into a star: light bends round the blades, two rays for each of seven
vec3 sunstar(vec2 u){vec2 p=(u-uSunPx.xy)*vec2(uAsp,1.);float r=length(p),q=(atan(p.y,p.x)+.22)*2.2282,i=floor(q+.5),e=abs(q-i)*r*.449,l=(.042+.050*h(vec2(mod(i,14.),3.7)))*sqrt(vSun),w=.0010+.0016*exp(-r*30.);
  return uSunC*vSun*(.62*(w*w/(w*w+e*e))*exp(-r/l)*exp(-e*90.)*vec3(1.,.93,.82)+.09*exp(-r*r*900.)+.010*exp(-r*7.));}
void main(){vec2 u=vUv;vec3 wl=vec3(0.);if(uDrops>.01){wl=wet(u);u+=wl.xy;}vec2 c=u-.5;float r2=dot(c,c);
  vec3 col=vec3(texture(tC,u-c*r2*.006).r,texture(tC,u).g,texture(tC,u+c*r2*.006).b);vec3 sh=col*4.-texture(tC,u+vec2(uPx.x,0.)).rgb-texture(tC,u-vec2(uPx.x,0.)).rgb-texture(tC,u+vec2(0.,uPx.y)).rgb-texture(tC,u-vec2(0.,uPx.y)).rgb;col=max(col+clamp(sh*.16,-col*.35,col*.35),0.);vec3 bl=texture(tB,u).rgb;col=mix(col,bl*.25,min(wl.z,1.)*.85);col=mix(col,bl,.04);
  vec2 g=1.-u;vec3 gh=max(texture(tB,(g-.5)*.55+.5).rgb-uSunK*1.2,0.)*vec3(.5,.8,1.)+max(texture(tB,(g-.5)*1.5+.5).rgb-uSunK*1.2,0.)*vec3(1.,.6,.4);col+=min(gh,uSunK*30.)*.006*smoothstep(.75,.1,length(c));if(vSun>.004)col+=sunstar(u)*uSunPx.z;
  float e=texture(tE,vec2(.5)).r;float ex=uKey/e*exp2(uEV);col*=ex;
  float l=dot(col,vec3(.15,.6,.25));col=mix(col,l*vec3(.62,.86,1.32),uNight*(.34*smoothstep(.26,.0,l)+.30*smoothstep(.75,.2,l)));
  col*=1.-.55*smoothstep(.12,.62,r2*1.15);col=agx(col*1.5);
  col+=(h(gl_FragCoord.xy+fract(uT)*517.)-.5)*uGrain*(1.-col.g*.6);gl_FragColor=vec4(pow(max(col,0.),vec3(1.0))*uBlack,1.);}`;
