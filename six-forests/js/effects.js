// Everything that moves through the air: rain and its splashes, drips from the canopy, snow, blown leaves,
// fireflies, lightning, and a flock of birds.
//
// Falling things are never simulated. Each one is a formula of time, so thousands can be placed on the GPU.
// A raindrop is defined by the spot where it lands: its height falls at a constant speed, and the wind only tilts
// the line it comes down along. The splash is drawn from the same numbers, so it appears where and when the drop hits.
import * as THREE from 'three';
import {COMMON} from './glsl.js';
import {rng} from './noise.js';

const V=COMMON+/*glsl*/`
attribute vec4 iS;uniform float uAmt,uShut,uCocK,uFocD,uFly,uFlown;uniform vec2 uRes,uDrift;uniform vec3 uCamV;
varying vec2 vU;varying vec3 vP,vC;varying float vA,vT,vS;flat varying float vR;
float sunTap(vec3 P){if(uShadowOn<.5)return 1.;vec3 c=(uM0*vec4(P,1.)).xyz,d=abs(c-.5);if(max(d.x,max(d.y,d.z))<.49)return textureLod(uS0,c,0.);
  c=(uM1*vec4(P,1.)).xyz;d=abs(c-.5);return max(d.x,max(d.y,d.z))<.49?textureLod(uS1,c,0.):.6;}
// light a drop or flake sends to the eye. wd: how much sun it scatters every way, fw and pw: how strongly and narrowly it throws it forward
vec3 lit(vec3 P,float can,float wd,float fw,float pw){vec3 e=normalize(P-uCam);float c=max(dot(e,uL),0.);
  vec3 L=uAmb[2]*(1.-.55*can)*.85+(uAmb[0]+uAmb[1]+uAmb[4]+uAmb[5])*.07+uFlash*vec3(.8,.9,1.2)*(.5+.5*max(dot(-e,uFlD),0.));
  L+=uSun*sunTap(P)*cloudSh(P)*terrSh(P)*(wd+fw*pow(c,pw));
  if(uLampOn>.01)for(int i=0;i<4;i++){vec3 l=uLamp[i].xyz-P;float q=dot(l,l);if(q<200.)L+=vec3(1.,.52,.2)*uLampOn*uLamp[i].w*pow(sat(1.-q/200.),2.)/(q+.3)*(.10+.5*pow(max(dot(e,normalize(l)),0.),4.));}
  return L;}
float cold(vec2 b){return max(textureLod(uBA,bUV(b),0.).a,smoothstep(70.,105.,hAt(b)));} // where rain falls as snow
float soft(float d){return min(uCocK*abs(d-uFocD)/max(d,.05),uRes.y*.03)*uPix*d;} // radius of the out-of-focus blur, in metres
// a rounded streak from p back along its path, always turned to face the camera
void streak(vec3 p,vec3 v,float w){vec3 r=v-uCamV;float sp=length(r);vec3 u=r/max(sp,1e-4),f=p-uCam,s=cross(u,f);float l=length(s),fl=length(f),len=sp*uShut;
  s=l>1e-5?s/l:vec3(1.,0.,0.);vec3 e=-normalize(cross(f,s)+vec3(0.,1e-6,0.));vS=len*l/max(fl,1e-4)*.5/w;vU=vec2(position.x,position.y*(vS+1.));
  vP=p-u*len*(position.y*.5+.5)+s*position.x*w+e*position.y*w;}
#ifdef BX
#define RB 18.
struct Drop{vec3 p,v;float g,age,big,can,id;vec2 b;};
#ifndef DRIP
// each seed is an endless column of drops 18 m apart; top picks the one just below that height
Drop drop(float top){Drop o;o.big=fract(iS.w*61.);float fall=6.4+2.8*o.big,s=iS.z*RB-fall*uTime,n=floor((top-s)/RB),y=s+n*RB;
  vec3 h=hash32(vec2(mod(n,4096.),iS.w*977.));o.id=h.z;o.b=uCam.xz+(fract(iS.xy+h.xy-uCam.xz/BX)-.5)*BX;
  o.g=max(hAt(o.b),0.);o.can=textureLod(uBB,bUV(o.b),0.).b;o.age=(o.g-y)/fall;
  vec2 tilt=uWind.xy*uWind.z*1.25/fall*(.45+1.1*gust(o.b));o.p=vec3(o.b-tilt*(y-o.g),y).xzy;o.v=vec3(tilt.x,-1.,tilt.y)*fall;return o;}
#else
// drips let go of a leaf, pick up speed, and keep coming after the rain has stopped
Drop drop(float top){Drop o;float T=2.6+4.*iS.w,c=uTime/T+iS.z,n=floor(c),t=(c-n)*T;vec3 h=hash32(vec2(mod(n,4096.),iS.w*977.));o.big=1.;o.id=h.z;
  o.b=uCam.xz+(fract(iS.xy+h.xy-uCam.xz/BX)-.5)*BX;o.g=max(hAt(o.b),0.);o.can=textureLod(uBB,bUV(o.b),0.).b;
  float H=3.+9.*fract(h.z*57.),tl=8.5/9.81*acosh(exp(H*9.81/72.25)),e=min(t,tl)*9.81/8.5,y=o.g+H-72.25/9.81*log(cosh(e)),v=8.5*tanh(e);
  o.age=t-tl;vec2 tilt=uWind.xy*uWind.z*.12;o.p=vec3(o.b-tilt*(y-o.g),y).xzy;o.v=vec3(tilt.x,-1.,tilt.y)*v;return o;}
#endif
#endif
void main(){vU=position.xy;vA=1.;vT=vS=vR=0.;vC=vec3(1.);float keep=1.;
#if K==0
  Drop o=drop(uCam.y+RB*.5);
  #ifdef DRIP
  keep=step(o.id,uAmt*smoothstep(.15,.7,o.can))*step(o.age,0.);float dia=.0050,gain=.55;
  #else
  keep=step(o.id,uAmt*(1.-.6*o.can))*step(o.g,o.p.y);float dia=.0014+.0024*o.big,gain=.62;
  #endif
  keep*=step(cold(o.b),.35+.3*o.big);float d=distance(o.p,uCam),px=uPix*d,w=sqrt(dia*dia*.25+px*px*.5+pow(soft(d),2.));
  vA=gain*dia*.5/w;vA=vA/(1.+2.2*vA)*smoothstep(BX*.5,BX*.38,distance(o.p.xz,uCam.xz))*smoothstep(.45,1.3,d)*smoothstep(RB*.5,RB*.4,abs(o.p.y-uCam.y));
  streak(o.p,o.v,w);if(keep>.5)vC=lit(o.p,o.can,.04,2.6,7.);
#elif K==1
  Drop o=drop(hAt(uCam.xz)+3.);float lake=step(hAt(o.b),0.);
  #ifdef DRIP
  keep=step(o.id,uAmt*smoothstep(.15,.7,o.can));float life=.34,size=.095;
  #else
  keep=step(o.id,uAmt*(1.-.6*o.can));float life=(.17+.12*o.big)*(1.+.5*lake),size=.034+.036*o.big;
  #endif
  vT=o.age/life;vR=(o.id*9.+.1)*(1.-2.*lake);keep*=step(0.,vT)*step(vT,1.)*step(cold(o.b),.5);
  vec3 p=vec3(o.b.x,o.g+.004,o.b.y),s=normalize(cross(p-uCam,vec3(0.,1.,0.)));float d=distance(p,uCam);
  vU=vec2(position.x*1.15,position.y*.55+.5);vS=max(.055,1.1*uPix*d/size);vA=.8*min(1.,.08/vS)*smoothstep(BX*.5,BX*.3,distance(p.xz,uCam.xz))*smoothstep(.25,.6,d);
  vP=p+(s*vU.x+vec3(0.,1.,0.)*(vU.y-.03))*size;if(keep>.5)vC=lit(p,o.can,.06,2.,6.);
#elif K==2
  float k=fract(iS.w*61.),k2=fract(iS.w*13.7),fall=.75+.75*k,a=iS.w*60.,c=.8+.4*k2,tb=min(uFly*.07,.7);vec3 bx=vec3(SX,SY,SX),off=vec3(uWind.x*uFlown*c,-fall*uTime,uWind.y*uFlown*c);
  vec3 p=uCam+(fract(iS.xyz+(off-uCam)/bx)-.5)*bx;vec2 q=vec2(uTime*(.9+.6*k2)+a,uTime*(.7+.5*k)+a*1.7);
  p+=vec3(sin(q.x)*.22,sin(q.y*1.6)*.07,cos(q.y)*.22);p.y+=tb*sin(q.y*1.9);p.xz+=uWind.xy*uWind.z*gust(p.xz)*1.6;
  vec3 v=vec3(uWind.x*uFly*c+cos(q.x)*.2,-fall+tb*1.9*(.7+.5*k)*cos(q.y*1.9),uWind.y*uFly*c-sin(q.y)*.2);
  float can=textureLod(uBB,bUV(p.xz),0.).b;keep=step(fract(iS.w*7.77),max(uAmt,uRain*smoothstep(.35,.7,cold(p.xz)))*(1.-.45*can))*step(max(hAt(p.xz),0.),p.y);
  float r=(.0024+.0056*k2*k2)*mix(1.4,.8,smoothstep(.2,1.,uWind.z)),d=distance(p,uCam),px=uPix*d,w=sqrt(r*r+px*px*.45+pow(soft(d),2.));
  vA=min(1.,1.15*r*r/(w*w)+.25*r/w)*smoothstep(SX*.5,SX*.36,distance(p.xz,uCam.xz))*smoothstep(SY*.5,SY*.38,abs(p.y-uCam.y))*smoothstep(.3,.9,d);vT=r/w;vR=k*6.;
  streak(p,v,w);vA/=1.+.34*vS;if(keep>.5)vC=lit(p,can,.13,.45,5.)*1.4;
#elif K==3
  // loose snow streaming along the ground in a strong wind
  float k=.55+.35*fract(iS.w*61.);vec2 b=uCam.xz+(fract(iS.xy+(uWind.xy*uFlown*k-uCam.xz)/30.)-.5)*30.;b+=vec2(-uWind.y,uWind.x)*sin(uTime*1.3+iS.w*50.)*.25;
  float g=hAt(b),gs=gust(b*1.7);vec3 p=vec3(b.x,max(g,0.)+.02+.5*iS.z*iS.z*(.4+gs),b.y),v=vec3(uWind.x,0.,uWind.y)*uFly*k;v.y=(hAt(b+uWind.xy*.5)-g)*2.*uFly*k;
  keep=step(fract(iS.w*7.77),uAmt*(.25+1.3*gs))*step(.05,g)*step(.35,max(uSnow,cold(b)));
  float d=distance(p,uCam),px=uPix*d,w=sqrt(.000025+px*px*.5+pow(soft(d),2.));vA=.32*min(1.,.006/w)*smoothstep(15.,9.,d)*smoothstep(.3,.9,d);streak(p,v,w);if(keep>.5)vC=lit(p,textureLod(uBB,bUV(b),0.).b,.13,.35,5.);
#elif K==4
  float k=fract(iS.w*17.),k2=fract(iS.w*53.),a=iS.w*80.;vec3 bx=vec3(38.,15.,38.),off=vec3(0.,-(.7+.55*k)*uTime,0.);off.xz=uDrift*(1.5+.9*k2)+uWind.xy*.15*uTime;
  vec3 p=uCam+(fract(iS.xyz+(off-uCam)/bx)-.5)*bx;float gy=max(hAt(p.xz),0.);
  p.xz+=vec2(sin(uTime*1.4+a),cos(uTime*1.1+a*1.3))*(.35+.4*k)+uWind.xy*gust(p.xz)*uWind.z*2.2;p.y+=sin(uTime*2.2+a*2.)*.12+uWind.z*uWind.z*gust(p.xz*1.7)*1.1*step(.6,k2);
  vec4 A=textureLod(uBA,bUV(p.xz),0.),B=textureLod(uBB,bUV(p.xz),0.);float r=fract(iS.w*911.)*(A.g+A.b+B.g+.0001);bool maple=r<A.g,petal=r>=A.g+A.b;
  keep=step(k2,(A.g*.75+A.b*.45+B.g*1.4)*(.02+uWind.z*.82))*step(gy+.02,p.y);
  float t1=uTime*(2.+k*3.5)+a,t2=uTime*(1.3+k2)+a*2.;vec3 X=vec3(cos(t1),sin(t1)*sin(t2),sin(t1)*cos(t2)),Y=normalize(cross(X,vec3(sin(t2),cos(t2),.3))),N=cross(X,Y);
  float sz=(petal?.015:maple?.052:.032)*(.75+.5*k),d=distance(p,uCam),s0=sz,ce=floor(fract(iS.w*331.)*(maple?15.99:5.99));
  vC=petal?mix(vec3(.72,.40,.47),vec3(.86,.66,.70),k):vec3(.7+.5*k);vT=petal?15.:maple?12.:13.;
  vec2 q=position.xy;vU=petal?q*.5+.5:(vec2(mod(ce,4.),3.-floor(ce/4.))+q*.48+.5)/4.;sz=max(sz,uPix*d*1.5);vA=smoothstep(19.,13.,d)*smoothstep(.5,1.2,d)*min(1.,.25+.9*s0/sz);
  vP=p+(X*q.x+Y*q.y+N*(q.x*q.x*.35-q.y*q.y*.2))*sz;if(dot(N,uCam-p)<0.)N=-N;
  if(keep>.5){float nl=dot(N,uL),fwd=pow(max(dot(normalize(p-uCam),uL),0.),4.);vC*=ambient(N)*(1.-.4*B.b)*(petal?1.25:1.)+uFlash*vec3(.75,.85,1.2)*.5+uSun*sunTap(p)*cloudSh(p)*terrSh(p)*(max(nl,0.)*.32+max(-nl,0.)*(petal?.34:.22)+fwd*(petal?.55:.30));}
#elif K==5
  vec3 q=fract(iS.xyz-uCam/vec3(70.,9.,70.))-.5,p=uCam+q*vec3(70.,9.,70.);float a=iS.w*70.;p.xz+=vec2(sin(uTime*.45+a)+sin(uTime*1.1+a*3.)*.35,cos(uTime*.38+a*1.7)+cos(uTime*.9+a)*.35)*1.3;p.y=max(hAt(p.xz),0.)+.35+iS.y*2.6+sin(uTime*.7+a)*.35;
  vec4 A=textureLod(uBA,bUV(p.xz),0.),B=textureLod(uBB,bUV(p.xz),0.);keep=step(fract(iS.w*37.),B.r*1.1+A.r*.45+A.b*.35+B.g*.35)*step(.01,uAmt);float bl=pow(sat(sin(uTime*(.9+fract(iS.w*7.)*.7)+a)),5.);
  float d=distance(p,uCam);vec3 f=normalize(p-uCam),s=normalize(cross(f,vec3(0.,1.,0.))),u=cross(s,f);float w=max(.026,uPix*d*2.2)+soft(d);vA=bl*uAmt*min(1.,.05/w)*smoothstep(35.,26.,d);vP=p+(s*position.x+u*position.y)*w;
#endif
  gl_Position=projectionMatrix*viewMatrix*vec4(vP,1.);if(keep<.5||vA<=.002)gl_Position=vec4(2.,2.,2.,0.);}`;

