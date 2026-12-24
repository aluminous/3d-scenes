// The sky, lighting, fog, resolve and print passes. Surfaces are in materials.js.
import { HEAD, VN } from './bake.js';

// ---------------------------------------------------------------- sky
export const SKYLIB = `
uniform sampler2D uSkyLUT,uCloudT; uniform vec3 uSun,uSunE,uMoon; uniform float uCov,uTime,uFlash,uNight,uCloudDark; uniform vec3 uFlashDir,uCloudSun,uCloudAmb; uniform vec2 uWindOff;
vec3 skyLUT(vec3 d){float el=asin(clamp(d.y,-1.,1.));float v=sqrt(sat(el/(PI*.5)));float u=atan(d.x,d.z)/(2.*PI)+.5;return textureLod(uSkyLUT,vec2(u,mix(.5/96.,1.-.5/96.,v)),0.).rgb;}
float hg(float c,float g){float k=1.+g*g-2.*g*c;return (1.-g*g)/(4.*PI*k*sqrt(k));}
float n3(vec2 q,float z,int c){float k=floor(z),f=z-k;f=f*f*(3.-2.*f);vec4 a=textureLod(uCloudT,q+k*vec2(.371,.173),0.),b=textureLod(uCloudT,q+(k+1.)*vec2(.371,.173),0.);return c==0?mix(a.r,b.r,f):mix(a.g,b.g,f);}
float cden(vec3 p,float h){vec2 q=p.xz+uWindOff*1000.;float a=textureLod(uCloudT,q/15500.+h*.02,0.).r,b=n3(mat2(.8,.6,-.6,.8)*q/4700.,p.y/300.,0),w=textureLod(uCloudT,q/52000.,0.).b;
 float n=a*.62+b*.3+n3((mat2(.6,.8,-.8,.6)*q+p.y*vec2(.6,-.35))/2100.,p.y/62.,1)*.21+(n3((q-p.y*vec2(.5,.8))/640.,p.y/23.,1)-.5)*.11;n+=(w-.5)*.32;
 float pr=smoothstep(0.,.16,h)*(1.-smoothstep(.45,1.,h));
 float c=mix(.98,.28,uCov);return sat((n*mix(.72,1.,pr)*(.8+.2*pr)-c+uCov*.05)*3.6)*pr;}
vec4 clouds(vec3 d,int N,float j){
 if(d.y<.015||uCov<.01)return vec4(0,0,0,1);
 float b=1300.,th=mix(260.,1300.,uCov*uCov),t0=b/(d.y+.012),t1=(b+th)/(d.y+.012);float dt=(t1-t0)/(1.+(t1-t0)/14000.)/float(N),t=t0+dt*j;
 float mu=dot(d,uSun);float ph=mix(hg(mu,.72),hg(mu,-.18),.45)*4.*PI*.5+.18;vec3 L=vec3(0);float T=1.;
 // broken light in a closed deck: read once where the ray enters, so it stays crisp
 vec2 cq=d.xz*t0+uWindOff*1000.;cq+=(vec2(n3(cq/5200.,1.3,0),n3(cq/5200.,4.7,0))-.5)*2600.;float cv=smoothstep(.34,.70,n3(cq/9800.,.6,0)*.72+n3(cq/2700.,2.2,0)*.24+textureLod(uCloudT,cq/1500.,0.).g*.1-.03);
 for(int i=0;i<N;i++){vec3 p=d*t;float h=sat((d.y*t-b)/th);float de=cden(p,h);
  if(de>.002){float od=0.;vec3 sd=normalize(uSun+vec3(0,.12,0));for(int k=1;k<=3;k++){float s=float(k*k)*55.;vec3 pp=p+sd*s;od+=cden(pp,sat(h+sd.y*s/th))*s*.9;}
   float ex=de*.012;float bt=exp(-od*.0085)*.75+exp(-od*.0016)*.25;float pw=1.-exp(-de*6.);
   vec3 s=uCloudSun*bt*ph*pw+uCloudAmb*(.35+.75*h)*(1.-uCloudDark*(1.-h)*.85)*mix(1.,mix(.2,2.3,cv),uCov*uCov*(.35+.65*uCloudDark));
   s+=uFlash*vec3(.75,.82,1.)*6.*exp(-3.5*acos(clamp(dot(d,uFlashDir),-1.,1.)))*(.4+de);
   float a=1.-exp(-ex*dt);L+=T*a*s;T*=1.-a;if(T<.01)break;}
  t+=dt;}
 float f=smoothstep(.015,.14,d.y);return vec4(L*f,mix(1.,T,f));}
`;
export const SKY_FS = HEAD + `
in vec2 vT; out vec4 o; uniform vec3 uSun,uMoon,uNightCol,uTint; uniform float uMie,uOver,uNight,uSunI,uWash,uCool,uPale; uniform vec3 uOverCol;
const float Rg=6360.,Rt=6460.;const vec3 bR=vec3(5.802,13.558,33.1)*1e-3,bO=vec3(.65,1.881,.085)*1e-3;
float rs(vec3 o,vec3 d,float r){float b=dot(o,d),c=dot(o,o)-r*r,h=b*b-c;return h<0.?-1.:-b+sqrt(h);}
vec3 dens(float h){return vec3(exp(-h/8.),exp(-h/1.2)*uMie,max(0.,1.-abs(h-25.)/15.));}
vec3 ext(vec3 q){return bR*q.x+vec3(4.44e-3)*q.y+bO*q.z;}
vec3 tr(vec3 p,vec3 s){float b=dot(p,s),c=dot(p,p)-Rg*Rg;if(b<0.&&b*b-c>0.){float k=sqrt(b*b-c);if(-b-k>0.)return vec3(0);}float L=rs(p,s,Rt)/8.;vec3 a=vec3(0);for(int i=0;i<8;i++)a+=dens(length(p+s*(float(i)+.5)*L)-Rg)*L;return exp(-ext(a));}
vec3 scat(vec3 d,vec3 s){vec3 p=vec3(0,Rg+.15,0);float L=rs(p,d,Rt);vec3 od=vec3(0),r=vec3(0),ms=vec3(0);float mu=dot(d,s),pr=3./(16.*PI)*(1.+mu*mu),g=.78,k=1.+g*g-2.*g*mu,pm=(1.-g*g)/(4.*PI*k*sqrt(k));float t0=0.;
 for(int i=0;i<24;i++){float t1=L*pow(float(i+1)/24.,2.2),dt=t1-t0,t=(t0+t1)*.5;t0=t1;vec3 q=p+d*t;vec3 de=dens(length(q)-Rg);od+=de*dt;vec3 T=exp(-ext(od)),S=tr(q,s);vec3 sc=bR*de.x*pr+vec3(3.996e-3)*de.y*pm;r+=T*S*sc*dt;ms+=T*(bR*de.x+3.996e-3*de.y)*dt*exp(-ext(dens(length(q)-Rg)*12.));}
 float e=sat((s.y+.12)/.4);return r+ms*.062*vec3(.86,.97,1.1)*e*e;}
void main(){float el=vT.y*vT.y*PI*.5;float a=(vT.x-.5)*2.*PI;vec3 d=vec3(sin(a)*cos(el),sin(el),cos(a)*cos(el));
 vec3 c=scat(d,uSun)*uSunI*uTint;c+=scat(d,uMoon)*.05*uNight;
 c+=uNightCol*(.35+.65*exp(-el*3.2));
 float l=lum(c);c=mix(c,l*vec3(.90,1.02,1.08),uWash)*(1.+1.6*uWash);l=lum(c);
 // in clear air an evening sky runs from cream over the roofs to a pale cold blue
 {float s=max(0.,dot(d,normalize(vec3(uSun.x,.05,uSun.z))));vec3 t=mix(mix(vec3(1.02,1.04,.70),vec3(.62,1.08,1.12),smoothstep(.02,.62,el)),vec3(1.34,.98,.42),pow(s,9.)*.7);c=mix(c,l*t*2.1,uCool*(1.-.45*pow(s,24.)));}l=lum(c);c=mix(c,uOverCol*(.62+.55*sin(el)+uPale*.62*(1.-sin(el))),uOver);
 o=vec4(c,1);}`;
