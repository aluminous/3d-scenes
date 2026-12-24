// Physically based atmosphere, sun and moon paths, stars, aurora, and ray-marched clouds.
import * as THREE from 'three';
import {COMMON,NIGHT} from './glsl.js';
import {clamp} from './noise.js';

// ---- the same single-scattering model on the CPU, used for sun colour and ambient light
const RG=6360,RT=6460,BR=[5.802e-3,13.558e-3,33.1e-3],BM=3.996e-3,BME=4.44e-3,BO=[.65e-3,1.881e-3,.085e-3];
const dens=h=>[Math.exp(-h/8),Math.exp(-h/1.2),Math.max(0,1-Math.abs(h-25)/15)];
const exit=(y,mu)=>{const r=RG+y,b=r*mu;return-b+Math.sqrt(Math.max(0,b*b-r*r+RT*RT))};
export function transmittance(y,mu){
  if(mu<-.12)return[0,0,0];const L=exit(y,mu),n=18,r=RG+y;let a=0,b=0,c=0;
  for(let i=0;i<n;i++){const t0=(i/n)**2*L,t1=((i+1)/n)**2*L,t=(t0+t1)/2,h=Math.sqrt(r*r+t*t+2*r*t*mu)-RG;if(h<-2)return[0,0,0];const d=dens(Math.max(0,h));a+=d[0]*(t1-t0);b+=d[1]*(t1-t0);c+=d[2]*(t1-t0)}
  return[0,1,2].map(k=>Math.exp(-(BR[k]*a+BME*b+BO[k]*c)));
}
function radiance(d,L,E){ // softer sun glow than the visible sky, so ambient light changes smoothly

  const n=8,far=Math.min(exit(.05,Math.max(d[1],.01)),400),cs=d[0]*L[0]+d[1]*L[1]+d[2]*L[2],pr=.0597*(1+cs*cs),g=.5,pm=.1194*(1-g*g)*(1+cs*cs)/((2+g*g)*Math.pow(1+g*g-2*g*cs,1.5));
  const o=[0,0,0],od=[0,0,0];
  for(let i=0;i<n;i++){const t0=(i/n)**2*far,t1=((i+1)/n)**2*far,t=(t0+t1)/2,dt=t1-t0,x=d[0]*t,y=RG+.05+d[1]*t,z=d[2]*t,r=Math.hypot(x,y,z),h=r-RG,q=dens(h);
    const mu=(x*L[0]+y*L[1]+z*L[2])/r,T=transmittance(h,mu);
    for(let k=0;k<3;k++){od[k]+=(BR[k]*q[0]+BME*q[1]+BO[k]*q[2])*dt;o[k]+=E[k]*Math.exp(-od[k])*(T[k]*(BR[k]*q[0]*pr+BM*q[1]*pm)+T[k]*.02*BR[k]*q[0]*4)*dt}}
  const f=clamp((.04-L[1])/.09)*clamp((d[1]-.06)/.34);return[o[0]*(1-.36*f),o[1]*(1+.04*f),o[2]*(1+.24*f)]; // ozone and light bounced many times keep a twilight sky blue, not violet
}
// Light that has bounced more than once keeps the sky glowing long after sunset: orange at the horizon, then yellow, teal and deep blue.
// Stops are [height, r, g, b], for the sunset side and for the side facing it
const TWI_S=[[0,3,.98,.16],[.11,2.5,1.05,.24],[.20,1.45,1.12,.56],[.33,.50,.86,.80],[.58,.17,.44,.80],[1,.08,.21,.54]],TWI_W=[[0,.17,.30,.56],[.10,.30,.31,.50],[.20,.22,.31,.58],[.45,.12,.29,.64],[1,.08,.21,.54]];
const twiA=y=>y>.06||y<-.37?0:.062*Math.exp(y*14)*clamp((.06-y)/.11)*clamp((y+.37)/.07);
function twilight(d,L){const A=twiA(L[1]);if(!A)return[0,0,0];const e=Math.max(d[1],0)*(1-1.2*Math.min(L[1],0)),c=(d[0]*L[0]+d[2]*L[2])/(Math.hypot(d[0],d[2])*Math.hypot(L[0],L[2])+1e-5),a=Math.pow(.5+.5*c,2.5);
  const at=t=>{let i=0;while(i<t.length-2&&e>t[i+1][0])i++;const p=t[i],q=t[i+1],k=clamp((e-p[0])/(q[0]-p[0]));return[1,2,3].map(j=>p[j]+(q[j]-p[j])*k)},s=at(TWI_S),w=at(TWI_W);return[0,1,2].map(k=>A*(w[k]+(s[k]-w[k])*a))}
