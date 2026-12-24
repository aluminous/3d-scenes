// Every surface in the city. Rules that keep it from ever repeating:
//   the baked textures only hold fine grain, and are read through a shifting offset (two)
//   formwork boards are laid one at a time, each a different plank in a different place
//   stains, damp, cracks and wear come from noise in world space, wrapped every 3072 m
import { HEAD, VN, GRAPHIC } from './bake.js';


export const G_VS = `#version 300 es
layout(location=0) in vec3 aP; layout(location=1) in vec4 aN; layout(location=2) in vec4 aU; layout(location=3) in vec4 aI; layout(location=4) in vec4 aJ;
uniform mat4 uVP; uniform vec3 uOff; uniform float uTime,uWind,uZ; invariant gl_Position;
out vec3 vRel,vPos; out vec4 vN; out vec2 vU,vE,vJ; flat out vec2 vSz; flat out vec4 vI;
void main(){int m=int(aI.x+.5);bool ins=(int(aJ.y+.5)&64)!=0&&m!=5;
 vRel=aP+uOff;vPos=aP+vec3(0,0,uZ);vN=aN;vU=aU.xy;vSz=aU.zw;vE=ins?vec2(aI.z,aJ.x)*.02:vec2(aI.z*.2,aJ.x>254.5?40.:aJ.x*.125);vJ=aJ.zw/255.;vI=vec4(aI.x,aI.y,aI.w/255.,aJ.y);gl_Position=uVP*vec4(vRel,1);}`;
export const DEPTH_VS = `#version 300 es
layout(location=0) in vec3 aP; uniform mat4 uVP; uniform vec3 uOff; invariant gl_Position; void main(){vec3 r=aP+uOff;gl_Position=uVP*vec4(r,1);}`;
export const DEPTH_FS = `#version 300 es
precision mediump float; void main(){}`;

// ---------------------------------------------------------------- shared state and samplers
const BASE = `
in vec3 vRel,vPos; in vec4 vN; in vec2 vU,vE,vJ; flat in vec2 vSz; flat in vec4 vI;
layout(location=0) out vec4 o0; layout(location=1) out vec4 o1; layout(location=2) out vec4 o2;
uniform sampler2D uCast,uGrunge,uStone,uTurf,uTar,uDigits,uWords,uGlyph; uniform sampler2DArray uPlank;
uniform float uFade,uFrame,uLit,uLamp,uTime,uWinI,uGlow,uSnow,uShop; uniform vec3 uLampIn;
vec3 N,T,B;      // surface frame
vec3 PX,PY;vec2 UX,UY; // screen derivatives of position and uv, taken once before any branch
vec2 W,Wx,Wy,F;  // place on the surface in metres, its screen derivatives, pixel footprint across and up
float px,S,tone; // largest footprint, seed 0..255, building batch
int fl;          // 1 no side joints, 2 no level joints, 4 sill above, 8 overhang above, 16 staggered, 32 runs round a curve,
                 // 64 indoors, 128 a reveal that catches the light of its own window
vec2 G;float C,Ro;// slope, openness of the pores, roughness
vec2 oct(vec3 n){n/=abs(n.x)+abs(n.y)+abs(n.z);if(n.y<0.){vec2 s=vec2(n.x>=0.?1.:-1.,n.z>=0.?1.:-1.);return (1.-abs(n.zx))*s;}return n.xz;}
struct Sto{vec2 a,b;float k;};
// the offset changes with the noise and also climbs steadily, so that two places one texture apart rarely share it.
// The climb comes to 2048 and 4096 over the 3072 m wrap, hence the mod
Sto sto(vec4 a,vec4 b,vec4 c,float s){float q=a.w*30.+b.w*12.+c.w*5.+dot(W,vec2(2.,4.)/3.),i=floor(q);return Sto(h22(vec2(mod(i,2048.),s)),h22(vec2(mod(i+1.,2048.),s)),q-i);}
vec4 two(sampler2D t,float m,Sto s){vec2 dx=Wx/m*.75,dy=Wy/m*.75,p=W/m;vec4 a=textureGrad(t,p+s.a,dx,dy),b=textureGrad(t,p+s.b,dx,dy);return mix(a,b,smoothstep(.28,.72,s.k-.15*dot(a-b,vec4(1))));}
// a crack: at most one to a cell, wandering, tapering to nothing at both ends, sometimes forked.
// x is metres from it, y how far it has opened there, 0 to 1
vec2 crack(vec2 p,vec2 cell,float s,float slant,float odds){
 vec2 i=floor(p/cell);vec4 h=wn(i+s),k=wn(i+s+vec2(57.,23.));if(h.w>odds)return vec2(9.,0.);
 vec2 o=p-(i+.5)*cell,b=cell*.5-abs(o);o-=(h.xy-.5)*cell*vec2(.35,.2);float a=(h.z-.5)*slant,c=cos(a),n=sin(a),v=o.x*c-o.y*n,u=o.x*n+o.y*c,R=cell.y*(.18+.24*k.x),t=u/R;
 v+=(vn(vec2(u/.93+h.x*97.,k.y*97.)).x-.5)*.75+(vn(vec2(u/.23+h.y*97.,k.z*97.)).y-.5)*.22+(vn(vec2(u/.06,k.w*97.)).z-.5)*.045;
 float w=sat(1.-t*t),d=abs(v),f=(k.y-.35)*R;if(k.z>.45&&u>f){float e=abs(v+(u-f)*(k.w>.5?.55:-.55)+(vn(vec2(u/.17,k.x*97.)).w-.5)*.16*min(1.,(u-f)*3.));if(e<d){d=e;w*=.6;}}
 return vec2(d,w*sat(min(b.x,b.y)*3.));}
float line(float d,float w,float p){return (1.-smoothstep(w-p*.5,w+p,d))*min(1.,w*2.4/p);}
float plank(vec2 u,float s){float k=floor(u.y/.16);vec4 h=wn(vec2(k*7.+floor(s*400.),k*3.));return textureLod(uPlank,vec3(fract(u.y/.16),u.x/3.+h.x*3.,floor(h.y*16.)),clamp(log2(px/.003+1e-3),0.,7.)).b;}
`;