export const PANO_FS = HEAD + SKYLIB + `
in vec2 vT; out vec4 o; uniform vec3 uGround;
void main(){float el=(vT.y-.5)*PI,a=(vT.x-.5)*2.*PI;vec3 d=vec3(sin(a)*cos(el),sin(el),cos(a)*cos(el));
 vec3 c;if(d.y<0.)c=mix(skyLUT(vec3(d.x,.02,d.z))*.35,uGround,smoothstep(0.,-.12,d.y));else{c=skyLUT(d);vec4 k=clouds(d,7,.5);c=c*k.a+k.rgb;}
 o=vec4(min(c,vec3(60.)),1);}`;
export const IRR_FS = HEAD + `
in vec2 vT; out vec4 o; uniform sampler2D uPano;
void main(){float el=(vT.y-.5)*PI,a=(vT.x-.5)*2.*PI;vec3 n=vec3(sin(a)*cos(el),sin(el),cos(a)*cos(el));
 vec3 t=normalize(abs(n.y)<.9?cross(n,vec3(0,1,0)):cross(n,vec3(1,0,0))),b=cross(n,t);vec3 s=vec3(0);
 for(int i=0;i<96;i++){float u=(float(i)+.5)/96.,p=float(i)*2.39996323;float r=sqrt(u);vec3 d=t*cos(p)*r+b*sin(p)*r+n*sqrt(1.-u);
  s+=textureLod(uPano,vec2(atan(d.x,d.z)/(2.*PI)+.5,asin(clamp(d.y,-1.,1.))/PI+.5),3.5).rgb;}
 o=vec4(s/96.,1);}`;

// ---------------------------------------------------------------- shared screen-space inputs
const GEO = `
uniform sampler2D uDepth,uBN; uniform mat4 uInvVP,uVPj; uniform vec3 uCam; uniform vec2 uRes,uNF; uniform float uFrame;
// where along its range each pixel takes its samples. Neighbours always differ, with no order the eye can follow
float bn(vec2 p,float k){return fract(texelFetch(uBN,ivec2(p)&63,0).r+mod(uFrame,128.)*k);}
vec3 relAt(vec2 t,float d){vec4 p=uInvVP*vec4(vec3(t,d)*2.-1.,1.);return p.xyz/p.w;}
float lin(float d){return uNF.x*uNF.y/(uNF.y-d*(uNF.y-uNF.x));}
vec3 unoct(vec2 e){vec3 n=vec3(e.x,1.-abs(e.x)-abs(e.y),e.y);if(n.y<0.){vec2 s=vec2(n.x>=0.?1.:-1.,n.z>=0.?1.:-1.);n.xz=(1.-abs(n.zx))*s;}return normalize(n);}
`;
const SHADOW = `
uniform sampler2DShadow uShadow; uniform mat4 uCas[4]; uniform vec4 uCasT; // metres per texel
float shTap(vec3 c){return textureLod(uShadow,c,0.);}
// first cascade whose tile holds the point; 4 means outside them all
int cascade(vec3 p,float m,out vec3 q){for(int c=0;c<4;c++){q=(uCas[c]*vec4(p,1)).xyz;vec2 u=abs(q.xy-vec2(c%2,c/2)*.5-.25);if(max(u.x,u.y)<.25-m&&q.z<1.)return c;}return 4;}
float shadow1(vec3 p){vec3 q;int c=cascade(p,.004,q);return c>3?1.:shTap(q);}
float shadowPCF(vec3 p,vec3 N,float j){vec3 q;int c=cascade(p,.008+.02*j,q);if(c>3)return 1.;q=(uCas[c]*vec4(p+N*uCasT[c]*1.6,1)).xyz;float s=0.,r=(c==0?2.8:c==1?2.:1.5)*uTexel;
 for(int i=0;i<7;i++){float a=(float(i)+j)*2.39996,l=sqrt((float(i)+.5)/7.)*r;s+=shTap(vec3(q.xy+vec2(cos(a),sin(a))*l,q.z));}return s/7.;}
`;
const HFIELD = `
uniform sampler2D uTop; uniform vec4 uTopM; // centre relative xz, size, absolute camera height
float topH(vec2 p){vec2 t=(p-uTopM.xy)/uTopM.z+.5;if(any(lessThan(t,vec2(0)))||any(greaterThan(t,vec2(1))))return -20.;return 420.-textureLod(uTop,t,0.).r*440.;}
`;

export const AO_FS = HEAD + GEO + `
in vec2 vT; out vec4 o; uniform sampler2D uG1;
void main(){ivec2 px=ivec2(gl_FragCoord.xy)*2;float d=texelFetch(uDepth,px,0).r;if(d>=1.){o=vec4(1);return;}
 vec2 t=(vec2(px)+.5)/uRes;vec3 p=relAt(t,d),N=unoct(texelFetch(uG1,px,0).xy);float z=lin(d);
 float j=bn(gl_FragCoord.xy,.618034),R=clamp(z*.09,.9,5.),rp=R/z*uVPj[1][1]*.5;rp=min(rp,.16);float s=0.;vec2 as=vec2(uRes.y/uRes.x,1.);
 for(int i=0;i<10;i++){float a=(float(i)+j)*2.39996+j*6.28,r=(float(i)+.3+j*.7)/10.;vec2 q=t+vec2(cos(a),sin(a))*r*r*rp*as*1.2;vec3 v=relAt(q,textureLod(uDepth,q,0.).r)-p;float vv=dot(v,v);s+=max(0.,dot(v,N)-.012*z*.12-.015)/(vv+.04)*smoothstep(R*R*2.,R*R*.2,vv)*min(1.,sqrt(vv)*1.6+.35);}
 o=vec4(pow(sat(1.-s*.34),1.25),z,0,1);}`;
