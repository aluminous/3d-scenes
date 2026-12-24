/* leaves: clusters that face the viewer. Light comes from the crown, the scallop from the cluster itself */
S.leaf = [COMMON+INST+`
layout(location=0) in vec3 aP;layout(location=1) in vec3 aN;layout(location=2) in vec4 aQ; // corner.xy, size, seed
out vec2 vU;out vec3 vW;out vec3 vN;flat out vec4 vK;out vec2 vQ;
void main(){
  mat4 M=mat4(i0,i1,i2,i3);vec3 c=(M*vec4(aP,1.)).xyz;
  vec3 w=windAt(c.xz);float sc=length(i1.xyz),hgt=aP.y*sc;
  c.xz+=w.xy*.035*hgt;c+=vec3(1.,.5,.7)*sin(uCam.w*(2.+aQ.w*2.)+aQ.w*40.+c.x)*.045*sc*(.3+w.z+uWind.z*.5);
  float a=(fract(aQ.w*7.31)-.5)*1.3+sin(uCam.w*1.7+aQ.w*90.)*.10*(.4+w.z);
  vec2 q=mat2(cos(a),sin(a),-sin(a),cos(a))*aQ.xy*aQ.z*sc;
  #ifdef SHADOWPASS
  vec3 P=c+uLR*q.x+uLU*q.y;gl_Position=uSP*vec4(P,1.);
  #else
  vec3 P=c+uRight.xyz*q.x+uUp.xyz*q.y;gl_Position=uVP*vec4(P,1.);
  #endif
  float cell=floor(fract(aQ.w*13.7)*4.);
  vU=(aQ.xy*.49+.5+vec2(mod(cell,2.),floor(cell*.5)))*.5;vQ=aQ.xy;vW=c;vN=normalize(mat3(M)*aN);vK=vec4(aQ.w,iK.xyz);
}`, COMMON+SHADOW+GBUF+`
uniform sampler2D tLeaf;in vec2 vU;in vec3 vW;in vec3 vN;flat in vec4 vK;in vec2 vQ;
void main(){
  vec4 t=texture(tLeaf,vU);float al=smoothstep(.30,.62,t.a);if(al<.08)discard;
  float k=t.r/max(t.a,.01);vec3 n=normalize(vN);
  float sh=mix(.42,1.,shadowAt(vW+n*.35+uSun.xyz*.5))*mix(.3,1.,cloudShade(vW.xz));
  // crown first, then the cluster: lit on its shoulder, dark underneath, so clusters read as overlapping scallops
  float v=dot(n,uSun.xyz)*.38+n.y*.17+.31+vQ.y*.13+dot(vQ,vec2(dot(uRight.xyz,uSun.xyz),dot(uUp.xyz,uSun.xyz)))*.07+(k-.60)*.42+(vK.x-.5)*.15;
  vec3 a0=vec3(.22,.30,.13),a1=vec3(.30,.40,.14),a2=vec3(.44,.52,.17),a3=vec3(.65,.68,.27);
  vec3 c=mix(mix(mix(a0,a1,smoothstep(.27,.30,v)),a2,smoothstep(.50,.53,v)),a3,smoothstep(.74,.77,v));
  // a leaf with the sun behind it glows
  float bk=pow(sat(dot(normalize(vW-uCam.xyz),normalize(uSun.xyz*vec3(1.,.55,1.)))),2.5)*(1.-uSun.w)*smoothstep(.42,.62,sh)*smoothstep(.40,.60,k);c=mix(c,vec3(.66,.76,.20),bk*.75);v+=bk*.3;
  c*=mix(vec3(1.),vec3(.88,1.10,.85),vK.y);c*=mix(1.,.45,smoothstep(.34,.16,k));
  if(fract(vK.x*57.3)<vK.w&&vQ.y>-.8)c=mix(vec3(.86,.30,.14),vec3(1.,.70,.24),fract(vK.x*91.7))*mix(.45,1.,smoothstep(.30,.55,k));   // in flower
  float lit=smoothstep(.20,.52,v)*sh;
  put(fogIt(light(c,lit),vW),n,.35);oC.a=al;
}`];

