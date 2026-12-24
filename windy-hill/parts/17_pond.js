/* ───────── the tarn: a mirror of the world above it, with reeds, lilies and things made by hand ───────── */
// its outline has an exact twin in the page's JavaScript
const POND=`
const vec3 TARN=vec3(-296.,7.6,216.);
float lobes(float a){return 20.5+3.2*sin(a*2.+.6)+2.1*sin(a*3.+2.)+1.1*sin(a*5.+.4)+.5*sin(a*9.+1.);}
float tarnAt(vec2 p){vec2 d=p-TARN.xz;if(dot(d,d)>15000.)return 99.;float c=cos(.42),s=sin(.42),u=(d.x*c+d.y*s)/1.42,v=d.y*c-d.x*s;return(length(vec2(u,v))-lobes(atan(v,u)))*1.12;}
vec2 onShore(float a,float T){float r=T/1.12+lobes(a),c=cos(.42),s=sin(.42),u=r*cos(a)*1.42,v=r*sin(a);return TARN.xz+vec2(u*c-v*s,u*s+v*c);}
// a bed of lily pads: at most one to a cell, and it keeps inside it. xy: middle, z: radius (0: none), w: which way its notch points
vec4 padIn(ivec2 i,float S,int seed){
  vec3 r=h3(ivec3(i,0),seed),q=h3(ivec3(i,1),seed);vec2 c=(vec2(i)+.5)*S;float T=tarnAt(c),R=S*(.17+.17*r.y);
  float bed=smoothstep(.50,.60,nz(c/31.+.13).b+.10*nz(c/6.).r)*smoothstep(-1.2,-2.2,T)*smoothstep(-13.,-8.,T);
  c+=(r.yz-.5)*(S-2.*R)*.9+.025*S*vec2(sin(uCam.w*.5+q.x*9.),cos(uCam.w*.43+q.y*9.));
  return vec4(c,r.x<bed*.86?R:0.,q.z*6.2832);
}`;
S.tarn=[COMMON+LATT+POND+`out vec3 vW;void main(){vec2 q=vec2[6](vec2(-1,-1),vec2(1,-1),vec2(1,1),vec2(-1,-1),vec2(1,1),vec2(-1,1))[gl_VertexID];vW=TARN+vec3(q.x*44.,0.,q.y*44.);gl_Position=uVP*vec4(vW,1.);}`,
COMMON+SHADOW+GBUF+LATT+POND+`
uniform sampler2D tRefl;uniform float uMir;in vec3 vW;
void pads(vec2 p,float S,int seed,float px,float nr,inout vec3 c,inout float on,inout float ink){
  ivec2 i=ivec2(floor(p/S));vec4 q=padIn(i,S,seed);if(q.z<=0.)return;
  vec2 v=p-q.xy;float l=length(v),a=mod(atan(v.y,v.x)-q.w+9.4248,6.2832)-3.1416,fw=max(fwidth(l),.002),R=q.z*(1.+.035*sin(a*5.+q.w)+.02*sin(a*11.));
  float nt=smoothstep(-fw,fw,abs(a)*l-l*.20-.004),in_=smoothstep(fw,-fw,l-R)*nt;
  // underneath, the pad darkens the water toward us
  float sh=smoothstep(R*1.25,R*.9,length(v+normalize(vW.xz-uCam.xz)*R*.10));c*=1.-.45*sh*(1.-in_)*(1.-on);
  vec3 r=h3(ivec3(i,2),seed);float ve=abs(fract(a*1.75+.5)-.5)/1.75*l;
  vec3 g=mix(vec3(.30,.46,.18),vec3(.47,.60,.22),step(.5,r.x));g=mix(g,vec3(.62,.50,.22),step(.90,r.y));g*=.88+.16*step(0.,sin(a+.6))+.12*smoothstep(R*.80,R*.94,l);
  g*=1.-.22*cov(ve,.006,fw)*nr*step(.06,l);
  c=mix(c,g,in_);on=max(on,in_);ink=max(ink*(1.-in_),in_*cov(abs(l-R*.985),.006+fw*.35,fw)*.85);
}
void main(){
  vec2 p=vW.xz;float T=tarnAt(p);if(T>3.)discard;
  float d=distance(vW,uCam.xyz),t=uCam.w,px=d*uRight.w;vec3 V=(uCam.xyz-vW)/d;vec2 uv=gl_FragCoord.xy*uRes.zw;
  // still, but for patches where the wind comes down, and a ring now and then where something has touched it
  float gu=smoothstep(.10,.75,windAt(p*1.6).z),n1=texture(tNoise,p/vec2(5.3,2.9)+vec2(-t*.018,t*.011)).r,n2=texture(tNoise,p/vec2(1.9,1.1)+vec2(t*.05,t*.03)).b,n3=texture(tNoise,p/17.+t*.004).b;
  vec2 s=(vec2(n1,texture(tNoise,p/vec2(4.1,3.3)+.4-t*.014).b)-.5)*.018*(.35+gu)+(vec2(n2,texture(tNoise,p/1.7+t*.04).r)-.5)*.020*gu*smoothstep(.10,.03,px);
  ivec2 ri=ivec2(floor(p/8.));vec3 rr=h3(ivec3(ri,int(floor(t/6.5+h3(ivec3(ri,3),19).x))),17);float ra=fract(t/6.5+h3(ivec3(ri,3),19).x)*6.5;
  vec2 rv=p-(vec2(ri)+.5+(rr.xy-.5)*.35)*8.;float rl=length(rv),rg=0.;
  if(rr.z<.55){float w=ra*.62-rl;rg=sin(w*17.)*smoothstep(0.,.12,w)*smoothstep(1.1,.2,w)*exp(-ra*.55)*smoothstep(2.9,2.,rl);s+=rv/max(rl,.05)*rg*.030;}
  for(int i=0;i<8;i++){vec2 v=p-uTouch[i].xy;float l=length(v),w=(1.-uTouch[i].z)*1.6-l;s+=v/max(l,.05)*sin(w*15.)*uTouch[i].z*smoothstep(1.7,.3,l)*.05*step(.02,uTouch[i].z);}
  float F=mix(.13,1.,pow(1.-V.y,3.6)),al=dot(s,normalize(p-uCam.xz)),ac=dot(s,uRight.xz);
  vec2 q=vec2(uv.x+ac*.35*smoothstep(0.,.03,min(uv.x,1.-uv.x)),1.-uv.y+al*1.9);
  vec3 sky=mix(cHor.rgb,cMid.rgb,smoothstep(.02,.35,V.y+al*2.)),r=uMir>.5?texture(tRefl,clamp(q,.002,.998)).rgb:sky;
  r=mix(r,sky,.25*gu*smoothstep(.02,.10,px));                           // far off, roughened water only holds the colour of the sky
  // the bottom, where one can look down to it
  float dep=T<0.?.12+min(2.4,-T*.24):.05;vec3 b=mix(vec3(.50,.44,.30),vec3(.36,.36,.24),smoothstep(.45,.5,texture(tNoise,p/2.3).b));
  if(px<.02&&dep<.9){ivec2 id,nb;float e;vec2 g;vec2 S=vec2(.15,.12);plates2((p+s*3.+.02*sin(p.yx*31.))/S,S,63,id,nb,e,g);vec3 k=h3(ivec3(id,1),64);float o=step(k.x,.42)*smoothstep(.012,.030,e)*smoothstep(.9,.3,dep)*smoothstep(.02,.012,px);b=mix(b,mix(vec3(.45,.42,.34),vec3(.66,.61,.50),k.y),o*.7);}
  vec3 deep=mix(vec3(.10,.22,.20),vec3(.16,.34,.31),n3);float lit=mix(.35,1.,shadowAt(vW))*mix(.4,1.,cloudShade(p));
  vec3 un=light(mix(b,deep,1.-exp(-dep*1.7)),lit*.75);
  float on=0.,ink=0.,nr=smoothstep(.02,.008,px);vec3 c=mix(un,r*vec3(.90,.94,.96),F);
  // thin pale lines where the surface breaks the picture, and along the bank
  float ln=textureLod(tNoise,p/vec2(5.3,2.9)+vec2(-t*.018,t*.011),3.4).r;c=mix(c,r*1.10+.06,cov(abs(ln-.60),.006,fwidth(ln)*1.2+.002)*gu*.42*smoothstep(.02,.012,px*.4)*smoothstep(.22,.10,V.y));c+=max(rg,0.)*.10*cSun.rgb;
  float ft=max(fwidth(T),.004);c=mix(c,r*1.08+.05,cov(abs(T+.10+.12*(n2-.5)),.02,ft)*.6);
  vec3 g=vec3(0.);float o2=0.;vec3 pc=c;
  // lilies are lit things lying on the mirror
  vec3 L0=vec3(1.);float pi=0.;pads(p,1.35,71,px,nr,pc,on,pi);pads(p+.4,.74,72,px,nr,pc,on,pi);
  if(on>0.)c=mix(c,mix(light(pc,lit),r,.16*F),on);else c=pc;ink=pi;
  c=mix(c,cInk.rgb*.5+c*.2,ink);
  put(c,vec3(0.,1.,0.),.35);
}`];
/* reeds: blades and bulrushes, each worked out from its number, standing in beds round the shore */
S.reed=[COMMON+SHADOW+LATT+POND+`
out vec3 vC;out vec2 vU;flat out vec3 vN;
void main(){
  gl_Position=vec4(2.,2.,2.,1.);vC=vec3(0.);vU=vec2(0.);vN=vec3(0.,1.,0.);
  vec3 r=rnd3(uvec3(gl_InstanceID/9,411,7)),s=rnd3(uvec3(gl_InstanceID,412,8)),q=rnd3(uvec3(gl_InstanceID,413,9));
  float a=r.x*6.2832,T=mix(-3.4,.6,r.y*r.y*.6+r.y*.4);
  float bed=smoothstep(.40,.52,nz(vec2(a*.39+.21,.37)).r)*smoothstep(.34,.60,abs(mod(a-1.50+3.1416,6.2832)-3.1416))+smoothstep(.16,.06,abs(a-2.10));   // kept clear of the landing
  if(r.z>bed)return;
  vec2 p=onShore(a,T)+(s.xy-.5)*vec2(.9,.9);vec3 hg=hGrad(p);bool rush=q.x<.13;
  float h=(rush?1.55+.75*s.z:1.05+1.15*s.z)*mix(.75,1.15,nz(p/9.).r),d=eyeTo(p,TARN.y);
  vec3 root=vec3(p.x,min(hg.x,TARN.y+.4),p.y),w=windAt(p);h+=max(0.,TARN.y-hg.x);
  vec2 lean=(w.xy*.42+uWind.xy*sin(uCam.w*(1.5+q.y)+q.z*6.28)*(.03+.05*w.z))*(rush?.55:1.)+(q.yz-.5)*(rush?.16:.62);
  int row=gl_VertexID/2;const float N=9.;float t=float(row)/N,side=row==9?0.:float(gl_VertexID&1)*2.-1.;
  vec3 P=root+vec3(lean.x*t*t*h,h*t*(1.-.16*dot(lean,lean)*t),lean.y*t*t*h);if(!rush)P.y-=.22*h*pow(max(t-.62,0.)/.38,2.)*q.y;
  float wd=rush?(t>.72&&t<.93?.019:.0055):.0135*(.7+.6*q.z)*(1.-pow(t,2.6)*.93);wd=max(wd,d*uRight.w*.5*(rush?1.:1.-t*.7));
  vec3 V=normalize(root-uCam.xyz),sd=normalize(cross(V,vec3(0,1,0))+vec3(cos(q.z*6.28),0.,sin(q.z*6.28))*(rush?.0:.45));
  P+=sd*side*wd;gl_Position=uVP*vec4(P,1.);
  float lit=mix(.35,1.,shadowAt(root+vec3(0.,h*.6,0.)))*mix(.35,1.,cloudShadeV(p)),bk=pow(sat(dot(V,uSun.xyz)),4.)*(1.-uSun.w);
  vec3 c=mix(vec3(.40,.52,.20),vec3(.66,.68,.27),s.z);c=mix(c,vec3(.80,.70,.38),step(.80,q.y)*.8)*mix(.42,1.12,smoothstep(.0,.75,t))*(1.+bk*.6*lit);
  if(rush){c=mix(vec3(.38,.44,.20),vec3(.52,.54,.26),t);if(t>.72&&t<.93)c=vec3(.36,.21,.13)*(side>0.?1.25:.85);else if(t>=.93)c=vec3(.62,.52,.32);}
  c*=step(.12,s.x)*.45+.55;
  vC=fogIt(light(c,lit),root);vU=vec2(side,d);
}`,S.grass[1]];
/* planks, posts, rope and paint. aT: metres along the piece and across it, its seed, and what it is made of */
S.craft=[COMMON+INST+`
layout(location=0) in vec3 aP;layout(location=1) in vec3 aN;layout(location=2) in vec4 aT;out vec3 vW;out vec3 vN;out vec4 vT;
void main(){mat4 M=mat4(i0,i1,i2,i3);vec4 w=M*vec4(aP,1.);vW=w.xyz;vN=mat3(M)*aN;vT=aT;
  #ifdef SHADOWPASS
  gl_Position=uSP*w;
  #else
  gl_Position=uVP*w;
  #endif
}`,COMMON+SHADOW+GBUF+`
in vec3 vW;in vec3 vN;in vec4 vT;
void main(){
  vec3 n=normalize(vN),V=normalize(uCam.xyz-vW);if(dot(n,V)<0.)n=-n;int k=int(vT.w+.5);float sd=vT.z,px=distance(vW,uCam.xyz)*uRight.w;
  vec4 a=texture(tNoise,vec2(vT.x*.33,vT.y*3.7)+sd*3.71),b=texture(tNoise,vec2(vT.x*.9,vT.y*9.)+sd*1.37);
  vec3 c0,c1,c2;
  if(k==1){c0=vec3(.44,.27,.17);c1=vec3(.66,.43,.27);c2=vec3(.84,.62,.40);}          // warm wood
  else if(k==2){c0=vec3(.45,.36,.23);c1=vec3(.68,.57,.37);c2=vec3(.88,.78,.55);}     // rope
  else if(k==3){c0=vec3(.62,.66,.66);c1=vec3(.84,.86,.82);c2=vec3(.97,.97,.91);}     // white paint
  else if(k==4){c0=vec3(.10,.28,.38);c1=vec3(.14,.42,.54);c2=vec3(.27,.58,.67);}     // blue paint
  else{c0=vec3(.36,.32,.29);c1=vec3(.56,.51,.45);c2=vec3(.75,.71,.62);}              // wood gone grey in the weather
  float v=dot(n,uSun.xyz)+(a.b-.5)*.45+(fract(sd*7.3)-.5)*.25;vec3 c=mix(mix(c0,c1,smoothstep(.08,.12,v)),c2,smoothstep(.50,.54,v));
  if(k>2)c=mix(c,vec3(.52,.44,.35),smoothstep(.70,.73,b.r*.6+a.b*.4+.06*step(.5,fract(sd*3.1))));   // worn through
  float fw=fwidth(a.b)*1.1+.003,ln=cov(abs(a.b-.5),.007,fw)*smoothstep(.12,.04,fw)*(k>2?.35:1.),f2=fwidth(b.b)*1.1+.003;ln=max(ln,cov(abs(b.b-.46),.006,f2)*smoothstep(.12,.04,f2)*.5*float(k<2));
  if(k==2){float tw=(vT.x+vT.y*.6)*34.,ft=fwidth(tw);ln=max(ln,smoothstep(.16+ft,.02,abs(fract(tw)-.5))*smoothstep(.7,.25,ft));}
  float lit=smoothstep(0.,.07,dot(n,uSun.xyz)+.03)*shadowAt(vW+n*.05)*mix(.25,1.,cloudShade(vW.xz));
  vec3 col=light(c,lit);col=mix(col,cInk.rgb*.45+col*.15,ln*.8);if(k==2)col*=1.3;
  put(fogIt(col,vW),n,k==2?.12:.85);                                     // ropes are too thin to be outlined
}`];
