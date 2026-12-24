// Shaders for the people of body.js. The vertex shader takes the pose out of the table of strides
// made in gait.js; the fragment shader paints skin, faces and clothes by where a point lies on the
// figure at rest, so that a button stays a button whatever the arm is doing.
import { HEAD, VN } from './bake.js';
import { BONES, PHASES, CLIPS, CLIP, REST, J } from './gait.js';

const AD = J.armDir, N = Object.keys(CLIPS).length, f3 = v => `vec3(${v.map(c => c.toFixed(4)).join(',')})`;
const PLACE = `
layout(location=0) in vec3 aP; layout(location=1) in vec4 aN; layout(location=2) in vec4 aU; layout(location=3) in vec4 aI; layout(location=4) in vec4 aJ; // material, part, -, style | two bones, share of the second
layout(location=5) in vec4 iA; // place, yaw
layout(location=6) in vec4 iB; // size, seed, height factor, how far through the stride
layout(location=7) in vec4 iC; // light indoors from the sky (-1 outdoors) and from lamps, share of pixels shown, pitch
layout(location=8) in vec4 iD; // moved since the last frame, stride since the last frame
layout(location=9) in vec4 iE; // the clip that goes with the distance walked, the one that goes with the clock, how much of the second, head turned
uniform float uTime,uDT; uniform sampler2D uPose;
const vec3 REST[${BONES}]=vec3[${BONES}](${REST.map(f3).join(',')});
vec3 qv(vec4 q,vec3 v){return v+2.*cross(q.xyz,cross(q.xyz,v)+q.w*v);}
void get(float b,float c,float u,out vec4 q,out vec4 x){float r=(c*${BONES}.+b)*2.,s=u+${(.5 / PHASES).toFixed(6)};q=normalize(texture(uPose,vec2(s,(r+.5)/${(N * BONES * 2).toFixed(1)})));x=texture(uPose,vec2(s,(r+1.5)/${(N * BONES * 2).toFixed(1)}));}
void bone(int b,float u,float t,inout vec3 p,inout vec3 n){vec4 q=vec4(0,0,0,1),x=vec4(0);float k=iE.z;
 if(k<.999)get(float(b),iE.x,u,q,x);if(k>.001){vec4 r,y;get(float(b),iE.y,t,r,y);if(k>.999){q=r;x=y;}else{if(dot(q,r)<0.)r=-r;q=normalize(mix(q,r,k));x=mix(x,y,k);}}
 vec3 o=p-REST[b];if(b==4){o*=mix(1.24,1.,smoothstep(.60,.92,iB.x));} // the heads of children are larger
 if(b==3||b==4){float a=iE.w*(b==4?.5:.22);vec2 h=vec2(sin(a),cos(a));q=vec4(h.y*q.x+h.x*q.z,h.y*q.y+h.x*q.w,h.y*q.z-h.x*q.x,h.y*q.w-h.x*q.y);}
 if(aI.z>0.&&aI.y<.5&&(b==7||b==10)){ // fingers close: a spiral from the knuckles, a little shorter the tighter it is
  float s=b==7?1.:-1.,a=x.w*aI.z/255.;vec2 K=vec2(s*${AD[0].toFixed(4)},${AD[1].toFixed(4)})*.084,e=o.xy-K,c=vec2(cos(a),s*sin(a));o.xy=K+vec2(e.x*c.x+e.y*c.y,e.y*c.x-e.x*c.y)/(1.+.13*a*a);
  a+=atan(a);c=vec2(cos(a),s*sin(a));n.xy=vec2(n.x*c.x+n.y*c.y,n.y*c.x-n.x*c.y);}
 if(b>20&&x.w>0.&&(aI.y==2.&&(aI.w==2.||aI.w==6.||aI.w==9.)||aI.y==3.&&aI.w==4.)){ // a skirt on somebody seated lies round both thighs
  float t=clamp(-o.y/.43,0.,1.2),i=dot(n.xz,o.xz)<0.?.94:1.;vec2 c=normalize(o.xz/vec2(.165,.115)+1e-5),w=(mix(vec2(.188,.113),vec2(.216,.081),t)+(aI.w==6.||aI.w==4.?0.:.014))*i;
  o.xz=mix(o.xz,sign(c)*pow(abs(c),vec2(.6))*w,x.w);vec2 m=sign(c)*pow(abs(c),vec2(1.4))/w*(i<1.?-1.:1.);n=normalize(mix(n,normalize(vec3(m.x,0.,m.y)),.8*x.w));}
 p=qv(q,o)+x.xyz;n=qv(q,n);}
void pose(float u,float t,out vec3 p,out vec3 n){float w=aJ.z/255.;p=aP;n=aN.xyz;bone(int(aJ.x+.5),u,t,p,n);if(w>.004){vec3 a=aP,m=aN.xyz;bone(int(aJ.y+.5),u,t,a,m);p=mix(p,a,w);n=mix(n,m,w);}}
void place(inout vec3 p,inout vec3 n){bool walks=iE.x!=${CLIP.ride}.; // on stairs people stay upright, and the foot ahead stands higher or lower than the one behind
 if(iC.w!=0.&&walks)p.y+=iC.w*p.z*(1.-smoothstep(.15,.90,p.y));
 p*=vec3(1.,iB.z,1.)*iB.x;
 if(iC.w!=0.&&!walks){float c=cos(iC.w),s=sin(iC.w);p.yz=vec2(p.y*c+p.z*s,p.z*c-p.y*s);n.yz=vec2(n.y*c+n.z*s,n.z*c-n.y*s);}
 float c=cos(iA.w),s=sin(iA.w);p=vec3(p.x*c+p.z*s,p.y,p.z*c-p.x*s)+iA.xyz;n=vec3(n.x*c+n.z*s,n.y,n.z*c-n.x*s);}
float idle(){return uTime*(.095+.03*fract(iB.y*7.7))+iB.y*31.;}
`;
export const F_VS = `#version 300 es
precision highp float; precision highp sampler2D;
${PLACE}
uniform mat4 uVP,uVPn,uPrevVP; uniform vec3 uCamD,uCam;
out vec3 vRel,vObj,vPos,vCur,vOld,vU; out vec4 vN; flat out vec4 vI,vS; flat out vec3 vT;
void main(){vec3 p,n,q,m;float t=idle();pose(iB.w,t,p,n);vec3 l=p;m=n;place(p,n);vRel=p;vObj=aP;vPos=p+uCam;vN=vec4(n,aN.w);vU=vec3(aU.xy,aI.z/2550.-.05);vI=vec4(aI.y,aI.w,iB.y,aU.z);vS=vec4(iC.xyz,length(iA.xyz));vT=vec3(iB.x,t,iE.w);
 // where the same point was a frame ago, limbs and all. Far off the limbs move by less than a pixel
 if(dot(iA.xyz,iA.xyz)<2000.)pose(iB.w-iD.w,t-uDT*(.095+.03*fract(iB.y*7.7)),q,m);else q=l;place(q,m);
 vCur=(uVPn*vec4(p,1)).xyw;vOld=(uPrevVP*vec4(q+uCamD-iD.xyz,1)).xyw;gl_Position=uVP*vec4(p,1);}`;