/* bark: ridges that wind up the limb */
S.bark = [COMMON+INST+`
layout(location=0) in vec3 aP;layout(location=1) in vec3 aN;layout(location=2) in vec2 aT;out vec3 vW;out vec3 vN;out vec2 vT;
void main(){mat4 M=mat4(i0,i1,i2,i3);vec4 w=M*vec4(aP,1.);vW=w.xyz;vN=normalize(mat3(M)*aN);vT=aT;
  #ifdef SHADOWPASS
  gl_Position=uSP*w;
  #else
  gl_Position=uVP*w;
  #endif
}`, COMMON+SHADOW+GBUF+`
in vec3 vW;in vec3 vN;in vec2 vT; // around the limb, along it in metres
void main(){vec3 n=normalize(vN);
  vec2 q=vec2(vT.x*3.+vT.y*.22,vT.y*.16);vec4 a=texture(tNoise,q),b=texture(tNoise,q*vec2(1.,2.2)*2.+.3);
  float v=dot(n,uSun.xyz)+(a.b-.5)*.7+(b.r-.5)*.3;
  vec3 c=mix(mix(vec3(.33,.22,.19),vec3(.55,.37,.28),smoothstep(.02,.06,v)),vec3(.80,.59,.42),smoothstep(.46,.50,v));
  float fw=fwidth(a.b)+.004,ln=smoothstep(.016+fw,.002,abs(a.b-.5))*smoothstep(.16,.05,fw);
  c=mix(c,vec3(.40,.46,.19),smoothstep(.60,.63,b.b+n.y*.12)*.7);
  vec3 col=light(c,smoothstep(0.,.08,v)*mix(.34,1.,shadowAt(vW+n*.15)));   // the crown lets some light through
  put(fogIt(mix(col,cInk.rgb*.45+col*.12,ln*.85),vW),n,1.);
}`];

/* impostors: whole trees, hedges and copses are modelled leaf by leaf at start-up, photographed once into an atlas
   as normals and tone, and relit here from wherever the sun is */
S.shootLeaf=[COMMON+`
layout(location=0) in vec3 aP;layout(location=1) in vec3 aN;layout(location=2) in vec4 aQ;uniform vec4 uBox;out vec2 vU;out vec3 vN;out vec3 vP;out vec2 vQ;
void main(){float a=(fract(aQ.w*7.31)-.5)*1.3;vec2 q=mat2(cos(a),sin(a),-sin(a),cos(a))*aQ.xy*aQ.z;vec3 p=aP+vec3(q,aQ.y*.02);
  float cell=floor(fract(aQ.w*13.7)*4.);vU=(aQ.xy*.49+.5+vec2(mod(cell,2.),floor(cell*.5)))*.5;vN=aN;vP=aP;vQ=aQ.xy;
  gl_Position=vec4((p.x-uBox.x)/uBox.z,(p.y-uBox.y)/uBox.w*2.-1.,-p.z*.12,1.);}`,COMMON+GBUF+`
uniform sampler2D tLeaf;uniform vec4 uBox;in vec2 vU;in vec3 vN;in vec3 vP;in vec2 vQ;
void main(){vec4 t=texture(tLeaf,vU);if(t.a<.5)discard;vec3 n=normalize(normalize(vN)+vec3(vQ.x*.35,vQ.y*.45,.12));
  oC=vec4(n*.5+.5,1.);oN=vec4(t.r/max(t.a,.01),0.,clamp((vP.y-uBox.y)/uBox.w,0.,1.),1.);}`];