export const AOB_FS = HEAD + `
in vec2 vT; out vec4 o; uniform sampler2D uT;
void main(){ivec2 c=ivec2(gl_FragCoord.xy);vec2 m=texelFetch(uT,c,0).rg;float s=0.,w=0.;ivec2 mx=textureSize(uT,0)-1;for(int y=-2;y<2;y++)for(int x=-2;x<2;x++){vec2 q=texelFetch(uT,clamp(c+ivec2(x,y),ivec2(0),mx),0).rg;float k=exp(-abs(q.g-m.g)/(.02*m.g+.05));s+=q.r*k;w+=k;}o=vec4(s/max(w,1e-3),m.g,0,1);}`;

export const CLOUD_FS = HEAD + GEO + SKYLIB + `
in vec2 vT; out vec4 o; uniform int uSteps;
void main(){ivec2 px=ivec2(gl_FragCoord.xy)*2;ivec2 mx=ivec2(uRes)-1;float d=0.;for(int i=0;i<9;i++)d=max(d,texelFetch(uDepth,clamp(px+ivec2(i%3-1,i/3-1)*2,ivec2(0),mx),0).r);
 if(d<1.){o=vec4(0,0,0,1);return;}vec3 r=normalize(relAt(vT,1.));o=clouds(r,uSteps,bn(gl_FragCoord.xy,.618034));}`;