// ---------------------------------------------------------------- concrete
const CONCRETE = `
vec3 batch(){float a=fract(tone*7.31),b=fract(tone*3.7);vec3 c=mix(vec3(.555,.560,.545),vec3(.600,.545,.465),a);c=mix(c,vec3(.560,.475,.400),step(.42,a)*step(a,.60));return mix(c,vec3(.375,.372,.370),smoothstep(.86,.90,b));}
float bord(float k,float n,float s){return k+(k<.5||k>n-.5?0.:(h11(k*1.37+s)-.5)*.38);}
// formwork, one board at a time. q runs across the boards and along them
float boards(vec2 q,vec2 qx,vec2 qy,vec2 s,float w0,float key,bool sw,float rel){
 float n=max(1.,floor(s.x/w0+.5)),bw=s.x/n,x=q.x/bw,k=clamp(floor(x),0.,n-1.),a=bord(k,n,key),b=bord(k+1.,n,key);
 if(x<a&&k>.5){b=a;k-=1.;a=bord(k,n,key);}else if(x>=b&&k<n-1.5){a=b;k+=1.;b=bord(k+1.,n,key);}
 float w=(b-a)*bw,u=(x-a)/(b-a),pa=length(vec2(qx.x,qy.x))+1e-5;vec2 kk=vec2(floor(key),floor(key*1.7)+7.);
 vec4 h=wn(kk+vec2(k*3.,k));float z=h.y,L=s.y<4.2?s.y*2.:3.4,ly=q.y+h.w*L,j=floor(ly/L),cut=min(ly-j*L,(j+1.)*L-ly);h=wn(kk+vec2(k*3.+j*31.,k+j*7.+91.));
 vec2 sg=vec2(fract(h.x*9.)<.5?-1.:1.,fract(h.x*23.)<.5?-1.:1.),st=vec2(sg.x<0.?1.-u:u,q.y*sg.y/3.+h.z*7.);
 vec4 t=textureGrad(uPlank,vec3(st,floor(h.x*15.99)),qx*sg/vec2(w,3.)*.75,qy*sg/vec2(w,3.)*.75);
 vec2 g=(t.xy-.5)*1.2*sg*rel;
 float l=(x-a)*bw,r=(b-x)*bw,d=min(l,r),kb=fk(w,pa),e=max(pa,.007),zn=wn(kk+(l<r?vec2(-3.,-1.):vec2(3.,1.))+vec2(k*3.,k)).y;
 g.x+=(l<r?z-zn:zn-z)*.0075/e*(1.-smoothstep(e*.4,e,d))*rel;
 float ln=line(d,.0045,pa),je=line(cut,.002,length(vec2(qx.y,qy.y))+1e-5);ln=max(ln,je*.6);
 float sh=h.z*h.z;C*=(1.-.45*ln*(.15+sh))*(1.-.6*t.a);G+=sw?g.yx:g;
 return (.40+1.2*t.b)*(1.+(h.y-.5)*.36*kb)*(1.-ln*(.10+.55*sh));}

vec3 concrete(int m,vec2 uv0,vec2 dx,vec2 dy,vec2 sz){
 vec2 uv=uv0,id=vec2(0);
 if(sz.x<0.){sz=-sz;id.y=floor(uv.y/sz.y);if((fl&16)!=0&&mod(id.y,2.)>.5)uv.x+=sz.x*.5;id.x=floor(uv.x/sz.x);uv-=id*sz;}
 vec2 key=id*vec2(61.,37.)+vec2(S*3.,S*11.);vec4 h=wn(key),h2=wn(key+vec2(131.,73.));
 bool wall=abs(N.y)<.6,up=N.y>=.6,soff=m==4,brd=m==1||m==2||soff,in_=(fl&64)!=0;float worn=fract(tone*13.7),age=.10+.62*worn*worn,bk=tone*97.;
 // three fields, each bent a little by the finer one. On walls the two wide ones are drawn out downward, the way water runs
 vec4 M2=vf(mat2(.8,-.6,.6,.8)*W/1.7+bk*.7,1.7,px),M,M0;if(wall){M=vn(W/vec2(3.7,13.)+(M2.xy-.5)*vec2(.30,.11)+bk);M0=vn(W/vec2(13.,43.)+(M.xy-.5)*vec2(.30,.11)+bk*.3);}else{M=vn(mat2(.97,.24,-.24,.97)*W/5.3+(M2.xy-.5)*.28+bk);M0=vn(mat2(.91,-.42,.42,.91)*W/19.+(M.xy-.5)*.28+bk*.3);}
 vec4 g=vec4(.5,.5,.056,.81);Sto s1=sto(M0,M,M2,3.);bool fine=px<.5;if(fine)g=mix(two(uGrunge,3.,s1),g,smoothstep(.25,.5,px));
 float pk=fk(min(sz.x,sz.y),px),gz=g.g-.5,gr=g.r-.5;
 vec3 al=soff&&!in_?vec3(.375,.270,.195):batch();
 al*=(1.+(h.x-.5)*.20*pk)*(.90+.20*M0.x)*(.91+.18*M.x)*(.93+.14*M2.x);al*=1.+(h.z-.5)*vec3(.08,0.,-.09)*pk;
 // ---- the face as it came out of the mould
 float ag=0.;vec4 sn=vec4(.5,.5,.5,1.);
 if(brd){if(px<.33){bool sw=m!=1;float w0=soff?.165:mix(.10,.155,h2.x);al*=mix(1.,boards(sw?uv.yx:uv,sw?dx.yx:dx,sw?dy.yx:dy,sw?sz.yx:sz,w0,floor(h.x*199.)+S+id.x*5.,sw,soff?1.2:1.),fk(.42,px));}}
 else if(fine){vec4 t=two(uCast,3.,s1);G+=(t.xy-.5)*1.1;al*=.44+1.05*t.b;C*=1.-.55*t.a;}
 if(m==3){ // hammered corduroy: ridges knocked back to the stone
  float p=mix(.095,.175,fract(tone*5.9)),x=uv0.x/p,i=floor(x),f=x-i,k=fk(p,F.x);vec4 r=vf(vec2(i*7.31+S,W.y/.13+i*3.7),.13,F.y);
  float br=smoothstep(.52,.80,r.x*.7+g.r*.45),j1=(r.z-.5)*.20+gr*.35,j2=(r.w-.5)*.20-gr*.35,ri=smoothstep(.06,.26,f+j1)-smoothstep(.76,.96,f+j2),fr=.7+.3*r.y;
  G.x+=(step(f,.26)*step(.05,f)-step(.74,f)*step(f,.95))*1.15*fr*(1.-.6*br)*k;
  if(px<.05){sn=textureGrad(uStone,(W+vec2(0.,i*.37))/.55+h22(vec2(i,S)),Wx/.55,Wy/.55);G+=(sn.xy-.5)*3.2*ri*.45*fk(.05,px);al*=mix(1.,.72+.56*sn.b,ri*.75);}
  al*=mix(.74,mix(.46,1.-.24*br+.14*(r.z-.5),ri),k);C*=mix(.75,mix(.35,1.,ri),k);}
 // a stop in the pour, then the next lift
 float pour=0.,py=1e3;if(wall&&!soff&&m!=3&&h2.y<.34&&sz.y>2.&&sz.x>1.6){py=uv.y-(.22+.55*h2.z)*sz.y-(M2.y-.5)*.30-gr*.07;al*=1.+(h2.w-.5)*.24*smoothstep(F.y+.02,-F.y-.02,py)*pk;pour=line(abs(py),.007,F.y);al*=1.-.55*pour;}
 // honeycomb where the mix did not settle, and broken corners: bare aggregate
 vec2 ed=min(uv,sz-uv);if((fl&1)!=0)ed.x=9.;float md=min(ed.x,ed.y),jw=soff?.006:mix(.007,.017,fract(tone*17.3));
 float hc=0.,rim=0.;if(px<.12&&!soff){
  if(h2.w<.10&&wall&&!in_)hc=smoothstep(.0,.07,M2.z*.75+gr*.85-.42-uv.y*.24);
  vec4 cn=vn(W/.16+bk);float bite=max(0.,cn.x*.65+M2.y*.5-.80)*.30;float q=bite-(md-jw)+gr*.02;float ch=smoothstep(-.002,.004+px*.6,q)*step(.002,bite)*step(jw*.4,md);rim=smoothstep(-.012-px,.0,q)*(1.-ch)*step(.002,bite);hc=max(hc,ch);
  if(hc>.01){sn=textureGrad(uStone,W/.62+s1.a,Wx/.62,Wy/.62);ag=hc;al=mix(al,batch()*mix(vec3(.62,.58,.52),vec3(1.04,1.0,.93),sn.b)*(.62+.5*sn.a),hc*.9);G=mix(G,(sn.xy-.5)*2.4*fk(.05,px),hc);C*=1.-.35*hc*(1.-sn.a);}al*=1.-.3*rim;}
 // joints and tie holes
 float rag=gr*.012,jx=line(ed.x+rag,jw,F.x),jy=line(ed.y+rag,jw,F.y),jn=max(jx,jy);al*=1.-.80*jn;C*=1.-.6*jn;
 {float bx=(1.-smoothstep(jw,jw+.018+F.x,ed.x))*sat(.05/F.x),by=(1.-smoothstep(jw,jw+.018+F.y,ed.y))*sat(.05/F.y);G-=vec2(uv.x<sz.x*.5?-1.:1.,0.)*bx*.5+vec2(0.,uv.y<sz.y*.5?-1.:1.)*by*.5;}
 float tie=0.,tr=0.;if(wall&&m<3&&px<.09&&sz.x>1.7&&sz.y>1.7){
  vec2 c=vec2(1.2,1.1),q=uv-sz*.5+c*.5,i=floor(q/c),o=q-(i+.5)*c;vec4 r=wn(key+i*vec2(7.,3.)+vec2(17.,5.));o-=(r.xy-.5)*.03;float d=length(o),v=fk(.09,px),R=.026+.006*r.z;
  float hole=1.-smoothstep(R-px*.4,R+px*.6,d);bool plug=r.w<.42;al=mix(al,plug?al*(1.02+.35*r.z):al*.13,hole*v);C*=1.-(plug?.15:.7)*hole*v;al*=1.-.35*v*(1.-smoothstep(0.,.009+px,abs(d-R-.004)))*min(1.,.01/px);
  if(r.y>.80&&!plug)tr=v*(1.-smoothstep(.0,.035+.03*r.x,abs(o.x+gz*.03)+max(0.,o.y)*3.))*smoothstep(-(.35+.6*r.x),-.02,o.y)*step(o.y,.01);}
 // ---- what the weather did. One potential, broken up by the dirt texture: solid soot, then
 // dense vertical dashes, then a few flecks, as on the towers in the first two references
 float kf=fk(.55,px),w=mix(.80,.42,kf),n=gz*1.50+gr*1.05,rust=0.,lime=0.;
 float p=(M0.z-.5)*1.05+(M.z-.5)*.75+(M2.z-.5)*.55+(age-.78)*.80+(1.-vN.w)*.30-.30;
 if(in_)p=-9.;
 else if(wall){
  vec4 d1=vf(vec2(W.x/.66+31.,W.y/23.),.66,F.x),d2=vf(vec2(W.x/.17+bk,W.y/6.),.17,F.x);p+=.10*worn;float dd=vE.x,hb=vE.y,ht=max(vPos.y,0.),up_=sz.y-uv.y,low=mix(.12,1.,sat((dd+ht-.6)/7.));p+=(d1.w-.5)*.60+(d2.w-.5)*.38; // low: planters and kerbs collect less run-off than a tower
  if((fl&8)!=0)p+=(1.05*exp(-dd/.75)+.85*exp(-dd/(1.6+2.2*M.y)))*(.6+.5*age)+.35*sat(d2.x*1.6-.5-dd/4.);
  else{float a=sat(d1.x*1.9-.58-dd/(8.+10.*M.w)),b=sat(d2.x*1.9-.66-dd/(3.+4.*d1.y));p+=age*(.85*a*a+.62*b)*(.35+1.1*M.y)*low;al*=1.+.20*sat(1.1-d1.x*2.)*exp(-dd/8.);}
  if((fl&4)!=0)p+=.80*sat(d2.y*1.8-.5-up_/(.4+1.5*d1.y));else p+=.55*sat(d2.y*1.7-.66-up_/1.1)*pk;
  p+=(.34*exp(-ht/.42)+.14*exp(-ht/1.9))*low;p+=(.75*exp(-hb/.35)+.75*sat(1.05-hb/(2.6*M2.y+.4)))*smoothstep(.25,.7,M.y+.35*M2.x-.1);
  float rf=.55*smoothstep(.55,.98,fract(tone*5.3+.13));
  rust=smoothstep(.0,.85,(M0.y-.5)*.9+(M.y-.5)*.7+(M2.y-.5)*.5+(d1.y-.5)*1.5+(d2.x-.5)*.9+rf*.34-.42+gz*2.1+gr*.5)*.62*rf;rust=max(rust,tr*.45*(.75+gz));
  lime=smoothstep(.60,.80,d2.z+gz*.35)*smoothstep(.50,.72,M.w+.25*(M2.w-.5))*smoothstep(2.6,.1,up_)*.40;if(py<0.)lime=max(lime,smoothstep(.62,.85,d2.z+gz*.3)*exp(py/.45)*.45);
 }else if(up){p+=.10+.5*(M2.w-.5)+.35*vf(W/.55,.55,px).x-.17;}
 else{p+=-.25+.5*exp(-min(ed.x,ed.y)/.14)*(M2.y-.2);lime=smoothstep(.62,.80,M2.y+gr*.4)*exp(-min(ed.x,ed.y)/.10)*.4;rust=smoothstep(.76,.88,M2.w+gr*.3)*.22;}
 // cracks, lime sweating out of a few of them, and crazing where the surface dried too fast
 if(fine&&!soff&&!in_){vec2 k=crack(W+bk,vec2(5.,7.),floor(bk),wall?1.5:6.,.10);float ck=line(k.x,.0042*k.y,px)*step(.001,k.y)*(.55+.8*g.g),cz=(1.-smoothstep(.0,.06,g.a))*min(1.,.007/px)*smoothstep(.70,.86,M.x)*smoothstep(.50,.70,M2.z)*.6;
  al*=1.-.62*max(ck,cz*.7);C*=1.-.4*max(ck,cz);lime=max(lime,sat(k.y*3.)*smoothstep(.11,.01,k.x+gr*.09)*smoothstep(.52,.72,M2.w)*.55);}
 float so=smoothstep(.58-w,.58+w,p+n),lo=smoothstep(-.35,1.,p+n*.55);
 al*=mix(vec3(1),vec3(.76,.715,.665),lo*.75);
 // soot darkens what is under it, so the boards still show, and it flakes
 al=mix(al,al*mix(vec3(.70,.645,.59),vec3(.49,.465,.44),so*so)*(.66+.7*g.r)+vec3(.010,.009,.008),so*(.97-.35*smoothstep(.45,.80,g.b+g.r*.45)));
 al*=mix(vec3(1),mix(vec3(.44,.27,.17),vec3(.86,.52,.30),sat(g.r*1.7-.4)),rust*(1.-.55*so)); // a stain, not a paint
 al=mix(al,vec3(.66,.665,.62),lime*(.35+.75*sat(g.r*1.6-.3))*.55);
 // green where it stays damp, lichen where it stays dry
 float dm=in_?-9.:wall?.45*exp(-max(vPos.y,0.)/.5)+.35*exp(-min(vE.x,40.)/.4)*((fl&8)!=0?0.:1.):up?.42:0.;float mo=smoothstep(.62,1.30,dm*.70+(M.w-.5)*1.3+(M2.x-.5)*.6+gr*1.3+gz*.5);al=mix(al,mix(vec3(.050,.054,.036),vec3(.120,.122,.070),sat(g.r*1.5-.3)),mo*(up?.62:.60));
 if(px<.06&&!in_)al=mix(al,mix(vec3(.44,.46,.33),vec3(.46,.38,.13),step(.7,M2.w)),smoothstep(.35,.8,g.b+gr*.5)*smoothstep(.70,.92,M2.y*.8+M2.x*.2+gr*.35+.16*(up?.5:exp(-vE.x/1.2)))*.20*(1.-.6*so)*fk(.07,px));
 al*=1.-.35*smoothstep(.3,.9,g.b)*fk(.06,px)*step(M2.y,.55);
 Ro=mix(.90,.80,so)-.05*g.r+.06*ag-(in_?.10:0.);return al;}

// skyline towers, 300 m off and more: no fine grain, only batch, lifts, runs and panel lines
vec3 farConcrete(vec2 uv){
 vec2 c=vec2(9.,6.6),id=floor(uv/c),f=uv-id*c;vec4 h=wn(id*vec2(61.,37.)+S*3.),M1=vn(W/vec2(5.,8.)+tone*31.),M=vn(mat2(.91,-.42,.42,.91)*W/vec2(19.,27.)+(M1.xy-.5)*.30+tone*91.),d=vf(vec2(W.x/1.5+S,W.y/37.),1.5,F.x);M.z=mix(M.z,M1.z,.35);
 vec3 al=batch()*(1.+(h.x-.5)*.2*fk(6.,px))*(.80+.3*M.x);float p=(M.z-.5)*1.1+.9*sat(d.x*1.7-.5-vE.x/26.)+.3*sat(d.y*1.7-.6-(c.y-f.y)/5.);
 al=mix(al,vec3(.175,.160,.145),smoothstep(.10,1.1,p)*.60);al*=1.-.5*max(line(min(f.x,c.x-f.x),.03,F.x),line(min(f.y,c.y-f.y),.03,F.y));Ro=.9;return al;}
`;