const F=/*glsl*/`precision highp float;precision highp sampler2DArray;
uniform sampler2D uDist;uniform vec2 uRes;uniform vec3 uCam;varying vec2 vU;varying vec3 vP,vC;varying float vA,vT,vS;flat varying float vR;
float sat01(float x){return clamp(x,0.,1.);}
#if K==4
uniform sampler2DArray uLeaf;
#endif
void main(){float d=distance(vP,uCam);if(d>abs(texture(uDist,gl_FragCoord.xy/uRes).a)+.02)discard;float a=vA,add=0.;vec3 col=vC;
#if K==0||K==3
  float r=length(vec2(vU.x,max(abs(vU.y)-vS,0.)));a*=max(1.-r*r,0.);
#elif K==1
  // a crown of droplets on short arcs, and the rim they were thrown from; on open water a jet springs back up
  float t=vT,e=0.;for(int i=0;i<6;i++){float h=fract(sin(vR+float(i)*12.99)*43758.5),h2=fract(h*57.31+vR);
    vec2 c=vec2((float(i)*.4-1.)*(.35+.6*h)*t,(1.5+1.3*h2)*t-2.4*t*t);e=max(e,smoothstep(vS,vS*.35,length(vU-c)));}
  if(vR<0.)e=max(e,smoothstep(vS*1.2,vS*.3,abs(vU.x))*step(vU.y,.95*sin(3.14*clamp((t-.15)/.85,0.,1.))));
  a*=max(e,smoothstep(.13,.02,abs(abs(vU.x)-.10-.42*t))*smoothstep(.42*(1.-t)+.04,0.,vU.y)*.8*(1.-t))*(1.-t*t);
#elif K==2
  vec2 q=vec2(vU.x,sign(vU.y)*max(abs(vU.y)-vS,0.));float an=atan(q.y,q.x+1e-6),kf=vT/(1.+vS*.7),r=length(q)*(1.+kf*(.20*sin(an*3.+vR)+.13*sin(an*7.+vR*2.7)+.08)),en=abs(vU.y)/(vS+1.);
  a*=mix(smoothstep(1.,0.,r),smoothstep(1.,.5,r)*.9,kf)*(1.-sat01(vS*.5)*en*en*en*.85); // a fast flake is a soft smear, a slow one keeps its ragged edge
#elif K==4
  vec4 t=texture(uLeaf,vec3(vU,vT));a*=smoothstep(.35,.6,t.a);col*=vT>14.5?vec3(mix(.45,1.45,t.r)):pow(t.rgb,vec3(2.2));
#elif K==5
  float r=length(vU);a*=exp(-r*r*5.)*smoothstep(1.,.7,r);col=vec3(.75,1.,.16)*.16;add=1.;
#endif
  if(a<.002)discard;gl_FragColor=vec4(col*a,a*(1.-add));}`;