// ---------------------------------------------------------------- lighting
const FOGLIB = `uniform vec4 uFog; // ground density, falloff height, haze, sun scatter
float fden(float y){return uFog.x*exp(-max(y,0.)/uFog.y)+uFog.z*exp(-max(y,0.)/130.);}
float fint(float y0,float dy,float t){float a=dy*t;float r=0.;for(int i=0;i<2;i++){float H=i==0?uFog.y:130.,d=i==0?uFog.x:uFog.z;float k=dy/H;float e0=exp(-max(y0,0.)/H);r+=d*e0*(abs(k*t)<1e-3?t:(1.-exp(-min(k*t,60.)))/k);}return max(r,0.);}
`;
export const LIGHT_FS = (tex) => HEAD + `const float uTexel=${(1 / tex).toFixed(8)};` + GEO + SKYLIB + SHADOW + HFIELD + VN + FOGLIB + `
in vec2 vT; out vec4 o; uniform sampler2D uG0,uG1,uG2,uAO,uClouds,uPano,uIrr,uHist; uniform vec3 uLightDir,uLightCol,uGround; uniform mat4 uPrevVP; uniform vec3 uCamD;
uniform float uWet,uRain,uSnow,uStars,uDisc,uCShadow; uniform vec3 uLampIn,uAmbK,uFogTint; uniform float uCool,uReset; bool ins=false; float skyIn=0.;
vec3 pano(vec3 d,float l){return textureLod(uPano,vec2(atan(d.x,d.z)/(2.*PI)+.5,asin(clamp(d.y,-1.,1.))/PI+.5),l).rgb;}
vec3 irr(vec3 n){vec3 c=textureLod(uIrr,vec2(atan(n.x,n.z)/(2.*PI)+.5,asin(clamp(n.y,-1.,1.))/PI+.5),0.).rgb;return mix(c,lum(c)*vec3(.92,1.01,1.15),uCool);}
vec2 ripple(vec2 p,float t){vec2 g=vec2(0);for(int k=0;k<2;k++){vec2 q=p*(k==0?2.1:3.3)+float(k)*7.7,c=floor(q);vec2 h=h22(c);float ph=fract(t*(.7+h.x*.5)+h.y);vec2 v=q-c-.5-(h-.5)*.4;float d=length(v),w=(d-ph*.5)*34.;g+=v/max(d,1e-3)*sin(w)*exp(-w*w*.06)*(1.-ph)*step(d,.5);}return g;}
// reflections: screen first, then the city height field, then the sky
vec3 reflectCity(vec3 p,vec3 r,float ro,float j,float skyV){
 float t=.25+j*.3,pt=0.;vec3 hit=vec3(0);bool ok=false,front=true;
 // on every step from in front of the picture to behind it, close in on the crossing and keep it only if there is a surface there.
 // Judging the coarse step itself would give an answer that changes with the jitter, and shows as speckle
 for(int i=0;i<30;i++){vec3 q=p+r*t;vec4 c=uVPj*vec4(q,1);if(c.w<.1)break;vec2 u=c.xy/c.w*.5+.5;if(any(lessThan(u,vec2(0)))||any(greaterThan(u,vec2(1))))break;
  float df=c.w-lin(textureLod(uDepth,u,0.).r);
  if(df>0.){if(front){float a=pt,b=t,g=df;for(int k=0;k<6;k++){float m=(a+b)*.5;vec4 e=uVPj*vec4(p+r*m,1);float s=e.w-lin(textureLod(uDepth,e.xy/e.w*.5+.5,0.).r);if(s>0.){b=m;g=s;}else a=m;}if(g<.12+b*.02){hit=p+r*b;ok=true;break;}}front=false;}else front=true;
  pt=t;t+=max(.3,t*.17);if(t>420.)break;}
 vec3 fb;if(ins)fb=irr(vec3(0,1,0))*uAmbK*skyIn*.3+uLampIn*.10;else{float s=2.*pow(1.25,j),h=0.,hd=900.;for(int i=0;i<24&&h<1.;i++){vec3 q=p+r*s;h=max(h,sat((topH(q.xz)-q.y-uTopM.w)/(.05*s)+.5));if(h>.5)hd=min(hd,s);s*=1.25;}
  vec3 sky=pano(vec3(r.x,max(r.y,.02),r.z),ro*6.);vec3 fr=normalize(vec3(-r.x,.12,-r.z));vec3 w=irr(fr)*.2+uLightCol*max(0.,dot(fr,uLightDir))*.035;fb=mix(sky,w,r.y<-.02?1.:h);
  fb=mix(fb,mix(uCloudAmb*.62,skyLUT(normalize(vec3(r.x,.06,r.z)))*uFogTint,.5),1.-exp(-fint(p.y+uCam.y,max(r.y,.01),hd)*.8));}
 if(ok&&uReset<.5){vec4 c=uPrevVP*vec4(hit+uCamD,1);vec2 u=c.xy/c.w*.5+.5;vec2 f=smoothstep(vec2(0),vec2(.09),u)*smoothstep(vec2(0),vec2(.09),1.-u);
  // the few rays that happen to meet a lamp in the ceiling of a hall would show as specks on the floor
  if(c.w>0.){vec3 s=textureLod(uHist,u,0.).rgb;float top=ins?mix(40.,.8*uLampIn.r,smoothstep(.05,.2,ro)):40.;return mix(fb,s*min(1.,top/max(max(s.r,s.g),max(s.b,1e-4))),f.x*f.y);}}
 return fb;}
void main(){ivec2 px=ivec2(gl_FragCoord.xy);float dz=texelFetch(uDepth,px,0).r;vec3 p=relAt(vT,dz);vec3 V=normalize(p);
 if(dz>=1.){vec3 c=skyLUT(V);vec4 k=textureLod(uClouds,vT,0.);
  if(uStars>.01&&V.y>0.){vec3 a=V*190.;vec3 i=floor(a);vec3 f=a-i-.5;float h=h21(i.xy+i.z*37.);float s=smoothstep(.985,1.,h)*exp(-dot(f,f)*26.);c+=s*uStars*mix(vec3(1.,.8,.6),vec3(.7,.85,1.),h11(h*99.))*.5*sat(V.y*5.);}
  float md=dot(V,uMoon);if(uStars>.01){float m=smoothstep(.99985,.99990,md);vec3 q=V-uMoon;float cr=textureLod(uCloudT,q.xy*38.+.3,2.).r;c+=m*vec3(.9,.95,1.)*(.4+.9*cr)*uStars*1.3+uStars*vec3(.5,.6,.8)*.06*pow(sat(md),900.);}
  float sd=dot(V,uSun);c+=uSunE*uDisc*(smoothstep(.99994,.99998,sd)*34.+pow(sat(sd),2600.)*.5);
  c=c*k.a+k.rgb;o=vec4(c,1);return;}
 vec4 g0=texelFetch(uG0,px,0),g1=texelFetch(uG1,px,0);vec4 g2=texelFetch(uG2,px,0);vec3 al=g0.rgb*g0.rgb,em=g2.rgb;vec3 N=unoct(g1.xy);float ro=g1.z,fl=g1.w,dist=length(p);
 // types: 0 plain, 1 glass, 2 water, 3 leaf, 4 ground, 7 enamel, 8 chrome. From 5 up to 6 is indoors, and the rest of the number says how much sky gets in there
 skyIn=fl-5.;ins=fl>4.5&&fl<6.;if(ins)fl=5.;
 // the two must drift at different rates: in step, their difference would stay on screen as a hatch
 float j=bn(gl_FragCoord.xy,.7548777),j2=bn(gl_FragCoord.yx+vec2(37.,17.),.5698403);
 vec3 wp=p+uCam;float hgt=wp.y;
 // open to the sky? decides rain, snow and most of the ambient light
 float cover=ins?1.:0.;if(!ins){vec2 q=p.xz+(vec2(j,j2)-.5)*1.4;cover=smoothstep(.6,2.2,topH(q+N.xz*.6)-hgt);}
 float open=1.-cover,vis=1.;
 if(!ins){float s=0.,wt=0.;vec2 nx=N.xz;float up=sat(abs(N.y));float ba=atan(nx.y,nx.x);for(int a=0;a<4;a++){float f=(float(a)+j)/4.;float an=mix(ba+(f-.5)*PI*.94,f*2.*PI,step(.6,up));vec2 dr=vec2(cos(an),sin(an));float mxs=0.;
   for(int k=0;k<3;k++){float r=2.2*pow(5.2,float(k)+j2*.9);float H=topH(p.xz+dr*r+nx*.7);mxs=max(mxs,(H-hgt)/r);}
   float sn=mxs/sqrt(1.+mxs*mxs);float w=up>.6?1.:max(.15,dot(dr,normalize(nx+1e-4)));s+=w*(1.-sn*mix(.9,1.,up)*(up>.6?sn:1.));wt+=w;}
  vis=s/wt;}
 vis=mix(vis,1.,smoothstep(230.,330.,dist)*.6);
 // light that has already bounced between facades fills the canyon
 vis=mix(.34+.10*sat(hgt/60.),1.,vis);vis*=mix(1.,.5,cover*step(-.5,N.y));
 float ao=g0.a*textureLod(uAO,vT,0.).r;
 // weather on surfaces. World coordinates wrap at 3072 m, and every cell size below divides it
 float wet=uWet*open*(fl==1.||fl>6.?0.:1.);bool gnd=fl==4.;float ft=dist*1.1/uVPj[1][1]/uRes.y*2.;if(gnd||fl==2.)ft/=pow(max(.05,-V.y),.7); // a pixel covers more ground the flatter it is seen
vec2 gq=wp.xz,rq=vec2(.6*gq.x+.8*gq.y,-.8*gq.x+.6*gq.y);
 if(gnd){float n=vn(gq/6.).x*.50+vn(gq.yx/3.+19.).y*.30+vf(rq/.6,.6,ft).z*.13+vf(gq/.1875,.1875,ft).x*.07;float pud=smoothstep(.555-.115*uWet,.585-.085*uWet,n+(1.-g2.a)*.10)*smoothstep(.3,.8,wet);
  float damp=wet*smoothstep(.62,.30,abs(n-.5)*(1.4-uRain));al*=mix(1.,.46,max(wet*.8,damp));ro=mix(ro,.26+.30*n,wet);ro=mix(ro,.025,pud);al=mix(al,al*.5,pud);vec3 rn=vec3(0,1,0);float rk=uRain*open*fk(.22,ft);vec2 rp=rk>0.?ripple(gq,uTime)*rk:vec2(0);
  if(pud>.01&&dist<90.){vec2 wv=(vf(rq/.6+uTime*vec2(.9,.5),.6,ft).xy-.5)*.5+(vn(gq/.24-uTime*vec2(.6,1.1)).xy-.5)*.35*fk(.24,ft);rp+=wv*.16*(.3+uRain)*pud;}
  N=normalize(mix(N,rn,max(pud,wet*.35))+vec3(rp.x,0,rp.y)*(.05+.12*pud));}
 else if(fl==0.){float c=wp.x+wp.z,k=vf(vec2(c/.5,wp.y/7.),.5,ft).x*.6+vf(vec2(c/.125+7.,wp.y/2.3),.125,ft).y*.4;float w=wet*step(-.5,N.y)*(N.y>.5?1.:mix(.45,1.,smoothstep(.62-.35*uRain,.70-.30*uRain,k+.12*uWet)));al*=mix(1.,.50,w);ro=mix(ro,mix(.52,.24,smoothstep(.4,.62,k)),w);}
 else if(fl==3.){float w=wet*smoothstep(-.3,.5,N.y);al*=mix(vec3(1),vec3(.72,.76,.74),w);ro=mix(ro,.5,w*.6);} // grass and leaves in the rain
 if(fl==2.){float a=uTime;vec2 g=(vn(gq/3.+a*vec2(.05,.09)).xy-.5)*.55+(vn(rq/1.2-a*vec2(.13,.07)).xy-.5)*.40+(vf(gq.yx/.5+a*vec2(-.21,.17),.5,ft).zw-.5)*.26+(vf(rq/.2+a*vec2(.4,.31),.2,ft).xy-.5)*.16;g*=(.055+.05*vn(gq/6.+a*.01).x)/(1.+dist*.004);g+=ripple(gq*.8,a)*uRain*.12*fk(.28,ft);N=normalize(vec3(-g.x,1.,-g.y));
  float sc=smoothstep(.56,.74,vn(gq/6.+a*vec2(.004,.012)).w*.6+vn(rq/1.2+a*.02).z*.25+vf(rq/.24,.24,ft).y*.15);al=mix(al,vec3(.034,.070,.040),sc*.6);ro=mix(ro,.2,sc);}
 if(uSnow>.01&&fl!=1.&&fl<6.&&!ins){float a1=vn(gq/6.).z,a2=vn(rq/1.2).x,a3=vf(gq/.375,.375,ft).y,n=a1*.45+a2*.33+a3*.22;float s=smoothstep(.35,.72,N.y+(n-.5)*.42)*open;
  if(N.y<.6){vec2 u=vec2(wp.x+wp.z,wp.y),v=vec2(.8*u.x+.6*u.y,-.6*u.x+.8*u.y);float am=sat(dot(N.xz,vec2(.55,-.83))*1.3+.12)*(1.-sat(N.y)),fb=vf(v/.6,.6,ft).x*.24+vf(u/.3,.3,ft).y*.28+vf(v/.12,.12,ft).z*.28+vf(u/.05,.05,ft).w*.20;
   s=max(s,am*open*smoothstep(.40,.80,fb+(1.-g2.a)*.45+.25*exp(-wp.y/.6))*.42);}
  if(gnd){s*=1.-.85*smoothstep(.62,.22,g2.a);N.xz+=(vn(gq/.75).xy-.5)*.10*s+(vf(rq/.2,.2,ft).xy-.5)*.10*s;}
  s*=uSnow*(fl==2.?.35:1.);al=mix(al,vec3(.78,.81,.86)*(.94+.12*a3),s);ro=mix(ro,.75,s);N=normalize(mix(N,vec3(0,1,0),s*.4));}
 // sun or moon
 vec3 L=uLightDir;float nl=dot(N,L);float sh=0.;if(max(uLightCol.r,uLightCol.b)>1e-4){float w=fl==3.?1.:step(0.,nl);if(w>0.)sh=shadowPCF(p,N*(fl==3.?.2:1.),j);
  float cs=textureLod(uCloudT,(wp.xz+L.xz/max(L.y,.12)*600.)/3072.+uWindOff*.34,1.).r;sh*=mix(1.,smoothstep(.3,.62,1.05-cs),uCShadow);}
 if(fl==0.||gnd)sh*=mix(1.,sat(nl*1.6+2.2*g2.a*g2.a-1.1),.75);
 float dif=fl==3.?.55*sat(nl*.5+.5)+.5*pow(sat(dot(V,L)),4.):sat(nl);
 if(ins)sh*=.50;
 vec3 c=al*uLightCol*dif*sh/PI;
 // ambient, with one bounce from the lit side of the street
 vec3 ir=irr(N);float grd=sat(.5-.5*N.y);vec3 amb=ir*uAmbK*mix(vis,mix(.45,1.,open),grd*.6);
 float side=sat(.5-.5*dot(normalize(N.xz+1e-4),normalize(L.xz+1e-4)));vec3 bounce=uLightCol*max(L.y,.06)*.06*mix(.35,1.,vis)*(.35+side)*vec3(1.05,.98,.88);
 if(fl==3.){amb*=1.5;ao=mix(ao,1.,.25);} // leaves pass light on to one another
 if(ins){amb=irr(vec3(0,1,0))*uAmbK*skyIn;bounce=vec3(0);em*=.35+.65*ao;}
 c+=al*(amb+bounce)*ao*mix(vec3(1),al*1.6+.25,.35*(1.-ao))*(fl==8.?.25:1.);
 // specular
 vec3 R=reflect(V,N);float nv=sat(-dot(N,V));
 bool refl=fl==1.||fl==2.||fl>6.||ins&&ro<.45||ro<.5&&(gnd||wet>.2);
 if(refl){float a=ro*ro;vec3 r=R;if(ro>.09){vec2 x=vec2(j,j2*.62); // leave out the far tail of the lobe, which is all noise
   float f=6.2831853*x.x,ct=sqrt((1.-x.y)/(1.+(a*a*.6-1.)*x.y)),st=sqrt(1.-ct*ct);vec3 t=normalize(abs(N.y)<.9?cross(N,vec3(0,1,0)):cross(N,vec3(1,0,0)));vec3 H=t*cos(f)*st+cross(N,t)*sin(f)*st+N*ct;r=reflect(V,H);}
  if(gnd||fl==2.)r.y=abs(r.y)+.004;float F0=fl==1.?.07:fl==7.?.045:fl==8.?.55:.03;float F=F0+(1.-F0)*pow(1.-nv,5.)*(1.-ro*.75);if(fl==2.)F=.05+.95*pow(1.-nv,3.6)*(1.-ro);if(gnd)F*=mix(sat(wet*1.6)*smoothstep(.5,.4,ro),1.,step(ro,.05));
  vec3 rf=reflectCity(p+N*.06,normalize(r),ro,j,vis);if(gnd)rf*=mix(.10,1.,smoothstep(.10,.50,ao));c=mix(c,rf,F);} // under a bus there is only the bus to see
 {vec3 H=normalize(L-V);float a=max(ro*ro,.004),nh=sat(dot(N,H)),d=nh*nh*(a*a-1.)+1.,D=a*a/(PI*d*d),k=a*.5+.05,G=1./((nv*(1.-k)+k)*(sat(nl)*(1.-k)+k)*4.);float F=.04+.96*pow(1.-sat(dot(H,-V)),5.);c+=min(D*G*F,fl==1.||fl==2.||fl>6.?60.:4.)*sat(nl)*sh*uLightCol;}
 c+=uFlash*al*vec3(.7,.8,1.)*(.4+1.3*sat(dot(N,uFlashDir)))*vis*3.;
 o=vec4(c+em,1);}`;

