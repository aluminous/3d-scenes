/* ───────────────────────── shaders ───────────────────────── */
const COMMON = `#version 300 es
precision highp float; precision highp int;
precision highp sampler2D; precision highp sampler3D; precision highp sampler2DShadow;
layout(std140) uniform F{
  mat4 uVP; mat4 uIVP; mat4 uS0; mat4 uS1;
  vec4 uCam;    // xyz, time
  vec4 uRight;  // xyz, pixel angle
  vec4 uUp;     // xyz, layer view
  vec4 uSun;    // light direction, night 0..1
  vec4 uDisc;   // visible sun direction, disc strength
  vec4 uWind;   // dir.xy, strength, distance travelled
  vec4 uRes;    // w,h,1/w,1/h
  vec4 uMisc;   // near, far, pano rotation, pano mix
  vec4 cSun,cShade,cFog,cTop,cMid,cHor,cC0,cC1,cC2,cC3,cC4,cInk,cAir;
  vec4 uTouch[8];
};
uniform sampler2D tNoise,tHeight,tMask;
const float HALF=400.,HN=512.;
float sat(float x){return clamp(x,0.,1.);}
// how much of a pixel p wide is covered by a pen line of half width w whose middle is e away: hairlines fade, they do not break into dots
float cov(float e,float w,float p){return clamp((min(e+.5*p,w)-max(e-.5*p,-w))/p,0.,1.);}
// the same for a line that is a wide on this side of the joint and b on the other, so that a pixel on the thin side still sees its share of the thick one
float cov2(float e,float a,float b,float p){return clamp((min(e+.5*p,a)-max(e-.5*p,-b))/p,0.,1.);}
vec4 nz(vec2 p){return textureLod(tNoise,p,0.);}
uvec3 pcg(uvec3 v){v=v*1664525u+1013904223u;v.x+=v.y*v.z;v.y+=v.z*v.x;v.z+=v.x*v.y;v^=v>>16u;v.x+=v.y*v.z;v.y+=v.z*v.x;v.z+=v.x*v.y;return v;}
vec3 rnd3(uvec3 v){return vec3(pcg(v))*(1./4294967295.);}
vec3 hGrad(vec2 p){
  vec2 g=clamp((p+HALF)/(2.*HALF),0.,.99999)*HN;ivec2 i=ivec2(g);vec2 f=g-vec2(i);
  float a=texelFetch(tHeight,i,0).r,b=texelFetch(tHeight,i+ivec2(1,0),0).r,c=texelFetch(tHeight,i+ivec2(0,1),0).r,d=texelFetch(tHeight,i+ivec2(1,1),0).r;
  return vec3(mix(mix(a,b,f.x),mix(c,d,f.x),f.y),mix(b-a,d-c,f.y)*HN/(2.*HALF),mix(c-a,d-b,f.x)*HN/(2.*HALF));
}
float eyeTo(vec2 p,float y){return distance(vec3(p.x,y,p.y),uCam.xyz);}
vec4 mask4(vec2 p){return textureLod(tMask,(p+HALF)/(2.*HALF),0.)*vec4(8.,4.,1.,1.);} // + kind of path: 0 bare earth, 1 paved
vec2 maskAt(vec2 p){vec2 m=textureLod(tMask,(p+HALF)/(2.*HALF),0.).rg;return m*vec2(8.,4.);} // metres to path, to rock
// gust fronts: two noise layers advected at different speeds. xy = push, z = gust
vec3 windAt(vec2 p){
  float T=uWind.w;
  float a=nz((p-uWind.xy*T)/120.).r,b=nz((p-uWind.xy*T*1.4)/37.+.37).b;
  float g=smoothstep(.40,.74,a*.62+b*.38);
  float s=uWind.z;
  return vec3(uWind.xy*(.12+.25*s+g*(.25+1.1*s)),g*(.35+.9*s));
}
// clouds draw their shadows over the land; when the sun is low its light comes in under them
float under(float k){return mix(1.,k,smoothstep(.14,.50,uSun.y));}
float cloudShade(vec2 p){
  vec2 q=p-uWind.xy*uCam.w*7.;
  float n=texture(tNoise,q/2300.).r*.7+texture(tNoise,q/760.).b*.3;
  return under(smoothstep(.60,.545,n));
}
// the same shadows over the open country, where they are smaller and a little thinner
float cloudFar(vec2 p){vec2 q=p-uWind.xy*uCam.w*7.;return under(smoothstep(.655,.625,nz(q/2300.).r*.7+nz(q/760.).b*.3));}
float cloudShadeV(vec2 p){
  vec2 q=p-uWind.xy*uCam.w*7.;
  return under(smoothstep(.60,.545,nz(q/2300.).r*.7+nz(q/760.).b*.3));
}
// how near the border of the detailed ground, where grass thins out. The cliff side has none: there the land ends in air
float rimOf(vec2 p){return max(max(-p.x,abs(p.y)),mix(p.x,0.,smoothstep(-250.,-190.,p.y)*smoothstep(320.,260.,p.y)));}
bool bare(vec2 p,vec3 hg){vec2 q=p-vec2(-296.,216.);return p.x>250.&&(hg.x<-34.||hg.y*hg.y+hg.z*hg.z>1.1)||hg.x<7.66&&dot(q,q)<2600.;}   // sand and cliff faces grow nothing
vec3 grassCol(float a,float b,float c){
  vec3 k=mix(vec3(.37,.55,.12),vec3(.56,.68,.14),smoothstep(.34,.58,a*.6+b*.4));
  k=mix(k,vec3(.76,.765,.17),smoothstep(.50,.72,c*.45+b*.55));
  return k;
}
// seen from afar a meadow is flat tongues of colour lying across the slope. k: how far
vec2 lay(vec2 p,float h){vec2 u=vec2(dot(p,vec2(.966,.259)),dot(p,vec2(-.259,.966))+h*3.5);u.y+=5.*sin(u.x/61.)+2.5*sin(u.x/23.+u.y/40.);return u;}   // along and across the slope
vec3 strokes(vec3 c,vec2 p,float h,float k){
  vec2 u=lay(p,h);float a=nz(u/vec2(560.,170.)).b*.6+nz(u/vec2(190.,56.)+.3).r*.4,b=nz(u/vec2(150.,34.)+.7).b;
  vec3 q=mix(vec3(.46,.575,.185),vec3(.59,.68,.20),smoothstep(.43,.45,a));q=mix(q,vec3(.72,.74,.24),smoothstep(.57,.59,a));
  return mix(c,mix(q,q*vec3(.80,.87,.84),smoothstep(.62,.64,b)),k);
}
float grazing(vec3 w){return 1.-.62*smoothstep(.10,.42,(uCam.y-w.y)/distance(w,uCam.xyz));}   // those marks are for hillsides seen along the ground, not from the air
vec3 light(vec3 alb,float lit){alb=mix(alb,dot(alb,vec3(.3,.59,.11))*vec3(.82,1.,1.12),.62*uSun.w);return alb*mix(cShade.rgb,cSun.rgb,lit);}
float fogAmt(float d){return (1.-exp(-d*d/(d+900.)/4300.))*.93;}
// air in two steps, as a background painter does it: first everything drifts toward the blue of the air while
// keeping its own light and dark, and only much farther out does it wash into the haze of the horizon
vec3 fogIt(vec3 c,vec3 w){
  float d=distance(w,uCam.xyz),a=1.-exp(-pow(d/2300.,1.85)),l=dot(c,vec3(.3,.59,.11));
  c=mix(c,cAir.rgb*(.46+1.16*l),a*.90);
  return mix(c,cFog.rgb,(1.-exp(-pow(d/12500.,1.7)))*.94);
}
`;
const SHADOW = `
uniform sampler2DShadow tSh0,tSh1;
float shadowAt(vec3 w){
  vec3 a=(uS0*vec4(w,1.)).xyz*.5+.5;
  vec2 e=abs(a.xy-.5);
  if(max(e.x,e.y)<.485){
    float o=1./2048.;a.z-=.0009;
    return (texture(tSh0,a+vec3(-o,-o,0))+texture(tSh0,a+vec3(o,-o,0))+texture(tSh0,a+vec3(-o,o,0))+texture(tSh0,a+vec3(o,o,0)))*.25;
  }
  a=(uS1*vec4(w,1.)).xyz*.5+.5;e=abs(a.xy-.5);
  if(max(e.x,e.y)<.49){a.z-=.0022;return texture(tSh1,a);}
  return 1.;
}`;
const GBUF = `
layout(location=0) out vec4 oC; layout(location=1) out vec4 oN;
void put(vec3 c,vec3 n,float ink){oC=vec4(c,1.);oN=vec4(n*.5+.5,ink);}
`;
// Cell lattices. h3() has an exact twin in the page's JavaScript, so meshes, hedges and shaders agree on every cell.
const LATT = `
vec3 h3(ivec3 c,int s){return vec3(pcg(uvec3(c+8192+ivec3(s*17,s*59,s*83)))>>8u)*(1./16777216.);}
// nearest cell, distance in metres to its closest edge, direction to that edge and who lives across it
void plates2(vec2 u,vec2 S,int seed,out ivec2 id,out ivec2 nb,out float e,out vec2 g){
  ivec2 b=ivec2(floor(u)),o1=ivec2(0);vec2 f=u-vec2(b),r1=vec2(0.);float m=1e9;
  for(int i=0;i<9;i++){ivec2 o=ivec2(i%3,i/3)-1;vec2 r=vec2(o)+.5+(h3(ivec3(b+o,0),seed).xy-.5)*.85-f;float d=dot(r,r);if(d<m){m=d;r1=r;o1=o;}}
  id=b+o1;nb=id;e=1e9;g=vec2(1.,0.);
  for(int i=0;i<9;i++){if(i==4)continue;ivec2 o=o1+ivec2(i%3,i/3)-1;vec2 r=vec2(o)+.5+(h3(ivec3(b+o,0),seed).xy-.5)*.85-f,w=r-r1,q=w/S;
    float k=dot(.5*(r1+r),w)/length(q);if(k<e){e=k;g=q;nb=b+o;}}
  g=normalize(g);
}
float ee;   // the second closest edge, for rounding corners
void plates3(vec3 u,vec3 S,int seed,out ivec3 id,out ivec3 nb,out float e,out vec3 g){
  ivec3 b=ivec3(floor(u)),o1=ivec3(0);vec3 f=u-vec3(b),r1=vec3(0.);float m=1e9;
  for(int i=0;i<27;i++){ivec3 o=ivec3(i%3,(i/3)%3,i/9)-1;vec3 r=vec3(o)+.5+(h3(b+o,seed)-.5)*.85-f;float d=dot(r,r);if(d<m){m=d;r1=r;o1=o;}}
  id=b+o1;nb=id;e=ee=1e9;g=vec3(1.,0.,0.);
  for(int i=0;i<27;i++){if(i==13)continue;ivec3 o=o1+ivec3(i%3,(i/3)%3,i/9)-1;vec3 r=vec3(o)+.5+(h3(b+o,seed)-.5)*.85-f,w=r-r1,q=w/S;
    float k=dot(.5*(r1+r),w)/length(q);if(k<e){ee=e;e=k;g=q;nb=b+o;}else ee=min(ee,k);}
  g=normalize(g);
}`;
// short pen dashes that lie along the slope: one to a cell, some cells empty. They fade when they get thinner than a pixel
const DASH = `
float dash(vec2 u,vec2 S,int seed,float dens,vec2 fw){
  vec2 q=u/S;ivec2 i=ivec2(floor(q));vec3 r=h3(ivec3(i,0),seed),s=h3(ivec3(i,1),seed);
  vec2 d=u-(vec2(i)+vec2(.5,.25+.5*r.y))*S;d.y-=d.x*(s.x-.5)*.16+d.x*d.x*(s.y-.5)/S.x*.5;
  float l=S.x*(.10+.36*r.z*r.z),t=min(max(fw.y*(.35+.45*s.z),S.y*.022),S.y*.14);                     // as wide as the pen, whatever the distance
  return step(r.x,dens)*cov(d.x,l,fw.x)*cov(d.y,t*sqrt(max(0.,1.-pow(d.x/l,2.))),fw.y);
}
float dashes(vec2 p,float h){vec2 u=lay(p,h),fw=max(vec2(abs(dFdx(u.x))+abs(dFdy(u.x)),abs(dFdx(u.y))+abs(dFdy(u.y))),.01);
  float bare=smoothstep(.40,.52,texture(tNoise,p/210.+.3).b);return max(dash(u,vec2(19.,8.5),31,.46*bare,fw),dash(u+vec2(7.,3.),vec2(52.,17.),32,.5,fw));}
`;
// the stones of the path: which cells hold one, and how proud it sits
const PAVE = `
const vec2 SA=vec2(.80,.40),SB=vec2(.27,.15);
vec2 wander(vec2 p){return p+.055*sin(p.yx*5.3+1.)+.022*sin(p.yx*14.+2.);}
float isle(float n,float kind){return smoothstep(.555,.63,n)*1.1*smoothstep(.45,.05,kind);}            // turf has closed over parts of the bare earth
float roughPath(vec2 p,vec4 m){return m.x*mix(.70,1.,smoothstep(.0,.5,m.b))+(nz(p/11.).r-.5)*1.7+(nz(p/3.1).r-.5)*.7+isle(nz(p/4.3+.2).b,m.b);} // distance to the path's middle, its edge eaten away by noise
float laid(ivec2 id,vec2 S,int seed,out float h,out vec3 r){
  vec3 a=h3(ivec3(id,0),seed);r=h3(ivec3(id,1),seed);
  vec2 c=(vec2(id)+.5+(a.xy-.5)*.85)*S;vec4 m=mask4(c);float w=roughPath(c,m);
  float cov=mix(.10,.80,smoothstep(.0,.9,m.b))*smoothstep(1.30,.62,w);
  h=.35+.65*r.y;return step(r.x,cov);
}
float gapOf(vec3 r,float ty){return SA.y*(.055+.10*r.z*r.z)*(1.-.75*step(ty,.12));}
vec3 stoneCol(float ty,vec3 r){
  vec3 a=mix(vec3(.60,.51,.41),vec3(.78,.70,.56),r.y);                    // paved: tans, some pink, some grey-green
  a=mix(a,vec3(.70,.55,.46),step(.80,r.z));a=mix(a,vec3(.62,.64,.55),step(r.z,.18));
  vec3 b=mix(vec3(.58,.40,.25),vec3(.77,.57,.36),r.y);                    // shale: ochres and a few pale flakes
  b=mix(b,mix(vec3(.62,.60,.54),vec3(.76,.75,.69),r.x),step(.72,r.z));b=mix(b,vec3(.66,.42,.30),step(r.z,.14));
  vec3 c=mix(vec3(.84,.60,.40),vec3(.92,.72,.50),r.y);c=mix(c,vec3(.68,.47,.33),step(r.z,.18));   // sand crust
  return ty<.5?mix(c,b,smoothstep(.12,.30,ty)):mix(b,a,smoothstep(.62,.82,ty));
}
const float NEAR3D=40.; // closer than this the large stones are real geometry
// for whatever grows here: 1 where a slab is in the way
float onSlab(vec2 p){
  vec2 u=wander(p)/SA;ivec2 id,nb;float e;vec2 g;plates2(u,SA,3,id,nb,e,g);float h;vec3 r;
  return laid(id,SA,3,h,r)*smoothstep(.0,.05,e);
}`;
// the lie of the land beyond the hill: fields and woods, shared with the code that plants the trees
const LAND = `
float hsh(ivec2 p,int s){uint h=uint(p.x)*374761393u+uint(p.y)*668265263u+uint(s)*1274126177u;h=(h^(h>>13u))*1274126177u;return float(h^(h>>16u))*(1./4294967296.);}
float vn(vec2 p,int s){ivec2 i=ivec2(floor(p));vec2 f=p-vec2(i),u=f*f*f*(f*(f*6.-15.)+10.);
  return mix(mix(hsh(i,s),hsh(i+ivec2(1,0),s),u.x),mix(hsh(i+ivec2(0,1),s),hsh(i+ivec2(1,1),s),u.x),u.y);}
const vec2 SF=vec2(205.,118.);
vec2 fieldWarp(vec2 p){
  vec2 q=vec2(.9362*p.x+.3514*p.y,-.3514*p.x+.9362*p.y);
  q.x+=46.*sin(q.y/210.+1.3)+22.*sin(q.y/83.+q.x/170.);q.y+=34.*sin(q.x/260.+.4)+15.*sin(q.x/97.+2.1);q.x+=8.*sin(q.y/21.+q.x/47.);q.y+=6.*sin(q.x/23.+1.7);return q;}
float riverAt(vec2 p){float z=p.y,X=-690.+150.*sin(z/390.+.6)+62.*sin(z/143.+2.1)+22.*sin(z/61.),k=.385*cos(z/390.+.6)+.434*cos(z/143.+2.1)+.36*cos(z/61.);return abs(p.x-X)/sqrt(1.+k*k);}
float woodAt(vec2 p,ivec2 id,float e){
  float n=vn(p/1500.,61)*.5333+vn(p*2.03/1500.+vec2(17.1,9.7),62)*.2667+vn((p*2.03/1500.+vec2(17.1,9.7))*2.03+vec2(17.1,9.7),63)*.2;
  float r=sqrt(length(p*p));n+=.05*smoothstep(-400.,900.,p.x);
  return max(smoothstep(.600,.615,n),step(h3(ivec3(id,1),9).x,.15)*smoothstep(3.,8.,e))*smoothstep(500.,560.,r+(n-.5)*300.);
}`;
const S = {};