// Rain too far off to draw drop by drop: thin streaks on five shells around the camera, hidden behind whatever is nearer
const VEIL=COMMON+/*glsl*/`
uniform sampler2D uDist;uniform mat4 uInv;uniform float uAmt;varying vec2 vUv;
void main(){vec4 q=uInv*vec4(vUv*2.-1.,.5,1.);vec3 d=normalize(q.xyz/q.w);float sd=abs(texture(uDist,vUv).a),hl=length(d.xz);if(hl<.12)discard;
  float az=atan(d.z,d.x)/6.28318+.5,a=0.;vec2 tg=vec2(-d.z,d.x)/hl;
  for(int i=0;i<5;i++){float D=13.*pow(1.62,float(i)),R=D/hl,vis=smoothstep(0.,D*.22,sd-R);if(vis<=0.)break;vec3 P=uCam+d*R;
    float cw=.10+.011*D,nC=floor(6.28318*D/cw);cw=6.28318*D/nC;float sl=dot(uWind.xy*uWind.z*.16*(.45+1.1*gust(P.xz)),tg);
    float u=az*nC+sl*(P.y-uCam.y)/cw,id=floor(u);vec3 h=hash32(vec2(mod(id,nC),float(i)*7.3+1.7));float L=1.1+.9*h.y,v=(P.y+8.4*(.85+.3*h.x)*uTime)/L+h.z*17.,row=floor(v);vec3 g=hash32(vec2(mod(id,nC)+mod(row,997.)*1.37,mod(row,991.)*.73+float(i)*3.1));
    float px=uPix*R,wd=sqrt(.0000022+px*px*.55),x=abs(fract(u)-.2-.6*g.x)*cw/wd,ln=min(.34/L,.7),y=(fract(v)-g.y*(1.-ln))/ln;
    vec4 A=textureLod(uBA,bUV(P.xz),0.);float sheet=.35+1.3*smoothstep(.38,.62,textureLod(uNoise,vec3(P.xz*.010-uGust.xz*.010,.13),0.).r);
    a+=max(1.-x*x,0.)*sat(y*4.)*sat((1.-y)*4.)*vis*step(g.z,uAmt*(1.-.5*textureLod(uBB,bUV(P.xz),0.).b))*sheet*step(A.a,.5)*.0030/wd*exp(-R*.006);}
  a=min(a*smoothstep(.12,.4,hl)*.62,.6);if(a<.002)discard;float c=max(dot(d,uL),0.);
  vec3 col=uAmb[2]*.8+(uAmb[0]+uAmb[1]+uAmb[4]+uAmb[5])*.08+uSun*(.02+1.3*pow(c,7.))*(1.-.8*uCover)+uFlash*vec3(.8,.9,1.2)*.7;gl_FragColor=vec4(col*a,a);}`;

