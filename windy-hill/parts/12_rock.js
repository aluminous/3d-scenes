/* rock: a convex body cut by planes, cracked into a few blocks, its skin split into flakes along one grain. The same
   functions carve the mesh once on the GPU (S.bake) and find, for every pixel, the flake it lies on: each flake is a
   true plane, so it takes one flat tone, throws its shadow on the lower one beside it and weights the ink between them */
const INST=`layout(location=3) in vec4 i0;layout(location=4) in vec4 i1;layout(location=5) in vec4 i2;layout(location=6) in vec4 i3;layout(location=7) in vec4 iK;`;
const NP=26,NB=7;
const ROCK=LATT+`
uniform vec4 uPl[${NP}];uniform vec4 uBk[${NB}];   // the planes; where the blocks sit and how proud
uniform vec4 uRk;uniform vec4 uRm;uniform mat3 uBd; // flake size, seed | mean radius, relief, tilt, depth of the cracks | stone to grain
struct Flake{vec3 P,N,r;int b;};
// radius along d before anything has flaked off, and which way the stone faces there
float body(vec3 d,out vec3 g){
  float s=0.;g=vec3(0.);for(int k=0;k<${NP};k++){float c=dot(d,uPl[k].xyz);if(c>.12){float q=c*c;q*=q;q*=q;q*=q;q*=q;s+=q;g+=uPl[k].xyz*(q/c);}}   // a power of 32: edges stay sharp
  g=normalize(g);return uRm.x*pow(s,-1./32.);
}
vec3 bend(vec3 u){return .30*sin(u.yzx*1.15+uRk.w)+.11*sin(u.zxy*2.7+uRk.w*2.3);}
vec3 grain(vec3 p){vec3 u=uBd*p/uRk.xyz;return u+bend(u);}
Flake flake(ivec3 id){
  int s=int(uRk.w);vec3 u=vec3(id)+.5+(h3(id,s)-.5)*.85,p=(((u-bend(u))*uRk.xyz)*uBd),g;Flake f;
  vec3 d=normalize(p+1e-5);float r=body(d,g);p=d*r;f.r=h3(id,s+1);vec3 q=h3(id,s+2)-.5;
  float m=1e9;f.b=0;for(int k=0;k<${NB};k++){vec3 v=uBd*(p-uBk[k].xyz)*vec3(.45,1.,.75);float D=dot(v,v);if(D<m){m=D;f.b=k;}}
  q=q*vec3(.30,.60,.74)+(h3(ivec3(f.b,3,0),s)-.5)*vec3(.34,.46,.56);
  f.N=normalize(g+(q*uRm.z)*uBd);f.P=p+g*((f.r.x-.5)*uRm.y+uBk[f.b].w);
  return f;
}
float rise(Flake f,vec3 O,vec3 g){return clamp(dot(f.P-O,f.N)/max(dot(g,f.N),.35),-.17*uRm.x,.10*uRm.x);}   // how far its plane stands off the body at O
`;
S.bake=[COMMON+ROCK+`
layout(location=0) in vec3 aD;uniform vec4 uOc[130];uniform vec4 uOb[6];uniform int uOn[7];uniform vec4 uCe;uniform float uEd; // planes of the rocks leaning on this one, and a sphere round each | centre, 1 if it stands on the hill | angle between mesh points
out vec3 bP;out vec3 bN;out vec4 bO;
void main(){
  vec3 d=normalize(aD),g,q;float r=body(d,g);vec3 O=d*r;ivec3 id,nb;float e;
  plates3(grain(O),uRk.xyz,int(uRk.w),id,nb,e,q);Flake A=flake(id),B=flake(nb);
  // on both sides of a joint the nearest points are drawn onto it: every flake ends in a clean edge with an upright step below
  vec3 tb=q*uBd;tb-=g*dot(tb,g);float ts=max(length(tb),.25),es=e/ts;tb/=ts;
  if(es*length(tb-d*dot(tb,d))<uEd*r*mix(1.12,1.6,smoothstep(2.5,6.,uRk.y/(uEd*r)))){O+=tb*(es-.015*uRk.y);d=normalize(O);r=body(d,g);O=d*r;e=0.;}
  float gr=A.b==B.b?0.:smoothstep(uRm.w*1.1,0.,e);bP=O+g*(rise(A,O,g)-uRm.w*gr);bN=g;
  // open sky above each point, with the hill and the neighbouring rocks in the way
  float oc=0.,W=0.,Lm=1.5*uRm.x;vec3 o=bP+A.N*.05*uRm.x,t1=normalize(cross(A.N,abs(A.N.y)<.9?vec3(0,1,0):vec3(1,0,0))),t2=cross(A.N,t1);
  for(int i=0;i<12;i++){
    float y=sqrt(1.-(float(i)+.5)/12.),a=float(i)*2.39996,k=sqrt(1.-y*y),hit=0.;vec3 l=(t1*cos(a)+t2*sin(a))*k+A.N*y;
    for(int j=0;j<6;j++){int s0=uOn[j],s1=uOn[j+1];if(s0==s1)continue;vec3 c=uOb[j].xyz-o;float b=dot(c,l),D=dot(c,c),u=uOb[j].w-D+b*b;if(u<0.||b<0.&&D>uOb[j].w||b-sqrt(u)>Lm)continue;float n0=0.,n1=Lm;
      for(int m=s0;m<s1&&n0<n1;m++){float dn=dot(uOc[m].xyz,l),h=uOc[m].w-dot(uOc[m].xyz,o);if(dn>1e-4)n1=min(n1,h/dn);else if(dn<-1e-4)n0=max(n0,h/dn);else if(h<0.)n1=-1.;}
      if(n0<n1)hit=max(hit,1.-n0/Lm);}
    if(uCe.w>.5)for(int m=0;m<3;m++){float t=(.12+.35*float(m*m)*.5)*uRm.x;vec3 w=uCe.xyz+o+l*t;if(w.y<hGrad(w.xz).x)hit=max(hit,1.-t/Lm);}
    oc+=hit;}
  bO=vec4(O,uCe.w<0.?2.:(1.-oc/12.)*(1.-.75*gr));   // 2: a loose stone, shaded by its height above the ground instead
  gl_Position=vec4(0.);gl_PointSize=1.;
}`,`#version 300 es
precision mediump float;void main(){}`,['bP','bN','bO']];
S.rock = [COMMON+INST+`
layout(location=0) in vec3 aP;layout(location=1) in vec3 aN;layout(location=2) in vec4 aO;
out vec3 vW;out vec3 vN;out vec4 vO;flat out vec3 vR0;flat out vec3 vR1;flat out vec3 vR2;flat out vec4 vK;flat out vec3 vS;flat out vec3 vC;
void main(){
  mat4 M=mat4(i0,i1,i2,i3);vec4 w=M*vec4(aP,1.);vW=w.xyz;vC=i3.xyz;
  vS=vec3(length(i0.xyz),length(i1.xyz),length(i2.xyz));vR0=i0.xyz/vS.x;vR1=i1.xyz/vS.y;vR2=i2.xyz/vS.z;
  vN=normalize(mat3(vR0,vR1,vR2)*(aN/vS));vO=aO;vK=iK;
  #ifdef SHADOWPASS
  gl_Position=uSP*w;
  #else
  gl_Position=uVP*w;
  #endif
}`, COMMON+SHADOW+GBUF+ROCK+`
uniform sampler3D tV;
in vec3 vW;in vec3 vN;in vec4 vO;flat in vec3 vR0;flat in vec3 vR1;flat in vec3 vR2;flat in vec4 vK;flat in vec3 vS;flat in vec3 vC; // vK: random, palette, brightness, moss
const mat3 SLANT=mat3(.8035,.5050,-.3152,-.0376,.5715,.8197,.5941,-.6468,.4783);   // a face that cuts the block of noise at a slant never shows the same mark twice
vec3 ramp4(vec3 a,vec3 b,vec3 c,vec3 d,float v,vec3 t){vec3 w=vec3(.018);vec3 k=smoothstep(t-w,t+w,vec3(v));return mix(mix(mix(a,b,k.x),c,k.y),d,k.z);}
void main(){
  mat3 R=mat3(vR0,vR1,vR2);float d=distance(vW,uCam.xyz),p1=d*uRight.w,sc=(vS.x+vS.y+vS.z)/3.;int s=int(uRk.w);
  vec3 O=vO.xyz,g;ivec3 id,nb;float e;plates3(grain(O),uRk.xyz,s,id,nb,e,g);float e2=ee;
  Flake A=flake(id),B=flake(nb);float T=uRk.y*sc,k1=smoothstep(.62,.22,p1/T);                 // flakes only a pixel or two thick blend into the face
  vec3 Lo=uBd*O*sc,dX=dFdx(Lo),dY=dFdy(Lo),L=uBd*(((vW-vC)*R)/vS)*sc,n0=normalize(vN),NA=normalize(R*(A.N/vS)),NB=normalize(R*(B.N/vS)),N=normalize(mix(n0,NA,k1));
  // the joint, measured along the face, its corners rounded as a pen would
  vec3 gb=g*uBd,gw=normalize(R*gb),Q=O+gb*e,g0=normalize((n0*R)*vS);float gn=dot(gw,N),rt=sqrt(max(1.-gn*gn,.07));
  float gap=(rise(B,Q,g0)-rise(A,Q,g0))*sc;bool bl=A.b!=B.b;                                  // > 0: the neighbour stands higher
  // the upright step between two flakes: a face of its own that belongs to the higher one
  float wall=step(e,sqrt(max(1.-pow(dot(gb,g0),2.),.06))*.021*uRk.y)*step(1.6,abs(gap)/p1)*step(.1,k1);   // (thinner than a line, it is left to the pen)
  if(wall>0.){N=normalize(gw-n0*dot(gw,n0))*(gap>0.?-1.:1.);if(gap>0.)A=B;}
  float rr=uRk.y*.42,hh=max(rr-(e2-e),0.)/rr;e=(e-hh*hh*rr*.25)*sc/rt;
  float px=max(length(vec2(dot(g,dX),dot(g,dY)))/rt,p1*.6),aa=px*.6;
  float hb=.5*sat(1.-e/(px*.75))*k1*(1.-wall);N=normalize(mix(N,normalize(mix(n0,NB,k1)),hb));A.r=mix(A.r,B.r,hb);
  // stone noise that runs with the grain
  vec3 sd=vec3(uRk.w*.37,uRk.w*.19,uRk.w*.53)+vK.x*7.,big=smoothstep(.7,1.,T)*vec3(1.),Lk=L/clamp(T/.22,.45,mix(1.6,5.5,big.x));
  vec4 f0=texture(tV,L*vec3(.045,.10,.07)+sd.zyx),f1=texture(tV,Lk*vec3(.16,.62,.34)+sd),b1=textureLod(tV,L/(uRk.xyz*sc)*vec3(.13,.15,.14)+sd*.31,2.4),f2=texture(tV,Lk*vec3(.55,1.7,.95)+sd.yzx),f3=texture(tV,Lk*vec3(1.6,4.1,2.5)+sd.zxy);
  vec3 eh=h3(id+nb,s+5);
  float seam=max(smoothstep(.05,.30,abs(gap)/T),smoothstep(.012,.06,1.-dot(NA,NB))),brk=smoothstep(.34,.44,f2.a+.30*max(gap,0.)/T+(bl?.2:0.));
  float wi=px*(.24+.50*eh.x*eh.x)+clamp(gap,0.,T)*.13+(bl?T*.10*eh.y:0.),ink=cov(e,wi,px*1.12)*seam*brk*k1;
  float sl=dot(gw,uSun.xyz),nl=dot(N,uSun.xyz),ws=min(max(gap,0.)*max(sl+.25,0.)/max(nl,.30)*1.5,T*1.1),shd=smoothstep(ws+aa,ws-aa,e)*step(px*.35,ws)*k1;
  float rim=smoothstep(T*.10+px*1.4,T*.03,abs(e-T*.12-px))*smoothstep(-.10,-.35,gap/T)*smoothstep(.45,.55,f2.g)*k1;   // a worn, paler arris above a drop
  // smaller flakes inside some of the large ones: a face needs quiet places too
  vec3 S2=uRk.xyz*sc*vec3(.40,.34,.40),r2=vec3(.5),m=N;float i2=0.,c2=0.,k2=smoothstep(.55,.20,p1/S2.y)*smoothstep(.40,.50,A.r.y+(f1.r-.5)*.5)*(1.-wall);
  if(k2>.01){
    vec3 a=L/S2+(f2.rgb-.5)*.5+.16*sin(L.yzx/S2*1.9+sd),h2;ivec3 i,j;float w;plates3(a,S2,s+20,i,j,w,h2);
    vec3 hw=normalize(R*(h2*uBd));float hn=dot(hw,N),ht=sqrt(max(1.-hn*hn,.07));r2=h3(i,s+21);vec3 q=h3(i,s+22)-.5,rj=h3(j,s+21);float df=rj.x-r2.x,ad=abs(df);bool lo=df>0.;
    w/=ht;float pw=max(length(vec2(dot(h2,dX),dot(h2,dY)))/ht,p1*.6);
    m=normalize(N+R*((q*vec3(.30,.55,.70)*k2)*uBd));
    float wt=pw*.16,ww=wt+pw*.40*(lo?r2.y:rj.y)+ad*S2.y*.10;i2=cov2(w,lo?ww:wt,lo?wt:ww,pw*1.1)*smoothstep(.10,.30,ad)*smoothstep(.40,.50,f2.b*.6+f1.a*.4+.10*ad);
    float w2=min(max(ad-.1,0.)*S2.y*.55*max(dot(lo?hw:-hw,uSun.xyz)+.25,0.)/max(nl,.3),S2.y*.8);c2=cov2(w,lo?w2:0.,lo?0.:w2,pw*1.1);
  }
  float ao=vO.w,gy=vW.y-hGrad(vW.xz).x,ft=smoothstep(-.4,2.2,gy/T+(f2.g-.5)*1.4);if(ao>1.5){ao=mix(.45,1.,smoothstep(-.2,3.5,gy/T));}
  // in the light: four flat tones, one to a flake, now and then a second brushed across it
  float q1=1.-wall,pal=vK.y,v=dot(m,uSun.xyz)+(b1.r-.5)*.22*q1+(A.r.z-.5)*.18*q1+(r2.z-.5)*.10*k2-.12*wall;
  vec3 a1=mix(vec3(.36,.305,.25),vec3(.36,.335,.34),pal),a2_=mix(vec3(.50,.45,.36),vec3(.575,.55,.50),pal),a3=mix(vec3(.655,.61,.49),vec3(.735,.72,.645),pal),a4=mix(vec3(.80,.76,.62),vec3(.88,.88,.81),pal);
  vec3 al=ramp4(a1,a2_,a3,a4,v,vec3(.18,.44,.70));al=mix(al,a4*1.05,rim*.7);
  // blocks are mostly mixed from one pot, a few flakes from another
  float w=(f0.b-.5)*4.+2.5+(h3(ivec3(A.b,5,0),s).x-.5)*1.6+(A.r.z-.5)*1.5+(r2.z-.5)*k2*.7;
  vec3 hu=w<1.1?mix(vec3(1.05,.91,.81),vec3(1.07,.94,.90),pal):w<2.1?mix(vec3(1.02,.96,.89),vec3(1.03,.98,.96),pal):w<3.2?vec3(1.):w<4.1?vec3(.93,1.,.90):mix(vec3(.95,.99,1.03),vec3(.92,1.,1.02),pal);
  float ru=step(.945,A.r.y)*.8+step(.93,r2.y)*k2*.6;hu=mix(hu,mix(vec3(1.02,.78,.66),vec3(1.10,.80,.70),pal),sat(ru));   // iron
  al*=hu*(.93+.14*r2.x*k2+.07*A.r.x);al*=mix(1.,.86,smoothstep(.555,.565,b1.g)*.8*q1);
  // in shade: near black in the cracks, teal or slate where a flake sees the sky
  float ks=.40+.30*m.y+(A.r.x-.5)*.46+(r2.x-.5)*.26*k2+(b1.b-.5)*.36*q1+(f0.r-.5)*.30-(1.-ao)*.62-.12*wall;
  vec3 s0=mix(vec3(.24,.21,.20),vec3(.31,.21,.21),pal),s1=mix(vec3(.42,.39,.36),vec3(.60,.43,.42),pal),s2=mix(vec3(.57,.56,.50),vec3(.80,.60,.58),pal),s3=mix(vec3(.76,.74,.62),vec3(1.05,.80,.76),pal);
  vec3 sh=ramp4(s0,s1,s2,s3,ks,vec3(.14,.40,.68))*mix(vec3(1.),hu,.45);
  sh+=vec3(.09,.13,.0)*al*smoothstep(1.6,.0,gy)*smoothstep(.4,-.4,m.y)*1.3;                                    // green thrown up by the grass
  // under the nose: pits, crystals and short scratches
  float nr=smoothstep(.0085,.0030,p1);
  if(nr>.01){vec4 f4=texture(tV,SLANT*(L*vec3(1.5,4.3,2.4))+sd,1.7),f5=texture(tV,SLANT*(L*vec3(9.7,12.1,10.3))+sd.yxz);float bz=mix(.30,1.,smoothstep(.44,.56,f2.b*.6+f1.b*.4));
    al*=1.-(.10*smoothstep(.40,.375,f4.r)-.07*smoothstep(.62,.645,f4.b))*nr*bz;al=mix(al,al*.50,smoothstep(.33,.29,f5.g)*nr*.8);al=mix(al,min(al*1.25+.04,1.),smoothstep(.70,.73,f5.b)*nr*.7);sh*=1.-.17*smoothstep(.40,.375,f4.r)*nr*bz;}
  // hatching that follows the grain and dies out, and a few cracks across it
  float gl=L.y*9./clamp(T/.22,.6,mix(2.,7.,big.x))+f1.g*5.+f2.b*2.4,gf=fwidth(gl),hat=cov(abs(fract(gl)-.5),.045,gf)*smoothstep(.55,.63,f2.a)*smoothstep(.50,.15,gf);
  float cw=fwidth(f2.r)*1.1+.002,crk=cov(abs(f2.r-.49),.005,cw)*smoothstep(.56,.62,f1.a)*smoothstep(.11,.03,cw);
  // moss in the seams and on what faces up; lichen in small coins
  float mo=m.y*.44+f1.a*.46+f2.g*.28+(f3.g-.5)*.22+smoothstep(T*.5,0.,e)*.14+(1.-ao)*.16-.22*(1.-vK.w),ms=smoothstep(.98,1.0,mo)*step(.02,vK.w)*(1.-wall*.8);
  vec3 mc=mix(vec3(.33,.40,.15),vec3(.47,.53,.20),smoothstep(.47,.50,f3.r));mc=mix(mc,vec3(.60,.63,.26),smoothstep(.62,.65,f3.b)*step(.3,v));
  vec3 lc=L/.31+sd,li=floor(lc),lr=h3(ivec3(li),77);float ld=length(lc-li-.3-.4*lr)-(.06+.17*lr.x)*step(lr.y,.30)+(f3.r-.5)*.30+(f2.b-.5)*.12,la=p1/.31*.8;
  float lic=smoothstep(la,-la,ld)*step(lr.y,.30)*smoothstep(.10,.03,p1);vec3 lk=lr.z<.80?vec3(.80,.83,.70):vec3(.84,.64,.30);
  al=mix(al,lk,lic*.7);sh=mix(sh,lk*.75,lic*.5);al=mix(al,mix(al*.7,mc,.86),ms);sh=mix(sh,mc*vec3(.80,.78,.60),ms*.9);
  // where the sea reaches: a pale tide line, dark wet rock and weed under it, foam at the waterline
  if(vW.x>250.&&vW.y<-29.){float wy=vW.y+40.+(f1.r-.5)*2.6+(f2.g-.5)*1.1,wt=smoothstep(4.9,4.2,wy),we=smoothstep(3.1,2.6,wy+(f3.r-.5)*1.4);
    al=mix(al,al*1.10+.05,smoothstep(7.4,6.2,wy)*(1.-wt)*.8);al*=mix(1.,.56,wt);sh*=mix(1.,.72,wt);al=mix(al,vec3(.27,.35,.17),we*.62);sh=mix(sh,vec3(.24,.33,.20),we*.5);
    float fo=smoothstep(.75,.55,vW.y+40.+(f2.g-.5)*1.5-.45*sin(uCam.w*.9+vW.z*.35+vW.x*.2));al=mix(al,vec3(.95,.98,.97),fo);sh=mix(sh,vec3(1.35,1.32,1.22),fo);ms*=1.-max(wt,fo);}
  ink=mix(ink,smoothstep(5.,2.2,abs(gap)/p1),wall);   // a step only a pixel or two high is simply a line
  float line=max(max(ink,i2*k2*.85*q1),max(hat*.45,crk*.75*q1)*(1.-ms*.7))*(1.-lic*.5);
  float open=smoothstep(.30,.36,ao+(A.r.y-.5)*.16);
  float lit=smoothstep(.0,.035,v)*smoothstep(-.12,.0,dot(N,uSun.xyz)+(b1.r-.5)*.1)*shadowAt(vW+n0*.11)*mix(.25,1.,cloudShade(vW.xz))*(1.-max(shd,c2*k2*.85)*.94)*open;
  {float gz=dot(n0,uSun.xyz);lit*=mix(1.,smoothstep(-.30,-.04,gz)*mix(smoothstep(.44,.50,f2.g*.7+f1.r*.3),1.,smoothstep(.06,.24,gz)),wall);}   // where the sun only grazes a face, its steps catch the light here and there
  float Ng=.62*uSun.w;al=mix(al,dot(al,vec3(.3,.59,.11))*vec3(.82,1.,1.12),Ng);sh=mix(sh,dot(sh,vec3(.3,.59,.11))*vec3(.82,1.,1.12),Ng);
  vec3 col=mix(sh*cShade.rgb,al*cSun.rgb,lit)*mix(.70,1.,ft)*vK.z;
  col=mix(col,cInk.rgb*.40+col*.10,line*.94);
  put(fogIt(col,vW),n0,1.);
}`];