export const SUN_E=[20,19.4,18.6],MOON_E=[.030,.040,.062];

export function celestial(hour){
  const lat=.76,dec=.2,pos=(H,dc)=>new THREE.Vector3(-Math.cos(dc)*Math.sin(H),Math.sin(lat)*Math.sin(dc)+Math.cos(lat)*Math.cos(dc)*Math.cos(H),-(Math.cos(lat)*Math.sin(dc)-Math.sin(lat)*Math.cos(dc)*Math.cos(H))).normalize();
  const H=(hour-12)/24*Math.PI*2;return{sun:pos(H,dec),moon:pos(H+Math.PI*.94,.1),H};
}
const DIRS=Array.from({length:18},(_,i)=>{const y=(i+.5)/18,r=Math.sqrt(1-y*y),a=i*2.39996;return[Math.cos(a)*r,y,Math.sin(a)*r]});
// Everything the light depends on for one moment: key light, ambient cube, metering hint
export function lighting(hour,cover){
  const c=celestial(hour),s=c.sun,m=c.moon,over=clamp((cover-.62)/.35);
  const Ts=transmittance(.05,s.y),Tm=transmittance(.05,m.y);
  const sunOn=clamp((s.y+.015)/.05),moonOn=clamp((m.y-.02)/.1)*clamp((-.045-s.y)/.11);
  const useSun=s.y>-.03,L=(useSun?s:m).clone();if(L.y<.035){L.y=.035;L.normalize()}
  const key=[0,1,2].map(k=>(useSun?SUN_E[k]*Ts[k]*sunOn:MOON_E[k]*Tm[k]*moonOn*1.6)*(1-.93*over));
  const amb=Array.from({length:6},()=>[0,0,0]),wt=[0,0,0,0,0,0],mean=[0,0,0],glow=[.0011,.0015,.0026];
  const Sa=[s.x,s.y,s.z],Ma=[m.x,m.y,m.z];
  for(const d of DIRS){const a=radiance(d,Sa,SUN_E),b=m.y>-.1&&s.y<.05?radiance(d,Ma,MOON_E):[0,0,0];
    const tw=twilight(d,Sa);for(let k=0;k<3;k++){a[k]=a[k]*1.25+tw[k]+b[k]+glow[k];mean[k]+=a[k]/18}
    const ax=[d[0],-d[0],d[1],-d[1],d[2],-d[2]];for(let i=0;i<6;i++)if(ax[i]>0){wt[i]+=ax[i];for(let k=0;k<3;k++)amb[i][k]+=a[k]*ax[i]}}
  const up=Math.max(0,s.y),g=(mean[0]+mean[1]+mean[2])/3;
  const grey=[.98,1,1.05].map((v,k)=>v*(up*20*.072*(.35+.65*Ts[k])+g*.55));
  const cl=clamp((cover-.1)/.75);
  for(let i=0;i<6;i++)for(let k=0;k<3;k++){let v=amb[i][k]/Math.max(wt[i],1e-4);v=v+(grey[k]*(i===2?1.2:.85)-v)*cl*.85;amb[i][k]=v*(i===2?1:i===3?0:.66)}
  const bounce=[.13,.12,.07];
  for(let k=0;k<3;k++){const e=(key[k]*L.y*.32*(1-cl*.6)+amb[2][k])*bounce[k];amb[3][k]=e*1.5+amb[2][k]*.05;for(const i of[0,1,4,5])amb[i][k]+=e*.6}
  const lum=v=>v[0]*.2126+v[1]*.7152+v[2]*.0722;
  const Th=transmittance(1.2,s.y),cloudSun=[0,1,2].map(k=>s.y>-.045?SUN_E[k]*Th[k]*clamp((s.y+.045)/.04):MOON_E[k]*Tm[k]*moonOn*1.6);
  return{...c,L,key,amb,cloudSun,cirrus:[0,1,2].map(k=>{const t=transmittance(8.5,s.y);return s.y>-.10?SUN_E[k]*t[k]*clamp((s.y+.10)/.05)+MOON_E[k]*Tm[k]*moonOn:MOON_E[k]*Tm[k]*moonOn*1.6}),dark:clamp((-.09-s.y)/.20),key18:.185-.143*Math.pow(clamp((.01-s.y)/.28),.7),stars:clamp((-.035-s.y)/.22),cloudL:(s.y>-.045?s:m).clone(),day:clamp((s.y+.12)/.22),meter:lum(amb[2])*.22+lum(key)*L.y*.035+.0004,useSun};
}

