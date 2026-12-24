/* where the land breaks off: rock in the same flakes as the boulders, sand at its foot, and the water that works at both */
const COAST_=`
uniform sampler2D tShore;                          // metres to whatever breaks the water, round the cliff
float shoreAt(vec2 p){vec2 q=(p-vec2(280.,-470.))/vec2(512.,768.),k=min(q,1.-q);return mix(64.,textureLod(tShore,q,0.).r*64.,smoothstep(0.,.03,min(k.x,k.y)));}
vec3 cliffRock(vec3 w,vec3 n,float d,out float ink){
  float px=d*uRight.w,a=w.z*.92-w.x*.39;vec2 S=vec2(7.5,1.7),u=vec2(a,w.y+.34*a+1.4*sin(a/17.)+.5*sin(a/5.3+w.y*.2));
  ivec2 id,nb;float e;vec2 g;plates2(u/S,S,41,id,nb,e,g);vec3 r=h3(ivec3(id,1),42),q=h3(ivec3(id,2),42)-.5;
  float k=smoothstep(1.3,.4,px),v=dot(normalize(n+q*vec3(.9,.7,.9)*k),uSun.xyz)+(texture(tNoise,u/vec2(60.,17.)).b-.5)*.3;
  vec3 c=mix(vec3(.36,.31,.27),vec3(.52,.47,.40),smoothstep(.16,.20,v));c=mix(c,vec3(.68,.64,.53),smoothstep(.42,.46,v));c=mix(c,vec3(.82,.79,.67),smoothstep(.68,.72,v));
  c*=.90+.2*r.x;c=mix(c,c*vec3(1.05,.80,.68),step(.93,r.y)*k);c=mix(c,vec3(.42,.49,.20),smoothstep(.62,.66,texture(tNoise,w.xz/23.).b+n.y*.35)*.8);
  vec4 f=texture(tNoise,u/vec2(11.,4.3));ink=max(cov(e,(.02+.15*r.z)*smoothstep(.34,.62,f.r),px)*.85,cov(abs(f.b-.47)*2.2,.035*smoothstep(.40,.60,f.r),max(px,.02))*.5)*k;return c;
}
// the turf hangs over the edge in tufts, a ragged fringe that runs down the rock. hg: metres below the edge
void fringe(vec3 w,vec3 g,float hg,inout vec3 rk,inout float ik){
  float a=w.z*.92-w.x*.39,f1=texture(tNoise,vec2(a*.115,.3)).b,f2=texture(tNoise,vec2(a*.62,w.y*.045)).b,f3=texture(tNoise,vec2(a*2.3,w.y*.21)).r;
  hg+=(f1-.5)*5.+(f2-.5)*3.4+(f3-.5)*.9;float ha=fwidth(hg)*.7+.03,tf=smoothstep(4.1+ha,4.1-ha,hg);
  vec3 tg=g*mix(vec3(.50,.60,.52),vec3(1.),smoothstep(.45,.49,f2*.6+f3*.4))*mix(vec3(1.),vec3(1.14,1.08,.92),smoothstep(.56,.60,f2*.45+f3*.55))*mix(.62,1.,smoothstep(4.2,2.2,hg));
  rk=mix(rk,tg,tf);ik=max(ik*(1.-tf),cov(abs(hg-4.1),.05,ha*1.5)*.8*step(.40,f1));
}
vec3 sandCol(vec2 p,float up){vec3 c=mix(vec3(.86,.77,.56),vec3(.93,.86,.66),smoothstep(.45,.48,texture(tNoise,p/vec2(31.,13.)).b));return mix(c*vec3(.70,.72,.70),c,smoothstep(.55,.75,up+(texture(tNoise,p/19.).r-.5)*.8));}
// noise whose marks keep their size on the page and yet stay put in the world: one octave of scale fades into the next
vec4 pageNoise(vec2 p,vec2 S,float px,vec2 dx,vec2 dy){float k=log2(max(px*5.,1.)),i=floor(k),f=smoothstep(.2,.8,k-i),s=exp2(i);
  return mix(textureGrad(tNoise,p/(S*s)+i*.37,dx/(S*s),dy/(S*s)),textureGrad(tNoise,p/(S*s*2.)+i*.37+.37,dx/(S*s*2.),dy/(S*s*2.)),f);}
// water near enough to have waves. sd: metres to the shore or a rock
vec3 seaNear(vec2 p,float d,float dep,float sd,float cs,out float ink){
  float t=uCam.w,px=d*uRight.w;vec2 q=mat2(.86,-.51,.51,.86)*p,dx=dFdx(q),dy=dFdy(q);   // x along the crests, y the way they travel
  q.x+=5.*sin(q.y/31.+t*.07);
  vec4 A=pageNoise(q+vec2(0.,-t*.9),vec2(150.,46.),px,dx,dy),B=pageNoise(q+vec2(t*.4,-t*1.7),vec2(52.,17.),px,dx,dy);
  float k=A.b*.60+B.r*.40,fw=fwidth(k)*.8+.004;
  vec3 c=mix(vec3(.145,.375,.50),vec3(.20,.47,.60),smoothstep(.40-fw,.40+fw,k));c=mix(c,vec3(.29,.575,.69),smoothstep(.55-fw,.55+fw,k));
  ink=smoothstep(.006+fw,.0,abs(k-.40))*smoothstep(.46,.58,B.b)*.55;
  // the bottom shows through where it is shallow
  float sh=sd+(A.r-.5)*16.+(B.b-.5)*6.;c=mix(c,mix(vec3(.17,.50,.60),vec3(.27,.63,.68),smoothstep(.47,.50,B.r)),smoothstep(27.,24.,sh));c=mix(c,vec3(.42,.76,.74),smoothstep(11.,9.,sh));
  // crests catch the light
  float cr=B.r*.55+A.r*.45,cp=pageNoise(q*vec2(1.,1.5)+vec2(t*.7,-t*2.1),vec2(58.,15.),px,dx*vec2(1.,1.5),dy*vec2(1.,1.5)).b*.74+cr*.26;
  float gu=smoothstep(.40,.62,texture(tNoise,p/610.+t*.0012).r);cp-=.045*(1.-gu);   // white horses run in the gusts
  c=mix(c,vec3(.62,.86,.90),smoothstep(.665-fw,.665+fw,cr)*.75);c=mix(c,vec3(.97,.99,.98),smoothstep(.71-fw,.71+fw,cp)*.95);
  // foam: a net that tears as it drifts away from the rock, and lines of surf running in
  if(sd<34.){
    vec2 f=q+vec2(sin(q.y*.7+t*.5),cos(q.x*.6+t*.4))*.45,S=vec2(3.1,1.9);ivec2 a,b;float e;vec2 g;plates2((f+vec2(0.,-t*.35))/S,S,51,a,b,e,g);
    float n=texture(tNoise,p/27.+t*.004).b,n2=texture(tNoise,p/8.3-t*.01).r,near=smoothstep(30.,1.,sd+(n-.5)*26.);
    float u=sd/8.5+t*.13+n*1.5,w=fract(u),run=smoothstep(.0,.05,w)*smoothstep(.52,.10,w)*smoothstep(26.,9.,sd);
    float net=cov(e,(.05+.42*near*near)*(.55+.9*n2),max(px,.05))*smoothstep(.10,.32,near);
    float solid=smoothstep(.50,.56,run*.75+n2*.35+near*.12)+smoothstep(2.1,1.5,sd+(n2-.5)*2.6+.8*sin(t*.9+n*9.));
    float fo=sat(max(net*.92,solid));
    c=mix(c,mix(c,vec3(.55,.80,.85),.75),sat(near*1.2)*.5);c=mix(c,vec3(.955,.985,.975),fo);ink*=1.-near;
  }
  return c;
}
`;
/* hill: meadow, and a path of slabs, chips and beaten earth. Every stone is a cell that knows its neighbours,
   so it can tilt, catch a lit rim, drop a shadow on the lower stone beside it and take an ink line of varying weight */