S.shootWood=[COMMON+`layout(location=0) in vec3 aP;layout(location=1) in vec3 aN;uniform vec4 uBox;out vec3 vN;
void main(){vN=aN;gl_Position=vec4((aP.x-uBox.x)/uBox.z,(aP.y-uBox.y)/uBox.w*2.-1.,-aP.z*.12,1.);}`,COMMON+GBUF+`in vec3 vN;void main(){oC=vec4(normalize(vN)*.5+.5,1.);oN=vec4(.55,1.,.1,1.);}`];
S.far=[COMMON+`
layout(location=3) in vec4 i0;layout(location=4) in vec4 i1; // foot, height | sprite + 16 if mirrored, tint*8 + seed, slope x, slope z
uniform vec4 uBx[16];                                        // width over height, and the sprite's place in the atlas
out vec2 vU;out vec3 vW;out float vH;flat out vec3 vR;flat out vec3 vT;flat out vec4 vK;flat out float vCs;
void main(){
  vec2 q=vec2[6](vec2(-1,0),vec2(1,0),vec2(1,1),vec2(-1,0),vec2(1,1),vec2(-1,1))[gl_VertexID];
  vec3 to=normalize(vec3(uCam.x-i0.x,0.,uCam.z-i0.z)),r=vec3(to.z,0.,-to.x);int sp=int(i1.x+.5);float mi=sp>15?-1.:1.;vec4 bx=uBx[sp&15];
  float w=windAt(i0.xz*.4).z;
  vec3 P=i0.xyz+r*q.x*bx.x*.5*i0.w+vec3(0,1,0)*(q.y*1.04-.04)*i0.w+to*i0.w*.35;P.xz+=uWind.xy*w*q.y*i0.w*.025;
  vU=bx.yz+vec2(q.x*mi*.5+.5,q.y)*vec2(.125,.5);vH=q.y;vW=P;vR=r*mi;vT=to;vK=vec4(0.,0.,fract(i1.y),floor(i1.y)/8.);vCs=cloudFar(i0.xz);
  gl_Position=uVP*vec4(P,1.);
}`,COMMON+GBUF+`
uniform sampler2D tIA,tIB;in vec2 vU;in vec3 vW;in float vH;flat in vec3 vR;flat in vec3 vT;flat in vec4 vK;flat in float vCs;
void main(){
  vec4 a=texture(tIA,vU);float al=smoothstep(.26,.55,a.a);if(al<.08)discard;
  vec4 b=texture(tIB,vU);vec3 m=a.xyz/max(a.a,.05)*2.-1.;b/=max(b.a,.05);
  vec3 n=normalize(vR*m.x+vec3(0,1,0)*m.y+vT*m.z*.8);
  float v=dot(n,uSun.xyz)*.40+n.y*.16+.34+(b.r-.60)*.45+(vK.z-.5)*.12+(b.b-.5)*.10;
  vec3 a0=vec3(.13,.21,.12),a1=vec3(.22,.33,.14),a2=vec3(.39,.50,.18),a3=vec3(.60,.65,.27);
  vec3 c=mix(mix(mix(a0,a1,smoothstep(.27,.31,v)),a2,smoothstep(.47,.51,v)),a3,smoothstep(.69,.73,v));
  c*=mix(vec3(.90,1.02,.92),vec3(1.12,1.,.82),vK.w);c=mix(c,vec3(.36,.26,.20),b.g);
  c*=mix(.72,1.,smoothstep(.0,.25,b.b));
  put(fogIt(light(c,smoothstep(.22,.54,v)*mix(.42,1.,vCs)),vW),n,.45);oC.a=al;
}`];
/* the shadow each of those trees lays on the field */
S.farShade=[COMMON+`
layout(location=3) in vec4 i0;layout(location=4) in vec4 i1;uniform vec4 uBx[16];out vec2 vU;out float vF;
void main(){
  vec2 q=vec2[6](vec2(-1,-1),vec2(1,-1),vec2(1,1),vec2(-1,-1),vec2(1,1),vec2(-1,1))[gl_VertexID];
  float wd=uBx[int(i1.x+.5)&15].x*i0.w*.5,L=min(2.6,length(uSun.xz)/max(uSun.y,.12))*i0.w;
  vec2 s=-normalize(uSun.xz),t=vec2(-s.y,s.x);
  // it lies on the ground, so it is as long as the sun is low
  vec2 c=i0.xz+s*L*.46;vec2 o=t*q.x*wd*.86+s*q.y*(L*.52+wd*.45);
  vec3 P=vec3(c.x+o.x,i0.y+.35,c.y+o.y);P.y+=dot(P.xz-i0.xz,i1.zw);
  vU=q;float d=distance(P,uCam.xyz);vF=1.-exp(-d*d/(d+1300.)/3000.);gl_Position=uVP*vec4(P,1.);gl_Position.z-=.00002*gl_Position.w;
}`,COMMON+GBUF+`
in vec2 vU;in float vF;void main(){float r=length(vU*vec2(1.,1.))+(texture(tNoise,vU*.7).r-.5)*.35;float a=smoothstep(.92,.80,r);if(a<.02)discard;
  vec3 k=clamp(cShade.rgb/cSun.rgb*1.25,0.,1.);oC=vec4(mix(vec3(1.),k,a*(1.-vF*.75)*(1.-.7*uSun.w)),1.);oN=vec4(1.);}`];