// ---------------------------------------------------------------- the ground
const GROUND = `
// patches of a metre or so: three sizes on grids turned different ways, so none of them shows
vec4 damp(vec2 q,float s){return (vf(q.yx/2.+s,2.,px)-.5)*.62+(vf(mat2(.6,-.8,.8,.6)*q/1.2+s,1.2,px)-.5)*.50+(vf(mat2(.8,-.6,.6,.8)*q/.6+s,.6,px)-.5)*.34+.5;}
// people keep to a line that wanders along each side of the street
float trod(vec2 q){float s=q.x<0.?5.:9.;return exp(-pow2((abs(q.x)-10.-7.*vl(vec2(s,q.y/24.),128.).x-(vn(vec2(q.y/3.,s)).x-.5)*.7)/.55))*smoothstep(.25,.4,vl(vec2(s+10.,q.y/24.),128.).x);}
// slabs and setts. q.x metres from the centre line, q.y metres along the avenue
vec3 kerbstone(vec2);vec3 blister(vec2);
vec3 paving(vec2 q){
 float tn=tone*255.;if(tn<.5)return blister(q);if(tn<1.5)return kerbstone(q);
 float kind=mod(S,4.),st=0.,ax=abs(q.x),y0=floor(q.y/9.6);vec2 r=q,c,id;vec4 hb=wn(vec2(y0*3.+11.,kind*7.+2.));
 // a kerb course and a second line run with the street; cross bands turn up where they please
 float by=q.y-y0*9.6-.6-hb.y*7.;bool cb=kind<.5&&hb.x<.55&&by>0.&&by<.6||kind>.5&&kind<1.5&&hb.x<.4&&by>0.&&by<.3,rb=kind<1.5&&(ax>9.&&ax<9.5||ax>17.&&ax<17.3)||kind>2.5&&ax>13.2&&ax<13.6;
 if(cb||rb){st=1.;c=rb?vec2(.1,.2):vec2(.2,.1);r+=rb?vec2(0.,mod(floor(q.x/c.x),2.)*.1):vec2(mod(floor(q.y/c.y),2.)*.1,0.);}
 else if(kind<.5){c=vec2(1.5,.75);r.x+=mod(floor(r.y/c.y),2.)*.75;}
 else if(kind<1.5){c=vec2(2.4,1.2);r.x+=floor(wn(vec2(floor(r.y/c.y),3.)).x*4.)*.6;}
 else if(kind<2.5)c=vec2(4.8);
 else{c=vec2(1.6,.4);r.x+=floor(wn(vec2(floor(r.y/c.y),5.)).x*8.)*.2;}
 id=floor(r/c);r-=id*c;
 vec4 h=wn(id+st*200.),h2=wn(id+vec2(31.,177.)),M2=damp(q,3.),M=vn(q/6.+(M2.xy-.5)*.22),M0=vl(q/24.+(M.xy-.5)*.28,128.),g=vec4(.5,.5,.056,.81),t=vec4(.5,.5,.535,0),sn=vec4(.5,.5,.5,1);Sto s=sto(M0,M,M2,5.);bool fine=px<.4;if(fine){float k=smoothstep(.2,.4,px);g=mix(two(uGrunge,3.,s),g,k);t=mix(two(uCast,3.,s),t,k);}
 float gr=g.r-.5,ks=fk(min(c.x,c.y),px),new_=step(.955,h2.x)*(1.-st);
 vec3 al=mix(vec3(.375,.366,.345),vec3(.430,.380,.315),smoothstep(.3,.7,M0.y));if(st>.5)al=vec3(.175,.150,.135);else if(kind>1.5&&kind<2.5)al=vec3(.370,.355,.325);else if(kind>2.5)al=mix(vec3(.400,.300,.235),vec3(.365,.335,.290),step(.45,h11(floor(q.y/9.6)*.37+.2)));
 al*=1.+(h.x-.5)*mix(.24,.60,st)*ks;al*=1.+(h.y-.5)*vec3(.10,0.,-.10)*ks;al=mix(al,al*(h2.y<.5?1.22:.78),new_*ks);al*=(.80+.40*M0.x)*(.86+.28*M.x)*(.88+.24*M2.x)*(.45+1.02*t.b);
 // worn faces show their stone
 if(px<.035){float k=(st>.5?.8:kind>1.5&&kind<2.5?.75:.25)*fk(.04,px);sn=textureGrad(uStone,q/.4+s.a,Wx/.4,Wy/.4);al*=mix(1.,.66+.66*sn.b,k);G+=(sn.xy-.5)*1.3*k;}
 G+=(t.xy-.5)*.9+(h.zw-.5)*.045*ks*(1.-.4*st);C*=1.-.5*t.a;
 vec2 e=min(r,c-r);float md=min(e.x,e.y),jw=st>.5?.008:.0055;float cr=length(max(vec2(.10*h2.z*h2.z*h2.z)-e,0.)*vec2(1.));md-=cr*step(.6,h2.w)*.8;
 float jn=(1.-smoothstep(jw+gr*.004-px*.4,jw+px*.9,md))*min(1.,jw*2.8/px),rd=(1.-smoothstep(jw,jw+.02+px,md))*sat(.05/px);
 G-=(e.x<e.y?vec2(r.x<c.x*.5?-1.:1.,0.):vec2(0.,r.y<c.y*.5?-1.:1.))*rd*mix(.35,.9,st);
 float grn=.35*smoothstep(.50,.74,M.w*.6+M0.w*.4+(M2.y-.5)*.5);al=mix(al,mix(vec3(.050,.044,.036),vec3(.060,.080,.028)*(.6+g.r),grn),jn*.9);C*=1.-.5*jn;
 // moss creeps out of the joint in crumbs, thick in some places and missing in others
 if(px<.06&&grn>.02){float mz=vf(q/.03,.03,px).x*.55+vf(q.yx/.012,.012,px).y*.45,ms=smoothstep(.0,.30,grn*.75-md/.032+(mz-.5)*1.5+(M2.w-.5)*2.2+gr*1.4)*fk(.06,px);al=mix(al,mix(vec3(.030,.033,.018),vec3(.088,.092,.040),mz)*(.7+.6*g.r),ms*.9);G+=(vf(q/.03,.03,px).zw-.5)*.7*ms;}
 // a cracked slab now and then
 if(px<.05&&h2.z>.985&&st<.5){float a=h.z*3.14;float v=dot(r-c*(.3+.4*h.xy),vec2(cos(a),sin(a)))+(M2.z-.5)*.22+gr*.05;float ck=line(abs(v),.004,px);al*=1.-.75*ck;G+=vec2(cos(a),sin(a))*sign(v)*.03;}
 // spills, tyre and foot traffic, gum
 float p=(M0.z-.5)*1.1+(M.z-.5)*1.0+(M2.z-.5)*.8+gr*1.0+(g.b-.05)*.5;al*=1.-.24*smoothstep(-.05,.95,p);al*=1.+.14*smoothstep(.1,.6,(M.y-.5)*1.4+gr*.6);
 al=mix(al,mix(vec3(.10,.10,.10),vec3(.45,.45,.43),step(.5,h.w)),smoothstep(.4,.9,g.b)*step(.80,M2.y)*.25*fk(.05,px));
 if(uSnow>.01)C=mix(C,.47,uSnow*trod(q)*sat(.2+1.2*g.r));
 Ro=.80-.10*t.b+.05*st;return al;}

// granite kerbs, .914 m to a stone. q.y runs along them, q.x climbs the face from the gutter
vec3 kerbstone(vec2 q){
 float L=.9142857,i=floor(q.y/L),r=q.y-i*L,d=min(r,L-r);vec4 h=wn(vec2(i,S+5.)),a=vf(q/.0075,.0075,px),b=vf(mat2(.6,-.8,.8,.6)*q/.0125+3.,.0125,px),m=vn(vec2(q.y/1.9,q.x*.7+S)),w=vf(q/.21,.21,px);
 vec3 al=mix(vec3(.300,.300,.296),vec3(.390,.372,.345),h.x)*(.86+.28*a.x)*(.84+.32*w.x)*(.88+.24*m.x);al*=1.-.42*smoothstep(.56,.74,b.x*.6+a.y*.4);float j=line(d,.0045,px);al=mix(al,vec3(.060,.054,.045),j*.85);
 if(abs(N.y)<.7){float y=abs(q.x)<1.?q.x:q.x>0.?q.x-8.:-7.86-q.x;al*=mix(.42,1.,smoothstep(-.01,.075,y+(m.y-.5)*.06));al*=1.-.55*smoothstep(.60,.80,vn(vec2(q.y/.8,y/.035)).x)*step(.03,y);}
 G+=(a.xy-.5)*.06+(h.zw-.5)*.035;C*=1.-.4*j;Ro=.66;return al;}
// slabs with rows of studs, which tell a foot where the kerb is let down
vec3 blister(vec2 q){
 vec2 i=floor(q/.4),r=q-i*.4,b=(fract(r/.0666667)-.5)*.0666667,e=min(r,.4-r);vec4 h=wn(i+77.),n=vf(q/.11,.11,px),m=vn(q/1.7+5.);float d=length(b),k=fk(.045,px),j=line(min(e.x,e.y),.0035,px);
 vec3 al=mix(vec3(.430,.310,.155),vec3(.500,.380,.215),h.x)*(.84+.30*n.x)*(.80+.36*m.x);al*=1.+k*(.22*(1.-smoothstep(.0105,.0140,d))-.30*smoothstep(.0125,.0150,d)*(1.-smoothstep(.0165,.0215,d)));al*=1.-.55*j;
 G+=b/max(d,1e-3)*k*.60*smoothstep(.0085,.0120,d)*(1.-smoothstep(.0140,.0165,d));Ro=.80;C*=1.-.25*j;return al;}

// ---- the road
// how much of a dash of length l, repeated every p metres, covers this spot
float dash(float y,float p,float l){return smoothstep(-px,px,l*.5-abs(fract(y/p)-.5)*p);}
float band(float d,float w){return (1.-smoothstep(w-px*.5,w+px*.5,abs(d)))*min(1.,w*2./px);}
float letter(vec2 q,float id,vec2 x,vec2 y){if(any(lessThan(q,vec2(.02)))||any(greaterThan(q,vec2(.98))))return 0.;return textureGrad(uGlyph,vec2((id+q.x)/37.,1.-q.y),x*vec2(1./37.,-1.),y*vec2(1./37.,-1.)).r;}
// a crack in a road, gentler than those in a wall: at most one to a cell, along y. Metres from it, and how far it has opened
vec2 split(vec2 p,vec2 cell,float s,float odds){vec2 i=floor(p/cell);vec4 h=wn(i+s),k=wn(i+s+vec2(57.,23.));if(h.w>odds)return vec2(9.,0.);vec2 o=p-(i+.5+(h.xy-.5)*vec2(.45,.2))*cell;float R=cell.y*(.16+.24*k.x),t=o.y/R;if(abs(t)>=1.)return vec2(9.,0.);
 o.x+=(vn(vec2(o.y/2.7+h.x*97.,k.y*97.)).x-.5)*.62+(vn(vec2(o.y/.62+h.y*97.,k.z*97.)).y-.5)*.13+(vn(vec2(o.y/.11,k.w*97.)).z-.5)*.022+o.y*(h.z-.5)*.24;return vec2(abs(o.x),1.-t*t);}
// parking bays are laid in setts, with a paler course between one car and the next and oil where the engines stand
vec3 setts(vec2 q,float x,vec4 g,vec4 M){
 vec2 c=vec2(.10,.15),r=vec2(x-5.50,q.y);r.y+=mod(floor(r.x/c.x),2.)*.075;vec2 i=floor(r/c);r-=i*c;float sd=q.x<0.?90.:0.;vec4 h=wn(i+vec2(sd,11.)),n=vf(q/.045,.045,px);vec2 e=min(r,c-r);float md=min(e.x,e.y),ks=fk(.11,px),j=(1.-smoothstep(.0035,.0075+px*.8,md))*min(1.,.020/px);
 vec3 al=mix(vec3(.142,.140,.138),vec3(.225,.205,.185),mix(.45,h.x,ks))*(1.+(h.y-.5)*.36*ks)*(.86+.28*n.x);float by=(fract(q.y/6.+.5)-.5)*6.,pale=mix(band(by,.075),step(mod(i.y+.5,40.),1.),ks);al=mix(al,vec3(.460,.445,.405)*(.84+.32*h.y),pale*.92);
 al*=(.80+.40*M.x)*(.70+.60*g.r);al=mix(al,mix(vec3(.050,.046,.038),vec3(.052,.066,.026),smoothstep(.45,.7,M.w)),j*.85);
 vec4 hb=wn(vec2(floor(q.y/6.),sd+3.));vec2 o=vec2(x-6.76,(fract(q.y/6.)-.5)*6.)-(hb.xy-.5)*vec2(.5,2.6);float oil=exp(-dot(o,o)/(.05+.20*hb.z))*step(.30,hb.w)*smoothstep(.15,.70,g.r+(n.y-.5)*.3)+.35*exp(-pow2((abs(x-6.76)-.66)/.12))*(.4+M.y);al*=1.-.55*min(oil,1.);
 G+=(n.xy-.5)*.10+(h.zw-.5)*.10*ks-(e.x<e.y?vec2(r.x<c.x*.5?-1.:1.,0.):vec2(0.,r.y<c.y*.5?-1.:1.))*(1.-smoothstep(.003,.015+px,md))*.55*ks;C*=1.-.45*j;Ro=.68+.12*h.z-.18*min(oil,1.);return al;}

// Two lanes, a cycle track each side, bays at the kerb. S 128 is an ordinary street, others carry fewer marks. It was laid in lengths, at different
// times and to different recipes, and has been dug up here and there since. Tones from 198 to 201 are the pieces of a bus stop: see carriageway() in city.js
vec3 asphalt(vec2 q){
 vec4 M2=damp(q,41.),M=vn(q/6.+(M2.xy-.5)*.22+17.),M0=vl(q/24.+5.,128.),M3=vl(vec2(q.x/2.+30.,q.y/24.),128.),g=vec4(.5,.5,.056,.81);Sto s=sto(M0,M,M2,8.);if(px<.4)g=mix(two(uGrunge,3.,s),g,smoothstep(.2,.4,px));
 bool town=S>126.&&S<130.;float x=abs(q.x),sg=q.x<0.?-1.:1.,sd=q.x<0.?1.:0.,gr=g.r-.5,rel=99.,tn=floor(tone*255.+.5);if(town&&x>5.34&&tn>197.)rel=(tn-200.)*8.-sg*(mod(q.y,8.)-4.);bool stop=rel<50.;
 float zy=town?mod(q.y,128.)-95.8:99.,az=abs(zy),ap=zy*sg,lane=abs(x-1.85),on=smoothstep(3.80,3.50,x);
 // which length is this, how old is it, what went into it. The two halves of the road were not always done together
 float yi=floor(q.y/96.),cut=(yi+.2+.6*wn(vec2(mod(yi,32.),211.)).x)*96.,n=mod((q.y>cut?yi:yi-1.)+32.,32.);vec4 hs=wn(vec2(n*3.,217.));bool half_=hs.w>.45;if(half_)hs=wn(vec2(n*3.+1.+sd,223.));float age=hs.x,chip=smoothstep(.45,.55,hs.y);
 vec3 al=mix(vec3(.054,.055,.060),vec3(.126,.123,.117),age)*(.80+.40*M.x)*(.88+.24*M2.x)*(.90+.20*M0.x)*(.86+.28*g.r);
 // two wheel paths, worn down to the stone, and the line of drips between them. Rubber where people brake
 float wb=(M3.x-.5)*.30,wh=exp(-pow2((lane-.74+wb)/.27))*on,oil=exp(-pow2((lane+(M3.y-.5)*.25)/.30))*on,rub=smoothstep(30.,7.,ap)*step(2.2,ap)*wh*(.4+1.1*g.g);al*=1.+wh*(.16+.16*M3.z+.24*(g.g-.5))-oil*(.10+.42*smoothstep(.35,.80,g.r*.6+M2.z*.4)*(.35+M3.w));al*=1.-.40*rub;
 float k=fk(.055,px),stone=.5;
 if(k>.01){vec4 t=two(uTar,1.2,s);float big=smoothstep(.72,.95,t.a),sm=1.-smoothstep(.12,.42,t.a);stone=t.b;al*=mix(1.,.40+1.36*t.b,k*(.80+.20*age));al=mix(al,mix(vec3(.205,.200,.196),vec3(.330,.285,.240),fract(t.b*9.7))*(.45+1.05*t.b),big*chip*k*(.30+.45*age));G+=(t.xy-.5)*1.15*k*(1.-.45*wh);C*=1.-.30*k*sm;}
 else al=mix(al,vec3(.20,.19,.175),.05*chip);
 // the seam between two passes of the machine, the joint between two lengths of road
 float seam=band(q.x-.10+(M3.w-.5)*.10,.007)*(half_?1.:.45)+band(x-3.52+(M3.y-.5)*.08,.007)*.7;al*=1.-.60*min(seam,1.)*(.4+.6*smoothstep(.3,.6,g.r));float jd=abs(q.y-cut+(M2.y-.5)*.10),tar=(1.-smoothstep(.034,.042+px,jd+(M2.w-.5)*.03))*min(1.,.08/px)*on;
 // cracks: along the wheel path and across the lane. Most have been sealed with a ribbon of bitumen
 if(px<.12&&x<3.6&&age>.18){
  vec2 a=split(q+vec2(8.,0.),vec2(4.,16.),31.,.05+.20*age),b=split(vec2(q.y,q.x+7.2),vec2(12.,7.2),67.,.05+.26*age),c=a.x<b.x?a:b;c.y*=smoothstep(3.6,3.4,x);
  if(hs.z<.66)tar=max(tar,(1.-smoothstep(.021-px*.3,.026+px,c.x+(M2.w-.5)*.016))*smoothstep(0.,.12,c.y)*min(1.,.05/px));else{float f=line(c.x,.0035*c.y+.0005,px)*smoothstep(0.,.08,c.y);al*=1.-.78*f;C*=1.-.6*f;al*=1.+.14*exp(-c.x*c.x/.0009)*c.y*fk(.05,px);}}
 // where it was dug up and made good: a trench across, or a square, its edges sealed
 float pi_=floor(q.y/24.),py=q.y-pi_*24.;vec4 hp=wn(vec2(pi_*2.+sd,231.)),hq=wn(vec2(pi_*2.+sd,239.));float ne=0.;
 if(hp.x<.44){bool tr=hq.x<.5;vec2 a=tr?vec2(hq.y<.5?-1.:1.9,2.+hp.y*18.):vec2(.35+hq.y*1.3,2.+hp.y*14.),b=tr?vec2(5.34,a.y+.55+.45*hp.z):a+vec2(1.+hq.z*1.1,1.4+hp.z*3.6),e=min(vec2(x,py)-a,b-vec2(x,py));float d=min(e.x,e.y)+(M2.y-.5)*.02;ne=smoothstep(-px*.6,px*.6,d);al*=mix(1.,mix(.58,1.26,hp.w),ne);tar=max(tar,band(d,.016)*.9);Ro=mix(Ro,.9,ne);}
 // the cycle track, red chippings
 float cyc=smoothstep(3.64,3.67,x)*(1.-smoothstep(5.31,5.34,x))*smoothstep(-px,px,az-2.2);{vec3 r=mix(vec3(.190,.082,.060),vec3(.255,.124,.092),M0.y)*(.80+.32*M.x)*(.66+.64*g.r)*mix(1.,.50+1.12*stone,k);r*=1.-.30*exp(-pow2((x-4.48+(M3.x-.5)*.4)/.22))*(.4+M3.z)*.8;al=mix(al,r,cyc*(.96-.62*ne));}
 al=mix(al,vec3(.019,.019,.020),tar*.90);G*=1.-.75*tar;Ro=mix(.88-.14*wh-.06*(1.-age),mix(.46,.86,smoothstep(.006,.030,px)),tar);C=mix(C,mix(1.,.55,smoothstep(.006,.030,px)),tar*.7);
 // at the side: a flush course of pale stone, the bays or the bus stop, a channel for the rain
 float white=0.,yel=0.,gut=0.;
 if(town&&x>5.33){
  float ed=smoothstep(5.34-px,5.34+px,x),in_=smoothstep(5.50-px,5.50+px,x);gut=smoothstep(7.72-px,7.72+px,x);vec4 h=wn(vec2(floor(q.y/.9142857),x<6.?55.:58.+sd));float j=line(min(fract(q.y/.9142857),1.-fract(q.y/.9142857))*.9142857,.004,px);
  vec3 st=mix(vec3(.300,.295,.285),vec3(.375,.350,.320),h.x)*(.66+.62*g.r)*(.8+.4*M2.x);st*=1.-.6*j;
  if(stop){al*=.86;yel=band(x-5.64,.05)*dash(q.y,2.,1.25)+(band(rel+19.86,.05)+band(rel-11.86,.05))*step(5.59,x)*step(x,7.52)+band(x-7.50,.085);
   vec2 t=vec2((3.9-rel-4.)/.96,(x-5.92)/1.18);float c=floor(t.x);if(c>-1.&&c<8.&&c!=3.){float id=c<1.?1.:c<2.?20.:c<3.?18.:c<5.?18.:c<6.?19.:c<7.?14.:15.;yel=max(yel,letter(vec2((t.x-c)*1.10-.05,t.y),id,vec2(UX.y,UX.x)*sg*vec2(1.146,.847),vec2(UY.y,UY.x)*sg*vec2(1.146,.847)));}}
  else if(in_>0.&&gut<1.){vec3 b=setts(q,x,g,M);al=mix(al,b,in_);}
  al=mix(al,st,max(ed*(1.-in_),gut));if(gut>0.)al*=mix(1.,.62,gut*smoothstep(7.72,8.0,x));G=mix(G,vec2(sg*.16*(x-7.80)/.12,0.),gut);Ro=mix(Ro,.72,max(ed*(1.-in_),gut));tar*=1.-ed;}
 // paint
 float cdash=dash(q.y,8.,4.),keep=smoothstep(4.2,4.3,az);if(az<20.){white=band(q.x,.055)*keep;white=max(white,band(ap-2.95,.10)*dash(x+.2,.9,.55)*step(.10,x)*step(x,5.25));white=max(white,smoothstep(-px,px,.275-abs(fract(q.x/1.1)-.5)*1.1)*smoothstep(-px,px,1.8-az)*step(x,5.42));cdash=0.;}
 white=max(white,band(q.x,.055)*cdash);white=max(white,band(x-3.61,.055)*smoothstep(-px,px,az-2.2)*(town?1.:step(x,8.)));if(!town)white=max(white,band(x-5.42,.050));
 // a bicycle on the track
 {vec2 r=vec2((x-4.48)*sg,mod(q.y*sg,64.)-20.)*vec2(-1.,1.);if(abs(r.y)<1.3&&abs(r.x)<.6&&px<.1){r=r.yx*vec2(1.,-1.);float w=.030,d=min(abs(length(r-vec2(-.46,-.18))-.27),abs(length(r-vec2(.46,-.18))-.27));vec2 v[5]=vec2[5](vec2(-.46,-.18),vec2(-.18,.24),vec2(.32,.22),vec2(-.04,-.16),vec2(-.46,-.18));for(int i=0;i<4;i++){vec2 e=v[i+1]-v[i],f=r-v[i];d=min(d,length(f-e*sat(dot(f,e)/dot(e,e))));}{vec2 e=vec2(.12,-.52),f=r-vec2(.34,.34);d=min(d,length(f-e*sat(dot(f,e)/dot(e,e))));}{vec2 f=r-vec2(-.18,.32);d=min(d,max(abs(f.x)-.10,abs(f.y)));}{vec2 f=r-vec2(.36,.36);d=min(d,max(abs(f.x)-.12,abs(f.y)));}white=max(white,1.-smoothstep(w,w+px,d));}}
 // it chips and wears, most of all under the wheels, and lets the stones through
 float cov=max(white,yel),wear=mix(1.,smoothstep(.10,.44,g.r+(M2.z-.5)*.24+(g.a-.8)*.2-.10*wh*(.5+M3.z)),.46)*(1.-.60*k*smoothstep(.44,.66,1.-stone)*(.35+.65*smoothstep(.55,.35,g.r)));wear*=1.-.92*tar*step(.5,hs.z+.3);
 vec3 pc=(yel>white?vec3(.600,.370,.030):vec3(.630,.620,.570))*(.76+.40*g.r)*(1.-.30*wh)*(1.-.22*rub);float pw=sat(cov)*wear;al=mix(al,pc,pw*.95);Ro=mix(Ro,.56,pw);G*=1.-.55*pw;C=mix(C,1.,pw*.6);
 // iron: round and square covers, and a grate at the kerb every sixteen metres
 if(px<.2&&x<5.2){vec2 mc=vec2(16.,24.),mi=floor(vec2(q.x+8.,q.y)/mc),mf=vec2(q.x+8.,q.y)-mi*mc;vec4 mh=wn(mi*vec2(3.,7.)+301.);if(mh.x<.72){
  vec2 o=mf-vec2(5.0+6.0*mh.y,3.+18.*mh.z);bool sq=mh.w>.55;float d=sq?max(abs(o.x)-.30,abs(o.y)-.45):length(o)-.33,in_=1.-smoothstep(-px*.5,px*.5,d);vec2 u=sq?o/.075:mat2(.707,-.707,.707,.707)*o/.062,f=abs(fract(u)-.5);float st=sq?step(.5,fract((floor(u.x)+floor(u.y))*.5))*(1.-smoothstep(.16,.24,abs(f.x-.25)))+.25:smoothstep(.10,.20,min(f.x,f.y)),kc=fk(.07,px);
  al=mix(al,al*.62,(1.-smoothstep(.10,.16+gr*.06,d))*.8);al=mix(al,vec3(.085,.076,.068)*(1.+.30*wh)*mix(.92,.52+.72*st,kc)*(.8+.4*g.r),in_);al*=1.-.78*line(abs(d+.045),.006,px)*in_;al*=1.-.75*line(abs(d),.010,px);if(sq)al*=1.-.75*line(abs(o.y),.005,px)*in_;G=mix(G,(vec2(st)-.5)*.10*kc,in_);C*=1.-.35*in_*(1.-st)*kc;Ro=mix(Ro,.46,in_);}}
 if(town&&x>7.1&&px<.2){float y=mod(q.y,16.)-5.;vec2 o=vec2(x-7.52,y);float d=max(abs(o.x)-.21,abs(o.y)-.23);al*=1.-.45*exp(-dot(o,o)/.16)*smoothstep(.2,.7,g.r+.2);if(d<.05){float in_=1.-smoothstep(-px*.5,px*.5,d),fr=smoothstep(-.035-px,-.035+px,d),bar=max(fr,smoothstep(.18,.26,abs(fract(o.y/.046)-.5)));bar=max(bar,1.-smoothstep(.010,.014+px,abs(o.x)));bar=mix(.55,bar,fk(.05,px)*.9+.1);al=mix(al,mix(vec3(.006),vec3(.080,.072,.065),bar),in_);al*=1.-.7*line(abs(d),.008,px);G*=1.-in_;C=mix(C,mix(.25,1.,bar),in_);Ro=mix(Ro,.5,in_);}}
 // silt along the kerb, and a few leaves
 float si=town?smoothstep(7.25,8.0,x+(M2.x-.5)*.5+gr*.3)*(.35+.65*smoothstep(.35,.65,M.y)):0.;al=mix(al,vec3(.125,.105,.078)*(.6+.8*g.r),si*.55);
 if(town&&px<.045&&x>3.7){vec2 c=q/.27,i=floor(c);vec4 h=wn(i+vec2(17.,140.));if(h.x>mix(.985,.80,smoothstep(6.8,7.95,x)*(.3+M0.z))){vec2 o=(c-i-.5)*.27-(h.yz-.5)*.14;float a=h.w*6.2831853;o=vec2(o.x*cos(a)+o.y*sin(a),o.y*cos(a)-o.x*sin(a));float R=.018+.016*fract(h.x*37.),d=length(o*vec2(1.,1.55+.5*abs(o.x)/R))-R,in_=(1.-smoothstep(-px*.4,.002+px*.4,d))*fk(.05,px);vec3 lc=mix(vec3(.300,.170,.035),mix(vec3(.170,.075,.028),vec3(.210,.205,.050),step(.5,fract(h.y*7.))),step(.45,fract(h.w*9.)));al*=1.-.35*(1.-smoothstep(0.,.012,d))*fk(.05,px);al=mix(al,lc*(.7+.6*fract(h.z*13.))*(1.-.4*line(abs(o.y),.0012,px)),in_);G=mix(G,o/R*.35,in_);Ro=mix(Ro,.7,in_);}}
 // rain stands in the wheel paths and along the kerb
 C*=1.-.10*wh*(.5+M3.z)-.22*si-.16*gut;
 if(uSnow>.01)C=mix(max(C,.6),.15,uSnow*max(wh,cyc*.6)*(.7+.5*(g.g-.5))*(.5+M3.z*.7));return al;}

// mown grass, in the stripes the mower leaves
vec3 lawn(vec2 q){
 vec4 M2=damp(q,7.),M=vn(q/6.+(M2.xy-.5)*.25+61.),M0=vl(q/24.+(M.xy-.5)*.28+9.,128.),g=vec4(.5,.5,.056,.81),tf=vec4(.5,.5,.337,.244);Sto s=sto(M0,M,M2,6.);if(px<.4)g=mix(two(uGrunge,3.,s),g,smoothstep(.2,.4,px));if(px<.16)tf=mix(two(uTurf,1.5,s),tf,smoothstep(.06,.16,px));
 float st=smoothstep(-.06-px,.06+px,sin(q.x*2.618+.3*(M.x-.5)))*2.-1.,mw=step(S,150.);
 vec3 al=mix(vec3(.092,.150,.034),vec3(.170,.235,.062),sat(M2.w*.55+M.w*.45+(g.r-.5)*.5));al*=1.+.13*st*mw*fk(1.2,px);al=mix(al,vec3(.180,.175,.070),smoothstep(.55,.85,M0.y*.5+M2.y*.5)*.55);al*=.42+1.72*tf.b;
 if(px<.05){vec4 d=wn(floor(q/.21)+91.);vec2 o=(fract(q/.21)-.2-.6*d.xy)*.21;float f=(1.-smoothstep(.013,.013+px,length(o)))*step(.90,d.z+.10*M.y)*fk(.06,px);al=mix(al,d.w<.3?vec3(.68,.52,.06):vec3(.72,.72,.68),f);}
 G=(tf.xy-.5)*1.1;C*=.55+1.25*tf.b;Ro=.95;return al;}

// trampled ground at the margin: mud, stones, moss, last year's grass
vec3 earth(vec2 q){
 vec4 M2=damp(q,7.),M=vn(q/6.+(M2.xy-.5)*.25+61.),M0=vl(q/24.+(M.xy-.5)*.28+9.,128.),M3=vf(q/.3,.3,px),g=vec4(.5,.5,.056,.81),sn=vec4(.5,.5,.5,0),tf=vec4(.5,.5,.337,.244);Sto s=sto(M0,M,M2,6.);if(px<.4)g=mix(two(uGrunge,3.,s),g,smoothstep(.2,.4,px));if(px<.16){sn=two(uStone,1.2,s);tf=mix(two(uTurf,1.5,s),tf,smoothstep(.06,.16,px));}
 // people cut the corner: a trodden line wanders along each side
 float gr=g.r-.5,path=trod(q);
 float veg=(M0.x-.5)*1.2+(M.x-.5)*1.1+(M2.x-.5)*1.1+gr*.7+(M3.x-.5)*.25+(tf.b-.337)*.7-1.1*path,st=smoothstep(.05,.35,(M.y-.52)*1.6+(M2.y-.5)*.9+gr*.5)*fk(.14,px)*(1.-.7*path);
 vec3 al=mix(vec3(.082,.063,.045),vec3(.125,.100,.074),sat(M2.z*.9+gr+.3*path))*(.55+.5*g.g+.4*g.r);al=mix(al,mix(vec3(.10,.097,.09),vec3(.30,.285,.26),sn.b),st*sn.a*.9);G+=(sn.xy-.5)*2.4*st+(M3.xy-.5)*.35;
 float cv=smoothstep(-.10,.22,veg)*(1.-.6*st);vec3 gs=mix(mix(vec3(.060,.073,.030),vec3(.098,.102,.044),M2.w),vec3(.225,.186,.100),sat(tf.a*.8+(M.z-.55)*1.1+(M2.y-.5)*.5));al=mix(al,gs*(.16+2.5*tf.b),cv);G=mix(G,(tf.xy-.5)*1.7,cv);C*=mix(.9,.35+1.6*tf.b,cv);Ro=.95;return al;}

vec3 metal(){vec4 n=vn(W/.35+S),g=textureGrad(uGrunge,W/1.2,Wx/1.2,Wy/1.2);float r=smoothstep(.52,.72,n.x*.6+g.r*.5)*fk(.3,px);Ro=mix(.42,.85,r);return mix(vec3(.030,.031,.034),vec3(.115,.055,.028)*(.6+.8*g.r),r*.7);}
// the iron grille over the roots of a street tree. Its slots run in squares round the hole that the trunk stands in
vec3 grille(){vec2 q=vU-.5*vSz,a=abs(q);float o=max(a.x,a.y),l=a.x>a.y?q.y:q.x,h=length(q)-.30,e=.5*px+.001;
 float s=line(abs(fract(o/.07)-.5)*.07,.015,px)*(1.-line(abs(fract(l/.24)-.5)*.24,.016,px))*(1.-line(abs(a.x-a.y)*.71,.022,px))*smoothstep(-e,e,h-.045)*smoothstep(-e,e,.835-o);h=1.-smoothstep(-e,e,h);
 vec3 g=earth(W),i=metal()*1.1+.020;G*=h;C=mix(mix(1.,.4,s),C,h);Ro=mix(Ro,.95,max(s,h));return mix(mix(i,g*.3,s),g,h);}

vec3 gravel(vec2 q){
 vec4 M2=damp(q,3.),M=vn(mat2(.91,-.42,.42,.91)*q/4.3+(M2.xy-.5)*.28+23.),M0=vn(q/19.),g=vec4(.5,.5,.056,.81),sn=vec4(.5,.5,.5,1);Sto s=sto(M0,M,M2,2.);if(px<.4){float k=smoothstep(.2,.4,px);g=mix(two(uGrunge,3.,s),g,k);sn=mix(two(uStone,1.9,s),vec4(.5,.5,.5,.88),k);}
 vec3 al=mix(vec3(.15,.146,.138),vec3(.45,.437,.41),sn.b*sn.b*1.15)*(.72+.5*M.x);al=mix(al,al*vec3(1.05,.86,.70),M2.y*.5);G+=(sn.xy-.5)*2.9*fk(.13,px);C*=mix(1.,.45+.55*sn.a,fk(.13,px));
 float mo=smoothstep(.06,.66,(M0.x-.5)*1.3+(M.w-.5)*.8+(M2.z-.5)*.8+(g.r-.5)*1.1+(sn.a-.5)*.25);al=mix(al,mix(vec3(.050,.060,.026),vec3(.125,.125,.060),g.r),mo*.66);G*=1.-.6*mo;al*=1.-.34*smoothstep(-.1,.7,(M0.z-.5)*1.2+(M.z-.5)*.8+(M2.w-.5)*.5+(g.r-.5)*.9);Ro=.94;return al;}

vec3 bark(){vec4 g=textureGrad(uGrunge,vec2(W.x*1.6,W.y*.5)+S*.13,Wx*1.6,Wy*.5),n=vn(vec2(W.x/.05,W.y/.35)+S);float f=smoothstep(.25,.7,g.g*.6+n.x*.5);G.x+=(n.y-.5)*1.4;C*=.55+.45*f;Ro=.95;return mix(vec3(.028,.022,.018),mix(vec3(.105,.088,.070),vec3(.11,.12,.075),n.z*g.r*1.3),f);}
`;