// ---------------------------------------------------------------- the windows of cars and buses, over the finished picture
export const GLASS_FS = (tex) => HEAD + `const float uTexel=${(1 / tex).toFixed(8)};` + GEO + SHADOW + HFIELD + FOGLIB + `
in vec3 vRel,vN; in vec2 vU; flat in vec4 vS; flat in vec3 vI; out vec4 o; uniform sampler2D uPano,uIrr; uniform vec3 uLightDir,uLightCol,uLampIn; uniform float uCool,uRain;
vec3 pano(vec3 d,float l){return textureLod(uPano,vec2(atan(d.x,d.z)/(2.*PI)+.5,asin(clamp(d.y,-1.,1.))/PI+.5),l).rgb;}
vec3 irr(vec3 n){vec3 c=textureLod(uIrr,vec2(atan(n.x,n.z)/(2.*PI)+.5,asin(clamp(n.y,-1.,1.))/PI+.5),0.).rgb;return mix(c,lum(c)*vec3(.92,1.01,1.15),uCool);}
void main(){if(vS.z<1.){float d=ign(gl_FragCoord.xy,mod(uFrame,8.));if(vS.z>0.?d>=vS.z:d<-vS.z)discard;}
 vec3 V=normalize(vRel),N=normalize(vN);if(dot(N,V)>0.)N=-N;float j=bn(gl_FragCoord.xy,.7548777),nv=sat(-dot(N,V)),D=length(vRel);
 vec3 r=reflect(V,N);float h=0.,s=2.*pow(1.35,j);for(int i=0;i<15&&h<1.;i++){vec3 q=vRel+r*s;h=max(h,sat((topH(q.xz)-q.y-uTopM.w)/(.13*s)+.5));s*=1.38;}
 vec3 fr=normalize(vec3(-r.x,.12,-r.z)),wall=irr(fr)*.2+uLightCol*max(0.,dot(fr,uLightDir))*.035,c=mix(pano(vec3(r.x,max(r.y,.02),r.z),0.),wall,r.y<-.02?1.:h);if(vS.x>=0.)c=uLampIn*.05;
 float F=.04+.96*pow(1.-nv,5.);F=2.*F/(1.+F);c*=F;
 float nl=sat(dot(N,uLightDir));if(nl>0.&&max(uLightCol.r,uLightCol.b)>1e-4){vec3 H=normalize(uLightDir-V);float nh=sat(dot(N,H)),a=.0050,d=nh*nh*(a*a-1.)+1.;c+=min(a*a/(PI*d*d)*.25*F,24.)*nl*shadowPCF(vRel,N,j)*uLightCol;}
 float T=exp(-fint(uCam.y,V.y,D));o=vec4(c*T,(1.-.84*(1.-F))*T);}`;

