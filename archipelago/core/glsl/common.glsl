uniform vec3 uCam,uR,uU,uF,uL,uSunD,uSun,uLit,uShade,uBase,uHaze,uZen,uHor;
uniform vec2 uTan,uRes,uW1,uW2,uShC; uniform float uT,uCover,uNight,uFrame,uGlow;
uniform sampler2D tT,tN,tW,tW0,tS,tX,tL; uniform highp sampler3D t3; uniform float uLamp,uLate; // tL: light spilled by every lamp and window
uniform float uLift; // how much higher than by themselves the clouds hang, km
#define CB (1.25+uLift) // base and top of the clouds
#define CT (4.75+uLift)
const float SHR=24.;
// squall cells. uSq: xy centre, z rain radius, w rain strength. uSr: x cloud radius, y cloud strength, z lightning, w seed
uniform vec4 uSq[5],uSr[5]; uniform float uSquall,uFlash;
uniform vec4 uSl[5];                                             // xy: how the wind slants the rain, offset per km of height. zw: where the cloud's heart lies from the rain
float sat(float x){ return clamp(x,0.,1.); }
// Rain of cell i at s (km from its axis) after falling u of the way (0 cloud base, 1 sea). x: strength, y: strands, z: distance out (1 = nominal rim).
// Drops left the cloud a while ago, when the source stood elsewhere: looking the source up at that moment bends every shaft and sends bursts down it.
vec3 shafts(int i,vec2 s,float u,float lo){
  if(length(s)>uSq[i].z*(2.05+.27*u*u)) return vec3(0.,0.,9.);                                                   // clear air outside the shower
  float tau=uT-u*11., sd=uSr[i].w; vec4 g=textureLod(tN,s/5.3+sd*.37,2.); s+=(g.ra-.5)*u*vec2(1.1,.8);         // neighbours lean a little differently
  vec4 n=textureLod(tN,(s+vec2(.023,-.012)*tau)/2.9+sd,lo); float b=textureLod(tN,s/3.7-vec2(.006,.009)*tau+sd*.5,1.).r;
  float rr=length(s)/(uSq[i].z*(1.10+.18*u*u)), rim=smoothstep(.05,.80,rr), e=smoothstep(1.42,.45,rr+((n.r-.5)*2.2+(b-.5)*2.6)*rim)*smoothstep(1.50,.88,rr);  // always a solid heart; the edges go ragged
  return vec3(e*mix(.85,.42+.85*smoothstep(.43,.60,n.r*.5+n.a*.12+b*.38+.07*(1.-rim)),smoothstep(0.,.45,u)),smoothstep(.40,.62,n.a),rr); } // one sheet at the base, parting into shafts lower down