// ---------------------------------------------------------------- rooms behind the glass: a box traced per pixel, furnished, lit by one lamp that casts shadows
const ROOMS = `
struct Room{vec3 o,d,sz;float s,h1,h2,h3,kind;int type;};
void bx(vec3 o,vec3 i,vec3 a,vec3 b,int id,inout float t,inout vec3 n,inout int h){vec3 p=(a-o)*i,q=(b-o)*i,l=min(p,q),u=max(p,q);float e=max(l.x,max(l.y,l.z)),x=min(u.x,min(u.y,u.z));if(e<x&&e>.02&&e<t){t=e;h=id;n=e==l.x?vec3(-sign(i.x),0,0):e==l.y?vec3(0,-sign(i.y),0):vec3(0,0,-sign(i.z));}}
void furnish(Room r,vec3 o,vec3 d,inout float t,inout vec3 n,inout int h){
 vec3 i=1./(d+vec3(1e-5));float W=r.sz.x,H=r.sz.y,Z=r.sz.z;float m=r.h3>.5?1.:0.;
 #define BX(ax,ay,az,bx_,by_,bz_,id) bx(o,i,vec3(m>.5?W-(bx_):(ax),ay,az),vec3(m>.5?W-(ax):(bx_),by_,bz_),id,t,n,h)
 if(r.type==0){ // living room
  float x=.35+r.h1*.5;BX(x,0.,Z*.55,x+2.,.42,Z*.55+.85,3);BX(x,.42,Z*.55+.62,x+2.,.88,Z*.55+.85,3);BX(x,.42,Z*.55,x+.2,.62,Z*.55+.85,3);
  BX(x+.5,.34,1.1,x+1.5,.40,1.7,1);BX(x+.55,0.,1.15,x+.62,.34,1.22,2);BX(x+1.38,0.,1.58,x+1.45,.34,1.65,2);
  BX(W-1.15,0.,Z-.36,W-.12,2.05,Z,5);BX(W-.62,0.,.35,W-.3,.5,.67,7);
 }else if(r.type==1){ // kitchen
  BX(0.,0.,Z-.62,W*.72,.9,Z,4);BX(0.,.9,Z-.65,W*.72,.94,Z,1);BX(.2,1.5,Z-.36,W*.62,2.15,Z,4);BX(W*.74,0.,Z-.66,W*.74+.62,1.85,Z,8);
  BX(W*.3,.7,1.2,W*.3+1.3,.75,2.,1);BX(W*.3+.6,0.,1.55,W*.3+.7,.7,1.65,2);BX(W*.3-.45,0.,1.4,W*.3-.08,.45,1.8,2);BX(W*.3-.45,.45,1.4,W*.3-.4,.92,1.8,2);
 }else if(r.type==2){ // office
  for(int k=0;k<2;k++){float z=.8+float(k)*2.1,x=.3+r.h1*.6*float(k);BX(x,.7,z,x+1.5,.74,z+.7,4);BX(x+.03,0.,z+.05,x+.08,.7,z+.65,2);BX(x+1.42,0.,z+.05,x+1.47,.7,z+.65,2);BX(x+.45,.86,z+.3,x+1.05,1.22,z+.34,6);BX(x+.7,.74,z+.32,x+.8,.9,z+.36,2);BX(x+.5,.46,z+.95,x+1.,1.05,z+1.02,2);}
  BX(W-.95,0.,Z-.5,W-.05,1.35,Z,8);BX(W-.9,1.35,Z-.45,W-.4,1.62,Z-.1,1);
 }else if(r.type==4){ // shop: goods to the ceiling, a counter, something on show in the window
  BX(0.,0.,Z-.38,W,2.35,Z,5);BX(W*.52,0.,Z-2.,W*.52+1.9,.98,Z-1.4,1);BX(.0,0.,1.6,.38,2.1,Z-.6,5);
  for(int k=0;k<3;k++){float f=float(k),x=.35+f*(W-1.1)/2.6;BX(x,0.,.35,x+.62,.30+.22*h11(r.s*31.+f),.95,9);BX(x+.12,.30+.22*h11(r.s*31.+f),.50,x+.46,.62+.55*h11(r.s*17.+f),.80,10);}
 }else if(r.type==5){ // cafe: tables, chairs, a bar with bottles behind it
  BX(W*.18,0.,Z-1.15,W*.92,1.05,Z-.65,4);BX(W*.18,1.05,Z-1.2,W*.94,1.10,Z-.60,1);BX(W*.24,1.45,Z-.30,W*.86,2.25,Z,5);
  for(int k=0;k<3;k++){float f=float(k),x=.35+f*(W-1.2)/2.4,z=.55+mod(f,2.)*1.0;BX(x,.70,z,x+.72,.74,z+.72,1);BX(x+.33,0.,z+.33,x+.39,.70,z+.39,2);BX(x-.42,.42,z+.18,x-.05,.46,z+.54,3);BX(x-.42,.46,z+.18,x-.38,.86,z+.54,3);BX(x+.78,.42,z+.18,x+1.12,.46,z+.54,3);BX(x+1.08,.46,z+.18,x+1.12,.86,z+.54,3);}
 }else{ // concrete hall: a partition with a passage, stair beyond
  float g=W*(.3+.3*r.h1);BX(0.,0.,1.7+r.h2,g,H,1.9+r.h2,7);BX(g+1.05,0.,1.7+r.h2,W+.1,H,1.9+r.h2,7);BX(g-.02,2.1,1.7+r.h2,g+1.1,H,1.9+r.h2,7);
  for(int k=0;k<4;k++){float f=float(k);BX(g-.4+f*.32,0.,Z-1.2,g-.08+f*.32,.18+f*.2,Z-.1,7);}
  BX(.2,.38,.7,1.7,.46,1.1,1);BX(.3,0.,.75,.4,.38,1.05,7);BX(1.5,0.,.75,1.6,.38,1.05,7);
 }}
// R cloud, G vertical dashes, B and A two broad mottles
vec4 mottle(vec2 u,float l){vec4 g=textureLod(uGrunge,u/3.,l),n=vn(u/.6);return vec4(g.r,g.g,g.r*.55+n.x*.45,g.r*.35+vn(u/1.3+9.).y*.65);}
vec3 roomTex(Room r,vec3 q,vec3 n,int h,float px,out float em){em=0.;vec2 u=abs(n.y)>.5?q.xz:abs(n.x)>.5?q.zy:q.xy;float lv=clamp(log2(px/.003+1e-3),0.,8.);vec4 g=mottle(u+r.s*13.,lv);float c=textureLod(uCast,(u+r.s*7.)/3.,lv).b;
 vec3 pl=mix(mix(vec3(.74,.62,.44),vec3(.6,.36,.2),step(.6,r.h1)),mix(vec3(.42,.52,.48),vec3(.66,.63,.58),r.h3),step(.55,r.h2));if(r.type==3||r.kind>.5&&r.kind<1.5)pl=vec3(.5,.45,.4)*(.45+1.1*c);
 if(h==0){ // the shell
  if(n.y<-.5){vec3 k=pl*.9;if(r.kind>.5&&r.kind<1.5)k=vec3(.95,.5,.42)*mix(.12,1.5,smoothstep(.3,.72,g.a*.6+plank(u.yx,r.s)*.4))*(.7+.6*g.g);
    if(r.type==2){vec2 l=abs(fract(vec2(q.x/1.5,q.z/2.4))-.5)*vec2(1.5,2.4);em=step(l.x,.13)*step(l.y,.62);float gr=min(abs(fract(q.x/.6)-.5),abs(fract(q.z/.6)-.5));k*=.75+.25*smoothstep(.0,.03+px,.5-abs(.5-gr));}return k*(.7+.5*g.r);}
  if(n.y>.5)return r.type==2?vec3(.13,.15,.17)*(.7+.6*g.b):r.type==3?vec3(.3)*(.4+c):mix(vec3(.30,.17,.085),vec3(.22,.12,.06),step(.5,fract(q.x*3.7+floor(q.z*.8)*.37)))*(.45+1.1*plank(u.yx*1.3,r.s));
  vec3 k=pl*(.72+.5*g.r)*(1.-.25*smoothstep(.55,.8,g.a));if(abs(n.z)>.5&&r.type<2){
   vec2 p=q.xy-vec2(r.sz.x*(.3+.35*r.h1),1.62);vec2 b=vec2(.3+.25*r.h2,.24+.2*r.h3);if(r.type==0&&all(lessThan(abs(p),b))){k=all(lessThan(abs(p),b-.035))?mix(vec3(.75,.68,.55),mix(vec3(.6,.1,.04),vec3(.1,.16,.22),step(.5,r.h3)),smoothstep(.02,.03,abs(length(p*vec2(1.,1.3)-.03)-.12)-.05*g.a))*(.7+.6*g.r):vec3(.05);}
   if(r.type==1&&q.y>.94&&q.y<1.5){vec2 t=abs(fract(q.xy/.15)-.5);k=mix(vec3(.7,.72,.68),vec3(.5,.55,.5),step(.6,h21(floor(q.xy/.15))))*(.7+.3*step(max(t.x,t.y),.46));}}
  return k;}
 if(h==1)return vec3(.36,.2,.1)*(.35+1.3*plank(u,r.s));if(h==2)return vec3(.045,.04,.038);
 if(h==3)return mix(vec3(.45,.12,.06),mix(vec3(.16,.24,.2),vec3(.42,.34,.2),step(.6,r.h1)),step(.4,r.h2))*(.7+.6*g.b);
 if(h==4)return mix(vec3(.72,.68,.6),vec3(.5,.28,.14)*(.4+1.2*plank(u.yx,r.s)),step(.55,r.h2))*(.4+.6*smoothstep(.0,.02+px,abs(fract(u.x/.6)-.5)*.6))*(.8+.3*g.r);
 if(h==5){ // shelves: books at home; in the shops also bottles, pots or folded cloth
  float sh=fract(q.y/.36),row=floor(q.y/.36),y=(sh-.08)*.36,ax=abs(n.x)>.5?q.z:q.x;if(sh<.08)return vec3(.2,.11,.06);int v=r.type==5?1:r.type==4?int(mod(S,4.)):0;
  if(v==0){float b=floor(ax/.045),hb=h21(vec2(b,row+r.s*91.));if(sh>.55+.35*hb||hb>.93)return vec3(.035,.022,.015);return mix(vec3(.5,.1,.05),mix(vec3(.12,.2,.25),vec3(.62,.52,.34),step(.5,fract(hb*7.))),step(.35,fract(hb*13.)))*(.6+.5*hb);}
  float w=v==1?.088:v==2?.27:.36,b=floor(ax/w),x=(fract(ax/w)-.5)*w,hb=h21(vec2(b*1.7,row*3.1+r.s*91.)),hc=fract(hb*17.),k=fk(w,px);vec3 bg=vec3(.115,.085,.060),c=bg;
  if(v==1){float rr=y<.15?.031:mix(.031,.0095,smoothstep(.15,.195,y));if(hb<.93&&abs(x)<rr&&y<.25+.04*hc){c=hc<.35?vec3(.045,.13,.045):hc<.6?vec3(.33,.13,.02):hc<.8?vec3(.035,.022,.018):vec3(.40,.46,.42);if(y>.045&&y<.115)c=mix(vec3(.62,.56,.42),vec3(.50,.10,.05),step(.7,fract(hb*41.)));c*=.55+.6*sqrt(max(0.,1.-x*x/(rr*rr)))+.5*step(abs(x+.012),.004);}return mix(vec3(.17,.14,.075),c,k);}
  if(v==2){float hh=.10+.17*hc,u=y/hh,rr=(.045+.055*fract(hb*41.))*(u<1.?.50+.62*sin(PI*pow(u,mix(.6,1.3,fract(hb*29.)))*.88):0.);if(hb<.9&&u<1.&&abs(x)<rr){float t=fract(hb*7.);c=t<.3?vec3(.66,.62,.54):t<.48?vec3(.045,.25,.26):t<.64?vec3(.56,.32,.06):t<.8?vec3(.44,.15,.06):vec3(.045);c*=.45+.7*sqrt(max(0.,1.-x*x/(rr*rr)));if(fract(hb*61.)>.6)c*=mix(1.,.55,step(.5,fract(u*4.)));}else c=vec3(.42,.38,.31)*.62;return mix(vec3(.33,.27,.20),c,k);}
  float hh=.07+.22*hc,ly=floor(y/.047),t=h21(vec2(b*3.+ly,row+r.s*47.));if(abs(x)<.145&&y<hh){c=t<.2?vec3(.60,.15,.05):t<.4?vec3(.05,.20,.24):t<.6?vec3(.62,.57,.46):t<.8?vec3(.56,.36,.08):vec3(.13,.16,.10);c*=.6+.4*smoothstep(0.,.4,fract(y/.047));}return mix(vec3(.24,.18,.13),c,k);}
 if(h==6){em=step(.35,h11(r.s*991.+floor(q.z)))*(.3+.7*step(.35,fract(q.y*14.+q.x)));return vec3(.03);}
 if(h==8)return vec3(.42,.43,.41)*(.75+.25*smoothstep(.0,.02+px,abs(fract(q.y/.45)-.5)*.45));if(h==9)return vec3(.66,.63,.56);
 if(h==10){float c=h11(floor(q.x*1.7)+r.s*51.);return c<.25?vec3(.62,.16,.05):c<.5?vec3(.05,.26,.28):c<.75?vec3(.72,.48,.08):vec3(.66,.60,.50);}
 return vec3(.46,.43,.39)*(.35+1.25*c);}
vec3 kindCol(float k,float h){return k<.5?mix(vec3(1.,.265,.045),vec3(1.,.42,.125),h):k<1.5?vec3(1.,.105,.024):k<2.5?mix(vec3(1.,.42,.135),vec3(1.,.80,.60),step(.90,h)):mix(vec3(1.,.44,.14),vec3(1.,.58,.26),h);}
// is anybody in? S and the kind fix the answer, so the wall round a window can ask too
float lit(float seed,float id,float kind){bool red=kind>.5&&kind<1.5,off=kind>1.5&&kind<2.5;if(kind>3.5)return uShop;float s=h21(vec2(id*7.13+seed*311.+3.)),h=h21(vec2(id*3.1+seed*97.+9.));if(red)s=fract(s*1.7);return step(h11(s*57.3+h),uLit*(red?1.25:off?1.1:1.)+(red?.5:0.))*step(kind,2.5);}
// returns true when the pixel is frame rather than glass
bool window_(vec2 uv,vec2 sz,out vec3 al,out vec3 em,out vec3 Nn){
 Nn=N;float seed=S/256.,kind=floor(vE.x*5./42.+.001);bool red=kind>.5&&kind<1.5,off=kind>1.5&&kind<2.5,shop=kind>3.5;
 float n=max(1.,floor(sz.x/(shop?2.3:1.45)+.5)),pw=sz.x/n;if(!shop&&n>1.5&&n<2.5&&h11(seed*23.)<.45){pw=sz.x*(h11(seed*29.)<.5?.36:.64);n=2.;}
 float mu=n<1.5?9.:n<2.5?abs(uv.x-pw):abs(uv.x-floor(uv.x/pw+.5)*pw);if(n>2.5&&(uv.x<pw*.5||uv.x>sz.x-pw*.5))mu=9.;float pane=n<2.5?step(pw,uv.x):floor(uv.x/pw);
 float trY=shop?sz.y*.80:red||h11(seed*13.7)<.5?sz.y*.72:99.;bool tall=sz.y>4.5;if(tall)trY=99.;
 float dm=min(min(uv.x,sz.x-uv.x),min(uv.y,sz.y-uv.y))-.035;dm=min(dm,min(mu-.012,abs(uv.y-trY)+.008));if(tall)dm=min(dm,abs(mod(uv.y+1.6,3.2)-1.6)-.06);
 float fr=(1.-smoothstep(.036,.036+px,dm))*min(1.,.07/px+.1);
 vec3 V=normalize(vRel);vec3 d=vec3(dot(V,T),dot(V,B),max(.02,-dot(V,N)));
 float rw=sz.x/max(1.,floor(sz.x/(shop?7.:4.4)+.5));vec2 id=vec2(floor(uv.x/rw),tall?floor(uv.y/3.2):0.);
 float rid=id.x+id.y*5.;Room r;r.s=h21(vec2(rid*7.13+seed*311.+3.));r.h1=h21(vec2(rid*3.1+seed*97.+9.));r.h2=h21(id+seed*517.);r.h3=h21(id*5.7+seed*211.+1.);r.kind=kind;
 // the room is bigger than its window: sill at .85, ceiling just over the head
 float ex=sz.x<5.?.7:0.,sill=tall||sz.y>2.7?.12:.85,hd=.22;r.sz=vec3(rw+ex*2.,tall?3.15:sz.y+sill+hd,3.6+r.h2*1.8);r.o=vec3(uv.x-id.x*rw+ex,uv.y-id.y*3.2+sill,0.);r.d=d;
 r.type=shop?(kind>4.5?5:4):red?(r.h1<.75?3:0):off?2:r.s<.5?0:r.s<.76?1:3;if(red)r.s=fract(r.s*1.7);if(shop){r.sz.z=4.2+r.h2*1.4;r.o.y=uv.y+.12;r.sz.y=sz.y+.45;}
 vec3 i=1./(d+vec3(1e-5)),fa=(vec3(i.x>0.?r.sz.x:0.,i.y>0.?r.sz.y:0.,r.sz.z)-r.o)*i;float t=min(fa.x,min(fa.y,fa.z));vec3 rn=t==fa.x?vec3(-sign(d.x),0,0):t==fa.y?vec3(0,-sign(d.y),0):vec3(0,0,-1);int hid=0;
 bool fine=px<.11;if(fine)furnish(r,r.o,d,t,rn,hid);
 vec3 q=r.o+d*t;float fx;vec3 rc=roomTex(r,q,rn,hid,px,fx);
 // pendant lamp, its cord, and its light
 vec3 lp=vec3(r.sz.x*(.36+.3*r.h3),r.sz.y-(off?.12:red?.5:.62+.3*r.h1),r.type==3?1.1:r.sz.z*.46);vec3 lc=kindCol(kind,h11(r.s*91.));
 float on=lit(seed,rid,kind);
 vec3 lv=lp-q;float l2=dot(lv,lv),ll=sqrt(l2);lv/=ll;float sh=1.;if(px<.045){float st=ll-.1;vec3 sn;int sh_=0;furnish(r,q+rn*.02,lv,st,sn,sh_);if(sh_!=0&&st<ll-.12)sh=.12;}
 vec3 e2=min(q,r.sz-q);e2+=abs(rn)*9.;float co=sat(min(e2.x,min(e2.y,e2.z+.3))/.55);co=.5+.5*sqrt(co);
 float li=(off?.62+.5/(1.+l2*.2):.16+2.5*(.25+.75*sat(dot(rn,lv)))*sh/(.5+l2));if(red)li=.10+(rn.y<-.5?2.6/(.7+l2*.5):.55*sh/(.6+l2));if(rn.y<-.5&&!red&&!off)li=.3+.7/(.4+l2);if(shop)li=.40+1.75*(.35+.65*sat(dot(rn,lv)))*sh/(.7+l2);
 em=lc*rc*li*co*on;if(fx>0.)em+=(hid==6?vec3(.35,.7,1.)*.8*step(.3,on+step(.93,r.s)):lc*5.*on)*fx;
 if(!off&&!red&&fine&&r.type<3){vec3 oc=r.o-lp;float b=dot(oc,d),c=dot(oc,oc)-.026,h=b*b-c;if(h>0.&&-b-sqrt(h)<t){em=lc*on*(3.4+2.*h/.026);rc=vec3(.6);}
  else{float tz=(lp.z-r.o.z)*i.z;vec3 k=r.o+d*tz;if(tz<t&&abs(k.x-lp.x)<.008+px*.4&&k.y>lp.y){em*=.45;}}}
 al=rc*(exp(-q.z*.5)*.75+.03)*co;
 // silhouettes near the glass: a plant on the sill, now and then somebody standing
 if(fine){float tz=.32*i.z;vec3 k=r.o+d*tz;vec2 c=vec2(r.sz.x*(.25+.5*r.h1),sill);
  if(r.h3>.45&&!off&&!shop&&tz<t){vec2 p=k.xy-c;float a=atan(p.x,p.y-.16),R=length(p-vec2(0,.16));float lf=.2+.24*abs(sin(a*3.5+r.s*9.))*(.6+.6*h11(floor(a*2.3)+r.s*77.));float w=1.-smoothstep(-px*.6,px*.6,min(max(R-lf,-p.y+.08),max(abs(p.x)-.1-.05*p.y,abs(p.y-.08)-.09)));al=mix(al,vec3(.02,.035,.015),w);em*=1.-.93*w;}
  if(r.h2>(shop?.35:.72)){tz=(shop?1.9:1.)*i.z;k=r.o+d*tz;if(tz<t){float sw=sin(uTime*.35+r.s*60.)*.05;vec2 p=k.xy-vec2(r.sz.x*(.3+.45*r.h3)+sw,0.);float f=length((p-vec2(sw*.3,1.62))*vec2(1.15,.9))-.115;f=min(f,max(abs(p.x)-mix(.13,.235,smoothstep(.75,1.38,p.y))*(1.-smoothstep(1.36,1.56,p.y)*.75),max(p.y-1.54,-p.y)));float w=1.-smoothstep(-px*.5,px*.5,f);al=mix(al,vec3(.03),w);em*=1.-.9*w;}}}
 // sheers, curtains, blinds
 float cv=0.;vec3 cc=mix(vec3(.72,.66,.55),vec3(.5,.17,.08),step(.72,r.h3));float x=r.o.x+d.x*i.z*.12,y=uv.y-id.y*3.2+d.y*i.z*.08,cg=vn(vec2(x/.09+r.s*500.,y/4.)).x;
 if(shop){}else if(!off&&!red&&r.h1>.2){float W=r.sz.x,w=ex+(W-2.*ex)*(.08+.26*r.h2)*(1.+.12*sin(y*2.+r.s*9.));if(r.h1>.9)w=W;float dd=r.h3>.75?x:min(x,W-x);float fd=.5+.5*sin(x*31.+sin(x*7.+r.s*9.)*2.+y*.3);float sheer=r.h1>.55?.62:.93;cv=(1.-smoothstep(w-.03-px,w+.03+px,dd))*sheer;cc*=(.38+.62*fd)*(.55+.9*cg);}
 else if(off&&r.h1>.3){float bt=tall?1.:sz.y*(.3+.65*r.h2);float k=sat(1.-px*11.);cv=smoothstep(bt-px,bt+px,y)*mix(.62,smoothstep(.22,.34,abs(fract(y*17.)-.5)*1.2+.08),k);cc=vec3(.62,.58,.5);}
 vec3 cl=lc*on*(.42+.35*exp(-abs(y-1.4)*.8));al=mix(al,cc*.7,cv);em=mix(em,cc*cl,cv);
 // misted lower panes under the burnt red ceilings of the first reference
 if(red&&!tall){float ms=(1.-smoothstep(trY-.03,trY,uv.y))*(.16+.42*h11(pane*3.+seed*71.));vec4 m1=mottle(uv+seed*17.,0.);al=mix(al,vec3(.40,.36,.37)*(.55+.7*m1.r),ms);em=mix(em,vec3(.55,.06,.028)*(.04+.17*on)*(.05+1.5*smoothstep(.25,.85,m1.a*.6+m1.r*.4))*(.6+.5*uv.y/sz.y),ms);}
 em*=.7+.6*h11(r.s*37.);em=em/(1.+lum(em)*.85)*uWinI*(red?mix(1.5,1.0,uLamp):shop?1.45:1.35)*((fl&64)!=0?.66:1.);
 al*=1.-fr;em*=1.-fr;al+=vec3(.022,.021,.02)*fr;Ro=.45;if(fr>.5)return true;
 // the pane itself: out of true, dirty at the bottom and under the drips
 vec2 w=(wn(vec2(pane*3.+S,S*2.+id.y)).xy-.5)*.022+(vn(uv/.9+S).xy-.5)*.020;Nn=normalize(N+T*w.x+B*w.y);vec4 dg=textureGrad(uGrunge,W/3.,Wx/3.,Wy/3.);float gm=smoothstep(.35,.95,dg.r*.7+dg.g*.45)*.35+exp(-uv.y*5.)*(.3+.5*dg.r)+.35*smoothstep(.55,.8,vn(vec2(W.x/.07,W.y/3.)).x)*exp(-(sz.y-uv.y)*1.2);al+=vec3(.050,.046,.040)*gm;Ro=.04+.05*gm;return false;}
`;