// ---------------------------------------------------------------- fog and light shafts
export const FOG_FS = (tex) => HEAD + `const float uTexel=${(1 / tex).toFixed(8)};` + GEO + SKYLIB + SHADOW + HFIELD + FOGLIB + `
in vec2 vT; out vec4 o; uniform vec3 uLightCol,uLightDir,uFogTint;
void main(){ivec2 px=ivec2(gl_FragCoord.xy)*2;float dz=texelFetch(uDepth,px,0).r;vec2 t=(vec2(px)+.5)/uRes;vec3 p=relAt(t,dz);float D=length(p);vec3 V=p/D;if(dz>=1.)D=6000.;
 float mx=min(D,820.),j=bn(gl_FragCoord.xy,.618034);float mu=dot(V,uLightDir);float ph=hg(mu,.76)*.62+hg(mu,.25)*.38;
 vec3 hz=skyLUT(normalize(vec3(V.x,max(V.y,.0)*.6+.035,V.z)))*uFogTint;
 vec3 nr=mix(uCloudAmb,vec3(lum(uCloudAmb)),.25)*.62+hz*.1;vec3 S=vec3(0);float T=1.,t0=0.;const int N=14;
 for(int i=0;i<N;i++){float a=float(i+1)/float(N);float t1=mx*a*a,dt=t1-t0,s=t0+dt*j;t0=t1;vec3 q=V*s;float y=q.y+uCam.y;float n=.55+.9*textureLod(uCloudT,(q.xz+uCam.xz)/256.+vec2(uTime*.004,y*.006),0.).r;float de=fden(y)*mix(n,1.,smoothstep(300.,700.,s))*(s<330.&&topH(q.xz)>y+1.?.22:1.);float e=1.-exp(-de*dt);
  float v=max(uLightCol.r,uLightCol.b)>1e-4?shadow1(q):0.;float occ=mix(.42,1.,sat(y/60.+s/900.));
  S+=T*e*(mix(nr,hz,smoothstep(20.,620.,s))*occ+uLightCol*uFog.w*ph*v+uFlash*vec3(.6,.7,1.)*.5);T*=1.-e;}
 if(D>mx){float od=fint(uCam.y+V.y*mx,V.y,D-mx);float e=1.-exp(-od);S+=T*e*(hz+uLightCol*uFog.w*ph*.75);T*=1.-e;}
 o=vec4(S,T);}`;
export const COMP_FS = HEAD + GEO + `
in vec2 vT; out vec4 o; uniform sampler2D uC,uFogT;
void main(){vec3 c=texelFetch(uC,ivec2(gl_FragCoord.xy),0).rgb;float d=lin(texelFetch(uDepth,ivec2(gl_FragCoord.xy),0).r);vec2 h=floor(uRes*.5);vec2 q=gl_FragCoord.xy*.5-.5;ivec2 b=ivec2(floor(q));vec2 f=fract(q);vec4 s=vec4(0);float w=0.;ivec2 mx=textureSize(uFogT,0)-1;
 for(int i=0;i<4;i++){ivec2 k=ivec2(i&1,i>>1),c2=clamp(b+k,ivec2(0),mx);float z=lin(texelFetch(uDepth,c2*2,0).r);float e=(k.x==1?f.x:1.-f.x)*(k.y==1?f.y:1.-f.y)+.02;e*=1./(1e-3+abs(z-d)/d);s+=texelFetch(uFogT,c2,0)*e;w+=e;}
 s/=w;o=vec4(c*s.a+s.rgb,1);}`;

// ---------------------------------------------------------------- local lights
export const LAMP_VS = `#version 300 es
layout(location=0) in vec4 iP; layout(location=1) in vec4 iC; uniform mat4 uVPj; out vec3 vR; flat out vec4 vP,vC;
void main(){int i=gl_VertexID;const int ix[36]=int[36](0,2,1,1,2,3,4,5,6,5,7,6,0,1,4,1,5,4,2,6,3,3,6,7,0,4,2,2,4,6,1,3,5,3,7,5);int k=ix[i];vec3 c=vec3(k&1,(k>>1)&1,(k>>2)&1)*2.-1.;vR=iP.xyz+c*iP.w;vP=iP;vC=iC;gl_Position=uVPj*vec4(vR,1);}`;
export const LAMP_FS = HEAD + GEO + FOGLIB + `
in vec3 vR; flat in vec4 vP,vC; out vec4 o; uniform sampler2D uG0,uG1; uniform float uGlowK;
void main(){vec2 t=gl_FragCoord.xy/uRes;float dz=texelFetch(uDepth,ivec2(gl_FragCoord.xy),0).r;vec3 p=relAt(t,dz);float D=length(p);vec3 V=p/D,P=vP.xyz;float R=vP.w;vec3 r=vec3(0);
 bool car=vC.w>3.5;vec2 way=vec2(0);if(car){float a=(vC.w-4.)*6.3466518;way=vec2(sin(a),cos(a));P.xz-=way*7.6;} // the lamps of a car stand behind the middle of what they light
 vec3 l=P-p;float d2=dot(l,l);if(car)R=17.5;
 if(d2<R*R&&dz<1.){vec4 g0=texelFetch(uG0,ivec2(gl_FragCoord.xy),0);vec4 g1=texelFetch(uG1,ivec2(gl_FragCoord.xy),0);vec3 N=unoct(g1.xy);float d=sqrt(d2);vec3 L=l/d;float f=1.-d2*d2/(R*R*R*R);f*=f;
  float nl=sat(dot(N,L));float sp=vC.w>2.5?smoothstep(.02,.55,L.y)*1.1+.03:1.;if(car){sp=smoothstep(.70,.97,-dot(L.xz,way))*(.05+.95*smoothstep(-.03,.035,L.y))*smoothstep(.6,5.5,d);nl=mix(nl*.26,nl*.5+.20,smoothstep(.5,.9,N.y));}vec3 H=normalize(L-V);float a=max(g1.z*g1.z,.02),nh=sat(dot(N,H)),q=nh*nh*(a*a-1.)+1.;float s=a*a/(PI*q*q)*.045/(.3+.7*sat(-dot(N,V)));
  r=(g0.rgb*g0.rgb/PI+s*4./(s+4.))*vC.rgb*nl*f*sp/(d2+.6)*g0.a*exp(-fden(uCam.y)*D);}
 // closed-form glow of a point light in uniform fog
 if(car)R=1.7;float b=dot(P,V),h2=max(dot(P,P)-b*b,0.),te=dz>=1.?1e4:D;float h=sqrt(h2+.05),k=sat(1.-h2/(R*R));float at=(atan((min(te,b+R)-b)/h)-atan(max(-b,-R)/h))/h;
 if(min(te,b+R)>max(0.,b-R)){float lo=max(0.,b-R),hi=min(te,b+R);at=(atan((hi-b)/h)-atan((lo-b)/h))/h;float dn=car?.22:1.;r+=vC.rgb*at*k*k*k*(fden(uCam.y+vP.y)+.0004)*.035*uGlowK*dn*exp(-fden(uCam.y)*max(b,0.));}
 o=vec4(r,1);}`;