// Snow too far off to draw flake by flake: five upright sheets lying along the wind, near to far on whichever side is in view.
// Everything on a sheet moves with the wind, so nothing shears; thicker curtains pass through, and streamers run along the ground.
const FLURRY=COMMON+/*glsl*/`
uniform sampler2D uDist;uniform mat4 uInv;uniform float uAmt,uFly,uFlown,uShut;varying vec2 vUv;
void main(){vec4 q=uInv*vec4(vUv*2.-1.,.5,1.);vec3 d=normalize(q.xyz/q.w);float sd=abs(texture(uDist,vUv).a),blow=smoothstep(2.5,9.,uFly);
  vec2 wd=normalize(uWind.xy),sw=vec2(-wd.y,wd.x);float al=dot(d.xz,wd),ac=dot(d.xz,sw),x0=dot(uCam.xz,wd),a=0.,mist=0.;
  float sp=length(vec2(uFly,1.1)),L=min(sp*uShut,.55);vec2 e=vec2(uFly,-1.1)/sp;
  for(int i=0;i<5;i++){float fi=float(i),z=pow(1.62,fi),R=6.5*z/max(abs(ac),.02),vis=smoothstep(0.,1.+z,sd-R)*smoothstep(95.,55.,R);if(vis<=0.)break;
    vec3 P=uCam+d*R;vec2 X=vec2(x0+al*R,P.y),c=vec2(max(.40*z,L*1.7),.17*z),F=vec2(uFlown*(.92+.05*fi),-uTime*(1.+.07*fi));
    float amt=max(uAmt,uRain*smoothstep(.35,.7,max(textureLod(uBA,bUV(P.xz),0.).a,smoothstep(70.,105.,P.y))));if(amt<.02)continue;
    float s=smoothstep(.34,.64,textureLod(uNoise,vec3((X.x-uFlown)*.011+fi*.37,X.y*.028,.13+fi*.17),0.).r);
    vec2 u=(X-F)/c+fi*vec2(17.3,5.1);u.x+=hash12(vec2(mod(floor(u.y),1777.),fi*7.+3.))*9.;vec2 id=floor(u);vec3 h=hash32(mod(id,1777.)+fi*31.);float h2=fract(h.z*91.7+h.x*13.3),px=uPix*R,r=.0025+.0035*h.x,w=sqrt(r*r+px*px*.5),l=L*(.4+.6*h2);
    vec2 m=min((abs(e)*l*.5+w*1.5)/c,.5),o=(fract(u)-.5-(h.xy-.5)*(1.-2.*m))*c;o.x+=sin(uTime*(.8+h.z)+h.y*6.3)*.06*(1.-blow);
    float k=max(abs(dot(o,e))-l*.5,0.),n=dot(o,vec2(-e.y,e.x));
    a+=exp(-(k*k+n*n)/(w*w))*vis*step(h.z,amt*mix(.55,.35+.9*s,blow))*min(1.,r/w)*mix(.85,.16+.44*h2*h2,blow);
    mist+=vis*blow*amt*s*(.03+.13*smoothstep(.42,.78,textureLod(uNoise,vec3((X.x-uFlown*1.1)*.043,X.y*.19,fi*.29+.5),0.).g));}
  if(blow>.01&&sd<75.){vec3 P=uCam+d*sd;float hh=P.y-hAt(P.xz);if(hh<1.6&&P.y>.05){vec2 g=vec2(dot(P.xz,wd),dot(P.xz,sw)+hh*.7);
    float n=textureLod(uNoise,vec3((g.x-uFlown*.75)*.045,g.y*.23,.3),0.).r*.62+textureLod(uNoise,vec3((g.x-uFlown*.9)*.16,g.y*.8,.7),0.).g*.38;
    mist+=blow*max(uSnow,textureLod(uBA,bUV(P.xz),0.).a)*smoothstep(.44,.70,n)*exp(-max(hh,0.)*2.2)*.5*smoothstep(75.,30.,sd)*smoothstep(.5,2.5,sd);}}
  a=min(1.-(1.-min(a,.9))*(1.-min(mist,.75)),.92);if(a<.003)discard;float cs=max(dot(d,uL),0.);
  vec3 col=uAmb[2]*.85+(uAmb[0]+uAmb[1]+uAmb[4]+uAmb[5])*.08+uSun*(.10+.4*pow(cs,5.))*(1.-.8*uCover)+uFlash*vec3(.8,.9,1.2)*.6;gl_FragColor=vec4(col*1.25*a,a);}`;