// ---------------------------------------------------------------- indoors and on the shop fronts
const HALL = `
// a row of downlights every four metres: vE holds how far to the side and below of them we are
float scallop(){if(vE.x+vE.y<.03)return 0.;vec3 l=vec3(vE.x,max(vE.y,.02),(fract(vPos.z/4.)-.5)*4.);float d=dot(l,l),r=sqrt(d),ct=l.y/r;return smoothstep(.50,.93,ct)*(abs(N.y)>.6?(N.y>0.?ct:0.):.25+.75*l.x/r)*2.1/(d+.25);}
// flagstones: squared slabs in many sizes. A coarse grid whose cells are halved, or not, one way or the other
vec3 flags(vec2 q){vec2 c=vec2(2.4,1.8),r=q;r.x+=step(1.,mod(floor(q.y/c.y),2.))*.8;vec2 i=floor(r/c),f=r-i*c,s=c;vec4 h=wn(i+401.);
 for(int k=0;k<3;k++){float cut=k==0?h.x:k==1?h.y:h.z;bool x=s.x>s.y*1.05;if(k>0&&cut>.72)break;float t=.36+.28*fract(cut*7.3);if(x){float m=s.x*t;if(f.x<m)s.x=m;else{f.x-=m;s.x-=m;h=h.yzwx+.137;}}else{float m=s.y*t;if(f.y<m)s.y=m;else{f.y-=m;s.y-=m;h=h.wxyz+.271;}}h=fract(h);}
 vec2 e=min(f,s-f);float j=(1.-smoothstep(.005,.008+px*.7,min(e.x,e.y)))*min(1.,.016/px);vec4 g=vf(q/.55+h.zw*9.,.55,px),n=vf(q.yx/.12,.12,px),w=vn(q/3.1+7.);
 vec3 a=mix(vec3(.330,.335,.330),vec3(.520,.505,.470),fract(h.z*3.7))*(.86+.28*g.x)*(.92+.16*n.x)*(.86+.28*w.x);a*=1.-.62*j;G+=(h.xy-.5)*.016+(n.xy-.5)*.02;C*=1.-.3*j;Ro=mix(.24,.75,j)+.12*g.y;return a;}
vec3 carpet(vec2 q){vec4 a=vn(q/2.3),b=vf(q/.05,.05,px),c=vf(q/vec2(.012,.03),.012,px);Ro=.95;C*=.9+.1*b.x;return vec3(.440,.052,.030)*(.86+.26*a.x)*(.80+.26*b.x+.14*c.y);}
vec3 fittings(int m,vec2 uv,vec2 sz,inout vec3 em,inout float ft){
 vec3 al=vec3(.5);
 if(m==31)return carpet(uv);
 if(m==32){ // the hall floor: a pale strip with dark tiled squares, carpet each side of it, flags beyond
  float x=abs(uv.x);if(x>5.45)return flags(uv);if(x>1.55&&x<5.35)return carpet(uv);
  vec2 q=uv/1.2;q.x+=.5;vec2 i=floor(q),e=(.5-abs(q-i-.5))*1.2;vec4 h=wn(i+57.),n=vf(uv/.3,.3,px),k=vn(uv/2.1);float mz=abs(mod(uv.y,16.)-8.),md=max(x,mz);Ro=.20+.12*n.y;
  if(md<1.32){vec2 t=abs(fract(uv/.12)-.5)*.12;float g=1.-smoothstep(.004,.006+px,.06-max(t.x,t.y));vec4 c=wn(floor(uv/.12)+13.);Ro=.24;return mix(vec3(.050,.056,.062),vec3(.105,.090,.070),step(.80,c.x))*(.7+.6*c.y)*(1.-.5*g*fk(.12,px));}
  al=vec3(.565,.535,.475)*(.90+.20*h.x)*(.90+.2*k.x)*(.95+.1*n.x);al*=1.-.55*line(min(e.x,e.y),.004,px);if(x>5.2)al=vec3(.16,.15,.14);return al;}
 if(m==33){float b=min(min(uv.x,1.-uv.x)*sz.x,min(uv.y,1.-uv.y)*sz.y);al=poster(uv,S,px/min(sz.x,sz.y));if(b<.035)al=vec3(.022);Ro=.35;return al;}
 if(m==34){ // lettering: S picks the word. Bright letters on a dark board, or dark ones on a lit board
  float w=mod(S,32.),c=floor(S/32.);vec2 q=vec2(mod(w,2.)+uv.x,(floor(w*.5)+1.-uv.y)/8.)*.5;float k=textureGrad(uWords,q,UX*vec2(.5,-1./16.),UY*vec2(.5,-1./16.)).r;
  vec3 bg=c<2.?vec3(.030,.032,.036):c<4.?ink(c*.143+.02):c<6.?vec3(.56,.53,.46):vec3(.24,.115,.045),f=c<4.?vec3(.80,.74,.60):c<6.?ink(fract(S*.137))*.22:vec3(.86,.74,.50);al=mix(bg,f,k);em=mix(vec3(1.,.62,.30),vec3(1.,.80,.56),step(3.,c))*(c<4.||c>=6.?k*1.9:(1.-k)*.42)*(.25+uLamp)*uWinI*max(uShop,.35);Ro=.5;return al;}
 if(m==36){vec2 e=min(uv,1.-uv);float r=smoothstep(.10,.16,min(e.x,e.y));al=vec3(.6);em=uLampIn*(1.2+9.*r);return al;}
 // painted panels, and from 200 up the coppery boards that line a few of the walls
 if(S<200.){vec4 g=textureGrad(uGrunge,W/3.,Wx/3.,Wy/3.);al=ink(fract(S*.0731))*(.86+.28*g.r);vec2 c=vec2(1.2,sz.y<0.?-sz.y:max(sz.y,.1)),q=vec2(mod(uv.x,c.x),uv.y);al*=1.-.55*line(min(q.x,c.x-q.x),.005,px);al*=1.-.12*smoothstep(.5,.8,g.g);Ro=.48;return al;}
 {vec2 c=vec2(1.35,2.7),i=floor(uv/c),q=uv-i*c;vec4 h=wn(i*vec2(3.,5.)+S),g=vn(vec2(uv.x/.02+h.x*70.,uv.y/1.1+h.y*9.)),k=vn(uv/1.7+S);al=mix(vec3(.420,.190,.085),vec3(.560,.310,.150),h.z)*(.74+.36*g.x)*(.86+.28*k.x);al*=1.-.7*line(min(min(q.x,c.x-q.x),min(q.y,c.y-q.y)),.008,px);Ro=.34;return al;}}
`;

