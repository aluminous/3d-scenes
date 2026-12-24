// Shaders for the things in props.js: leaves, cars, furniture. Drawn by instancing into
// the same geometry buffer as the city, so they share its light, fog and reflections.
import { HEAD, VN, GRAPHIC } from './bake.js';

// Where a vertex of an instance stands, relative to the camera. Wheels turn and steer, bodies dip and lean
const PLACE = `
layout(location=0) in vec3 aP; layout(location=1) in vec4 aN; layout(location=2) in vec4 aU; layout(location=3) in vec4 aI; layout(location=4) in vec4 aJ; // aJ: part that moves, and its centre
layout(location=5) in vec4 iA; // place, yaw
layout(location=6) in vec4 iB; // size, seed, height factor, metres rolled
layout(location=7) in vec4 iC; // light indoors from the sky (-1 outdoors) and from lamps, share of pixels shown, pitch
layout(location=8) in vec4 iD; // moved since the last frame, metres rolled since
layout(location=9) in vec4 iE; // steering, dip of the nose, lean, lights: 1 brakes, 2 left, 4 right, 8 all windows lit
uniform float uTime,uWind;
void place(out vec3 p,out vec3 n){p=aP;n=aN.xyz;int b=int(aJ.x+.5);
 if(b==1||b==2){vec3 o=vec3(aJ.y*.01-1.28,aJ.z*.005,aJ.w*.05-6.4);p-=o;float a=iB.w/o.y,c=cos(a),s=sin(a);p.yz=vec2(p.y*c-p.z*s,p.z*c+p.y*s);n.yz=vec2(n.y*c-n.z*s,n.z*c+n.y*s);
  if(b==1){c=cos(iE.x);s=sin(iE.x);p.xz=vec2(p.x*c+p.z*s,p.z*c-p.x*s);n.xz=vec2(n.x*c+n.z*s,n.z*c-n.x*s);}p+=o;}
 else if(b==4){vec3 o=vec3(0.,aJ.z*.005,aJ.w*.05-6.4);p-=o;float a=iB.w*1.282283,c=cos(a),s=sin(a);p.yz=vec2(p.y*c-p.z*s,p.z*c+p.y*s);n.yz=vec2(n.y*c-n.z*s,n.z*c+n.y*s);p+=o;} // pedals: once round in 4.9 metres
 else if(b==5){float o=smoothstep(0.,1.,fract(iE.w)/.98)*.34;p.x+=min(o,.17)*2.;p.z+=aJ.z*.005>.4?o:-o;} // the doors of a bus: drawn in, then aside
 else if(iE.y!=0.||iE.z!=0.){p.y-=.35;p+=vec3(p.y*iE.z,-p.x*iE.z-p.z*iE.y,p.y*iE.y);n+=vec3(n.y*iE.z,-n.x*iE.z-n.z*iE.y,n.y*iE.y);p.y+=.35;}
 p*=vec3(1.,iB.z,1.)*iB.x;
 if(iC.w!=0.){float c=cos(iC.w),s=sin(iC.w);p.yz=vec2(p.y*c+p.z*s,p.z*c-p.y*s);n.yz=vec2(n.y*c+n.z*s,n.z*c-n.y*s);}
 float c=cos(iA.w),s=sin(iA.w);p=vec3(p.x*c+p.z*s,p.y,p.z*c-p.x*s);n=vec3(n.x*c+n.z*s,n.y,n.z*c-n.x*s);
 float k=aI.z/255.;if(k>0.&&iC.x<0.){float g=iB.y*40.;p.xz+=(vec2(.8,.45)*(.35+.65*sin(uTime*.7+g))+vec2(sin(uTime*2.1+p.y*.7+g+p.x),cos(uTime*1.7+p.y*.6+g+p.z))*.45)*k*uWind*min(.30,.045*iB.x*(1.+length(aP)*.6));}
 p+=iA.xyz;}
`;
export const P_VS = `#version 300 es
#define PI 3.14159265
${PLACE}
uniform mat4 uVP,uVPn,uPrevVP; uniform vec3 uCamD,uCam;
out vec3 vRel,vObj,vPos,vCur,vOld; out vec4 vN; out vec2 vU; flat out vec4 vI,vS; flat out vec2 vSz; flat out vec3 vL; flat out float vE;
void main(){vec3 p,n;place(p,n);vRel=p;vObj=aP;vPos=p+uCam;vN=vec4(n,aN.w);vU=aU.xy;vSz=aU.zw;vI=vec4(aI.x,aI.y,iB.y,iB.z);vS=vec4(iC.xy,iC.z,length(iA.xyz));vL=iA.xyz+uCam;vE=iE.w;
 vCur=(uVPn*vec4(p,1)).xyw;vOld=(uPrevVP*vec4(p+uCamD-iD.xyz,1)).xyw;gl_Position=uVP*vec4(p,1);}`;