export function makeEffects(U,shared,quality){
  const scene=new THREE.Scene(),r=rng(17),val=v=>({value:v}),A={rain:val(0),drip:val(0),snow:val(0),drift:val(0),leaf:val(1),fire:val(0)},parts=[];
  const X={uShut:val(.02),uCocK:val(0),uFocD:val(10),uDrift:val(new THREE.Vector2()),uCamV:val(new THREE.Vector3()),uFly:val(0),uFlown:val(0)};
  const blend={side:THREE.DoubleSide,transparent:true,depthTest:false,depthWrite:false,blending:THREE.CustomBlending,blendSrc:THREE.OneFactor,blendDst:THREE.OneMinusSrcAlphaFactor,blendSrcAlpha:THREE.ZeroFactor,blendDstAlpha:THREE.OneFactor};
  const seeds=n=>{n=n*quality|0;const a=new Float32Array(n*4);for(let i=0;i<a.length;i++)a[i]=r();return new THREE.InstancedBufferAttribute(a,4)};
  const put=(name,s,defines,min=.01)=>{const g=new THREE.InstancedBufferGeometry();g.setAttribute('position',new THREE.Float32BufferAttribute([-1,-1,0,1,-1,0,1,1,0,-1,1,0],3));g.setIndex([0,1,2,0,2,3]);g.setAttribute('iS',s);g.instanceCount=s.count;
    const m=new THREE.Mesh(g,new THREE.ShaderMaterial({uniforms:{...U,...shared,...X,uAmt:A[name]},defines,vertexShader:V,fragmentShader:F,...blend}));m.frustumCulled=false;m.renderOrder=parts.length;scene.add(m);parts.push({m,amt:A[name],min});return m};
  const veil=(name,f,min)=>{const g=new THREE.BufferGeometry();g.setAttribute('position',new THREE.Float32BufferAttribute([-1,-1,0,3,-1,0,-1,3,0],3));const m=new THREE.Mesh(g,new THREE.ShaderMaterial({uniforms:{...U,...shared,...X,uAmt:A[name]},vertexShader:'varying vec2 vUv;void main(){vUv=position.xy*.5+.5;gl_Position=vec4(position.xy,0.,1.);}',fragmentShader:f,...blend}));m.frustumCulled=false;m.renderOrder=parts.length;scene.add(m);parts.push({m,amt:A[name],min});return m};
  veil('rain',VEIL,.02);
  const near=seeds(8500),dr=seeds(1800);
  put('rain',seeds(20000),{K:0,BX:'44.'});put('rain',near,{K:0,BX:'13.'});put('rain',near,{K:1,BX:'13.'});
  put('drip',dr,{K:0,BX:'26.',DRIP:1});put('drip',dr,{K:1,BX:'26.',DRIP:1});
  const flakes=[veil('snow',FLURRY,.01),put('snow',seeds(70000),{K:2,SX:'56.',SY:'24.'}),put('snow',seeds(21000),{K:2,SX:'16.',SY:'10.'})];put('drift',seeds(3500),{K:3});
  put('leaf',seeds(15000),{K:4});put('fire',seeds(650),{K:5});
  // lightning: a jagged path that forks on its way down
  const cap=700,bp=new Float32Array(cap*18),bg=new THREE.BufferGeometry();bg.setAttribute('position',new THREE.BufferAttribute(bp,3));const bl=new THREE.Mesh(bg,new THREE.ShaderMaterial({uniforms:{...U,...shared,uBolt:val(0)},
    vertexShader:'varying vec3 vP;void main(){vP=position;gl_Position=projectionMatrix*viewMatrix*vec4(position,1.);}',fragmentShader:'uniform sampler2D uDist;uniform vec2 uRes;uniform vec3 uCam;uniform float uBolt;varying vec3 vP;void main(){if(distance(vP,uCam)>abs(texture(uDist,gl_FragCoord.xy/uRes).a))discard;gl_FragColor=vec4(vec3(.75,.85,1.3)*26.*uBolt,0.);}',
    ...blend,blendDst:THREE.OneFactor}));
  bl.frustumCulled=false;bl.visible=false;bl.renderOrder=-1;scene.add(bl);
  const strike=(cam,x,z,ground)=>{let k=0;const side=new THREE.Vector3(z-cam.z,0,cam.x-x).normalize();
    const seg=(a,b,w)=>{if(k>=cap)return;const s=side.clone().multiplyScalar(w);[[a,-1],[a,1],[b,1],[a,-1],[b,1],[b,-1]].forEach(([p,q],i)=>{bp[k*18+i*3]=p.x+s.x*q;bp[k*18+i*3+1]=p.y;bp[k*18+i*3+2]=p.z+s.z*q});k++};
    const run=(p,end,w,depth)=>{const n=depth?14:46,st=(p.y-end)/n;for(let i=0;i<n&&k<cap;i++){const j=st*.75,q=p.clone().add(new THREE.Vector3((Math.random()-.5)*j*2,-st,(Math.random()-.5)*j*2));if(depth)q.addScaledVector(side,depth*st*.6);seg(p,q,w*(depth?1-i/n:1));p=q;if(depth<1&&depth>-1&&Math.random()<.16)run(p.clone(),p.y-(p.y-end)*(.2+Math.random()*.4),w*.45,Math.random()<.5?-1:1)}};
    run(new THREE.Vector3(x,960,z),ground,1.7,0);bg.setDrawRange(0,k*6);bg.attributes.position.needsUpdate=true};
  // s: rain, snow, wet, wind, night, cover (snow on the ground), vel (camera velocity), coc and focus from the lens
  const update=(dt,s)=>{A.rain.value=Math.pow(s.rain,.8);A.snow.value=s.snow;A.drip.value=s.wet*(s.rain>.05?.9:.7)*(1-s.cover);A.drift.value=THREE.MathUtils.smoothstep(s.wind,.7,1.35);A.fire.value=s.night*(1-s.rain)*(1-s.cover);
    X.uDrift.value.x+=dt*U.uWind.value.x*s.wind;X.uDrift.value.y+=dt*U.uWind.value.y*s.wind;
    const fly=1.7*s.wind+2.5*Math.pow(s.wind,3.5);X.uFly.value=fly;X.uFlown.value+=dt*fly; // metres a second: a flake idles in a breeze and tears past in a gale
    X.uCocK.value=s.coc;X.uFocD.value=s.focus;X.uCamV.value.copy(s.vel);
    X.uShut.value+=(Math.min(1/24,Math.max(1/55,dt))-X.uShut.value)*.1; // streaks as long as the frame, so they join up at low frame rates
    for(const p of parts)p.m.visible=p.amt.value>p.min;const th=.42+.58*THREE.MathUtils.smoothstep(s.wind,.6,1.35);
    for(const m of flakes){m.visible=s.snow>.01||s.rain>.02&&s.chill>.05;const g=m.geometry;if(g.isInstancedBufferGeometry)g.instanceCount=g.attributes.iS.count*th|0}}; // a blizzard carries more than twice the flakes
  return{scene,bolt:bl,strike,update,parts,X};
}