// ---------------------------------------------------------------- temporal resolve
export const TAA_FS = HEAD + GEO + `
in vec2 vT; out vec4 o; uniform sampler2D uC,uHist,uVel; uniform mat4 uPrevVP; uniform vec3 uCamD; uniform float uReset; uniform vec2 uJit;
vec3 enc(vec3 c){c=c/(1.+lum(c));return vec3(dot(c,vec3(.25,.5,.25)),dot(c,vec3(.5,0,-.5)),dot(c,vec3(-.25,.5,-.25)));}
vec3 dec(vec3 y){vec3 c=vec3(y.x+y.y-y.z,y.x+y.z,y.x-y.y-y.z);return c/max(1e-4,1.-lum(c));}
vec3 hist(vec2 u){vec2 r=uRes,s=u*r,c=floor(s-.5)+.5,f=s-c;vec2 w0=f*(-.5+f*(1.-.5*f)),w1=1.+f*f*(-2.5+1.5*f),w2=f*(.5+f*(2.-1.5*f)),w3=f*f*(-.5+.5*f),w12=w1+w2,o=w2/w12;vec2 a=(c-1.)/r,b=(c+o)/r,d=(c+2.)/r;
 vec4 x=vec4(textureLod(uHist,vec2(b.x,a.y),0.).rgb,1.)*w12.x*w0.y+vec4(textureLod(uHist,vec2(a.x,b.y),0.).rgb,1.)*w0.x*w12.y+vec4(textureLod(uHist,b,0.).rgb,1.)*w12.x*w12.y+vec4(textureLod(uHist,vec2(d.x,b.y),0.).rgb,1.)*w3.x*w12.y+vec4(textureLod(uHist,vec2(b.x,d.y),0.).rgb,1.)*w12.x*w3.y;return max(x.rgb/x.a,vec3(0));}
void main(){ivec2 c=ivec2(gl_FragCoord.xy),mx=ivec2(uRes)-1;vec3 m=vec3(0),m2=vec3(0),cur=vec3(0);float cw=0.,md=1.;ivec2 mo=ivec2(0);
 for(int y=-1;y<=1;y++)for(int x=-1;x<=1;x++){ivec2 q=clamp(c+ivec2(x,y),ivec2(0),mx);vec3 s=enc(min(texelFetch(uC,q,0).rgb,vec3(400.)));m+=s;m2+=s*s;vec2 e=vec2(x,y)+uJit;float w=exp(-dot(e,e)*2.2);cur+=s*w;cw+=w;float d=texelFetch(uDepth,q,0).r;if(d<md){md=d;mo=ivec2(x,y);}}
 cur/=cw;m/=9.;m2=sqrt(max(m2/9.-m*m,0.));
 vec2 t=(vec2(c+mo)+.5)/uRes;vec4 pc=uPrevVP*vec4(md>=1.?normalize(relAt(t,1.))*1e5:relAt(t,md)+uCamD,1);vec2 pu=pc.xy/pc.w*.5+.5-(vec2(mo)+uJit)/uRes,mv=texelFetch(uVel,clamp(c+mo,ivec2(0),mx),0).rg;if(dot(mv,mv)>0.){pu=vT-mv;pc.w=1.;}
 if(uReset>.5||any(lessThan(pu,vec2(0)))||any(greaterThan(pu,vec2(1)))||pc.w<0.){o=vec4(dec(cur),1);return;}
 vec3 h=enc(hist(pu));vec3 lo=m-m2*1.35,hi=m+m2*1.35;vec3 ce=(lo+hi)*.5,ex=(hi-lo)*.5+1e-4,v=h-ce;float k=max(max(abs(v.x/ex.x),abs(v.y/ex.y)),abs(v.z/ex.z));if(k>1.)h=ce+v/k;
 float vel=length((pu-vT)*uRes);float a=mix(.065,.13,sat(vel/30.));o=vec4(dec(mix(h,cur,a)),1);}`;

// ---------------------------------------------------------------- rain and snow
export const RAIN_VS = HEAD + `
uniform mat4 uVPj; uniform vec3 uCam,uVel; uniform float uTime,uSnowy,uCount; uniform vec2 uWindV; out vec2 vQ; out float vA; out vec3 vR;
void main(){int id=gl_VertexID/6,k=gl_VertexID%6;vec2 q=vec2(k==1||k==2||k==4?1.:0.,k==2||k==4||k==5?1.:0.);float f=float(id);vec3 s=vec3(h11(f*.731+1.),h11(f*.377+7.),h11(f*.913+3.));vec3 B=vec3(32.,22.,32.);
 float sp=mix(15.+s.x*6.,1.3+s.y*.8,uSnowy);vec3 v=vec3(uWindV.x,-sp,uWindV.y);vec3 p=s*B*7.3+v*uTime;if(uSnowy>.5)p.xz+=vec2(sin(uTime*.9+f),cos(uTime*.7+f*1.7))*.5;p=mod(p-uCam,B)-B*.5;
 vec3 rv=normalize(v-uVel*(uSnowy>.5?.12:.35));vec3 V=normalize(p);vec3 sd=normalize(cross(rv,V));
 float ln=uSnowy>.5?.035:.55+s.z*.6,w=uSnowy>.5?.022+.02*s.x:.003+.0008*length(p);vec3 up=uSnowy>.5?normalize(cross(V,sd)):rv;p+=up*(q.y-.5)*ln*(uSnowy>.5?1.2:1.)+sd*(q.x-.5)*w*2.;
 vQ=q*2.-1.;vA=smoothstep(17.,9.,length(p))*smoothstep(.5,1.6,length(p));vR=p;gl_Position=f<uCount?uVPj*vec4(p,1):vec4(2,2,2,1);}`;