vec2 lean(int i,float u){ return uSl[i].xy*CB*u*(.45+.55*u); }     // slower air near the sea: the curtain trails and curves
float rainAt(vec2 p){ float w=0.; for(int i=0;i<5;i++) if(uSq[i].w>.01){ vec2 s=p-uSq[i].xy+lean(i,1.); if(dot(s,s)<uSq[i].z*uSq[i].z*3.7) w=max(w,uSq[i].w*sat(shafts(i,s,1.,1.).x)); } return w; }
vec3 flashAt(vec3 p){ vec3 c=vec3(0); for(int i=0;i<5;i++) if(uSr[i].z>.004){ vec3 e=p-vec3(uSq[i].x+uSl[i].z,1.8+uLift,uSq[i].y+uSl[i].w); c+=uSr[i].z*vec3(.42,.56,1.20)*exp(-dot(e,e)/(uSr[i].x*uSr[i].x*.42)); } return c; }
vec3 ray(vec2 uv){ vec2 n=(uv*2.-1.)*uTan; return normalize(uF+n.x*uR+n.y*uU); }
const float ZN=.2,ZF=95.,ZA=(ZF+ZN)/(ZF-ZN),ZB=-2.*ZF*ZN/(ZF-ZN);          // depth buffer mapping shared by the ground and the trees
float zwin(float z){ return .5*(ZA+ZB/max(z,ZN))+.5; }
float ign(vec2 p){ return fract(52.9829189*fract(dot(p,vec2(.06711056,.00583715)))); }
// Signed cloud field: >0 inside. Domes (puffs) at several scales sit on a coverage map.
float gT=0.; // tower strength here
float gH=0.; // height within this particular cloud, 0 base to 1 top
float gR=0.; // rain-laden, darker cloud
float gP=.7; // how far out on a dome the last fine sample was (low = crease)
vec4 gW=vec4(0); // the weather here
float fieldW(vec3 p,vec4 w,int fine,float lod){
  float h=(p.y-CB)/(CT-CB); if(h<0.||h>1.) return -.3;
  float hh=h/mix(.20,1.,w.g);                                     // steep flanks, domed top
  gH=hh; gT=w.g; gR=w.b; float d=w.r+uCover-.63-.40*min(hh*hh*sqrt(hh),2.)-.26*smoothstep(.06,0.,h);
  if(d<-.36) return d+.12;
  vec3 q=p; q.xz-=uW2; q.y=(q.y-uLift)*.86-uT*.009;              // billows are a little taller than wide, and rise
  vec4 n=textureLod(t3,q/5.2,lod);
  float am=mix(.45,1.,smoothstep(-.1,.14,d)), cr=smoothstep(.05,.55,hh);  // crisp crowns, smoother bellies
  d+=am*((n.r-.68)*.37+(n.g-.68)*.23+(n.b-.68)*mix(.05,.095,cr));
  if(fine>0&&d>-.14){ vec4 m=textureLod(t3,q.zxy/1.37+.3,lod+max(0.,lod)); d+=mix(.45,1.,cr)*((n.a-.66)*.044+(m.g-.66)*.046+(m.b-.66)*.031+(m.a-.66)*.016); gP=n.g*.45+n.b*.35+m.g*.20; }
  return d;
}
float field(vec3 p,int fine,float lod){ if(p.y<CB||p.y>CT) return -.3; gW=textureLod(tW,(p.xz-uW1)/WP,0.); return fieldW(p,gW,fine,lod); }
// Sunlight reaching a point below the clouds, from the shadow map projected along the light
float cloudSh(vec3 p){
  vec2 q=p.xz-uL.xz/max(uL.y,.2)*p.y, u=(q-uShC)/SHR*.5+.5; vec2 e=smoothstep(vec2(.5),vec2(.42),abs(u-.5));
  return mix(.7,textureLod(tS,u,0.).r,e.x*e.y);
}
// How much cloud lies between a point inside the cloud deck and the light
float cloudOD(vec3 p){
  vec2 q=p.xz-uL.xz/max(uL.y,.2)*p.y, u=(q-uShC)/SHR*.5+.5, e=smoothstep(vec2(.5),vec2(.44),abs(u-.5)); vec4 b=textureLod(tS,u,0.);
  return b.a*sat((b.g-.05-p.y)/max(b.g-b.b,.15))*e.x*e.y; }
uniform vec3 uMoon; uniform float uSid,uDark; // uDark: how far twilight has drained away
                          // moon direction; how far the stars have wheeled
vec3 rotS(vec3 v){ const vec3 P=vec3(0.,.2425,.9701); float c=cos(uSid),s=sin(uSid); return v*c-cross(P,v)*s+P*dot(P,v)*(1.-c); } // into the frame of the stars
// The Milky Way in its own coordinates: x brightness, y how close to the glowing heart, z dust
const vec3 MG=vec3(.7071,-.1690,-.6866), MC=vec3(-.5432,.4810,-.6880);  // pole of the band, and its heart
vec3 galaxy(vec3 d){
  vec3 G=normalize(MG), C=normalize(MC-G*dot(MC,G)), E=cross(G,C); float b=asin(clamp(dot(d,G),-1.,1.)), l=atan(dot(d,E),dot(d,C)), heart=exp(-l*l*1.3); vec2 q=vec2(l/6.28318,b*.32);
  float n1=textureLod(tN,q*2.,0.).r, n2=textureLod(tN,q*vec2(5.,5.)+.3,0.).r, n3=textureLod(tN,q*vec2(9.,9.)+.6,0.).a, bb=b+(n1-.5)*.16, w=mix(.105,.20,heart);
  float band=exp(-bb*bb/(w*w)), glow=band*(.50+1.15*heart)*(.25+1.25*n2+.7*(n3-.5));
  float lane=abs(bb+.012+(n2-.5)*.17+(n3-.5)*.05), dust=.85*smoothstep(.065,.0,lane)*smoothstep(.43,.60,n1*.5+.5*textureLod(tN,q*3.+.8,0.).r+.10*heart)+.55*smoothstep(.56,.70,n2)*band;
  return vec3(glow*(1.-.82*sat(dust)),heart*band,band); }