// ---- GPU side
const ATM=/*glsl*/`
uniform vec3 uS,uM,uSE,uME;
const float RG=6360.,RT=6460.;const vec3 BR=vec3(5.802e-3,13.558e-3,33.1e-3),BO=vec3(.65e-3,1.881e-3,.085e-3);
vec3 den(float h){return vec3(exp(-h/8.),exp(-h/1.2),max(0.,1.-abs(h-25.)/15.));}
float ex(float r,float mu){float b=r*mu;return -b+sqrt(max(0.,b*b-r*r+RT*RT));}
vec3 Tr(float r,float mu){if(mu<0.&&r*r*(1.-mu*mu)<(RG-3.)*(RG-3.))return vec3(0.);float L=ex(r,mu);vec3 o=vec3(0.);for(int i=0;i<8;i++){float a=float(i)/8.,b=float(i+1)/8.;a*=a*L;b*=b*L;float t=(a+b)*.5;o+=den(max(0.,sqrt(r*r+t*t+2.*r*t*mu)-RG))*(b-a);}
  return exp(-(BR*o.x+4.44e-3*o.y+BO*o.z));}
vec3 scat(vec3 d,vec3 L,vec3 E){float r0=RG+.05,far=min(ex(r0,d.y),500.),disc=r0*r0*(d.y*d.y-1.)+RG*RG;if(d.y<0.&&disc>0.)far=min(far,-r0*d.y-sqrt(disc));
  float c=dot(d,L),pr=.0597*(1.+c*c),pm=.1194*.36*(1.+c*c)/(2.64*pow(1.64-1.6*c,1.5));vec3 o=vec3(0.),od=vec3(0.);
  for(int i=0;i<22;i++){float a=float(i)/22.,b=float(i+1)/22.;a*=a*far;b*=b*far;float t=(a+b)*.5,dt=b-a;vec3 p=vec3(0.,r0,0.)+d*t;float r=length(p);vec3 q=den(max(0.,r-RG));
    vec3 e=BR*q.x+4.44e-3*q.y+BO*q.z;od+=e*dt;vec3 T=Tr(r,dot(p,L)/r);o+=exp(-od)*(T*(BR*q.x*pr+3.996e-3*q.y*pm)+(T+.015)*.028*BR*q.x*3.)*dt;}
  return o*E*1.25*mix(vec3(1.),vec3(.64,1.04,1.24),sat((.04-L.y)/.09)*sat((d.y-.06)/.34));}`;
const v3=t=>`vec3(${t.slice(1).map(x=>x.toFixed(3))})`,ramp=(n,T)=>`vec3 ${n}=${v3(T[0])};`+T.slice(1).map((t,i)=>`${n}=mix(${n},${v3(t)},sat((e-${T[i][0].toFixed(3)})/${(t[0]-T[i][0]).toFixed(3)}));`).join('');
const TWI=`vec3 twi(vec3 d,vec3 L){float y=L.y;if(y>.06||y<-.37)return vec3(0.);float A=.062*exp(y*14.)*sat((.06-y)/.11)*sat((y+.37)/.07),e=max(d.y,0.)*(1.-1.2*min(y,0.)),c=dot(d.xz,L.xz)/(length(d.xz)*length(L.xz)+1e-5);
  ${ramp('s',TWI_S)}${ramp('w',TWI_W)}return A*mix(w,s,pow(.5+.5*c,2.5));}`;