export const RAIN_FS = HEAD + GEO + HFIELD + `
in vec2 vQ; in float vA; in vec3 vR; out vec4 o; uniform float uSnowy; uniform vec3 uCol;
void main(){vec2 t=gl_FragCoord.xy/uRes;float z=lin(textureLod(uDepth,t,0.).r);if(1./gl_FragCoord.w>z)discard;if(topH(vR.xz)>vR.y+uCam.y+.5)discard;
 float a=uSnowy>.5?smoothstep(1.,.2,length(vQ))*.9:(1.-abs(vQ.x))*smoothstep(1.,.2,abs(vQ.y))*.15;o=vec4(uCol*a*vA,a*vA*.8);}`;

// ---------------------------------------------------------------- birds, drawn into the geometry buffer
export const BIRD_VS = `#version 300 es
uniform mat4 uVP; uniform vec3 uOff; uniform float uTime; out vec3 vN;
float h(float p){p=fract(p*.1031);p*=p+33.33;p*=p+p;return fract(p);}
void main(){int id=gl_VertexID/6,k=gl_VertexID%6;float f=float(id),a=uTime*(.16+.05*h(f+3.))+f*.21+h(f)*1.4;float r=26.+22.*h(f+9.);vec3 c=vec3(cos(a)*r,sin(uTime*.3+f)*3.+h(f+5.)*12.,sin(a)*r*1.3);vec3 fw=normalize(vec3(-sin(a),0.,cos(a)*1.3)),rt=normalize(cross(fw,vec3(0,1,0)));
 float fl=sin(uTime*(7.+3.*h(f+1.))+f*2.)*smoothstep(-.3,.4,sin(uTime*.5+f));float s=k<3?1.:-1.;int q=k%3;vec3 p=q==0?fw*.34:q==1?-fw*.26:rt*s*.85-fw*.18+vec3(0,fl*.5+.08,0);vN=vec3(0,1,0);gl_Position=uVP*vec4(p*.75+c+uOff,1);}`;
export const BIRD_FS = `#version 300 es
precision highp float; in vec3 vN; layout(location=0) out vec4 o0; layout(location=1) out vec4 o1; layout(location=2) out vec4 o2; void main(){o0=vec4(.1,.1,.11,1);o1=vec4(0,0,.9,0);o2=vec4(0,0,0,1);}`;

// ---------------------------------------------------------------- bloom, exposure, print
export const DOWN_FS = HEAD + `in vec2 vT; out vec4 o; uniform sampler2D uT; uniform float uFirst;
void main(){vec2 e=1./vec2(textureSize(uT,0));vec3 a=vec3(0);float w=0.;for(int y=-1;y<=1;y++)for(int x=-1;x<=1;x++){vec3 c=min(textureLod(uT,vT+vec2(x,y)*e*1.5,0.).rgb,vec3(120.));float k=(x==0?2.:1.)*(y==0?2.:1.);if(uFirst>.5)k/=1.+lum(c)*.5;a+=c*k;w+=k;}o=vec4(a/w,1);}`;
export const UP_FS = HEAD + `in vec2 vT; out vec4 o; uniform sampler2D uT; uniform float uK;
void main(){vec2 e=1./vec2(textureSize(uT,0));vec3 a=vec3(0);for(int y=-1;y<=1;y++)for(int x=-1;x<=1;x++)a+=textureLod(uT,vT+vec2(x,y)*e,0.).rgb*(x==0?2.:1.)*(y==0?2.:1.);o=vec4(a/16.*uK,1);}`;
export const EXPO_FS = HEAD + `out vec4 o; uniform sampler2D uT,uP; uniform float uA;
void main(){float s=0.,w=0.;for(int y=0;y<8;y++)for(int x=0;x<12;x++){vec2 t=(vec2(x,y)+.5)/vec2(12,8);float k=1.-.55*length(t-.5);s+=log(max(1e-4,lum(textureLod(uT,t,0.).rgb)))*k;w+=k;}float l=exp(s/w);float p=texelFetch(uP,ivec2(0),0).r;if(!(p>0.)||p>1e4)p=l;o=vec4(mix(p,l,uA),0,0,1);}`;
export const FINAL_FS = HEAD + `
in vec2 vT; out vec4 o; uniform sampler2D uT,uB,uE,uP; uniform vec3 uShTint,uHiTint; uniform float uBias,uSat,uCon,uBloom,uTime,uVig; uniform vec2 uOut;
vec3 aces(vec3 v){v=mat3(.59719,.07600,.02840,.35458,.90834,.13383,.04823,.01566,.83777)*v;v=(v*(v+.0245786)-.000090537)/(v*(.983729*v+.4329510)+.238081);return mat3(1.60475,-.10208,-.00327,-.53108,1.10813,-.07276,-.07367,-.00605,1.07602)*v;}
void main(){vec2 e=1./vec2(textureSize(uT,0));vec2 q=vT-.5;
 vec3 c=textureLod(uT,vT,0.).rgb;vec3 n=textureLod(uT,vT+vec2(0,e.y),0.).rgb,s=textureLod(uT,vT-vec2(0,e.y),0.).rgb,w=textureLod(uT,vT-vec2(e.x,0),0.).rgb,a=textureLod(uT,vT+vec2(e.x,0),0.).rgb;
 vec3 mn=min(c,min(min(n,s),min(w,a))),mx=max(c,max(max(n,s),max(w,a)));c=clamp(c+(c*4.-n-s-w-a)*.17,mn*.9,mx*1.06);
 vec4 r=textureLod(uP,vT,0.);c=c*(1.-r.a*.5)+r.rgb;
 c=mix(c,textureLod(uB,vT,0.).rgb,uBloom);
 float L=texelFetch(uE,ivec2(0),0).r;float ex=.19/pow(max(L,.0012),.80)*uBias;c*=ex;
 c*=1.-uVig*dot(q,q)*1.15;
 float l=lum(c);c=mix(c*uShTint,c*uHiTint,smoothstep(.03,.75,l));c=mix(vec3(lum(c)),c,uSat);
 c=sat(aces(c*1.28));c=pow(c,vec3(1./2.2));c=mix(c,c*c*(3.-2.*c),uCon);
 float g=h21(gl_FragCoord.xy+fract(uTime)*771.)+h21(gl_FragCoord.xy*1.3+fract(uTime*1.7)*331.)-1.;c+=g*.021*(1.-.6*lum(c));
 o=vec4(c,1);}`;