// High ice clouds, 11 km up. Each is its own object with a shape, a drift and a lifetime, so there is open sky between them.
// x opacity, y how much light it catches
vec4 ch4(vec2 p){ vec4 q=fract(vec4(p.xyxy)*vec4(.1031,.1030,.0973,.1099)); q+=dot(q,q.wzxy+33.33); return fract((q.xxyz+q.yzzw)*q.zywx); }
float gCi=0.;
vec2 cirrus(vec3 rd){
  if(rd.y<.02) return vec2(0); const float C=15.; float d=(11.-uCam.y)/(rd.y+.015), fp=d*uTan.y*2./uRes.y/sqrt(rd.y+.05), A=0.,B=0.; vec2 q=uCam.xz+rd.xz*d-uT*vec2(.105,.036);   // the jet stream carries them briskly
  vec2 bend=vec2(.9*sin(q.y/3.9+uT*.006),1.0*sin(q.x/4.3-uT*.007+1.7)+.26*sin(q.x/1.7+q.y/2.3+uT*.011)), i0=floor(q/C); vec2 qq=q+bend;
  for(int k=0;k<9;k++){ vec2 c=i0+vec2(k%3-1,k/3-1); vec4 h=ch4(c+413.), g=ch4(c.yx+877.);
    float T=uT/mix(70.,130.,g.w)+h.x*7., n=floor(T), life=smoothstep(0.,.25,fract(T))*smoothstep(1.,.70,fract(T)); h=fract(h+n*vec4(.618,.754,.569,.327));                   // thickens, thins, and another forms elsewhere
    life*=smoothstep(0.,.10,.59+uCover*.6+1.1*smoothstep(.42,.60,textureLod(tN,c/19.+.31+n*.013,3.).r)-h.x); if(life<.01) continue; float an=.36+(g.x-.5)*.75, len=mix(5.,13.5,g.y), wid=mix(2.2,5.8,h.w); vec2 e=qq-(c+.5+.38*(h.yz*2.-1.))*C, x=vec2(cos(an),sin(an)); e=vec2(dot(e,x),dot(e,vec2(-x.y,x.x)));
    float u=e.x/len, sg=g.z<.5?-1.:1., f=0.; if(abs(u)>1.) continue; vec2 sd=h.yz*vec2(3.1,5.7)+n*.37; float lo=log2(fp/wid)+5.4;
    float a=(u+1.)*.5, dr=(textureLod(tN,vec2(a*.17+sd.y,e.y/wid*.05+sd.x-uT*.0007),1.5).r-.5); // filaments wander a little, each its own way
    if(g.z*7.<4.2){ // mares' tail: a soft tuft with hooked filaments fanning out behind it, every one of its own length
      float v=(e.y/wid-sg*.9*a*a+dr*.45*a)/mix(.26,1.,sqrt(a)); if(abs(v)>1.) continue;
      float L=.36+.9*smoothstep(.34,.66,textureLod(tN,vec2(sd.x,v*.11+sd.y),0.).r)*(1.-.55*v*v), f1=textureLod(tN,vec2(a*.10-uT*.0011+sd.x,v*.21+sd.y),max(0.,lo+.5)).a, f2=textureLod(tN,vec2(a*.20-uT*.0021+sd.y,v*.66+sd.x),max(0.,lo+2.2)).a, f3=textureLod(tN,vec2(a*.42-uT*.003+sd.x,v*1.7+sd.y),max(0.,lo+3.4)).a;
      float hd=exp(-a*3.4), st=smoothstep(.27,.74,f1*.44+f2*.38+f3*.18), body=smoothstep(L,L*.05,a)*smoothstep(1.,.15,abs(v))*smoothstep(0.,.13,a+(f1-.5)*.20)*(.50+.62*hd);
      f=smoothstep(0.,1.15,body*1.62-(1.-st)*1.02)*(.35+.65*st)+.17*body*body; }
    else if(g.z*7.<6.){ // brushed streaks: loose parallel strands, ragged at both ends
      float v=e.y/wid-sg*.45*u*u+dr*.7; if(abs(v)>1.) continue; float R=textureLod(tN,vec2(sd.y,v*.13+sd.x),0.).r, S=textureLod(tN,vec2(sd.x+.5,v*.10+sd.y),0.).r, a0=(.5-S)*1.6+.25, hl=.34+1.0*smoothstep(.40,.64,R);
      float f1=textureLod(tN,vec2(a*.12-uT*.0015+sd.x,v*.13+sd.y),max(0.,lo+.6)).a, f2=textureLod(tN,vec2(a*.26-uT*.0026+sd.y,v*.40+sd.x),max(0.,lo+1.8)).a, f3=textureLod(tN,vec2(a*.45-uT*.003+sd.x,v*1.1+sd.y),max(0.,lo+2.9)).a, x2=abs(u-a0+.25)/hl;
      float st=smoothstep(.27,.74,f1*.44+f2*.38+f3*.18), body=smoothstep(1.,.0,x2)*smoothstep(1.,.25,abs(v))*smoothstep(1.,.7,abs(u)); f=smoothstep(0.,1.1,body*1.50-(1.-st)*.98)*(.35+.65*st)+.14*body*body; }
    else { // a small shoal of ripples
      float v=e.y/(wid*1.3), rr=u*u+v*v+(textureLod(tN,e/9.+sd,1.).r-.5)*2.2; float w=e.x*9.5+e.y*1.7+(textureLod(tN,e/14.+sd.yx,1.5).r-.5)*18.; f=smoothstep(1.,.0,rr)*mix(.26,.13+.30*smoothstep(-.9,.9,sin(w))*(.5+textureLod(tN,e/6.+sd,max(0.,log2(fp*85.))).g*.7),smoothstep(.45,.12,fp)); }
    f*=life; A+=f; B=max(B,f); }
  return vec2((1.-exp(-A*1.25))*smoothstep(.02,.15,rd.y),.80+.42*smoothstep(.05,.7,B)); }