export const LUT_F=COMMON+ATM+TWI+/*glsl*/`varying vec2 vUv;
void main(){float az=(vUv.x-.5)*2.*PI,v=vUv.y*2.-1.,el=sign(v)*v*v*PI*.5;vec3 d=vec3(cos(az)*cos(el),sin(el),sin(az)*cos(el));
  vec3 c=scat(d,uS,uSE)+twi(d,uS);if(uM.y>-.1&&uS.y<.1)c+=scat(d,uM,uME)*.55;c+=vec3(.0008,.0012,.0024)*(1.-.5*abs(d.y));
  if(d.y<0.)c=mix(c,uAmb[3]+c*.3,smoothstep(0.,-.25,d.y));gl_FragColor=vec4(min(c,vec3(200.)),1.);}`;
export const CLOUD_F=COMMON+/*glsl*/`varying vec2 vUv;uniform vec3 uCL,uCS,uCI;
float cden(vec3 p,float lod){float h=(p.y-CB)/(CT-CB);if(h<0.||h>1.)return 0.;float cv=(cover2(p.xz)-.28)*1.39;if(cv<.01)return 0.;
  vec3 q=vec3(p.xz-uGust.xz*6.,p.y).xzy;float pr=smoothstep(0.,.08,h)*(1.-smoothstep(.22,1.,h/(.22+.78*cv)));float n=textureLod(uNoise,q*.0011,0.).r;float s=cv*pr*1.06-(1.-n)*.62;if(s<=0.)return 0.;
  float e=textureLod(uNoise,q*.0052+vec3(uTime*.0008),0.).g;if(lod<.5){vec3 w=vec3(textureLod(uNoise,q*.0031,0.).r,textureLod(uNoise,q*.0031+.5,0.).r,0.)-.5;e=e*.62+.38*textureLod(uNoise,(q+w*90.)*.0165+vec3(uTime*.002),0.).g;}return sat(s*1.9-(1.-e)*.62*(1.-s*.75));}
float hg(float c,float g){return (1.-g*g)/(4.*PI*pow(1.+g*g-2.*g*c,1.5));}
void main(){vec2 q=vUv*2.-1.;float r2=dot(q,q);if(r2>1.06){gl_FragColor=vec4(0.,0.,0.,1.);return;}vec3 d=normalize(vec3(2.*q.x,max(1.-r2,.02),2.*q.y));
  float t0=(CB-20.)/d.y,t1=(CT-20.)/d.y;t1=min(t1,t0+2600.);vec3 o=vec3(uCam.x,20.,uCam.z);float T=1.;vec3 C=vec3(0.);
  float c=dot(d,uCL),ph=mix(hg(c,.72),hg(c,-.2),.35)+.6*hg(c,.94)*.4;const int N=30;float ds=(t1-t0)/float(N),t=t0+ds*ign(gl_FragCoord.xy);
  vec3 au=uAmb[2]*1.7*(.5+1.1*smoothstep(.3,.7,textureLod(uNoise,vec3((uCam.xz+d.xz/d.y*900.-uGust.xz*6.)*.00045,.62),0.).r)),ad=mix(uAmb[0]+uAmb[1],uAmb[4]+uAmb[5],.5)*.75;
  if(uCover>.02)for(int i=0;i<N;i++){vec3 p=o+d*t;float k=cden(p,0.);if(k>.003){float od=0.;for(int j=1;j<5;j++){float s=float(j*j)*13.;od+=cden(p+uCL*s,1.)*13.*float(2*j-1);}
      od*=.034;float be=exp(-od)*.72+exp(-od*.22)*.28;float pw=1.-exp(-od*2.-.35);float h=(p.y-CB)/(CT-CB);
      vec3 S=uCS*be*ph*pw*2.4+mix(ad,au,smoothstep(0.,.9,h))*(.55+.45*h)*(1.-.45*uCover);float e=exp(-k*ds*.034);C+=T*(1.-e)*S;T*=e;if(T<.01)break;}t+=ds;}
  float hz=exp(-max(t0-1500.,0.)/9000.);vec3 sk=skyLut(d);C=mix(sk*(1.-T),C,hz);
  // cirrus, eight kilometres up: combed into fibres by the wind, and still in the sun after the valley has lost it
  vec2 cp=(o.xz+d.xz/max(d.y,.03)*5200.);cp=vec2(dot(cp,vec2(.86,.51)),dot(cp,vec2(-.51,.86)))+uGust.xz*7.;float c1=textureLod(uNoise,obl(cp*vec2(.00005,.00012))+.15,0.).r;vec2 cq=cp+vec2(0.,c1*1500.);float c2=textureLod(uNoise,obl(cq*vec2(.00010,.00056))+.52,0.).r,c3=textureLod(uNoise,obl((cq+vec2(0.,c2*260.))*vec2(.00026,.0018))+.81,0.).r;
  float cir=smoothstep(.40,.72,c1)*smoothstep(.22,.80,c2*.62+c3*.38+.10)*.62*(1.-uCover*.95);C+=T*cir*(uCI*(.06+ph*.42)+uAmb[2]*.55)*smoothstep(.02,.16,d.y);T*=1.-cir*.62;
  C*=mix(vec3(1.),vec3(.90,.99,1.10),uCover*uCover);gl_FragColor=vec4(C,T);}`;