S.hill = [COMMON+`
layout(location=0) in vec2 aP; out vec3 vW; out vec3 vN;
void main(){
  ivec2 i=ivec2(aP);vec2 p=aP/HN*2.*HALF-HALF;int m=int(HN);
  #define T(x,y) texelFetch(tHeight,clamp(i+ivec2(x,y),ivec2(0),ivec2(m)),0).r
  float s=4.*HALF/HN;
  vN=normalize(vec3((T(-1,0)-T(1,0))/s,1.,(T(0,-1)-T(0,1))/s));
  vW=vec3(p.x,T(0,0),p.y);gl_Position=uVP*vec4(vW,1.);
}`, COMMON+SHADOW+GBUF+LATT+DASH+PAVE+COAST_+`
in vec3 vW;in vec3 vN;
struct Mat{vec3 al;vec2 t;float ink;float shd;float v;};
void stones(vec2 p,vec2 S,int seed,float px,float rel,float ty,float vis,inout Mat m){
  ivec2 id,nb;float e;vec2 g;plates2(wander(p)/S,S,seed,id,nb,e,g);
  float h,hn;vec3 r,rn;float on=laid(id,S,seed,h,r),no=laid(nb,S,seed,hn,rn);h*=on;hn*=no;
  float aa=px*.7,jo=S.y*(.045+.07*r.z)*(1.-.75*step(ty,.12)),fade=smoothstep(.55,.20,px/S.y);
  float sl=dot(g,normalize(uSun.xz)),cot=length(uSun.xz)/max(uSun.y,.2);
  float ins=on*smoothstep(jo-aa,jo+aa,e)*vis;fade*=vis;
  // shadow thrown by the neighbour if it stands higher and the light comes over it
  float ws=max(0.,hn-h)*rel*max(sl,0.)*cot+jo*step(.001,hn-h)*step(0.,sl);
  float shd=smoothstep(ws+aa,ws-aa,e)*step(.001,ws)*fade;
  if(on<.5){m.shd=max(m.shd,shd);
    float wl=px*.5+S.y*.02;m.ink=max(m.ink,no*smoothstep(jo+wl+aa,jo+wl-aa,e)*fade*.55);return;}
  vec3 c=stoneCol(ty,r);
  vec4 q=texture(tNoise,p*vec2(.55,1.5)/S.y*.36+r.xy*7.),q2=texture(tNoise,p/S.y*.30+r.yz*5.);
  // worn face: a second flat tone, hairline cracks, a scatter of pits
  c=mix(c,c*vec3(.86,.83,.82),smoothstep(.535,.555,q.b)*.9);c=mix(c,c*1.10+.02,smoothstep(.60,.62,q2.r));
  float cw=fwidth(q2.r)*1.1+.002,cr=cov(abs(q2.r-.5),.004,cw)*smoothstep(.50,.62,q.b)*smoothstep(.10,.03,cw);
  float edge=smoothstep(jo+px*1.1+S.y*(.018+.05*max(0.,hn-h))+aa,jo+px*.3,e);
  // near the camera the two stones share the joint; the lower one carries the heavier line
  float b=smoothstep(max(rel*.55,px*1.7)+jo,jo,e);
  vec2 t=(h3(ivec3(id,2),seed).xy-.5)*.85*min(1.,rel*16.)+g*b*(hn<=h?.95:-.35);
  m.al=mix(m.al,c,ins);m.t=mix(m.t,t,ins);
  m.shd=mix(max(m.shd,shd),shd,ins);
  // a gap thinner than a pixel is simply part of the line
  m.ink=max(m.ink,max(smoothstep(1.3,.4,2.*jo/px),.55*(1.-no))*fade*smoothstep(jo+aa,jo-aa,e));
  float ik=max(edge*mix(.75,1.,step(h,hn)),cr*.75)*fade;
  ik*=mix(1.,smoothstep(.44,.52,q.r+.10*step(h,hn)),step(ty,.12));   // the crust only cracks here and there
  m.ink=mix(m.ink,ik,ins);m.v=mix(m.v,(r.x-.5)*.12,ins);
}
// fallen blades: sheets of thin leaves lying over one another, one leaf to a cell, every sheet at its own slant
float leafs(vec2 p,float an,int s,float px,out vec3 r,out float sh){
  float c=cos(an),k=sin(an);vec2 q=mat2(c,-k,k,c)*p/vec2(.31,.048),u=mat2(c,-k,k,c)*uSun.xz;float j=floor(q.y);
  q.x+=h3(ivec3(int(j),s,1),31).x;float i=floor(q.x);vec2 f=vec2(q.x-i,q.y-j);r=h3(ivec3(int(i),int(j),s),33);
  float x=(f.x-.5)/(.62+.36*r.y)+.5,b=4.*x*(1.-x),y=f.y-.5+(r.x-.5)*.30+(r.z-.5)*.34*b,w=(.09+.08*r.y)*sqrt(max(b,0.)),on=step(0.,b),a=px/.048;
  sh=on*sat((w-abs(y+sign(u.y)*.17))/a+.5);return on*sat((w-abs(y))/a+.5);
}
void main(){
  vec2 p=vW.xz;vec3 n=normalize(vN),V=normalize(uCam.xyz-vW);float d=distance(vW,uCam.xyz);
  float px=d*uRight.w/clamp(dot(n,V),.30,1.);
  vec4 A=texture(tNoise,p/170.),B=texture(tNoise,p/43.),C=texture(tNoise,p/11.),D=texture(tNoise,p/3.1),E=texture(tNoise,p/.83);
  vec4 mk=mask4(p);
  vec3 g=grassCol(A.r,B.r,A.b);
  // brush strokes: noise stretched along the lie of the grass, cut to flat marks
  vec2 q=mat2(uWind.x,uWind.y,-uWind.y,uWind.x)*p;
  float st=texture(tNoise,q*vec2(.055,.36)).b,st2=texture(tNoise,q*vec2(.02,.11)+.3).b;
  float brd=smoothstep(345.,394.,rimOf(p)),far=max(smoothstep(60.,240.,d),brd);   // brd: the grass thins out toward the plain
  float w=mk.x*mix(.70,1.,smoothstep(.0,.5,mk.b))+(C.r-.5)*1.7+(D.r-.5)*.7+isle(texture(tNoise,p/4.3+.2).b,mk.b);
  g*=mix(mix(.72,.52,smoothstep(1.,2.6,mk.x)),1.02,far);
  g*=1.-.30*smoothstep(.60,.66,st)*mix(.6,.35,far);
  g=mix(g,g*vec3(1.10,1.07,1.02),smoothstep(.60,.64,st2)*far);
  g=strokes(g,p,vW.y,smoothstep(70.,210.,d)*grazing(vW));
  // close to the eye: last year's blades lying under this year's
  float nr=smoothstep(15.,7.,d)*smoothstep(.14,.36,dot(n,V)),dn=smoothstep(1.,2.6,mk.x);
  if(nr>0.){
    vec3 l=g*vec3(.56,.62,.48),r;float sh;
    for(int i=0;i<5;i++){float fi=float(i),k=leafs(p+fi*3.7,-atan(uWind.y,uWind.x)+(fract(fi*.618+.1)-.5)*1.35,i,px,r,sh);
      vec3 b=r.z<mix(.30,.13,dn)?vec3(.68,.62,.30)*(.60+.40*r.x):r.z<.80?g*vec3(1.02,1.06,.84)*(.86+.40*r.y):g*vec3(.72,.76,.60);
      l*=1.-.42*sh;l=mix(l,b*(.62+.11*fi),k);}
    g=mix(g,l,nr);
  }
  // pen flicks in the turf, dense where the grass is short
  float fl=texture(tNoise,q*vec2(.9,4.2)).r,ff=fwidth(fl);
  g*=1.-.34*smoothstep(.030+ff,.0,abs(fl-.52))*smoothstep(.47,.56,D.b)*smoothstep(.12,.03,ff)*(1.-far);
  float gust=windAt(p).z;g*=1.+.16*gust*far;
  Mat m=Mat(g,vec2(0.),0.,0.,0.);
  float wf=max(fwidth(w)*.7,.012),soil=smoothstep(.76+wf,.76-wf,w),ty=mk.b;
  if(w<2.3&&d<150.){
    // earth: damp and dry patches, long drag marks across the slope, crumbs
    vec3 s1=mix(vec3(.50,.34,.22),vec3(.80,.56,.36),smoothstep(.75,.05,ty)),s2=mix(vec3(.62,.44,.29),vec3(.93,.71,.48),smoothstep(.75,.05,ty));
    vec3 so=mix(s1,s2,smoothstep(.40,.45,C.b*.6+D.r*.4));
    vec4 G=texture(tNoise,p*vec2(.34,1.35)+.3);
    so=mix(so,so*vec3(.80,.75,.74),smoothstep(.565,.585,G.b));
    so=mix(so,so*vec3(1.10,1.09,1.05),smoothstep(.60,.62,E.r*.5+D.b*.5));
    float gw=fwidth(G.r)*1.1+.003,dash=cov(abs(G.r-.5),.007,gw)*smoothstep(.50,.60,D.b)*smoothstep(.14,.04,gw);
    vec3 gap=mix(so,g*vec3(.62,.70,.60),smoothstep(.45,.95,ty)*smoothstep(.30,.42,D.b+.12*C.r));   // turf creeps into the joints of the paving
    m.al=mix(g,gap,soil);m.ink=dash*soil*.7;
    // the lip where the turf has been cut away: a dark line and its shadow on the earth
    float lip=cov(abs(w-.775),.022,wf*1.6)*smoothstep(.36,.48,D.b);m.ink=max(m.ink,lip*.85);
    m.shd=max(m.shd,smoothstep(.60,.70,w)*soil*.65*step(.42,D.r));
    if(px<.020)stones(p,vec2(.075,.050),11,px,.018,min(ty+.12,1.),1.,m);
    if(px<.075)stones(p,SB,7,px,.040,ty,1.,m);
    float flat_=smoothstep(NEAR3D*.72,NEAR3D*.95,d);
    if(flat_>.01)stones(p,SA,3,px,.105,ty,flat_,m);
    if(flat_<.99){                                  // up close the stones stand on the ground: only their shadow is drawn here
      ivec2 id,nb;float e,h;vec2 q=vec2(0.);vec3 r;float hT=mix(.03,.12,ty),k=0.;
      for(int i=0;i<2;i++){plates2(wander(p+q)/SA,SA,3,id,nb,e,q);float on=laid(id,SA,3,h,r);k=max(k,on*smoothstep(gapOf(r,ty)-.035,gapOf(r,ty)+.02,e)*(i==0?.8:1.));q=uSun.xz/max(uSun.y,.3)*hT*.6;}
      m.shd=max(m.shd,k*(1.-flat_));m.al*=1.-.35*k*(1.-flat_);
    }
  }
  m.al*=mix(.42,1.,smoothstep(-.3,.75,mk.y+(D.r-.5)*.5));
  vec3 nn=normalize(n+vec3(m.t.x,0.,m.t.y)*.55);
  float ndl=dot(nn,uSun.xyz)+m.v,on=smoothstep(2.3,1.6,w);
  // stones take three cut tones; the meadow keeps its soft one
  float tone=mix(1.,.80+.14*smoothstep(.44,.48,ndl)+.16*smoothstep(.76,.80,ndl),on*step(.0001,abs(m.t.x)+abs(m.t.y)));
  float lit=smoothstep(-.04,.16,ndl)*shadowAt(vW+n*.12)*mix(mix(.25,.50,far),1.,cloudShade(p))*(1.-m.shd*.92);
  if(p.x>250.){float st=smoothstep(.66,.56,n.y+(D.r-.5)*.1),lo=smoothstep(-36.2,-37.,vW.y+(D.r-.5)*1.2);if(st+lo>0.){float ik;vec3 rk=cliffRock(vW,n,d,ik)*mix(1.,.45,smoothstep(-470.,-455.,p.y)*smoothstep(345.,330.,p.y));
    vec2 uh=n.xz/-max(length(n.xz),.05);fringe(vW,g,hGrad(p+uh*9.).x-vW.y-9.*smoothstep(.28,.52,n.y),rk,ik);
    m.al=mix(m.al,sandCol(p,vW.y+40.),lo*(1.-st));m.al=mix(m.al,rk,st);m.ink=mix(m.ink,ik,max(st,lo));m.shd*=1.-max(st,lo);}}
  if(p.x<-240.&&p.y>160.&&abs(vW.y-7.5)<.7){vec2 q=p-vec2(-296.,216.);float mu=smoothstep(7.95,7.68,vW.y+(D.r-.5)*.24)*smoothstep(3000.,2600.,dot(q,q));vec3 w1=mix(vec3(.42,.34,.24),vec3(.60,.50,.36),smoothstep(.46,.50,D.b));m.al=mix(m.al,w1*mix(.72,1.,smoothstep(7.60,7.75,vW.y)),mu);}
  if(far>.02)m.ink=max(m.ink,(1.-step(250.,p.x)*smoothstep(.85,.75,n.y))*dashes(p,vW.y)*smoothstep(110.,230.,d)*grazing(vW)*(1.-soil)*.75);
  vec3 col=light(m.al*tone,lit);
  col=mix(col,cInk.rgb*.55+col*.16,m.ink*.92);
  put(fogIt(col,vW),n,soil*.2);
}`];

