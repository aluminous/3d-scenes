// Lighting shared by every material: one sun (or moon), sky light, lamps, shadows, clouds, wind.
export const COMMON=/*glsl*/`
#define PI 3.14159265
uniform float uPix,uJit,uTime,uWet,uPool,uSnow,uRain,uFlash,uLampOn,uCover,uHaze;
uniform vec3 uCam,uL,uSun,uAmb[6],uWind,uGust,uFlD;
uniform sampler2D uH,uNr,uBA,uBB,uTS,uSkyL,uCloudM;
uniform sampler3D uNoise;
uniform highp sampler2DShadow uS0,uS1;
uniform mat4 uM0,uM1;
uniform vec4 uLamp[4];
uniform float uShadowOn;
const float HALF=768.,CELL=1.5;
float sat(float x){return clamp(x,0.,1.);}
float hash12(vec2 p){vec3 q=fract(vec3(p.xyx)*.1031);q+=dot(q,q.yzx+33.33);return fract((q.x+q.y)*q.z);}
vec3 hash32(vec2 p){vec3 q=fract(vec3(p.xyx)*vec3(.1031,.1030,.0973));q+=dot(q,q.yxz+33.33);return fract((q.xxy+q.yzz)*q.zyx);}
float ign(vec2 p){p+=5.588238*uJit;return fract(52.9829189*fract(dot(p,vec2(.06711056,.00583715))));}
// a slanted slice through the noise block: it never lines up with itself, so the repeat cannot be seen
vec3 obl(vec2 p){return vec3(dot(p,vec2(.6247,.4691)),dot(p,vec2(-.5108,.7313)),dot(p,vec2(.5907,-.4953)));}
vec2 bUV(vec2 p){return (p+HALF)/(HALF*2.)+.5/512.;}
vec2 nUV(vec2 p){return (p+HALF)/(HALF*2.)+.5/1024.;}
float hAt(vec2 p){vec2 g=clamp((p+HALF)/CELL,0.,1022.99),f=fract(g);ivec2 i=ivec2(g);
  float a=texelFetch(uH,i,0).r,b=texelFetch(uH,i+ivec2(1,0),0).r,c=texelFetch(uH,i+ivec2(0,1),0).r,d=texelFetch(uH,i+ivec2(1,1),0).r;
  return mix(mix(a,b,f.x),mix(c,d,f.x),f.y);}
vec3 nAt(vec2 p){vec4 t=textureLod(uNr,nUV(p),0.);vec2 n=t.xy*2.-1.;return vec3(n.x,sqrt(max(.01,1.-dot(n,n))),n.y);}
// ---- wind: a slow gust field travelling downwind
float gust(vec2 p){vec2 q=p*.006-uGust.xz*.006;float a=textureLod(uNoise,vec3(q,.3),0.).r,b=textureLod(uNoise,vec3(q*3.7+.4,.7),0.).r;return sat((a*.65+b*.35-.28)*2.2);}
float swayK(){return uWind.z*(.62+.62*uWind.z);} // trees give a little in a breeze and a lot in a gale
// ---- rings from raindrops on standing water: xz tilt of the surface, and the bright fleck at each impact
vec3 rings(vec2 p,float amt){vec3 g=vec3(0.);for(int k=0;k<3;k++){vec2 q=p*(1.9+1.35*float(k))+float(k)*5.3,id=floor(q);float h=hash12(id+float(k)*17.),c=uTime*(.95+.5*h)+h*9.,n=floor(c),ph=c-n;
  vec3 r=hash32(id+mod(n,511.)*1.7+float(k)*31.);if(r.z>amt)continue;vec2 o=fract(q)-.32-r.xy*.36;float l=length(o),w=l-ph*.32;
  g.xy+=o/(l+.01)*sin(w*80.)*exp(-w*w*(w<0.?170.:900.))*smoothstep(0.,.06,ph)*(1.-ph)*(1.-ph);g.z+=smoothstep(.035,.0,l)*smoothstep(.16,.02,ph);}return g;}
// ---- clouds
const float CB=900.,CT=1500.;
float cover2(vec2 p){float n=textureLod(uNoise,vec3((p-uGust.xz*6.)*.00021,.37),0.).r*.68+textureLod(uNoise,vec3((p-uGust.xz*6.)*.00083,.81),0.).r*.32;
  return smoothstep(1.-uCover,1.-uCover+.26,n*1.05+.02);}
float cloudSh(vec3 P){float t=(CB-P.y)/max(uL.y,.12);return 1.-.88*cover2(P.xz+uL.xz*t)*smoothstep(.0,.18,uL.y);}
float terrSh(vec3 P){return smoothstep(-1.5,5.,P.y-textureLod(uTS,bUV(P.xz),0.).r);}
// ---- sun shadow maps (near and far cascades)
float tap4(sampler2DShadow s,vec3 c,float r,float a){float v=0.;vec2 d=vec2(cos(a),sin(a))*r;mat2 R=mat2(.7374,.6755,-.6755,.7374)*.8;
  for(int i=0;i<6;i++){v+=texture(s,vec3(c.xy+d,c.z));d=mat2(-.7374,.6755,-.6755,-.7374)*d*.9;}return v/6.;}
float cascade(vec3 P,float r0,float r1,float a){if(uShadowOn<.5)return 1.;
  vec3 c=(uM0*vec4(P,1.)).xyz,d=abs(c-.5);float e=max(d.x,max(d.y,d.z)),v=1.;
  if(e<.49){v=tap4(uS0,c,r0,a);if(e<.42)return v;}
  vec3 f=(uM1*vec4(P,1.)).xyz;d=abs(f-.5);float g=max(d.x,max(d.y,d.z));float w=1.;
  if(g<.495)w=mix(tap4(uS1,f,r1,a),.72,smoothstep(.4,.495,g));else w=.72;
  return e<.49?mix(v,w,smoothstep(.42,.49,e)):w;}
float sunVis(vec3 P,vec3 N,float rnd){vec3 Q=P+N*.05+uL*.04;return cloudSh(P)*terrSh(P)*cascade(Q,.0011,.0016,rnd*6.283);}
// How much sun gets past the rest of a crown to a leaf, judged by the way it faces. Near trees have this from the shadow map;
// the flat pictures of distant ones need it, or a tree would light up as it becomes a picture.
float crownSun(vec3 N){return .10+.80*smoothstep(-.35,.92,dot(N,uL));}
// ---- sky lookup
vec3 skyLut(vec3 d){float az=atan(d.z,d.x)/(2.*PI)+.5,el=asin(clamp(d.y,-1.,1.))/(PI*.5);return textureLod(uSkyL,vec2(az,.5+.5*sign(el)*sqrt(abs(el))),0.).rgb;}
vec4 cloudAt(vec3 d){return textureLod(uCloudM,d.xz/(1.+max(d.y,0.))*.5+.5,0.);}
vec3 skyRefl(vec3 d){d.y=max(d.y,.01);d=normalize(d);vec4 c=cloudAt(d);return skyLut(d)*c.a+c.rgb;}
vec3 ambient(vec3 n){vec3 q=n*n;return q.x*(n.x>0.?uAmb[0]:uAmb[1])+q.y*(n.y>0.?uAmb[2]:uAmb[3])+q.z*(n.z>0.?uAmb[4]:uAmb[5]);}
float ggx(float nh,float a){float a2=a*a,d=nh*nh*(a2-1.)+1.;return a2/(PI*d*d);}
// one surface, all lights. trans = light passing through thin leaves
float sheen=1.; // leaves in a spray face every way, so dry ones never shine all together
vec3 shade(vec3 P,vec3 N,vec3 alb,float rough,float trans,vec3 tcol,float ao,float vis){
  vec3 V=normalize(uCam-P),H=normalize(V+uL);float nl=dot(N,uL),nv=max(dot(N,V),.04),nh=max(dot(N,H),0.),vh=max(dot(V,H),0.);
  float F=.04+.96*pow(1.-vh,5.),a=max(rough*rough,.004);
  float vs=.5/(mix(2.*max(nl,.001)*nv,max(nl,.001)+nv,a)+.02);
  float dif=trans>0.?sat((nl+.35)/1.82):max(nl,0.);
  vec3 c=uSun*vis*(alb/PI*dif+ggx(nh,a)*vs*F*max(nl,0.)*.9*sheen);
  if(trans>0.){float back=pow(sat(dot(-V,uL)),5.);c+=uSun*vis*tcol*trans*(sat(-nl)*.5+.22+back*1.5)/PI;}
  c+=alb*(ambient(N)+uFlash*vec3(.75,.85,1.2)*(.22+.3*sat(N.y)+(trans>0.?.35:.95)*sat(dot(N,uFlD))))*ao;
  float Fa=.04+(max(1.-rough,.04)-.04)*pow(1.-nv,5.);
  if(rough<.62)c+=skyRefl(reflect(-V,N))*Fa*min((1.-rough)*(1.-rough)*1.15,1.)*ao*ao*smoothstep(.62,.3,rough);
  if(uLampOn>.01)for(int i=0;i<4;i++){vec3 l=uLamp[i].xyz-P;float d2=dot(l,l);if(d2<260.){float d=sqrt(d2);l/=d;float at=1./(d2+.25)*pow(sat(1.-d2/260.),2.);
    float q=dot(N,l);vec3 hh=normalize(V+l);c+=vec3(1.,.52,.2)*uLampOn*uLamp[i].w*at*(alb/PI*max(trans>0.?abs(q)*.6+.25:q,0.)+ggx(max(dot(N,hh),0.),max(a,.03))*.08*max(q,0.));}}
  return c;}
// snow on foliage settles on the upper side of each spray, in clumps; undersides stay dark
float snowLeaf(vec3 P,vec3 N,float top,float s,float far){float n=textureLod(uNoise,P*.16,0.).r*.65+textureLod(uNoise,P*.7,0.).g*.35;return smoothstep(.74-.80*s-far*.30,1.12-.58*s+far*.34,top*.62+N.y*.34+(n-.5)*mix(1.25,.8,far))*smoothstep(.05,.4,s)*.94;}
float snowMask(vec3 P,vec3 N,float loc){float s=max(uSnow,loc*.92);float n=textureLod(uNoise,P*.13,0.).r;return smoothstep(.98-s*.98,1.2-s*.86,N.y*.72+n*.42)*smoothstep(.12,.45,s);}
`;
// The night sky in one direction: stars, and the Milky Way with its warm core and torn dust lanes.
// soft spreads the light out, for reflections in moving water
export const NIGHT=/*glsl*/`
uniform mat3 uStar;uniform float uNight,uDark;
vec3 starLayer(vec3 s,float n,float p,float soft,float k){vec3 q=s*n,i=floor(q),r=hash32(i.xy+i.z*71.7);if(r.x>p)return vec3(0.);
  vec3 f=fract(q)-.5-(r.zxy-.5)*.6;f-=s*dot(f,s);float u=fract(r.y*7.13+r.z*3.7)+.0025,a=max(uPix*.60,.00050)*(1.+.55*smoothstep(.07,.004,u))*soft*n; // one star in ten is ten times brighter

  return exp(-dot(f,f)/(a*a))*k*pow(u,-.95)*(.8+.2*sin(uTime*(3.+r.z*5.)+r.y*60.))*mix(vec3(1.,.72,.5),vec3(.66,.8,1.25),smoothstep(.1,.75,r.z));}
vec3 nightSky(vec3 d,float soft){
  vec3 s=uStar*d;float tw=smoothstep(-.02,.24,d.y);
  const vec3 G=vec3(-.2927,.8582,-.4217),K=vec3(.9475,.3196,-.0073);
  float b=dot(s,G),k=dot(s,K)/sqrt(max(1.-b*b,1e-4)),core=exp((k-1.)*3.2); // height above the disc of the galaxy, and nearness to its heart
  #define NZ(p) textureLod(uNoise,p,0.).r
  float n1=NZ(s*.83+.17),n2=NZ(s*2.3+n1*.3),n3=NZ(s.zxy*5.3+n2*.25),n4=NZ(s.yzx*12.7+n3*.3),n5=NZ(s.xzy*31.+n4*.35),n6=soft>1.5?.5:NZ(s.zyx*79.);
  float f1=n2*.34+n3*.28+n4*.20+n5*.12+n6*.06,f2=n3*.36+n4*.30+n5*.22+n6*.12,bw=b+(n1-.5)*.09,w=mix(.105,.20,core);
  float disc=exp(-pow(abs(bw)/w,1.6)),bulge=exp(-b*b*22.-(1.-k)*5.5); // the thin disc, and the bright bulge at its centre
  float vein=1.-abs(n3*.55+n4*.45-.5)*3.6-abs(n5-.5)*.5; // dust hangs in veins that branch away from the mid-plane
  float rift=exp(-pow((bw+.010+(n2-.5)*.20)/mix(.020,.036,core),2.))*smoothstep(.22,.55,n1*.5+n3*.5)+.75*exp(-pow((bw-.056-(n1-.5)*.22)/.018,2.))*core;
  float dust=sat(rift*(.45+.9*smoothstep(.30,.66,f2)))*.9+disc*sat(vein)*(.22+.65*core)*(1.-sat(abs(b)*3.4));
  float lum=(disc*(.22+.55*core)+bulge*1.5)*(.45+1.1*smoothstep(.28,.70,f1)),glow=lum*exp(-dust*2.3);
  vec3 tint=mix(vec3(.50,.72,1.22),vec3(1.52,.84,.36),sat(core*1.15+bulge*.6-abs(b)*1.4));tint=mix(tint,vec3(1.75,.46,.20),sat(dust*.6)*core); // light through dust turns rusty
  tint=mix(tint,vec3(1.9,.34,.66),smoothstep(.60,.70,n4*.55+n5*.30+n3*.15)*disc*.7);
  vec3 c=tint*glow*(.55+.45*glow)*.0155*uDark*uDark;
  vec3 st=starLayer(s,96.,.16,soft,.0024);if(soft<1.5)st+=starLayer(s,210.,.10+.30*glow,soft,.0011)+starLayer(s,430.,.04+.60*glow,soft,.0010);c+=st*pow(uDark,1.5);
  return c*tw;}
`;
export const bump=/*glsl*/`
vec3 bumpN(vec3 P,vec3 N,vec2 uv,vec2 nxy){vec3 a=dFdx(P),b=dFdy(P);vec2 c=dFdx(uv),d=dFdy(uv);vec3 q=cross(b,N),r=cross(N,a);vec3 T=q*c.x+r*d.x,B=q*c.y+r*d.y;
  float m=inversesqrt(max(max(dot(T,T),dot(B,B)),1e-12));return normalize(N+(T*nxy.x+B*nxy.y)*m);}
`;