vec3 sky(vec3 rd){
  float y=max(rd.y,0.); vec3 c=mix(uHor,uZen,pow(sat(y*1.6),.55)); c=mix(mix(uHaze,uHor,.35),c,smoothstep(-.004,.13,rd.y));
  float s=max(dot(rd,uSunD),0.), mo=step(.9999,dot(uSunD,uMoon)); c+=uSun*(pow(s,6.)*.2+pow(s,90.)*.5)*(1.-.6*mo);
  c+=uSun*smoothstep(.9994,.9997,s)*4.*(1.-mo);
  float th=acos(clamp(dot(rd,uMoon),-1.,1.)), mk=uNight*smoothstep(-.02,.10,uMoon.y);
  if(uDark>.45&&rd.y>0.){ vec3 g=galaxy(rotS(rd)); float k=smoothstep(.45,1.,uDark)*smoothstep(.02,.34,rd.y)*(1.-.75*mk*exp(-th*2.6));
    c+=k*g.x*mix(vec3(.110,.150,.33),vec3(.36,.285,.31),sat(g.y*1.1))+k*g.z*vec3(.010,.012,.030); }
  c+=mk*(vec3(.40,.46,.62)*exp(-th*17.)+vec3(.085,.115,.21)*exp(-th*3.6))*smoothstep(-.02,.06,rd.y);                                   // moonlight in the air
  if(rd.y>0.){ vec2 ci=cirrus(rd); gCi=ci.x; vec3 cc=mix(uHor,uLit,.72)*(.55+.55*uGlow)*ci.y+uSun*(pow(s,12.)*.55+pow(s,2.)*.08)+mk*vec3(.42,.50,.70)*(exp(-th*6.)*.75+.20*smoothstep(.035,.0,abs(th-.384)));  // brighter near the light, with a faint 22 degree halo
    c=mix(c,cc,ci.x*mix(.90,.55,uNight)); }
  return c;
}