export const G_FS = HEAD + VN + BASE + CONCRETE + GROUND + ROOMS + GRAPHIC + HALL + `
void main(){
 PX=dFdx(vPos);PY=dFdy(vPos);UX=dFdx(vU);UY=dFdy(vU);
 if(uFade<1.&&ign(gl_FragCoord.xy,mod(uFrame,8.))>=uFade)discard;
 N=normalize(vN.xyz);int m=int(vI.x+.5);S=vI.y;tone=vI.z;fl=int(vI.w+.5);G=vec2(0);C=1.;Ro=.85;
 if(abs(N.y)<.94){T=normalize(cross(vec3(0,1,0),N));B=cross(N,T);}else{T=vec3(1,0,0);B=vec3(0,0,1);}
 // walls run on (along, up). Parallel planes are shifted apart so neighbours never match
 vec2 uv=vU,sz=vSz;bool flat_=(fl&32)==0;
 vec2 wa=vec2(flat_?dot(vPos,T):uv.x+S*3.1,vPos.y),wx=vec2(dot(PX,T),PX.y),wy=vec2(dot(PY,T),PY.y);
 if(abs(N.y)<.7){W=wa+vec2(flat_?dot(vPos,N)*3.7:0.,0.);Wx=wx;Wy=wy;if(!flat_){Wx.x=UX.x;Wy.x=UY.x;}}else{W=vPos.xz;Wx=PX.xz;Wy=PY.xz;}
 F=vec2(length(vec2(Wx.x,Wy.x)),length(vec2(Wx.y,Wy.y)))+1e-4;px=max(F.x,F.y);
 vec3 al=vec3(.4),em=vec3(0),Nn=N;float ft=0.;bool plain=true;
 if(m<=4){al=concrete(m,uv,UX,UY,sz);}
 else if(m==15){al=concrete(1,uv*sz,UX*sz,UY*sz,vec2(-40.));float a=mod(S,89.)+10.,t=floor(a/10.+.05);float d=uv.x<.5?t:a-t*10.;vec2 q=vec2(fract(uv.x*2.)*.1+d*.1,1.-uv.y);float k=textureGrad(uDigits,q,UX*vec2(.2,-1.),UY*vec2(.2,-1.)).r;
  vec4 g=textureGrad(uGrunge,W/3.+.4,Wx/3.,Wy/3.);k*=smoothstep(.30,.46,g.r+.25*(g.g-.5))*(1.-.8*smoothstep(.3,.7,g.b));float c=mod(S,4.);al=mix(al,(c<2.?vec3(.55,.07,.03):c<3.?vec3(.72,.72,.68):vec3(.05))*(.65+.6*g.r),k*.88);}
 else if(m==5){plain=false;ft=window_(uv,sz,al,em,Nn)?0.:1.;}
 else if(m==6){al=metal();}
 else if(m==7){al=asphalt(uv);ft=4.;}
 else if(m==8){al=vec3(.030,.062,.054);Ro=.03;ft=2.;}
 else if(m==9){em=(S<90.?vec3(1.,.52,.18):S<166.?vec3(1.,.7,.42):vec3(.72,.88,1.))*26.*uLamp;al=vec3(.5);}
 else if(m==10){bool tr=abs(N.y)<.8,gr=(fl&2)!=0;al=tr?bark():gr?grille():earth(W);ft=tr||gr?0.:4.;}
 else if(m==11){al=gravel(W);}
 else if(m==12){}
 else if(m==13){ // back-lit slats, amber like the great windows of the fourth reference
  float v=uv.y/sz.y,n=max(3.,floor(sz.x/.46)),c=floor(uv.x/sz.x*n),fy=floor(uv.y/2.9);vec4 hc=wn(vec2(c*5.+S,S*3.)),hf=wn(vec2(floor(c/4.)*3.+S,fy*7.+S));
  float gp=(.5-abs(fract(uv.x/sz.x*n)-.5))*sz.x/n,sl=smoothstep(.02,.05+px,gp),lv=smoothstep(.04,.10+px,abs(fract(uv.y/2.9)-.5)*2.9);
  float a=(.62+.45*hc.x)*(.70+.45*hf.x)*(1.12-.38*v)*(.8+.4*vn(uv/vec2(2.3,3.1)+S).x);vec3 c0=mix(vec3(1.,.30,.055),vec3(1.,.60,.23),sat(a*1.15-.25+.3*(hf.y-.5)));
  em=c0*a*mix(.16,1.,sl)*mix(.25,1.,lv)*uGlow*1.05;al=mix(vec3(.09,.06,.045),c0*.25,sl);Ro=.5;}
 else if(m==14){ // far-field facade: windows are drawn, with the reveal shading faked
  al=farConcrete(uv);if(abs(N.y)<.5){float s=S/255.,ty=floor(h11(s*41.)*5.);vec2 c=ty<1.?vec2(3.6,3.5):ty<2.?vec2(2.5,3.6):ty<3.?vec2(8.,3.6):ty<4.?vec2(5.2,3.4):vec2(4.1,7.2);vec2 id=floor(uv/c),f=fract(uv/c);
   vec4 r=ty<1.?vec4(.22,.26,.78,.78):ty<2.?vec4(.3,.06,.72,.94):ty<3.?vec4(.02,.42,.98,.88):ty<4.?vec4(.12,.3,.9,.86):vec4(.2,.1,.8,.92);vec2 q=F/c;
   float w=smoothstep(r.x-q.x,r.x+q.x,f.x)*(1.-smoothstep(r.z-q.x,r.z+q.x,f.x))*smoothstep(r.y-q.y,r.y+q.y,f.y)*(1.-smoothstep(r.w-q.y,r.w+q.y,f.y));
   vec4 bk=wn(floor(id/vec2(5.,4.))*vec2(3.,7.)+S*5.);w*=step(.26,bk.x)*step(6.,uv.y);
   vec4 hh=wn(id+S*vec2(3.,7.));float on=step(hh.x,uLit*.75)*step(.12,uLit+.1);al=mix(al,vec3(.028,.03,.033)*(1.+f.y)*(.7+.7*hh.w),w);
   em=kindCol(hh.x*20.<.8?1.:step(.7,h11(s*9.))*2.,hh.y)*on*w*uWinI*.75*(.4+hh.z);Ro=mix(Ro,.3,w);}}
 else if(m==16){al=paving(uv);ft=4.;}
 else if(m==35){al=lawn(uv);ft=3.;}
 else if(m==17){float bk=smoothstep(.55,.9,sin(uTime*2.2+S*.16));em=vec3(1.,.03,.015)*(1.+44.*bk)*uLamp;al=vec3(.2,.01,.01);}
 else if(m==26){vec4 g=vn(vec2(W.x/.9+floor(W.y/.14)*7.+S,W.y/.012));al=vec3(.265,.140,.062)*(.68+.62*g.x);al*=1.-.6*line((.5-abs(fract(W.y/.14)-.5))*.14,.004,F.y);Ro=.5;}
 else if(m>=30)al=fittings(m,uv,sz,em,ft);
 if((fl&128)!=0&&m<5){float kd=floor(vJ.x*255./42.+.001),on=lit(S/256.,0.,kd);em+=al*kindCol(kd,h11(h21(vec2(S/256.*311.+3.))*91.))*on*vJ.y*uWinI*.62;}
 if((fl&64)!=0&&m!=5){float dn=scallop();em+=al*uLampIn*(vJ.y*vJ.y*1.55+dn);ft=5.+min(.97,vJ.x*vJ.x);}
 if(plain)Nn=normalize(N-T*G.x-B*G.y);
 o0=vec4(sqrt(sat(al)),sat(C*vN.w));o1=vec4(oct(Nn),Ro,ft);o2=vec4(em,sat(C));}`;