export const SKY_F=COMMON+NIGHT+/*glsl*/`
uniform vec3 uS,uM,uSD;uniform mat4 uInv;uniform float uAur;varying vec2 vUv;
float n3(vec3 p){return textureLod(uNoise,p,0.).r;}
void main(){
  vec4 h=uInv*vec4(vUv*2.-1.,1.,1.);vec3 d=normalize(h.xyz/h.w);vec3 c=skyLut(d);
  if(uDark>.01&&d.y>-.05){c+=nightSky(d,1.);
    if(uAur>.01&&d.y>.04){vec3 a=vec3(0.);for(int i=0;i<22;i++){float t=(1.+float(i)*.055+ign(gl_FragCoord.xy)*.055)/ (d.y+.08);vec2 p=d.xz*t*.30;float w=n3(vec3(p*.55+uTime*.0016,uTime*.004));float b=pow(sat(1.-abs(w-.5)*10.),3.)*(.35+.65*pow(n3(vec3(p*5.5,uTime*.02)),1.5)*1.7);
        float z=float(i)/22.;a+=b*mix(vec3(.12,1.,.45),vec3(.55,.18,.95),z*z)*(1.-z)*exp(-z*1.6);}c+=a*.016*uAur*smoothstep(.04,.3,d.y);}
  }
  vec3 disc=vec3(0.);float md=dot(d,uM);if(md>.99985&&uM.y>-.05){vec3 t=normalize(cross(uM,vec3(0.,1.,0.)));vec3 b=cross(t,uM);vec2 q=vec2(dot(d,t),dot(d,b))/.0172;float r=dot(q,q);if(r<1.){vec3 n=vec3(q,sqrt(1.-r));float lt=sat(dot(n,normalize(vec3(.35,.2,.9))));float ma=.55+.75*smoothstep(.35,.65,n3(n*.55+.2));disc+=vec3(1.,.96,.88)*lt*ma*.42*smoothstep(1.,.93,r)*smoothstep(-.02,.08,uM.y)*(.25+uNight);}}
  float sd=dot(d,uS);float a=acos(min(sd,1.))/.0088;if(a<1.)disc+=uSD*(420.*pow(1.-a*a*.8,.45))*smoothstep(-.02,.0,d.y);
  c+=disc;
  if(d.y>0.){vec2 cp=uCam.xz+d.xz/max(d.y,.05)*1080.-uGust.xz*6.;vec3 e1=vec3(n3(obl(cp*.0031)),n3(obl(cp.yx*.0033)+.37),n3(obl(cp*.0083)+.61))-.5;float e2=n3(obl(cp*.0131+e1.xy*.3)+uTime*.002);
    vec4 k=cloudAt(normalize(d+vec3(e1.x,0.,e1.y)*.045*min(d.y*3.,1.)));float ka=k.a,ed=4.*ka*(1.-ka);k.a=sat(ka+(e2*.5+e1.z*.55+.25-.52)*ed*.95);k.rgb*=(1.-k.a)/max(1.-ka,.02);
    if(uFlash>.004){float q=max(dot(d,normalize(vec3(uFlD.x,.42,uFlD.z))),0.),w=textureLod(uNoise,vec3(d.xz/(d.y+.25)*.22,.4),0.).r;k.rgb+=(1.-k.a)*uFlash*vec3(1.5,1.75,2.5)*(.10+1.5*pow(q,9.))*smoothstep(.25,.75,w);}float f=smoothstep(0.,.035,d.y);c=c*mix(1.,k.a,f)+k.rgb*f;}
  else c=mix(c,uAmb[2]*.35,.2);
  gl_FragColor=vec4(min(c,vec3(600.)),1.);}`;