export const PD_VS = `#version 300 es
#define PI 3.14159265
${PLACE}
uniform mat4 uVP; out vec2 vU; flat out vec2 vLay;
void main(){vec3 p,n;place(p,n);vU=aU.xy;vLay=vec2(aI.x>11.5&&aI.x<12.5?(aU.z<0.?aU.z:mod(aU.z,16.)):-2.,aI.y);gl_Position=uVP*vec4(p,1);}`;
export const PD_FS = HEAD + `in vec2 vU; flat in vec2 vLay; uniform sampler2DArray uLeaf;
void main(){vec2 u=vU;if((vLay.x<2.5||vLay.x>3.5&&vLay.x<4.5)&&mod(vLay.y,2.)>.5)u.x=1.-u.x;float a=texture(uLeaf,vec3(u,max(vLay.x,0.))).a;if(vLay.x>-.5&&a<.45)discard;}`;


export const P_FS = HEAD + VN + GRAPHIC + `
#define TAU 6.2831853
in vec3 vRel,vObj,vPos,vCur,vOld; in vec4 vN; in vec2 vU; flat in vec4 vI,vS; flat in vec2 vSz; flat in vec3 vL; flat in float vE;
layout(location=0) out vec4 o0; layout(location=1) out vec4 o1; layout(location=2) out vec4 o2; layout(location=3) out vec2 o3;
uniform sampler2DArray uLeaf; uniform sampler2D uGrunge,uWords,uGlyph; uniform float uFrame,uLit,uLamp,uTime,uWinI; uniform vec3 uLampIn;
float edge(float d,float w,float p){return (1.-smoothstep(w-p*.5,w+p,abs(d)))*min(1.,w*2.4/p);}
vec3 paint(float h){int k=int(fract(h*7.31)*13.);return k==0?vec3(.60,.575,.50):k==1?vec3(.58,.27,.030):k==2?vec3(.50,.060,.022):k==3?vec3(.022,.165,.175):k==4?vec3(.115,.150,.040):k==5?vec3(.150,.290,.420):k==6?vec3(.40,.41,.42):k==7?vec3(.018,.048,.150):k==8?vec3(.170,.016,.022):k==9?vec3(.58,.48,.29):k==10?vec3(.022,.023,.026):k==11?vec3(.66,.66,.63):vec3(.60,.42,.055);}
// lettering: a word off the shop signs, and single characters. q runs from 0 to 1, upwards
float word(vec2 q,float id,vec2 x,vec2 y){if(any(lessThan(q,vec2(0)))||any(greaterThan(q,vec2(1))))return 0.;return textureGrad(uWords,vec2((mod(id,2.)+q.x)*.5,(floor(id*.5)+1.-q.y)/16.),x*vec2(.5,-.0625),y*vec2(.5,-.0625)).r;}
float glyph(vec2 q,float id,vec2 x,vec2 y){if(any(lessThan(q,vec2(.03)))||any(greaterThan(q,vec2(.97))))return 0.;return textureGrad(uGlyph,vec2((id+q.x)/37.,1.-q.y),x*vec2(1./37.,-1.),y*vec2(1./37.,-1.)).r;}
bool bit(int b){return (int(vE+.002)&b)!=0;}
vec3 dye(float h){int k=int(fract(h)*14.);return k==0?vec3(.30,.040,.022):k==1?vec3(.42,.235,.050):k==2?vec3(.030,.060,.115):k==3?vec3(.055,.125,.115):k==4?vec3(.23,.175,.115):k==5?vec3(.40,.36,.285):k==6?vec3(.050,.050,.056):k==7?vec3(.120,.130,.060):k==8?vec3(.22,.24,.26):k==9?vec3(.36,.115,.050):k==10?vec3(.10,.17,.27):k==11?vec3(.48,.46,.42):k==12?vec3(.26,.030,.080):vec3(.080,.070,.065);}
void main(){
 int m=int(vI.x+.5),pt=int(vI.y+.5);vec2 ux=dFdx(vU),uy=dFdy(vU);float sd=vI.z,px=length(abs(ux)+abs(uy))*.7+1e-5;vec3 N=normalize(vN.xyz),al=vec3(.4),em=vec3(0);float ro=.8,ft=0.,C=vN.w,occ=vN.w;
 if(vS.z<1.){float d=ign(gl_FragCoord.xy,mod(uFrame,8.));if(vS.z>0.?d>=vS.z:d<-vS.z)discard;}
 if(m==12){ // foliage
  float ly=vSz.x<0.?-1.:mod(vSz.x,16.);if(ly<-.5){ // deep inside a bush or a hedge: two layers of leaves in the shade of those in front
   vec4 f=textureGrad(uLeaf,vec3(fract(vU/.34+.21),1.),ux/.34,uy/.34),k=textureGrad(uLeaf,vec3(fract(vU.yx/.29),1.),ux.yx/.29,uy.yx/.29);float far=smoothstep(.008,.05,px);al=mix(mix(vec3(.020,.036,.011),vec3(.036,.070,.016)*(.5+k.r),mix(smoothstep(.35,.65,k.a),.3,far)),vec3(.056,.105,.022)*(.5+f.r),mix(smoothstep(.35,.65,f.a),.3,far));N=normalize(N+normalize(cross(vec3(.02,1.,.03),N))*(f.b-.5)*f.a);ro=.8;ft=3.;}
  else{int k=int(ly+.5);vec2 u=vU;if((k<3||k==4)&&(pt&1)==1)u.x=1.-u.x;if(vSz.x>15.5)k=int(vSz.x/16.+.01)-1; // far off, the picture is one of smaller leaves, in the same colours
  vec4 t=textureGrad(uLeaf,vec3(u,ly),ux,uy);float l=log2(max(1.,px*1.41*512.)),cut=int(ly+.5)==2||int(ly+.5)==3?mix(.5,.6,sat(l*.5)):.5-.02*max(0.,l-3.);if(t.a<cut)discard; // keeps the share of covered pixels at every size
   vec4 M=vn(vPos.xz/3.+vPos.y/5.);float h=h11(sd*17.3+3.),pr=h11(float(pt)*.713+sd*9.);
   vec3 a=vec3(.060,.115,.022),b=vec3(.145,.215,.045);                                 // plane
   if(k==1){a=vec3(.070,.125,.026);b=vec3(.190,.255,.060);}else if(k==2){a=vec3(.020,.052,.028);b=vec3(.075,.125,.062);}
   else if(k==3){a=vec3(.035,.105,.022);b=vec3(.130,.240,.055);}else if(k==5){a=vec3(.030,.078,.022);b=vec3(.110,.180,.048);}else if(k==6){a=vec3(.080,.120,.034);b=vec3(.270,.280,.105);}else if(k==7){a=vec3(.024,.068,.022);b=vec3(.100,.175,.052);}else if(k==8){a=vec3(.045,.100,.022);b=vec3(.130,.200,.050);}
   if(k==0&&h>.90){a=vec3(.150,.130,.022);b=vec3(.42,.31,.050);}                        // here and there a tree has turned
   a*=mix(vec3(.80,.90,.95),vec3(1.18,1.06,.85),h);b*=mix(vec3(.80,.92,1.05),vec3(1.20,1.05,.80),h);
   al=mix(a,b,sat(t.r*.75+.30*pr+.25*(M.x-.5)))*(.78+.44*M.y);
   al=mix(al,vec3(.075,.058,.038),1.-smoothstep(.07,.17,t.r+t.g));
   if(t.g>.02){vec3 lf=al;vec3 c=k==4?mix(vec3(.70,.30,.40),vec3(.90,.72,.75),t.r*.75+.25*h):k==6?mix(vec3(.38,.27,.17),vec3(.60,.49,.34),t.r):mix(vec3(.05,.03,.02),dye(0.),0.);
    if(k==8){int q=int(fract(sd*3.7+floor(pr*2.99)*.21)*6.);c=q==0?vec3(.72,.08,.03):q==1?vec3(.82,.46,.03):q==2?vec3(.72,.70,.64):q==3?vec3(.30,.10,.42):q==4?vec3(.70,.20,.32):vec3(.80,.62,.06);c*=.45+.75*t.r;c=mix(vec3(.30,.20,.03),c,smoothstep(.20,.32,t.r));}al=mix(lf,c,smoothstep(.30,.62,t.g));}
   vec3 T=normalize(cross(vec3(.02,1.,.03),N));N=normalize(N+T*(t.b-.5)*1.1+vec3(0.,(t.r-.5)*.5,0.));ro=.62;ft=3.;C=mix(.65,1.,t.r)*occ;}}
 else if(m==18){ // bark: 0 plane, flaking in plates; 1 birch; 2 pine, red above; 3 plain
  float H=vObj.y;vec2 u=vU;vec4 a=vn(u/vec2(.11,.17)+sd*31.),b=vn(u/vec2(.035,.055)+a.xy*1.5),g=textureLod(uGrunge,u*vec2(1.6,.5)+sd,sat(px*200.)*5.);
  if(pt==0){float f=a.x*.6+b.x*.4;al=mix(vec3(.155,.140,.105),mix(vec3(.30,.285,.215),vec3(.205,.215,.130),b.y),smoothstep(.46,.54,f));}
  else if(pt==1){float s=smoothstep(.62,.72,vn(vec2(u.x/.09+sd*9.,u.y/.017)).x*.6+a.x*.4);al=mix(vec3(.60,.585,.55),vec3(.040,.036,.034),s*(.5+.5*smoothstep(.9,.0,H*.3))+.55*smoothstep(1.2,.0,H)*a.y);}
  else if(pt==2){float f=smoothstep(.35,.65,g.g*.5+a.x*.5);al=mix(vec3(.050,.038,.030),mix(vec3(.150,.120,.095),vec3(.33,.155,.070),smoothstep(3.,8.,H)),f);}
  else{al=mix(vec3(.055,.043,.034),vec3(.135,.110,.088),smoothstep(.3,.7,g.g*.5+b.x*.5));}
  vec3 T=normalize(cross(vec3(0,1,0),N)+1e-4);N=normalize(N+(T*(b.z-.5)+vec3(0,b.w-.5,0))*.6);ro=.9;C=.8+.2*b.x;}
 else if(m==19){ // enamel
  ft=7.;ro=.08;al=paint(sd);vec4 g=textureLod(uGrunge,vU*.35+sd,2.);float film=.42*smoothstep(.62,.20,vObj.y)*(.45+g.r)+.05*g.g; // what the road throws up
  if(pt==0){float d=min(abs(vU.x-vSz.x),abs(vU.x-vSz.y));al*=1.-.82*edge(d,.0032,px)*step(.285,vU.y);al*=1.-.7*edge(vU.y-.285,.003,px);vec2 q=vec2(vObj.z+1.55,vObj.y-.74);if(vObj.x<0.)al*=1.-.6*edge(max(abs(q.x),abs(q.y))-.075,.0025,px);}
  else if(pt==1){float z=vU.x-vSz.x,s=vSz.y;if(z*s<0.){float k=sat(.02/px*1.2-.3);al*=mix(.72,.35+.65*step(.45,fract(vU.y/.024)),k*step(abs(vU.y),.50));ro=.3;}al*=1.-.80*edge(z,.0034,px)-.75*edge(abs(vU.y)-.615,.0034,px)*step(0.,z*s);}
  else if(pt==2){float y=vU.y-vSz.y,k=step(abs(vU.x),.60);if(vSz.x>0.)al*=1.-.75*edge(y+.040,.0032,px)*k;else al*=1.-.75*edge(y+.250,.0032,px)*k-.7*edge(abs(vU.x)-.60,.0032,px)*step(-.250,y);}
  else if(pt==4){vec2 q=vU*vec2(vSz.x,.15);float s=vSz.y,k=sat(.012/px-.25);vec2 c=s<1.5?vec2(9.,fract(q.y/.021)):s<2.5?vec2(fract(q.x/.020),9.):fract(q/.026);float on=s<1.5?step(.60,c.y):s<2.5?step(.62,c.x):max(step(.72,c.x),step(.72,c.y));al=mix(vec3(.012),s<2.5?vec3(.50,.51,.52):vec3(.045),mix(.36,on,k));ro=.28;ft=on*k>.5&&s<2.5?8.:0.;film=0.;}
  else if(pt==5){float i=floor(vU.x*8.4-.2);vec2 q=vec2(fract(vU.x*8.4-.2),(vU.y-.14)/.72);bool n=i>2.5&&i<5.5;float h=h11(i*3.1+sd*911.),t=i<0.||i>7.||i==2.||i==6.?0.:glyph(q,n?26.+floor(h*10.):floor(h*26.),ux*vec2(8.4,1.39),uy*vec2(8.4,1.39));float b=edge(max(abs(vU.x-.5)*vSz.x-(vSz.x*.5-.008),abs(vU.y-.5)*vSz.y-(vSz.y*.5-.008)),.0016,px*vSz.x);al=mix(vec3(.66,.65,.60),vec3(.018),max(t,b));ro=.4;ft=0.;film*=.5;}
  else if(pt==6){if(vSz.y>4.5&&vSz.y<5.5&&vObj.z>-2.9)al*=1.-.8*edge(vU.x,.004,px)-.5*edge(abs(vU.x)-.80,.003,px);
   else if(vSz.y>4.5&&vSz.y<5.5){ // the doors at the back of a lorry: bars that lock them, hinges, the name of the shop
   vec2 q=vObj.xy;float ax=abs(q.x),bar=abs(ax-.36);vec3 box=fract(sd*3.7)<.6?vec3(.62,.60,.54):paint(sd+.37),ink=lum(box)>.25?mix(paint(sd),vec3(.02),step(.25,lum(paint(sd)))):vec3(.68,.65,.56);al=box;ro=.42;ft=0.;
   al=mix(al,ink,.9*word(vec2(.5-q.x/1.6,(q.y-2.42)/.26),mod(floor(sd*911.),32.),ux/1.6,uy*vec2(1.,1./.26))*step(.35,fract(sd*7.7)));
   float fr=max(ax-.985,max(q.y-2.86,.945-q.y)),k=sat(.02/px-.2);al=mix(al,vec3(.36,.365,.37),smoothstep(-px,px,fr));al*=1.-.7*edge(q.x,.0045,px)-.6*edge(fr,.0035,px);
   float rod=smoothstep(.013+px,.013-px,bar)*k,hd=smoothstep(px,-px,max(abs(ax-.27)-.10,abs(q.y-1.36)-.014))*k,hg=smoothstep(px,-px,max(abs(ax-.95)-.055,abs(abs(abs(q.y-1.9)-.52)-.26)-.022))*k;al=mix(al*(1.-.35*smoothstep(.045,.013,bar)*k),vec3(.46,.47,.48),max(rod,max(hd,hg)));N=normalize(N+vec3((ax-.36)*sign(q.x)*45.*rod,-(q.y-1.36)*40.*hd,0.));ro=mix(ro,.28,max(rod,hd));}else al*=1.-.8*edge(vU.x-vSz.x,.0032,px);if(vSz.y>6.5)film*=.4;}
  else if(pt==7&&fract(sd*5.3)>.76)al=vec3(.62,.60,.55);
  else if(pt==8||pt==9){vec3 c=sd<.82?vec3(.50,.030,.020):vec3(.030,.150,.140);al=c;if(pt==8){float y=vObj.y;if(y>2.30&&y<2.40||y>2.86&&y<2.96)al=vec3(.66,.62,.52);al*=1.-.6*edge(vU.y-1.28,.004,px);if(abs(vObj.x)>1.2){float k=word(vec2(.5-sign(vObj.x)*(vObj.z-.2)/3.2,(y-2.46)/.34),mod(floor(sd*911.),32.),ux/3.2,uy*vec2(1.,1./.34));al=mix(al,vec3(.70,.66,.55),k);}}else if(vObj.y>4.2)al=vec3(.60,.585,.54);}
  else if(pt==10){vec2 q=vU*vSz;al=vec3(.012);ro=.3;ft=0.;float i=floor(q.x/.13),h=h11(floor(sd*97.)+i*7.),t=0.;if(i<2.)t=glyph(vec2(fract(q.x/.13),(q.y-.05)/.22),26.+floor(h*9.99),ux*vSz.x/.13,uy*vec2(1.,vSz.y/.22));else t=word(vec2((q.x-.30)/1.12,(q.y-.03)/.26),mod(floor(sd*613.),32.),ux*vec2(vSz.x/1.12,1.),uy*vec2(1.,vSz.y/.26));al=mix(al,vec3(.74,.72,.60),t);em=vec3(1.,.86,.56)*t*1.6*uLamp;film=0.;}
  else if(pt==11){ // the side of a van or a lorry: the name of a shop
   float big=vSz.y,z0=big>4.?-.78:-.97,W=big>4.?2.1:3.4,H=big>4.?.30:.50,y0=big>4.?1.42:1.72;vec3 box=big>4.?paint(sd):fract(sd*3.7)<.6?vec3(.62,.60,.54):paint(sd+.37);al=box;vec3 ink=lum(box)>.25?mix(paint(sd),vec3(.02),step(.25,lum(paint(sd)))):vec3(.68,.65,.56);
   float k=word(vec2(.5-sign(vObj.x)*(vObj.z-z0)/W,(vObj.y-y0)/H),mod(floor(sd*911.),32.),ux/W,uy*vec2(1.,1./H));al=mix(al,ink,k*step(.35,fract(sd*7.7)+step(big,4.)));if(big<4.){float y=vObj.y;al=mix(al,ink,step(1.42,y)*step(y,1.50));al*=1.-.35*edge(abs(vObj.z+.97)-2.04,.012,px);}else al*=1.-.8*edge(vObj.z-.72,.0032,px)-.5*edge(vObj.y-1.16,.003,px)*step(vObj.z,.7);ro=.16;film*=1.2;}
  else if(pt==12){film=0.;ro=.16;}
  else if(pt==13){al=mix(vec3(.018,.040,.060),paint(sd+.21),step(.34,vObj.y));al*=.85+.3*g.r;ro=.3;film=0.;}
  else if(pt==14){al=paint(sd+.47);vec2 q=abs(vec2(mod(vU.x+3.2,1.6)-.8,vU.y-.72));if(vObj.z<3.59&&vObj.z>-4.29&&(abs(q.x-.72)<.02||abs(q.y-.30)<.02))al=paint(sd+.77);ro=.25;film=0.;}
  else if(pt==15){al=vec3(.42,.40,.35);ro=.6;ft=0.;film=0.;}
  film*=.4+.9*fract(sd*23.);al=mix(al,vec3(.150,.135,.112),sat(film));ro=mix(ro,.55,sat(film*1.5));}
 else if(m==20){float r=length(vU);al=vec3(.56,.57,.58);ro=.08;ft=8.;
  if(pt==2){al=vec3(.72,.74,.76);ro=.03;}
  else if(pt==3){float a=atan(vU.y,vU.x),k=r<.60?1.-smoothstep(-.012,.012,length(vec2((fract(a/TAU*10.)-.5)*TAU/10.*r,r-.455))-.036):0.;al=mix(vec3(.40,.405,.41),vec3(.010),k*step(.36,r));ro=.34;ft=k>.5||r<.62?0.:8.;if(ft<1.)al*=.9;}
  else if(pt==4){al=vec3(.55,.56,.57);al*=1.-.5*edge(r-.21,.006,px)-.4*edge(r-.09,.005,px);ro=.10;}}
 else if(m==21){al=vec3(.016,.016,.018);ro=.9;if(pt==1){al=vec3(.028,.028,.030);ro=.52;}else if(pt==2){float r=length(vU),a=atan(vU.y,vU.x);al=vec3(.026,.026,.028)*(.85+.3*textureLod(uGrunge,vU*.4+sd,1.).r);float k=sat(.03/px*.6-.2);if(r>.965)al*=mix(.8,.45+.55*step(.25,fract(a/TAU*54.+.35*sign(vObj.x)*r)),k);else al*=1.-.35*edge(r-.84,.008,px)-.3*edge(r-.72,.006,px);ro=.84;al=mix(al,vec3(.105,.095,.080),.35*fract(sd*23.));}}
 else if(m==22){al=vec3(.018,.022,.022);ro=.05;ft=1.;if(pt==1){float r=abs(abs(vU.x-.5)-.21);al+=vec3(.030,.027,.024)*(1.-smoothstep(.0,.05,max(r-.075,vU.y-.42+r*r*14.)));} // two seats, just to be seen
  em=vec3(1.,.62,.30)*.015*uLamp;}
 else if(m==23){ // head lamps: ribbed glass over a reflector
  float on=(uLamp>.25||vS.x>=0.?1.:0.);if(pt<2){vec2 q=pt==0?vU:vU*2.-1.;float r=pt==0?length(q):max(abs(q.x),abs(q.y)),k=sat(.012/px*(pt==0?8.:4.)-.3);float rib=sin(q.x*(pt==0?30.:44.))*k;al=mix(vec3(.50,.51,.52),vec3(.74,.75,.74),.5+.5*rib);al*=1.-.45*smoothstep(.55,1.,r)*step(0.,-q.y+.2);al*=1.-.5*(1.-smoothstep(.10,.16,length(q)));ro=.10;ft=8.;N=normalize(N+vec3(rib*.16,0.,0.));em=vec3(1.,.90,.70)*uLamp*on*(vI.w<0.?0.:1.)*(10.+44.*(1.-smoothstep(.1,.8,length(q))))*step(.001,vS.w)*(bit(32)?0.:1.);if(on<.5)em=vec3(0);}
  else{al=vec3(.70,.68,.60);ro=.4;float t=0.;if(pt==4){float i=floor(vU.x*4.);t=glyph(vec2(fract(vU.x*4.),(vU.y+.05)/1.1),i<.5?19.:i<1.5?0.:i<2.5?23.:8.,ux*4.,uy);}al=mix(al,vec3(.02),t);em=vec3(1.,.72,.30)*(1.-t)*2.6*uLamp;}}
 else if(m==24){ // lamps at the corners: red, amber, white
  float k=sat(.012/px*.8-.2),rib=mix(1.,.72+.28*sin(vU.y*vSz.y/.0045),k),lamp=bit(32)?0.:uLamp;ro=.18;ft=0.;if(pt==0){al=vec3(.36,.016,.012)*rib;em=vec3(1.,.003,.002)*(bit(1)?1.05+.55*uLamp:.40*lamp)*(.55+.45*rib);}
  else if(pt==3){al=vec3(.66,.27,.022);float f=smoothstep(.0,.08,sin(uTime*3.9+sd*40.));em=vec3(1.,.40,.030)*f*(1.3+3.4*uLamp)*(.55+.45*abs(N.y));}
  else if(pt==1){al=vec3(.50,.19,.018)*rib;bool on=vObj.x>0.?bit(2):bit(4);em=vec3(1.,.36,.012)*(on&&fract(uTime*1.45+sd*7.)<.52?2.6+1.6*uLamp:.03*lamp);}else al=vec3(.52,.52,.50)*rib;}
 else if(m==38){ // the inside of cars and buses
  vec4 n=vn(vObj.xz*31.+vObj.y*23.+sd*50.);float lit=bit(8)?1.:0.;ro=.7;if(pt==0){float h=fract(sd*31.7);al=h<.30?vec3(.030,.030,.033):h<.52?vec3(.230,.115,.050):h<.68?vec3(.135,.022,.020):h<.84?vec3(.180,.165,.140):vec3(.035,.060,.050);float k=sat(.02/px-.3);al*=1.-.4*edge(fract(vU.x/.085)*.085-.042,.003,px)*step(abs(vU.x),.17)*k;al*=.86+.28*n.x;ro=.5;}
  else if(pt==1){al=vec3(.022,.022,.024);ro=.62;}else if(pt==2)al=vec3(.40,.38,.33);else if(pt==3){al=vec3(.085,.075,.062)*(.9+.2*n.x);al*=1.-.5*edge(vU.y-.62,.004,px);}
  else if(pt==4){vec2 q=vU/.075,i=floor(q);q=fract(q)-.5;float h=h21(i+floor(vObj.z/.41)*7.);vec3 a=vec3(.125,.040,.022),b=vec3(.52,.235,.045),c=vec3(.060,.085,.080);float d=h<.5?max(abs(q.x),abs(q.y)):abs(q.x)+abs(q.y),k=sat(.05/px*.6-.3);al=mix(mix(a,b,.30),mix(a,h<.33?c:b,step(d,.30)),k);ro=.95;}
  else if(pt==5){al=vec3(.085,.088,.090)*(.8+.4*n.x);ro=.6;}
  else if(pt==6){al=vec3(.62,.60,.54);float t=1.-smoothstep(.055,.070,abs(abs(vU.x)-.52));em=vec3(1.,.90,.72)*t*step(.12,fract(vU.y/1.25))*6.5*lit;}
  else if(pt==7){al=vObj.y<1.15?vec3(.155,.120,.080):vec3(.42,.40,.34);al*=1.-.3*edge(vObj.y-1.15,.006,px);}
  else{al=vec3(.62,.34,.035);ro=.3;}
  if(dot(N,vRel)>.01*vS.w){lit=0.;em=vec3(0);al=vec3(.020);ro=.8;}                                       // the far side of a floor or a lining
  em+=al*vec3(1.,.88,.70)*.62*lit;}
 else if(m==25){ // the fixed colours of street furniture
  vec4 n=vn(vec2(vObj.x*21.+vObj.z*17.+vObj.y*2.,vObj.y*4.6)+sd*50.);
  if(pt==10){al=vec3(.030,.031,.034);ro=.42;}
  else if(pt==11){float g=vn(vPos.xz/.03+7.).x;al=vec3(.56,.545,.50)*(.88+.24*g);ro=.35;}
  else if(pt==12){vec3 c=sd<.25?vec3(.66,.15,.045):sd<.5?vec3(.70,.42,.06):sd<.75?vec3(.035,.20,.20):vec3(.62,.59,.51);float st=fract(sd*7.)>.45?step(.5,fract(vU.x*.5+.25)):0.;al=mix(c,vec3(.66,.64,.57),st);if(vSz.x>1.5)al=c;ro=.8;ft=3.;}
  else if(pt==13){al=dye(floor(sd*5.)*.19+.05)*1.1;al*=.85+.3*n.x;}
  else if(pt==14){vec4 g=textureLod(uGrunge,(vObj.xy+vObj.z)*.45+sd,1.5);al=vec3(.40,.395,.37)*(.72+.5*g.r);ro=.88;}
  else if(pt==15){al=mix(vec3(.018),vec3(.66,.65,.61),smoothstep(-px,px,abs(fract(vObj.y/.62)-.5)*.62-.155));ro=.30;}
  else if(pt==16){vec2 q=vU-vec2(.5,.54),a=abs(q);float w=px*2.2,b=max(a.x-.24,abs(q.y-.02)-.25);b=max(b,a.x+abs(q.y-.02)-.455);float k=1.-smoothstep(-w,w,b);k*=smoothstep(-w,w,max(a.x-.185,abs(q.y-.115)-.085));k*=smoothstep(-w,w,max(a.x-.185,abs(q.y+.055)-.045));k*=smoothstep(-w,w,length(vec2(a.x-.155,q.y+.165))-.030);k=max(k,1.-smoothstep(-w,w,max(abs(a.x-.155)-.045,abs(q.y+.265)-.045)));al=mix(vec3(.50,.022,.016),vec3(.68,.67,.63),k);ro=.32;em=al*.30*uLamp;}
  else if(pt==17){vec2 q=vU*vec2(9.,30.);float t=step(.35,fract(q.y))*step(.18,fract(q.x))*step(.25,h11(floor(q.x)*3.1+floor(q.y)*7.7+floor(sd*31.)))*step(.06,vU.x)*step(vU.x,.94)*step(vU.y,.84);al=mix(vec3(.62,.61,.57),vec3(.05,.05,.06),t*.75*sat(.012/px));if(vU.y>.87)al=vec3(.50,.022,.016);ro=.22;}
  }
 else if(m==26){vec4 g=vn(vec2(vU.x/.9+floor(vU.y/.11)*7.+sd*9.,vU.y/.012));al=pt==1?vec3(.40,.215,.095):vec3(.255,.130,.058);al*=.68+.62*g.x;ro=pt==1?.35:.55;}
 else if(m==27){float h=fract(sd*5.1);al=h<.40?vec3(.66,.64,.58):h<.62?vec3(.62,.20,.035):h<.80?vec3(.035,.20,.205):vec3(.60,.42,.055);ro=.28;ft=7.;}
 else if(m==28){ // lit windows of buses and boats, with somebody at a few of them
  vec2 q=vU;float s=h11(vI.y*3.7+sd*91.);vec2 e=min(q,1.-q)*vSz;float fr=1.-smoothstep(.025,.025+px*vSz.x,min(e.x,e.y));al=vec3(.020,.023,.024);ro=.05;ft=1.;
  float seat=step(q.y,.30)*step(.12,abs(q.x-.5));vec2 c=vec2(.34+.3*s,.40);float head=1.-smoothstep(.0,.02,min(length((q-c-vec2(0.,.12))*vec2(vSz.x,vSz.y)*1.1)-.115,max(abs(q.x-c.x)*vSz.x-.20,q.y-c.y+.06)));float in_=vS.x>=0.?1.:uLamp;
  em=vec3(1.,.74,.42)*(.30+.55*smoothstep(.2,1.,q.y))*(1.-.75*seat)*(1.-.88*head*step(.45,s))*(.05+.95*in_)*uWinI*2.3;al=mix(al,vec3(.03),fr);em*=1.-fr;if(fr>.5)ft=0.;}
 else if(m==33){vec2 q=vU;al=poster(q,sd*50.+float(pt),px);ro=.5;}
 else if(m==6){al=vec3(.035,.036,.040);ro=.4;}
 if(vS.x>=0.){em+=al*vS.y*uLampIn*(.55+.45*sat(N.y*.7+.5));if(ft<1.||ft>2.&&ft<4.)ft=5.+min(.97,vS.x*(.7+.3*N.y));}
 o0=vec4(sqrt(sat(al)),sat(occ));o1=vec4(vec2(0),ro,ft);{vec3 n=N/(abs(N.x)+abs(N.y)+abs(N.z));if(n.y<0.){vec2 s=vec2(n.x>=0.?1.:-1.,n.z>=0.?1.:-1.);n.xz=(1.-abs(n.zx))*s;}o1.xy=n.xz;}
 o2=vec4(em,sat(C));o3=(vCur.xy/vCur.z-vOld.xy/vOld.z)*.5;}`;
// clear glass is drawn once everything behind it has been lit: see GLASS_FS in shaders.js
export const PG_VS = `#version 300 es
#define PI 3.14159265
${PLACE}
uniform mat4 uVP; out vec3 vRel,vN; out vec2 vU; flat out vec4 vS; flat out vec3 vI;
void main(){vec3 p,n;place(p,n);vRel=p;vN=n;vU=aU.xy;vS=vec4(iC.xyz,length(iA.xyz));vI=vec3(aI.y,iB.y,iE.w);gl_Position=uVP*vec4(p,1);}`;