export const FD_VS = `#version 300 es
precision highp float; precision highp sampler2D;
${PLACE}
uniform mat4 uVP; void main(){vec3 p,n;pose(iB.w,idle(),p,n);place(p,n);gl_Position=uVP*vec4(p,1);}`;
export const FD_FS = `#version 300 es
precision mediump float; void main(){}`;

const pal = (name, a) => `const vec3 ${name}[${a.length}]=vec3[${a.length}](${a.map(c => `vec3(${c.join(',')})`).join(',')});`;
export const F_FS = HEAD + VN + `
#define TAU 6.2831853
in vec3 vRel,vObj,vPos,vCur,vOld,vU; in vec4 vN; flat in vec4 vI,vS; flat in vec3 vT;
layout(location=0) out vec4 o0; layout(location=1) out vec4 o1; layout(location=2) out vec4 o2; layout(location=3) out vec2 o3;
uniform float uFrame,uLamp,uTime; uniform vec3 uLampIn;
${pal('SKIN', [[.60, .385, .285], [.54, .335, .235], [.47, .285, .185], [.35, .198, .122], [.232, .126, .078], [.142, .077, .051]])}
${pal('HAIR', [[.014, .012, .011], [.030, .019, .013], [.062, .036, .020], [.105, .058, .030], [.17, .062, .026], [.30, .20, .095], [.44, .33, .18]])}
${pal('SUIT', [[.034, .036, .042], [.020, .028, .058], [.125, .127, .130], [.110, .070, .042], [.062, .066, .036], [.38, .31, .205], [.026, .060, .064], [.20, .165, .125]])}
${pal('COAT', [[.42, .265, .125], [.52, .30, .042], [.40, .045, .025], [.022, .150, .160], [.60, .54, .43], [.022, .033, .075], [.030, .165, .090], [.56, .25, .235], [.21, .21, .22]])}
${pal('KNIT', [[.38, .115, .035], [.60, .55, .45], [.50, .295, .050], [.040, .105, .055], [.25, .39, .54], [.16, .022, .036], [.37, .28, .45], [.68, .67, .63], [.58, .20, .13], [.026, .040, .085], [.10, .20, .22]])}
${pal('LEG', [[.040, .041, .046], [.021, .028, .050], [.31, .24, .145], [.088, .092, .052], [.105, .064, .038], [.44, .40, .33], [.018, .018, .020]])}
float px,H=0.;
float ln(float d,float w){return (1.-smoothstep(w-px*.5,w+px,abs(d)))*min(1.,w*2.4/px);}   // a line of half width w
float ar(float d){return 1.-smoothstep(-px*.6,px*.6,d);}                                   // inside of a shape, d metres from its edge
float fine(float c){return sat(1.5-2.2*px/c);}                                             // detail of size c, gone before it can shimmer
vec3 pick(float h){return KNIT[int(fract(h)*10.99)];}
vec4 nz(vec2 p){return vn(p+vI.z*173.);}
// woven and printed patterns over a cloth of colour a, with b in it. s: 0 none
vec3 weave(vec3 a,vec3 b,vec2 q,int s){
 if(s==1){float k=fine(.02);return mix(a,b,.5*(1.-k)*.5+k*smoothstep(-.12,.12,sin(q.y*TAU/.052)-.35));}               // Breton stripes
 if(s==2){vec2 g=abs(fract(q/.058)-.5)*.058;float k=max(ln(g.x-.029,.0011),ln(g.y-.029,.0011));return mix(a,b,.55*k);}   // windowpane
 if(s==3){vec2 g=step(.5,fract(q/.024));float k=fine(.012);return mix(a,b,mix(.45,(g.x+g.y)*.5,k)*.8);}                  // gingham
 if(s==4){vec2 c=q/.036,i=floor(c);c=fract(c+vec2(.5*mod(i.y,2.),0.))-.5;return mix(a,b,ar(length(c)*.036-.0062));}    // dots
 if(s==5){vec4 n=nz(q/.030),m=nz(q/.055+7.);float k=smoothstep(.60,.66,n.x),j=smoothstep(.62,.68,m.y);return mix(mix(a,b,k*.9*fine(.02)+.25*(1.-fine(.02))),vec3(.62,.50,.20),j*.5*fine(.02));} // flowers
 if(s==6){float k=ln((fract(q.x/.019)-.5)*.019,.0005);return mix(a,vec3(.45),.22*k);}                                   // pinstripe
 if(s==7){vec2 c=abs(fract(q/.095)-.5);float k=step(.32,c.x)+step(.32,c.y);return mix(mix(a,b,k*.36),vec3(.55,.42,.12),.6*max(ln((c.x-.12)*.095,.0010),ln((c.y-.12)*.095,.0010)));}            // tartan
 return a;}
float hairline(vec3 p,float st,float fem){float a=atan(abs(p.x),p.z),t=mix(st>2.5?1.712:fem>.5?1.701:1.706,1.655,smoothstep(.55,1.05,a));t=mix(t,fem>.5?1.60:1.628,smoothstep(1.05,1.40,a));t=mix(t,st>2.5?1.60:1.565,smoothstep(1.75,2.3,a));return (p.y-t)/.016;}
void main(){
 int pt=int(vI.x+.5),st=int(vI.y+.5),tg=int(vI.w+.5);float w=vI.z*97.;vec3 p=vObj,N=normalize(vN.xyz),al=vec3(.4),em=vec3(0);float occ=mix(vN.w,max(vN.w,.70),smoothstep(.17,.05,length(vec3(abs(p.x)-.150,(p.y-1.335)*.8,p.z*.8)))),C=1.,ro=.85,ft=0.;
 if(vS.z<1.){float d=ign(gl_FragCoord.xy,mod(uFrame,8.));if(vS.z>0.?d>=vS.z:d<-vS.z)discard;}
 vec3 sx=dFdx(vRel),sy=dFdy(vRel);px=max(length(sx),length(sy))/vT.x;float ax=abs(p.x),front=step(0.,p.z);
 float hs=h11(w+1.),hh=h11(w+2.),hc=h11(w+3.),hk=h11(w+4.),hl=h11(w+5.);vec3 skin=SKIN[int(pow(hs,1.25)*5.99)],hair=HAIR[min(hs>.62?2:6,int(hh*6.99))];
 vec4 n=nz(vec2(p.x*31.+p.z*23.,p.y*27.)),m=nz(vec2(p.x-p.z,p.y)*7.);
 vec3 suit=SUIT[int(hc*7.99)],shirt=hk<.55?vec3(.66,.655,.63):hk<.75?vec3(.42,.52,.64):hk<.9?vec3(.60,.55,.44):vec3(.55,.36,.33);
 // sleeves run along the arm, everything else is measured from the ground. s: metres down the sleeve
 float s=(ax-.168)*.588-(p.y-1.402)*.809;bool arm=vU.z>0.;vec2 q=arm?vec2(p.z+(p.x-sign(p.x)*.33)*.8,s):vec2(atan(p.x,p.z+.02)*.155,p.y);
 if(pt==0){ // ---------------------------------------------------------------- skin
  al=skin*(.93+.14*n.x);ro=.50;
  if(st==2||st==3||st==4){
   bool f=st==4;vec2 a=vec2(ax,p.y),e;float fr=smoothstep(.0,.05,p.z);
   e=(a-vec2(.0320,1.6455))/vec2(.021,.0125);al*=mix(vec3(1),vec3(.74,.62,.60),.50*exp(-dot(e,e))*fr);
   e=(a-vec2(.0440,1.6090))/vec2(.020,.016);al*=mix(vec3(1),vec3(1.10,.80,.76),(f?.62:.42)*exp(-dot(e,e))*fr);
   e=(a-vec2(0.,1.6125))/vec2(.013,.012);al*=mix(vec3(1),vec3(1.06,.82,.78),.5*exp(-dot(e,e))*fr);
   vec3 bare=al;float nn=nz(p.xy*420.).x;
   if(!f){float j=smoothstep(1.607,1.588,p.y+.012*smoothstep(.03,.07,ax)-.030*smoothstep(.045,.070,ax))*smoothstep(-.012,.012,p.z)*smoothstep(1.520,1.552,p.y+.02*nn),mo=ar(abs(p.y-1.5935)-.0065)*ar(ax-.030)*fr,k=max(j,mo);
    al=st==3?mix(al,hair*(.55+.9*nn),k*(.72+.28*nn)):mix(al,al*vec3(.80,.82,.86),k*(.25+.45*hk));}
   {float u=ax/.0235,up=.0056*(1.-u*u)-.0015*exp(-ax*ax/1.8e-5),lo=.0076*(1.-u*u),y=p.y-1.5790,d=max(y-up,-lo-y),k=u<1.05?ar(d)*fr:0.;vec3 c=f&&hk<.34?mix(vec3(.40,.045,.045),vec3(.46,.12,.12),hc):bare*vec3(.98,.62,.60);al=mix(al,c,k*(f?.9:.62));ro=mix(ro,.34,k);
    al*=1.-.66*ln(y-.0010*sin(u*3.),.00065)*step(u,1.06)*fr;}
   al*=1.-.72*ar(length(vec2(ax-.0056,(p.y-1.6050)*1.5))-.0026)*step(.075,p.z);
   {float u=(ax-.0125)/.0335,y=p.y-(1.6598+.0042*sin(sat(u)*2.3)-.0010*u),t=mix(.0031,.0012,sat(u))*(f?.80:1.25);al=mix(al,hair*.75,ar(abs(y)-t)*ar(-u*.0335)*ar((u-1.)*.0335)*fr*(.70+.3*nn));}
   {float g=.0021*sin(floor(vT.y*7.+hs*9.)*4.7)+.0016*vT.z,u=(ax-.0320)/.0143,y=p.y-1.6440,bl=pow(max(0.,sin(uTime*(1.1+hh)+hs*40.)),120.),bo=-.0036*(1.-u*u),to=mix(.0050*(1.-u*u*u*u*.6-u*u*.4),bo,bl),k=abs(u)<1.?ar(max(y-to,bo-y))*fr:0.;
    float r=length(vec2(p.x-sign(p.x)*.0320-g,y-.0006));vec3 ir=hs>.55?vec3(.055,.026,.014):hh<.45?vec3(.060,.110,.130):vec3(.075,.050,.022);
    vec3 c=vec3(.47,.445,.42)*(1.-.55*smoothstep(-.001,.0050,y))*(1.-.25*smoothstep(.6,1.,abs(u)));c=mix(c,ir,ar(r-.0058));c=mix(c,vec3(.008),ar(r-.0025));al=mix(al,c,k);ro=mix(ro,.10,k);
    al*=1.-(f?.86:.62)*ln(y-to,f?.0011:.0007)*step(abs(u),1.06)*fr;al*=1.-.24*ln(y-.0092+.0030*u*u,.0008)*step(abs(u),.95)*fr;}
   if(tg>1){float k=smoothstep(-1.1,.5,hairline(p,vI.w,f?1.:0.)+(nz(vec2(atan(p.x,p.z)*60.,p.y*90.)).x-.5)*1.3);al=mix(al,hair*(tg==3?6.:1.)*(.6+.7*nn),k*.88);}
  }else if(st==5)al*=mix(vec3(1.02,.84,.80),vec3(.62,.40,.36),ar(length(vec2(p.z+.012,(p.y-1.637)*.62))-.0065)*.6);
  else if(st==1&&ax<.3&&p.y<.95){if(hl<.40){al=hl<.24?vec3(.020,.020,.023):vec3(.16,.09,.065);ro=.6;}else al*=1.-.10*exp(-pow2((p.y-.50)/.045));}
  else if(st==1)al*=mix(vec3(1.),vec3(1.05,.86,.82),.5*n.y);
 }else if(pt==1){ // ---------------------------------------------------------------- hair
  al=st==2?mix(vec3(.26),vec3(.52),hh)*vec3(1.,.985,.95):hair;float a=atan(p.x,-p.z-.01);
  if(st==3){vec4 c=nz(vec2(a*14.,p.y*110.)),d=nz(vec2(a*26.+3.,p.y*200.));al*=.45+.75*c.x+.3*d.x;H+=(c.y*.0040+d.y*.0018)*fine(.012);ro=.72;}
  else{vec4 c=nz(vec2(a*34.,p.y*16.)),d=nz(vec2(a*120.,p.y*30.));al*=.55+.60*c.x+.35*(d.x-.5)*fine(.004)+.2;H+=(c.y*.0022+d.y*.0006)*fine(.01);ro=.52;}
 }else if(pt==2||pt==7&&st==9){ // ---------------------------------------------------------------- what covers the body
  float b=0.,edge=0.;vec3 co=st==1?suit:st==2||st==8?COAT[int(hc*8.99)]:st==9?mix(vec3(.44,.335,.20),vec3(.27,.235,.165),hk):pick(hc),c2=pick(hc*3.7+.31);
  if(st==1){co=weave(co,co*2.4+.05,q,hk<.18?6:hk<.32?2:0);H+=.00022*n.z*fine(.01);}
  else if(st==2){co*=.84+.32*nz(q*190.).x*fine(.005)+.16*(1.-fine(.005));}
  else if(st==4){int k=hk<.28?1:0;co=hk<.28?weave(vec3(.66,.65,.61),hc<.6?vec3(.025,.038,.080):pick(hc),q,1):hk<.60?vec3(.66,.655,.63):co;if(k==0&&hk>.42&&!arm&&front>0.){vec2 g=vec2(p.x,p.y-1.235);float r=length(g);vec3 i=pick(hc+.17),j=pick(hc+.53);if(hk<.62)co=mix(co,i,ar(r-.062)*.92);else if(hk<.8){co=mix(co,i,ar(max(abs(g.x)-.085,abs(g.y)-.012)));co=mix(co,j,ar(max(abs(g.x)-.085,abs(g.y+.030)-.012)));}else{co=mix(co,i,ar(max(abs(g.x)-.060,abs(g.y)-.060)));co=mix(co,j,ar(max(length(g)-.050,-g.y)));}}}
  else if(st==5){vec3 l=hk<.30?vec3(.64,.63,.60):hk<.45?vec3(.40,.50,.62):co*.8+.10;co=weave(l,hk<.3?vec3(.18,.28,.42):c2,q,hc<.22?3:hc<.40?1:hc<.55?7:hc<.66?5:0);}
  else if(st==6)co=weave(co,hc<.5?vec3(.66,.63,.55):c2,q,hk<.34?5:hk<.60?4:hk<.72?1:0);
  else if(st==7){vec2 g=q/vec2(.0062,.0052);g.y+=abs(fract(g.x)-.5)*1.1;float k=abs(fract(g.y)-.5)*2.;H+=.0011*k*fine(.0062);co*=1.-.26*(1.-k)*fine(.0062);if(hk<.32&&!arm&&p.y>1.18||hk<.32&&arm&&s<.13){float y=arm?1.402-s*.9:p.y,r=fract(q.x/.030),v=abs(fract((y-1.20)/.052)-.5);co=mix(co,vec3(.66,.63,.55),step(abs(r-.5)*.9,v)*step(1.225,y)*.85*fine(.012)+.28*(1.-fine(.012))*step(1.225,y));}else if(hk>.80)co=mix(co,c2,smoothstep(-.1,.1,sin(q.y*TAU/.13)));}
  else if(st==3&&hk>.62&&!arm&&front>0.){vec2 g=vec2(p.x,p.y-1.255);co=mix(co,c2,ar(max(abs(g.x)-.082,abs(g.y)-.017))*.9);}
  float hem=st==1?.775:st==2?.50:st==3?.865:st==4?.86:st==5?.875:st==6?.56:st==7?.885:st==8?.84:.52,cuff=st==4?.165:st==5?.54:st==6?.10:.537;
  // ribbed edges of hoods, knits and quilted jackets
  if(st==3||st==7||st==8){float r=max(ar(hem+.050-p.y<0.?1.:-1.)*(arm?0.:1.),arm?step(cuff-.050,s):0.);if(arm?s>cuff-.055:p.y<hem+.055){float k=.5+.5*sin(q.x*TAU/(st==8?.012:.0085));H+=.0013*k*fine(.0085);co*=.80+.20*k*fine(.0085)+.08*(1.-fine(.0085));}b+=ln(arm?s-cuff+.055:p.y-hem-.055,.0011);}
  else{b+=.45*ln(arm?s-cuff+.022:p.y-hem-.022,.0007)+.8*ln(arm?s-cuff:p.y-hem,.0015);}
  b+=.45*ln(vU.z,.0008);                                                                   // where the sleeve is set in
  if(!arm){
   bool roll=tg==1;float V=min(st==1?(p.y-1.105)*.245:st==2?(p.y-1.235)*.40:st==9?(p.y-1.215)*.34:-1.,.0625+(p.y-1.36)*.05);
   if((st==1||st==2||st==9)&&front>0.&&p.y<1.50&&tg!=2){ // tag 2: the collar itself
    // the lapels: a turned edge that starts at the button and is notched below the collar
    float wd=st==1?.052:.066,lw=wd*smoothstep(-.005,.16,V+.02)+.004,o=V+lw*(1.-.30*smoothstep(1.383,1.390,p.y)*smoothstep(1.416,1.409,p.y)),in_=step(ax,V),lap=step(V,ax)*ar(ax-o)*step(0.,V+.004);
    H+=.0060*lap*smoothstep(0.,.02,V);b+=.75*ln(ax-o,.0012)*step(0.,V);
    if(in_>.5&&V>0.){vec3 sh=shirt;float tie=st==1&&hl<.62&&!roll?1.:0.,y=p.y;float tw=mix(.0085,.034,smoothstep(1.43,1.13,y))+.006*smoothstep(1.428,1.440,y);vec3 tc=pick(hl*5.3);if(lum(tc)>.36)tc=vec3(.030,.040,.085);tc=weave(tc,vec3(.60,.52,.32),p.xy*mat2(.8,.6,-.6,.8),hl<.2?1:hl<.36?4:0);vec3 rn=hk<.4?vec3(.030,.030,.034):hk<.7?vec3(.60,.56,.47):pick(hk*3.);co=roll?rn*(.80+.2*sin(ax*900.)*fine(.007)):st==1||hk<.5?mix(sh,tc,ar(ax-tw)*tie):pick(hk*7.);H-=.0050-.0045*ar(ax-tw)*tie;b=roll?0.:.5*ln(ax-tw,.0012)*tie+.5*ln(ax,.0008)*(1.-tie);
     if(tie<.5&&!roll)co=mix(co,vec3(.75),ar(length(vec2(p.x,mod(y,.085)-.04))-.0052)*.6);co*=1.-.45*smoothstep(.016,.0,V-ax);ro=.8;}
   }
   float top=st==5||st==8?1.47:st==1?1.105:1.235;if((st==1||st==2||st==9||st==8||st==5)&&front>0.&&p.y<top&&tg!=2){float x=p.x-(st==5||st==8?.0:.013+(st==1?.055*smoothstep(.95,.78,p.y):.07)*(st==1?1.:.8));b+=.85*ln(x,.0010);H+=.0016*smoothstep(.002,-.002,x)*smoothstep(0.,.05,top-p.y);} // the overlap down the front
   if(st==8){float z=ln(p.x,.0045)*front;co=mix(co,vec3(.06),z*.75);H-=.004*z;b*=.4;ro=.38;}
   if(st==1){for(int i=0;i<2;i++){float r=length(p.xy-vec2(0.,1.085-.105*float(i)))-.0085;co=mix(co,co*.35+.02,ar(r)*front);H+=.0018*ar(r)*front;}}
   if(st==2||st==9)for(int i=0;i<3;i++){float r=length(vec2(ax-.058,p.y-(1.175-.125*float(i))))-.0125;co=mix(co,vec3(.055,.035,.022),ar(r)*front);H+=.0025*ar(r)*front;}
   if(st==5){float r=length(vec2(p.x,mod(p.y+.01,.085)-.04))-.0050;co=mix(co,vec3(.62),ar(r)*front*.7);b+=.4*(ln(p.x-.016,.0006)+ln(p.x+.016,.0006))*front;}
   if(st==1||st==2||st==9){vec2 g=vec2(ax-.118,p.y-(st==1?.905:.90));g.y+=(st==1?.10:.55)*g.x;b+=.8*ar(abs(g.x)-.062)*ln(g.y,.0013)*front+.45*ar(max(abs(g.x)-.062,abs(g.y+.026)-.026))*ln(max(abs(g.x)-.062,abs(g.y+.026)-.026),.0010)*front;if(p.x>0.&&st==1){vec2 k=vec2(p.x-.098,p.y-1.275-.12*(p.x-.098));b+=.7*ar(abs(k.x)-.045)*ln(k.y,.0013)*front;if(hk>.7)co=mix(co,vec3(.66,.60,.52),ar(max(abs(k.x)-.032,abs(k.y-.007)-.008))*front);}}
   if(st==5&&p.x>0.&&hk<.6){vec2 g=vec2(p.x-.085,p.y-1.255);float d=max(max(abs(g.x)-.050,abs(g.y)-.058),(abs(g.x)*.45-g.y-.066));b+=.55*ln(d,.0008)*front;}
   if(st==3){float d=max(p.y-1.085,max(.905-p.y,ax-.150+.55*max(0.,p.y-.985)));b+=.7*ln(d,.0011)*front;H+=.0016*ar(d)*front;b+=.9*ar(max(1.32-p.y,p.y-1.445))*ln(ax-.026-.02*sin(p.y*20.),.0026)*front;co=mix(co,vec3(.68,.66,.62),ar(max(1.32-p.y,p.y-1.445))*ln(ax-.026-.02*sin(p.y*20.),.0026)*front);}
   if(st==9||st==2&&hl<.35){float d=abs(p.y-1.045);co=mix(co,co*.78,ar(d-.020));b+=.8*ln(d-.020,.0011);if(front>0.){vec2 g=abs(vec2(p.x+.03,p.y-1.045))-vec2(.022,.026);co=mix(co,vec3(.085,.055,.035),ln(max(g.x,g.y),.0035));}}
   if(st==6){float d=abs(p.y-1.055);if(hl<.5){co=mix(co,hl<.25?vec3(.10,.055,.030):c2,ar(d-.013));b+=.7*ln(d-.013,.0010);}else b+=.6*ln(p.y-1.055,.0010);}
   if(front<1.&&(st==1||st==2||st==9))b+=.6*ln(p.x,.0008)+.9*step(p.y,.95)*ln(p.x,.0016);
  }else if(st==1||st==2||st==9){for(int i=0;i<3;i++){float r=length(vec2(p.z+.055,s-.505+.017*float(i)))-.0055;co=mix(co,co*.35+.02,ar(r)*step(p.z,-.02));}}
  // cloth is pulled from the armpits towards the waist, gathers there, bunches in the crook of an arm and falls straight below a belt
  {float so=st==1?.62:st==2||st==8||st==9?.55:st==3||st==7?.85:1.,y=p.y,wa=st==6||st==9||st==2?1.05:.94,sk=st==6||st==2||st==9?smoothstep(wa,wa-.30,y):0.,k6=fine(.06),k3=fine(.034);
   if(arm)H+=so*(.0034*nz(vec2(q.x*8.,s*27.+q.x*11.)).x*(.22+exp(-pow2((s-.29)/.07))+.55*exp(-pow2((s-cuff+.05)/.05)))*k3+.0030*nz(vec2(q.x*13.,s*5.)).y*k6);
   else{float d=nz(vec2((ax+(y-1.2)*.62)*19.,(y-ax*.62)*4.5+step(0.,p.x)*9.)).x*smoothstep(0.,.055,ax),t=nz(vec2((p.x-p.z)*9.,y*24.)).y*exp(-pow2((y-wa-.015)/.06));
    H+=so*(1.-sk)*(.0062*d*k6+.0030*t*k3+.0020*m.x);if(sk>0.)H+=sk*(st==6?.0068:.0036)*(.5+.5*sin(atan(p.x,p.z)*(st==6?13.:7.)+4.5*nz(vec2(p.x*7.+p.z*3.,y*2.6)).x))*k6;}}
  if(st==8){co*=.94+.12*n.y;}
  al=co*(.955+.09*n.x)*(1.-.62*sat(b));H-=.0012*sat(b);ro=st==8?.42:st==1?.80:.90;
 }else if(pt==3){ // ---------------------------------------------------------------- trousers and skirts
  float b=0.;vec3 co=LEG[int(hl*6.99)];vec2 g=vec2(ax-mix(.104,.094,sat((p.y-.07)/.83)),p.y);
  if(st==2){vec3 d=hl<.40?vec3(.026,.042,.092):hl<.72?vec3(.075,.130,.235):hl<.88?vec3(.018,.019,.022):vec3(.23,.32,.44);float worn=.55*exp(-pow2((p.y-.62)/.16))*exp(-g.x*g.x/.0011)*front+.35*exp(-pow2((p.y-.50)/.05))*front;
   vec2 t=vec2(p.x+p.z,p.y);float tw=fract((t.x*.8+t.y)/.0021);co=d*(1.+1.1*worn*step(hl,.72))*(.74+.52*nz(vec2(p.x-p.z,p.y*.25)*260.).x*fine(.004)+.26*(1.-fine(.004)))*(.92+.16*tw*fine(.0021));
   float seam=ln(p.z+.004,.0009)*step(.02,abs(g.x));b+=.6*seam;co=mix(co,vec3(.40,.235,.075),.7*(ln(p.z+.012,.0005)*step(0.,g.x)+ln(p.y-.066,.0006)*step(p.y,.09)+(front<1.?ln(max(max(abs(ax-.082)-.055,.822-p.y),p.y-.945-.1*abs(ax-.08)),.0007):0.)));
   if(front<1.){b+=.7*ln(max(max(abs(ax-.082)-.057,.820-p.y),p.y-.947-.1*abs(ax-.08)),.0008);}H+=.0012*m.y;ro=.92;}
  else if(st==1){if(tg==1&&hc>-1.&&h11(w+9.)<.74)co=weave(suit,suit*2.4+.05,vec2(atan(g.x,p.z)*.07,p.y),hk<.18?6:hk<.32?2:0);b+=.35*ln(g.x,.0011)*step(p.y,.80);H+=.0020*(1.-smoothstep(0.,.006,abs(g.x)))*step(p.y,.80);b+=.6*ln(ax-.150+.25*max(0.,p.y-.86),.0010)*step(.83,p.y)*front;co*=.93+.14*nz(p.xy*240.).x*fine(.004);ro=.84;}
  else if(st==3){co=hl<.3?vec3(.52,.47,.38):hl<.5?vec3(.30,.115,.045):hl<.7?vec3(.035,.060,.105):co;co=weave(co,co*.4,vec2(p.x+p.z,p.y),hk<.15?6:0);H+=.0030*m.x;}
  else{co=tg==1?(hk<.5?suit:weave(suit*1.3,vec3(.45,.33,.15),q,7)):weave(pick(hl),vec3(.60),q,hk<.4?7:0);H+=.0022*sin(atan(p.x,p.z)*26.)*smoothstep(.95,.7,p.y)*fine(.02);b+=.7*ln(p.y-.548,.0008);}
  b+=.5*ln(p.x,.0011)*step(.80,p.y)*front;
  // legs crease behind the knee and where they break over the shoe, and hang in long folds between
  H+=.0030*nz(vec2(g.x*10.,p.y*30.+g.x*8.)).x*(exp(-pow2((p.y-.49)/.055))+.8*exp(-pow2((p.y-.115)/.045))+.5*exp(-pow2((p.y-.80)/.05)))*(st==0||tg==1&&st==3?0.:1.)*fine(.034)+.0032*nz(vec2((p.x-p.z)*17.,p.y*2.6)).y*fine(.06)-.0010*sat(b);
  al=co*(.955+.09*n.x)*(1.-.60*sat(b));
 }else if(pt==4){ // ---------------------------------------------------------------- shoes
  float y=p.y;vec3 le=hl<.45?vec3(.022,.017,.015):hl<.80?vec3(.115,.050,.022):vec3(.055,.028,.018);ro=.30;float x=ax-.107-.006*sat(p.z/.15);
  if(st==1){al=le;if(y<.019){al=vec3(.028,.020,.016);ro=.7;}al*=1.-.7*ln(y-.0195,.0010);if(p.z>.0&&p.z<.075&&y>.045){float k=ln(mod(p.z,.0135)-.0067,.0017)*ar(abs(x)-.012);al=mix(al,vec3(.015),k);H+=.0015*k;}al*=1.-.55*ln(p.z-.112-.5*x*x/.04,.0009)*step(.02,y);}
  else if(st==2){vec3 c=hl<.42?vec3(.60,.59,.56):hl<.60?vec3(.035,.036,.040):pick(hl*3.);al=c;ro=.62;if(y<.031){al=vec3(.62,.61,.575)*(1.-.5*ln(y-.012,.0008));}al*=1.-.5*ln(y-.0315,.0010);
   if(abs(x)>.018&&y>.034&&p.z>-.03&&p.z<.07){float k=ln(p.z-.02-.55*(y-.055),.0052)+ln(p.z-.045-.55*(y-.055),.0052)*step(.3,hk);al=mix(al,hl<.42?pick(hk*5.):vec3(.62,.61,.58),sat(k));}
   if(p.z>.005&&p.z<.088&&y>.05){float k=ln(mod(p.z,.0125)-.0062,.0022)*ar(abs(x)-.015);al=mix(al,vec3(.64,.63,.60),k);H+=.0020*k;}al=mix(al,vec3(.60,.59,.56),step(.150,p.z)*step(y,.045)*.7);}
  else if(st==3){al=hl<.5?vec3(.028,.021,.018):vec3(.135,.062,.026);if(y<.021){al=vec3(.022);ro=.75;}al*=1.-.6*ln(y-.0215,.0011);al*=1.-.5*ln(p.z+.012,.0009)*step(.09,y)*(1.-.5*n.x);H+=.0020*m.x*step(.09,y);}
  else{al=hl<.5?vec3(.024,.022,.022):pick(hl*2.3);if(y<.011)al=vec3(.12,.085,.055);ro=.42;}
  al*=.86+.28*n.x;
 }else if(pt==5){ // ---------------------------------------------------------------- bags
  vec3 le=hh<.5?vec3(.165,.075,.030):hh<.8?vec3(.040,.026,.020):vec3(.20,.115,.050);
  if(st==1){al=le*(.80+.4*n.x);ro=.36;float t=vU.y;al*=1.-.65*ln((t-.90)*.3,.0010);al=mix(al,vec3(.50,.42,.22),ar(max(abs(p.z-J_Z)-.018,abs(t-.86)*.3-.012))*step(.5,abs(N.x)));}
  else if(st==2){vec3 a=pick(hl),b=hk<.6?vec3(.64,.61,.53):pick(hl+.43);vec2 g=vec2(vU.x-.2,vU.y);al=hk<.35?mix(b,a,step(g.y,.42)):hk<.7?mix(b,a,ar((length(vec2(p.z-J_Z,(g.y-.52)*.37))-.095))):b;ro=.7;H+=.0030*m.x;}
  else if(st==3){al=(hk<.6?le:pick(hl))*(.82+.36*n.x);ro=.42;al*=1.-.5*ln(p.y-.985,.0011)-.4*ln(p.z+.025,.0009);H+=.0030*m.x;}
  else{al=pick(hl*1.7)*(.80+.3*n.x);ro=.7;float d=max(abs(p.x)-.105,abs(p.y-1.13)-.075);if(p.z<-.15){al*=1.-.65*ln(d,.0014);H+=.004*ar(d);al*=1.-.6*ln(p.y-1.315-.6*p.x*p.x*-4.,.0016);al=mix(al,vec3(.60,.58,.52),ar(max(abs(p.x)-.022,abs(p.y-1.255)-.012)));}H+=.0025*m.x;}
 }else if(pt==6){ // ---------------------------------------------------------------- caps, scarves, umbrellas
  if(st==1){al=weave(SUIT[int(hl*7.99)]*1.4,vec3(.30,.24,.15),vec2(p.x,p.z),7)*(.8+.4*n.x);b2:al*=1.-.4*ln(p.x,.0009);}
  else if(st==2){al=pick(hl);float k=.5+.5*sin(atan(p.x,p.z)*62.);al*=.75+.35*k;H+=.0016*k;}
  else if(st==3){vec3 a=pick(hl+.21),b=pick(hl+.67);float y=p.y<1.44&&front>0.&&ax<.06?p.y:atan(p.x,p.z)*.10+p.y*.3;al=hk<.45?mix(a,b,step(.5,fract(y/.075))):hk<.7?weave(a,b,vec2(p.x,y),7):a;al*=.80+.4*n.x;float k=nz(vec2(p.x*70.,p.y*70.)).x;H+=.0016*k+.0030*m.x;}
  else{if(dot(N,vRel)>0.)N=-N;float a=atan(p.z-J_Z-.01,p.x+J_X);int i=int(floor((a/TAU+.5)*8.));al=hl<.42?vec3(.018,.019,.022):hl<.60?pick(hk*4.):mix(pick(hk*4.),hl<.8?vec3(.64,.62,.56):pick(hk*4.+.37),float(i&1));ro=.45;C=.9;if(N.y<0.)al*=.55;}
 }else if(pt==7){al=st==1?(hk<.4?vec3(.030,.030,.034):hk<.7?vec3(.60,.56,.47):pick(hk*3.)):shirt;al*=.92+.16*n.x;if(st==1){float k=.5+.5*sin(atan(p.x,p.z+.02)*70.);H+=.0008*k;al*=.86+.18*k;}else al*=1.-.4*ln(p.y-1.5030+.02*p.z/.06,.0012);}
 else{ // ---------------------------------------------------------------- hard things
  if(st==1){al=hh<.6?vec3(.020,.017,.016):vec3(.42,.30,.12);ro=.25;}else if(st==2){al=vec3(.055,.055,.060);ro=.35;if(p.y<J_Y-.01){al=vec3(.13,.060,.025);ro=.4;}}
  else if(st==3){vec2 g=vU.xy;al=vec3(.012);ro=.06;ft=1.;float e=min(min(g.x,1.-g.x),min(g.y,1.-g.y));if(e>.05){em=mix(vec3(.10,.13,.17),vec3(.50,.55,.62),step(.45,h21(floor(vec2(g.x*3.,g.y*9.))+floor(uTime*.13)+hh*9.)))*.9;}}
  else if(st==4){al=vec3(.028,.029,.032);ro=.22;}
  else{float z=p.z-J_Z;al=vec3(.66,.64,.59);if(z>-.022&&z<.022)al=vec3(.20,.105,.045);if(z>.050)al=vec3(.030,.028,.028);ro=.55;}}
 // folds and seams as slopes, taken from the height across the screen
 {vec3 r1=cross(sy,N),r2=cross(N,sx);float d=dot(sx,r1),a=dFdx(H),b=dFdy(H),l=max(length(sx),length(sy));vec2 g=clamp(vec2(a,b),-.8*l,.8*l);N=normalize(abs(d)*N-sign(d)*(g.x*r1+g.y*r2)+N*1e-9);}
 if(vS.x>=0.){em+=al*vS.y*uLampIn*(.55+.45*sat(N.y*.7+.5));if(ft<1.)ft=5.+min(.97,vS.x*(.7+.3*N.y));}
 o0=vec4(sqrt(sat(al)),sat(occ));o1=vec4(vec2(0),ro,ft);{vec3 n=N/(abs(N.x)+abs(N.y)+abs(N.z));if(n.y<0.){vec2 s=vec2(n.x>=0.?1.:-1.,n.z>=0.?1.:-1.);n.xz=(1.-abs(n.zx))*s;}o1.xy=n.xz;}
 o2=vec4(em,sat(C*mix(.6,1.,occ)));o3=(vCur.xy/vCur.z-vOld.xy/vOld.z)*.5;}`.replace(/\bb2:/, '').replace(/J_([XYZ])/g, (m, a) => `(${REST[19]['XYZ'.indexOf(a)].toFixed(4)})`);