/* the larger path stones as real geometry, built in the vertex shader from the very cells the ground shader draws:
   each corner walks out from the middle of its cell until it meets the border with a neighbour */
S.slab = [COMMON+LATT+PAVE+`
uniform ivec4 uTile; uniform vec4 uLod; uniform vec4 uLod2;
out vec3 vW;out vec3 vN;out vec3 vE;flat out vec4 vR;
void main(){
  gl_Position=vec4(2.,2.,2.,1.);vW=vec3(0.);vN=vec3(0.,1.,0.);vE=vec3(0.);vR=vec4(0.);
  ivec2 id=uTile.xy*ivec2(5,10)+ivec2(gl_InstanceID%5,gl_InstanceID/5);
  float h;vec3 r;if(laid(id,SA,3,h,r)<.5)return;
  vec2 c=.5+(h3(ivec3(id,0),3).xy-.5)*.85,C=(vec2(id)+c)*SA;float d=distance(C,uCam.xz);if(d>NEAR3D)return;
  float ty=mask4(C).b;
  int v=gl_VertexID,ring,sg;
  if(v<48){int k=v%3;ring=min(k,1);sg=v/3+(k==2?0:k);}
  else{int q=(v-48)/6,k=(v-48)%6;ivec2 o=ivec2[6](ivec2(0,0),ivec2(0,1),ivec2(1,1),ivec2(0,0),ivec2(1,1),ivec2(1,0))[k];ring=1+q/16+o.y;sg=q%16+o.x;}
  float a=float(sg%16)*.392699,jo=gapOf(r,ty),acc=0.;vec2 dir=vec2(cos(a),sin(a));
  for(int i=0;i<9;i++){if(i==4)continue;ivec2 o=ivec2(i%3,i/3)-1;vec2 w=vec2(o)+.5+(h3(ivec3(id+o,0),3).xy-.5)*.85-c,q=w/SA;
    float g=dot(dir,q)/max(.5*dot(w,w)-jo*length(q),.001);if(g>0.)acc+=pow(g,14.);}
  float R=pow(acc,-1./14.)*(.86+.17*nz(C*.37+dir*.06).r+.10*nz(C*.71+dir*.17).b),H=mix(.030,.125,ty)*h*smoothstep(NEAR3D,NEAR3D*.78,d);
  float rad=ring==0?0.:ring==1?R*.66:ring==2?max(R-.028,R*.86):ring==3?R:R+.012,y=ring<2?1.:ring==2?.93:ring==3?.62:-.4;
  vec2 tl=(h3(ivec3(id,2),3).xy-.5)*.20*ty,q=C+dir*rad,p=q;
  for(int i=0;i<3;i++)p=q-(wander(p)-p);
  vec3 hg=hGrad(p),o3=vec3(dir.x,0.,dir.y),up=normalize(vec3(-hg.y-tl.x,1.,-hg.z-tl.y));
  vW=vec3(p.x,hg.x+(y+(ring<3?(nz(p*.8+r.xy).r-.5)*.5:0.))*H+(ring<4?dot(tl,p-C)*step(.01,H):0.),p.y);
  vN=ring==0?up:ring==1?up:ring==2?normalize(up+o3*.22):ring==3?normalize(up*.40+o3):normalize(o3+up*.05);
  vE=vec3(q,float(ring));vR=vec4(r,ty);gl_Position=uVP*vec4(vW,1.);
}`, COMMON+SHADOW+GBUF+LATT+PAVE+`
in vec3 vW;in vec3 vN;in vec3 vE;flat in vec4 vR;
void main(){
  vec3 n=normalize(vN),r=vR.xyz;float ty=vR.w,d=distance(vW,uCam.xyz),px=d*uRight.w;vec2 p=vW.xz;
  vec3 c=stoneCol(ty,r);
  // marks run along the stone, each stone turned its own way
  float an=(r.x-.5)*1.1;vec2 s=mat2(cos(an),sin(an),-sin(an),cos(an))*p;s.y+=vW.y*1.6;
  vec4 q=texture(tNoise,s*vec2(.95,2.9)+r.xy*7.),q2=texture(tNoise,s*vec2(.42,1.7)+r.yz*5.),q3=texture(tNoise,s*vec2(2.4,6.1)+r.zx*3.);
  float v=dot(normalize(n+vec3(q.r-.5,0.,q.b-.5)*.7),uSun.xyz)+(q3.r-.5)*.34+(q2.b-.5)*.25;
  c=mix(c,c*vec3(.87,.84,.83),smoothstep(.54,.56,q.b)*.85);c=mix(c,c*1.07+.025,smoothstep(.57,.59,q2.r));c=mix(c,c*vec3(.90,.97,.84),step(.55,r.y)*.8);
  float rim=smoothstep(1.3,2.2,vE.z);
  c=mix(c,vec3(.42,.48,.21),smoothstep(.70,.74,q2.g*.35+q3.b*.45+rim*.22+r.y*.16)*smoothstep(.3,.8,ty)*.8);
  c*=.72+.15*smoothstep(.40,.43,v)+.17*smoothstep(.78,.81,v);
  c*=1.+.16*smoothstep(1.55,1.95,vE.z)*smoothstep(2.35,2.05,vE.z)*smoothstep(.42,.52,q3.g);              // worn, paler arris
  float side=smoothstep(.72,.55,n.y);
  float cw=fwidth(q2.r)*1.1+.002,cr=cov(abs(q2.r-.47),.0035,cw)*smoothstep(.50,.60,q3.a*.25+q.g*.3+q.b*.6)*smoothstep(.12,.03,cw);
  float gl=vW.y*42.+q.r*3.,gw=fwidth(gl),st=side*smoothstep(.10+gw,.02,abs(fract(gl)-.5))*smoothstep(.45,.55,q3.b)*smoothstep(.6,.2,gw);
  float lit=smoothstep(-.02,.05,v)*shadowAt(vW+n*.1)*mix(.25,1.,cloudShade(p));
  vec3 col=mix(c*vec3(1.22,1.02,1.02)*cShade.rgb,c*cSun.rgb,lit);
  float N=.62*uSun.w;col=mix(col,dot(col,vec3(.3,.59,.11))*vec3(.82,1.,1.12),N);
  col*=1.-.45*smoothstep(3.0,3.8,vE.z);
  col=mix(col,cInk.rgb*.5+col*.18,max(cr*.8,st*.6));
  put(fogIt(col,vW),n,.85);
}`];