/* 3D noise, painted slice by slice on the GPU: stone has no unwrapped surface, it is carved out of this */
S.vol=[`#version 300 es
out vec2 vU;void main(){vec2 p=vec2((gl_VertexID<<1)&2,gl_VertexID&2);vU=p;gl_Position=vec4(p*2.-1.,0.,1.);}`,`#version 300 es
precision highp float;precision highp int;in vec2 vU;out vec4 o;uniform float uZ;
float h(ivec3 c,int s){uvec3 v=uvec3(c+ivec3(s*17,s*59,s*83))*1664525u+1013904223u;v.x+=v.y*v.z;v.y+=v.z*v.x;v.z+=v.x*v.y;v^=v>>16u;v.x+=v.y*v.z;return float(v.x>>8u)*(1./16777216.);}
float vn(vec3 p,int per,int s){ivec3 i=ivec3(floor(p));vec3 f=p-vec3(i);f=f*f*f*(f*(f*6.-15.)+10.);float r=0.;
  for(int k=0;k<8;k++){ivec3 o=ivec3(k&1,(k>>1)&1,k>>2);vec3 w=mix(1.-f,f,vec3(o));r+=w.x*w.y*w.z*h((i+o)%per,s);}return r;}
void main(){vec3 p=vec3(vU,uZ);vec4 q=vec4(0.);
  for(int c=0;c<4;c++){float a=.5,r=0.,n=0.;int per=5+c;for(int k=0;k<4;k++){r+=a*vn(p*float(per),per,c*11+k);n+=a;a*=.52;per*=2;}q[c]=clamp((r/n-.5)*2.1+.5,0.,1.);}
  o=q;}`];