export function makeBirds(U){
  const g=new THREE.InstancedBufferGeometry();// body, two wings, tail
  g.setAttribute('position',new THREE.Float32BufferAttribute([0,0,.32, .06,0,0, 0,0,-.3, -.06,0,0,  0,0,.12, 0,0,-.12, .42,0,-.02, .85,0,-.2,  0,0,.12, 0,0,-.12, -.42,0,-.02, -.85,0,-.2,  .1,0,-.48, -.1,0,-.48],3));
  g.setIndex([0,1,2,0,2,3, 4,6,5, 6,7,5, 8,9,10, 10,9,11, 2,12,13]);const n=46,a=new Float32Array(n*4),r=rng(6);for(let i=0;i<a.length;i++)a[i]=r();g.setAttribute('iS',new THREE.InstancedBufferAttribute(a,4));g.instanceCount=n;
  const m=new THREE.Mesh(g,new THREE.ShaderMaterial({side:THREE.DoubleSide,blending:THREE.NoBlending,uniforms:{...U},vertexShader:COMMON+/*glsl*/`attribute vec4 iS;varying vec3 vP;
  vec3 path(float t,float k){float a=t*.045+k*2.1;return vec3(cos(a)*(150.+k*90.)+sin(a*2.3)*70.,62.+k*20.+sin(a*3.1)*11.,sin(a)*(150.+k*90.)+cos(a*1.7)*80.);}
  void main(){float k=floor(iS.w*3.);float t=uTime+iS.x*1.6;vec3 c=path(t,k),f=normalize(path(t+.4,k)-c);vec3 s=normalize(cross(vec3(0.,1.,0.),f)),u=cross(f,s);
  c+=s*(iS.y-.5)*26.+u*(iS.z-.5)*9.+s*sin(uTime*.7+iS.w*30.)*1.4;float fl=sin(uTime*(8.+iS.x*3.)+iS.y*20.)*(.4+.6*smoothstep(-.3,.4,sin(uTime*.6+iS.z*20.)));vec3 p=position*1.15;float w=abs(p.x);p.y+=w*fl*.75-w*w*fl*.2;
  vP=c+s*p.x+u*p.y+f*p.z;gl_Position=projectionMatrix*viewMatrix*vec4(vP,1.);}`,fragmentShader:COMMON+'varying vec3 vP;void main(){gl_FragColor=vec4(vec3(.03)*(uAmb[3]*2.+uAmb[2]*.5+uSun*.12),1.);}'}));
  m.frustumCulled=false;return m;
}