/* turf in the joints and along the edge of the path */
S.turf = [COMMON+SHADOW+LATT+PAVE+`
uniform ivec4 uTile; uniform vec4 uLod; uniform vec4 uLod2;
out vec3 vC;out vec2 vU;flat out vec3 vN;
void main(){
  gl_Position=vec4(2.,2.,2.,1.);vC=vec3(0.);vU=vec2(0.);vN=vec3(0.,1.,0.);
  vec3 r=rnd3(uvec3(gl_InstanceID+91,uTile.x+4096,uTile.y*8+32768+uTile.z));
  // blades come in tufts: every sixth instance number shares a root
  vec3 tr=rnd3(uvec3(gl_InstanceID/7+40961,uTile.x+4096,uTile.y*8+32768+uTile.z));
  vec2 c=(vec2(uTile.xy)+tr.xy)*uLod.x,p=c+(r.xy-.5)*.13;
  if(abs(p.x)>HALF-2.||abs(p.y)>HALF-2.)return;
  vec4 mk=mask4(p);if(mk.y<.03)return;
  vec3 hg=hGrad(p);float w=roughPath(p,mk),d=eyeTo(p,hg.x),un=smoothstep(1.7,2.1,max(w,mk.x-1.4));   // un: under the tall grass, only near the eye
  float win=smoothstep(uLod.z,uLod.z*.7,d)*mix(1.,smoothstep(10.5,7.,d),un);if(win<.05)return;
  float in_=smoothstep(.85,.45,w);                                   // deep in the path only the joints are green
  if(in_>.02&&tr.z>mix(.10,.62,smoothstep(.45,.95,mk.b))+.9*(1.-in_))return;
  if(onSlab(c)>.4)return;
  vec3 s=rnd3(uvec3(gl_InstanceID+777,uTile.x+99,uTile.y+uTile.z*512+5555));
  vec3 root=vec3(p.x,hg.x-.01,p.y),n=normalize(vec3(-hg.y,1.,-hg.z));
  float h=mix(.105,.20,smoothstep(.6,1.5,w))*(.5+s.x)*win*(1.+.25*un);
  vec3 wi=windAt(p);vec2 out_=(p-c)*7.;
  vec2 lean=wi.xy*.5+out_*.9+uWind.xy*sin(uCam.w*(3.+s.y*2.)+s.z*6.28)*.06*(1.+wi.z);
  for(int i=0;i<8;i++){vec2 v=p-uTouch[i].xy;float q=uTouch[i].z*exp(-dot(v,v)*1.6);lean+=v/(length(v)+.05)*q;h*=1.-.3*q;}
  int row=gl_VertexID/2,rows=int(uLod2.y);float t=float(row)/float(rows),side=row==rows?0.:float(gl_VertexID&1)*2.-1.;
  vec3 P=root+vec3(lean.x*t*t,t*(1.-.22*dot(lean,lean)*t),lean.y*t*t)*h;
  vec3 V=normalize(root-uCam.xyz),sd=normalize(cross(V,vec3(0,1,0))+vec3(cos(s.z*6.28),0.,sin(s.z*6.28))*.6);
  P+=sd*side*max(.0042*(.7+.7*s.y),d*uRight.w*.55)*(1.-pow(t,1.6)*.86);
  gl_Position=uVP*vec4(P,1.);
  float lit=smoothstep(-.06,.14,dot(n,uSun.xyz))*shadowAt(root+vec3(0.,.09,0.))*mix(.25,1.,cloudShadeV(p));
  vec3 b=grassCol(nz(p/170.).r,nz(p/43.).r,nz(p/170.).b)*mix(.82,1.14,floor(tr.x*3.)/2.);
  b=mix(b,vec3(.80,.72,.36),step(.93,s.y)*.7);
  vC=fogIt(light(mix(b*vec3(.36,.46,.42),b*1.12,smoothstep(.0,.8,t))*mix(1.,.45,step(s.x,.14))*mix(1.,.78,un),lit),root);
  vU=vec2(side,d);vN=n;
}`, null];

/* broad-leaved plants at the foot of the rocks and the edge of the path: clover, plantain, dock */
S.weed = [COMMON+SHADOW+LATT+PAVE+`
uniform ivec4 uTile; uniform vec4 uLod; uniform vec4 uLod2;
out vec2 vU;out vec3 vW;flat out vec4 vK;flat out vec3 vC;
void main(){
  gl_Position=vec4(2.,2.,2.,1.);vU=vec2(0.);vW=vec3(0.);vK=vec4(0.);vC=vec3(0.);
  vec3 r=rnd3(uvec3(gl_InstanceID+4242,uTile.x+4096,uTile.y*8+32768));
  vec2 p=(vec2(uTile.xy)+r.xy)*uLod.x;if(abs(p.x)>HALF-3.||abs(p.y)>HALF-3.)return;
  vec3 hg=hGrad(p);float d=eyeTo(p,hg.x);if(d>uLod.z)return;
  vec4 mk=mask4(p);if(mk.y<.06)return;float w=roughPath(p,mk);if(w<.62)return;
  float zone=max(smoothstep(2.3,1.0,w),smoothstep(1.5,.2,mk.y))*.85+.5*smoothstep(.62,.72,nz(p/7.).b);
  if(r.z>zone*smoothstep(.36,.50,nz(p/5.+.4).r))return;
  if(w<1.4&&onSlab(p)>.3)return;
  vec3 s=rnd3(uvec3(gl_InstanceID+99,uTile.x+31,uTile.y+817));
  float pick=nz(p/6.+.7).r+(s.x-.5)*.25;int kind=pick<.45?0:pick<.62?1:2;
  int leaf=gl_VertexID/6,cv=gl_VertexID%6;vec2 q=vec2[6](vec2(-1,0),vec2(1,0),vec2(1,1),vec2(-1,0),vec2(1,1),vec2(-1,1))[cv];
  float fi=float(leaf),sz=(.75+.6*s.y)*smoothstep(uLod.z,uLod.z*.75,d);
  vec3 root=vec3(p.x,hg.x,p.y),dir,up=vec3(0,1,0);float len,wid,tilt;
  vec3 rl=rnd3(uvec3(gl_InstanceID*13+leaf,uTile.x+5,uTile.y+6));
  if(kind==0){                                       // clover: three round leaves on each of four stalks
    float st=floor(fi/3.),a=st*2.4+s.z*6.28;vec2 o=vec2(cos(a),sin(a))*(.035+.045*fract(st*.61+s.x))*sz;
    root.xz+=o;root.y+=(.07+.06*fract(st*.37+s.y))*sz;a+=mod(fi,3.)*2.094;dir=vec3(cos(a),.12,sin(a));len=.046*sz;wid=.027*sz;tilt=.1;
  }else if(kind==1){float a=fi*2.4+s.z*6.28;tilt=.35+.75*rl.x;dir=vec3(cos(a),tilt,sin(a));len=(.13+.09*rl.y)*sz;wid=.020*sz;}
  else{float a=fi*2.4+s.z*6.28;tilt=.45+.8*rl.x;dir=vec3(cos(a),tilt,sin(a));len=(.10+.09*rl.y)*sz;wid=.040*sz;}
  dir=normalize(dir);vec3 sd=normalize(cross(dir,up)),nl=cross(sd,dir);
  vec3 wi=windAt(p);
  vec3 P=root+dir*len*q.y+sd*wid*q.x;P.y-=len*(kind==0?.1:.55)*q.y*q.y;P.xz+=(wi.xy*.12+uWind.xy*sin(uCam.w*3.+s.z*9.+fi)*.02)*len*4.*q.y;
  gl_Position=uVP*vec4(P,1.);vW=P;vU=q;vK=vec4(float(kind),d,rl.z,s.x);
  float lit=shadowAt(root+vec3(0.,.08,0.))*mix(.25,1.,cloudShadeV(p));
  float nd=dot(normalize(nl+vec3(0.,.4,0.)),uSun.xyz);
  vec3 c=kind==0?vec3(.34,.47,.13):kind==1?vec3(.44,.54,.15):vec3(.30,.43,.13);
  c=mix(c,vec3(.56,.50,.20),step(.93,rl.z));c*=nd>.55?1.22:nd>.2?1.:.74;
  vC=light(c,lit*smoothstep(-.1,.15,nd));
}`, COMMON+GBUF+`
in vec2 vU;in vec3 vW;flat in vec4 vK;flat in vec3 vC;
void main(){
  float y=vU.y,pr=vK.x<.5?sqrt(max(0.,1.-pow(abs(y*2.-1.),2.4))):sin(3.1416*pow(clamp(y,0.,1.),vK.x<1.5?.75:.62));
  float x=abs(vU.x)/max(pr,.001);if(x>1.||pr<.05)discard;
  float nr=smoothstep(11.,3.,vK.y);
  vec3 c=vC*(vU.x>0.?1.:.84);
  if(vK.x<.5)c=mix(c,c*1.22+.03,smoothstep(.10,.05,abs(y-.55+abs(vU.x)*.25))*nr*.8);        // the pale chevron of clover
  c*=1.-.50*smoothstep(.16,.03,abs(vU.x))*nr*step(.5,vK.x);
  c*=1.-.62*smoothstep(.70,.95,x)*mix(.5,1.,nr);
  put(fogIt(c,vW),vec3(0,1,0),0.);
}`];

/* plain, woods, sea and far folds */
S.plain = [COMMON+`
layout(location=0) in vec3 aP;layout(location=1) in vec3 aN;layout(location=2) in float aD;out vec3 vW;out vec3 vN;out float vD;
void main(){vW=aP;vN=aN;vD=aD;gl_Position=uVP*vec4(aP,1.);}`, COMMON+GBUF+LATT+DASH+LAND+COAST_+`
in vec3 vW;in vec3 vN;in float vD;
void main(){
  vec3 n=normalize(vN),V=normalize(uCam.xyz-vW);vec2 p=vW.xz;float d=distance(vW,uCam.xyz),px=d*uRight.w;
  float cs=mix(cloudShade(p),cloudFar(p),smoothstep(420.,640.,length(p))),ink=0.;vec3 c;
  bool bay=max(abs(p.x),abs(p.y))<HALF-.5&&p.x>200.&&vW.y<-37.;float D_=bay?hGrad(p).x+40.:vD;
  if(D_<0.||bay){                                  // sea, stroked in bands that keep their size on the page
    vec2 v=p-uCam.xz;float th=(uCam.y-vW.y)/d,az=atan(v.x,-v.y),t=uCam.w;
    float y=pow(th,.62);vec2 s=vec2(az*1.6,y*15.);
    float a=texture(tNoise,s+vec2(t*.0025,-t*.0040)).b,b=texture(tNoise,s*vec2(2.7,2.2)+vec2(-t*.004,-t*.007)).r,k=a*.62+b*.38;
    vec3 deep=mix(vec3(.17,.42,.50),vec3(.45,.72,.78),smoothstep(1300.,7000.,d));
    c=mix(deep*.94,deep*1.12+vec3(.02,.04,.04),smoothstep(.46,.49,k));
    c=mix(c,vec3(.62,.88,.91),smoothstep(.585,.605,k)*.7);
    float fw=fwidth(k)+.002;c=mix(c,c*vec3(.46,.60,.72),smoothstep(.005+fw*.8,.0,abs(k-.43))*smoothstep(.42,.56,b)*.75);
    // shallows and the surf coming in
    float dp=-D_+(texture(tNoise,p/310.).r-.5)*5.;
    c=mix(c,vec3(.30,.70,.68),smoothstep(9.,1.,dp)*.75);
    float sw=sin(dp*1.15+t*.55+texture(tNoise,p/140.).b*5.);c=mix(c,vec3(.95,.98,.97),smoothstep(.80,.92,sw)*smoothstep(7.,1.5,dp)+smoothstep(1.1,.6,dp));
    c=mix(c,vec3(.95,.98,.97),smoothstep(.735,.75,texture(tNoise,mat2(.94,.34,-.34,.94)*s*vec2(2.6,5.2)+vec2(t*.006,0.)).r*.72+texture(tNoise,s*vec2(.61,.83)+.4).b*.28+.03)*smoothstep(4200.,1800.,d)*.7);
    float gl=pow(sat(dot(reflect(-V,normalize(vec3((a-.5)*.3,1.,(b-.5)*.3))),uDisc.xyz)),60.);
    float nr=smoothstep(1500.,650.,d);if(nr>0.){float ik,sd=min(shoreAt(p),64.);vec3 cn=seaNear(p,d,-D_,sd,cs,ik);c=mix(c,mix(cn,cInk.rgb*.5+cn*.3,ik),nr);}
    c=light(c,mix(.76,1.,cs));c+=cSun.rgb*gl*.8*uDisc.w;
    c=mix(c,cFog.rgb,(1.-exp(-pow(d/12500.,1.4)))*.9);c=mix(c,cAir.rgb,.18*smoothstep(900.,4000.,d));put(c,n,0.);return;
  }else{
    float r=length(p),far=smoothstep(1500.,2800.,d);
    vec4 B=texture(tNoise,p/430.),C=texture(tNoise,p/88.),D=texture(tNoise,p/23.);
    float fk=smoothstep(1300.,3000.,d);C=mix(C,texture(tNoise,p/643.),fk);D=mix(D,texture(tNoise,p/271.),fk);   // coarser marks far out, or the tiles would show
    ivec2 id,nb;float e;vec2 g;plates2(fieldWarp(p)/SF,SF,5,id,nb,e,g);
    vec3 k=h3(ivec3(id,2),9);float wd=woodAt(p,id,e),pw=max(abs(dot(g,dFdx(p)))+abs(dot(g,dFdy(p))),.02);
    // each field is one or two flat tones: hay, pasture, young corn; dry on the crests, greener in the hollows
    vec3 y1=vec3(.80,.74,.33),y2=vec3(.68,.68,.27),g1=vec3(.54,.62,.25),g2=vec3(.36,.50,.23);
    float dry=k.x*.86+(B.r-.5)*.55+(vW.y-4.)*.007,m=C.r*.6+D.b*.4;
    vec3 fi=dry>.58?mix(y2,y1,smoothstep(.45,.48,m)):dry>.32?mix(g1,y2,smoothstep(.55,.58,m)):mix(g2,g1,smoothstep(.50,.53,m));
    float an=k.y*3.1416;vec2 dr=vec2(cos(an),sin(an));float ro=dot(p+C.rb*3.,dr);
    if(k.z<.30){float z=ro/8.,f=fwidth(z);fi*=1.-.17*mix(smoothstep(.30,.20,abs(fract(z)-.5)),.45,smoothstep(.12,.40,f));}                 // rows of hay
    else if(k.z<.46){float z=ro/26.,f=fwidth(z);fi*=mix(.90,1.07,mix(smoothstep(.25-f,.25+f,abs(fract(z)-.5)),.5,smoothstep(.3,.9,f)));}     // mown in swathes
    else if(k.z>.84){float R=.33*smoothstep(.50,.74,D.b*.62+C.r*.38);fi=mix(fi,vec3(.27,.39,.17),smoothstep(R,R-.035,C.g)*step(.05,R)*step(.45,B.b)*.72);}   // gorse, in clumps
    // the foot of the hill is open meadow; fields begin where it levels out
    float mead=smoothstep(550.,465.,sqrt(length(p*p))+(B.r-.5)*110.);
    vec3 me=grassCol(texture(tNoise,p/170.).r,texture(tNoise,p/43.).r,texture(tNoise,p/170.).b);
    vec2 q=mat2(uWind.x,uWind.y,-uWind.y,uWind.x)*p;
    me*=1.-.105*smoothstep(.60,.66,texture(tNoise,q*vec2(.055,.36)).b);me=mix(me,me*vec3(1.10,1.07,1.02),smoothstep(.60,.64,texture(tNoise,q*vec2(.02,.11)+.3).b));me=strokes(me,p,vW.y,smoothstep(70.,210.,d)*grazing(vW));
    c=mix(fi,me,mead);
    // hedge banks and lanes between the fields, then the floor of the woods
    float hk=h3(ivec3(min(id,nb),3),9).x,open=(1.-mead)*(1.-far);
    c=mix(c,vec3(.80,.73,.55),cov(e,1.7,max(pw,.4))*step(hk,.12)*open*.9);
    vec3 dk=mix(vec3(.12,.23,.13),vec3(.20,.34,.16),smoothstep(.47,.53,D.b));
    c=mix(c,dk,cov(e,4.6+(D.r-.5)*7.+(C.b-.5)*5.,max(pw,2.))*step(.12,hk)*open*.94);
    vec3 can=mix(vec3(.13,.25,.15),vec3(.25,.39,.18),smoothstep(.46,.50,C.r*.5+D.b*.5));can=mix(can,vec3(.38,.49,.21),smoothstep(.56,.59,C.r*.45+D.r*.55));
    c=mix(c,can,wd);
    // far out it all runs together into long brush marks. They keep their size on the page and lie across the view
    vec2 pr=vec2(atan(p.x,-p.y)*2.6,pow(60./r,.55)*11.);float b1=texture(tNoise,pr).b,b2=texture(tNoise,pr*vec2(2.3,2.6)+.3).r,bv=b1*.55+b2*.45,bw=fwidth(bv)+.004;
    vec3 fc=mix(vec3(.17,.27,.18),vec3(.36,.46,.25),smoothstep(.43-bw,.43+bw,bv));fc=mix(fc,vec3(.52,.59,.29),smoothstep(.52-bw,.52+bw,bv));fc=mix(fc,vec3(.86,.82,.48),smoothstep(.60-bw,.60+bw,bv));
    fc*=mix(1.,.70,smoothstep(3500.,8000.,d));c=mix(c,fc,far);ink=smoothstep(.007+bw,.0,abs(bv-.43))*smoothstep(.45,.55,b2)*far*.45;
    ink=max(ink,dashes(p,vW.y)*smoothstep(110.,230.,d)*mix(.55,1.,mead)*(1.-wd)*(1.-far)*mix(.1,1.,grazing(vW))*.8);
    // the river
    float rv=riverAt(p),wr=9.+5.*C.b;
    if(rv<60.){float rp=max(fwidth(rv),.05),wa=smoothstep(wr+rp,wr-rp,rv);float wn=texture(tNoise,vec2(p.x/70.,p.y/17.)+uCam.w*.004).b,w2=texture(tNoise,p/vec2(31.,11.)-uCam.w*.006).r;
      // it carries the sky toward us along the ground, and shows its own green depth to whoever looks down
      vec3 wc=mix(mix(vec3(.17,.41,.47),vec3(.25,.54,.59),smoothstep(.47,.50,w2)),mix(vec3(.50,.76,.84),vec3(.80,.92,.94),smoothstep(.46,.50,wn)),smoothstep(.40,.56,pow(1.-sat(V.y),2.2)+(wn-.5)*.55));
      c=mix(c,vec3(.24,.36,.18),smoothstep(wr+9.,wr+3.,rv+(D.b-.5)*9.)*.8);c=mix(c,wc,wa);ink=max(ink*(1.-wa),cov(abs(rv-wr),rp*.45,rp)*.7);wd*=1.-wa;}
    // folds: one side takes the sun, the other goes a tone down, with a brushed edge between them
    vec3 nn=normalize(vec3(n.x*2.6,n.y,n.z*2.6));float nl=dot(nn,uSun.xyz),tn=nl-uSun.y+(B.b-.5)*.12+(C.r-.5)*.07;
    float bl=smoothstep(0.,90.,max(abs(p.x),abs(p.y))-HALF);c*=mix(vec3(1.),vec3(.66,.78,.76),smoothstep(-.045,-.075,tn)*bl);c*=1.+.07*smoothstep(.06,.09,tn)*bl;
    // pen: patches are outlined, and broken lines run with the contours as if following the fall of the ground
    ink=max(ink,cov(e,pw*.40,pw)*smoothstep(26.,7.,pw)*smoothstep(.15,.45,pw)*smoothstep(.36,.46,D.r*.5+C.g*.5)*open*.8);
    float hc=vW.y/3.6+B.r*2.6+C.b*.35,hw=fwidth(hc);ink=max(ink,smoothstep(min(.07,hw*1.3)+hw*.9,min(.01,hw*.3),abs(fract(hc)-.5))*smoothstep(.55,.60,texture(tNoise,p/vec2(150.,95.)+.6).b)*smoothstep(.45,.16,hw)*(1.-wd)*(1.-far)*(1.-mead)*.26*smoothstep(.45,.95,grazing(vW)));
    // sand along the shore
    float st=smoothstep(.80,.70,n.y)*step(250.,p.x);if(st>0.){float ik;vec3 rk=cliffRock(vW,n,d,ik);fringe(vW,me,10.-10.*smoothstep(.16,.48,n.y),rk,ik);c=mix(c,rk,st);ink=mix(ink,ik,st);}
    c=mix(c,sandCol(p,vD),smoothstep(3.4,2.4,vD)*(1.-st));
    float ga=windAt(p*.22).z;c*=1.+.13*ga*(1.-wd)*(1.-far);
    c=light(c,smoothstep(.02,.16,nl)*mix(mix(.40,.80,far),1.,max(cs,smoothstep(4200.,6500.,d))));
    c=mix(c,cInk.rgb*.5+c*.22,ink);
  }
  put(fogIt(c,vW),n,mix(.75,.30,smoothstep(700.,3000.,d))*step(0.,vD));
}`];
