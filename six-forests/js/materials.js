// Materials for the ground, plants, grass and distant trees.
import * as THREE from 'three';
import {COMMON,bump} from './glsl.js';
import {PALETTE,TINTS,NT} from './species.js';
const c=h=>{const k=new THREE.Color(h);return new THREE.Vector3(k.r,k.g,k.b)}; // sRGB hex -> linear
export const palette={uPal:{value:PALETTE.flat().map(c)},uTint:{value:TINTS.flat().map(v=>new THREE.Vector3(...v))}};
const PALS=`uniform vec3 uPal[${PALETTE.length*3}],uTint[${TINTS.length*2}];const float NT=${NT}.;float stretch(float r){return 1.+.22*(fract(r*7.31)-.5);}\n`;
const FLORA_V=/*glsl*/`
attribute vec4 aDat,iA,iB;
uniform vec4 uFade;${PALS}
varying vec3 vP,vN,vCa,vCb;varying vec2 vU;varying vec4 vF,vD,vI;
#include_common
void main(){
  float cs=cos(iB.x),sn=sin(iB.x);mat3 R=mat3(cs,0.,-sn,0.,1.,0.,sn,0.,cs);
  vec3 o=position;vI=vec4(iB.xy,fract(iB.z),iB.w);
  #ifndef BAKE
  if(iB.w<NT-.5){o.y*=stretch(iB.y);o.x+=floor(iB.z)*.01*max(o.y,0.);} // no two alike: a little taller or shorter, and leaning
  #endif
  vec3 p=R*(o*iA.w);vN=R*normal;vU=uv;
  {float k=abs(aDat.x)-step(aDat.x,-.5),row=floor(k/32.+.001),code=k-32.*row; // unpack picture and palette
    if(aDat.x>-.5){vD=vec4(code,aDat.yzw);int i=int(iB.y*2.999),b=int(row)*3;vCa=uPal[b+i];vCb=uPal[b+(i+1)%3];
      #ifdef BAKE
      vCa=vCb=vec3(.25);
      #endif
    }else{vD=vec4(-code-1.,aDat.yz,1.);int b=int(row)*2;vCa=vCb=mix(uTint[b],uTint[b+1],aDat.w);}}
  #ifndef BAKE
  float g=gust(iA.xz+p.xz),st=swayK();
  float w=max(aDat.y,0.),ph=aDat.z+iB.y*20.;
  float sway=(sin(uTime*(.9+.4*iB.y)+ph*.3)*.35+.65*g)*st;
  float hh=max(p.y,0.);
  p.xz+=uWind.xy*sway*(hh*hh*.0013/(1.+hh*.03)+w*.17*min(hh,6.)*.35);
  if(uRain>.02&&aDat.x>-.5){float c=uTime*(.7+.6*fract(ph*.37))+ph*3.1,f=fract(c);p.y-=w*uRain*.06*exp(-f*7.)*sin(f*26.)*step(fract(floor(c)*.618+ph),.7);} // struck by drops
  p+=w*st*.055*vec3(sin(uTime*2.1+ph),sin(uTime*2.7+ph*1.7)*.8,cos(uTime*1.9+ph*1.3))*(.4+g);
  if(aDat.x>-.5)p+=vN*w*st*.03*sin(uTime*7.+ph*5.+uv.y*3.+uv.x*2.)*(.3+g);
  #endif
  p+=iA.xyz;
  #ifndef BAKE
  if(aDat.x<-.5&&iB.w<NT-.5){ // roots lie on the slope, and a trunk reaches down to it on the low side
    if(aDat.y<0.)p.y-=(iA.y-hAt(p.xz))*-aDat.y;else if(position.y<-.05)p.y=min(p.y,hAt(p.xz)-.25);}
  #endif
  vP=p;
  float d=distance(iA.xyz,uCam);
  vF=vec4(uFade.y>0.?smoothstep(uFade.x,uFade.y,d):1.,uFade.w>0.?smoothstep(uFade.z,uFade.w,d):0.,aDat.y<0.?position.y*iA.w:p.y-iA.y,0.); // z: height above the roots, w: how closed the canopy is
  #if !defined(BAKE)&&!defined(DEPTH)
  vF.w=textureLod(uBB,bUV(iA.xz),0.).b;
  #endif
  gl_Position=projectionMatrix*viewMatrix*vec4(p,1.);
  if(vF.x<=0.||vF.y>=1.)gl_Position=vec4(2.,2.,2.,0.);
}`;
const FLORA_F=/*glsl*/`
uniform highp sampler2DArray uLeaf,uBark,uLeafN,uBarkN;
varying vec3 vP,vN,vCa,vCb;varying vec2 vU;varying vec4 vF,vD,vI;
#include_common
${bump}
void main(){
  float dz=ign(gl_FragCoord.xy),barkSh=1.,lg=1.;
  #ifndef BAKE
  #ifndef DEPTH
  if(dz>=vF.x||dz<vF.y||(vD.x>-.5&&dz>=smoothstep(.45,1.5,distance(vP,uCam))))discard;
  #endif
  #endif
  vec3 N=normalize(vN),N0=N,V=normalize(uCam-vP),ng=normalize(cross(dFdx(vP),dFdy(vP)));float top=dot(ng,V)<0.?-ng.y:ng.y; // which side of a spray we see: its top holds the snow
  vec3 alb,tc=vec3(0.);float a=1.,rough=.85,tr=0.,ao=vD.w,lodL=0.;
  int L=int(floor(vD.x+.5));
  if(L>=0){
    vec2 q=vU*float(textureSize(uLeaf,0).x);float lod=max(0.,.5*log2(max(dot(dFdx(q),dFdx(q)),dot(dFdy(q),dFdy(q)))));lodL=lod;
    #ifdef DEPTH
    if(texture(uLeaf,vec3(vU,float(L))).a*(1.+lod*(L==5||(L>7&&L<16)?.16:.05))<.45)discard;
    #else
    // up close a spray has crisp leaf edges; with distance it becomes partial cover
    vec4 t=texture(uLeaf,vec3(vU,float(L)),L==16?-1.1:-.7);float w=max(fwidth(t.a),.0001),nz=fract(dz+vD.z*1.7+vI.y*9.);bool ndl=L<2||L==4||L==16;
    a=mix(clamp((t.a-.5)/w+.5,0.,1.),sat(t.a*(L==5||(L>7&&L<16)?1.6:1.35)),smoothstep(.6,2.4,lod));
    #ifdef BAKE
    if(a<.12+.76*nz)discard;a=1.;
    #endif
    if(a<.06)discard;
    float k=vI.y*2.999;vec3 A=vCa,B=vCb;
    vec4 rl=texture(uLeafN,vec3(vU,float(L)));vec2 lt=(rl.rg*2.-1.)*1.1;bool photo=L<5||L==6||L==7||L>15;float shd,tw=step(.5,rl.a);
    if(photo){ // photographed leaves: stored relative to their own average, then tinted to this plant
      vec3 c=pow(t.rgb,vec3(2.2))*2.5;shd=sat(dot(c,vec3(.3,.59,.11))*.62);
      alb=mix(c*mix(A,B,sat(.35+(fract(k)-.5)*.7+(c.r-c.g)*.5)),pow(t.rgb,vec3(2.2)),tw);
    }else{shd=t.r;
      alb=mix(A,B,sat(t.b*.75+(fract(k)-.5)*.4))*(.42+1.05*t.r);
      alb=mix(alb,vec3(.055,.038,.026),step(.75,t.g)*float(L!=10));
      if(L==10)alb=mix(alb,vec3(.80,.54,.04),step(.75,t.g));
      if(L==5&&t.g>.2&&t.g<.75)alb=vec3(.5,.12,.16);
      if(L==9)alb=mix(alb,vec3(.09,.04,.018),step(.75,t.g)*step(.5,t.b));}
    float facing=dot(N,V)<0.?-1.:1.;{vec3 G=bumpN(vP,N,vU,lt);N=normalize(mix(N,G,exp(-lod*.22)));}
    float gap=smoothstep(.10,.55,shd);lg=mix(.12,1.,smoothstep(.22,.62,shd+rl.g*.5-.25));ao*=mix(L==5?.75:.45,1.,gap); // light struggles to reach leaves low in the pile
    alb=mix(alb,alb*vec3(1.16,1.05,.72)+vec3(.012,.012,.0),(1.-rl.b)*step(.2,rl.b)*(photo||L==5?0.:.7));if(L==5)alb*=vec3(1.12,1.02,1.22);
    if(facing<0.&&L!=5)alb=mix(alb,alb*.75+dot(alb,vec3(.33))*.35,.6);
    rough=L==11?.32:L==5?.7:ndl?.82:photo?mix(.62,.78,fract(vI.y*13.)):mix(.42,.6,fract(vI.y*13.));rough=mix(rough,.95,smoothstep(.5,5.,lod)*.75); // a crown seen from afar scatters light every way
    tr=L==1||L==16?.38:L==11?.15:L==5?.75:.9;tr*=mix(.35,1.12,rl.b)*mix(.6,1.,gap);tc=pow(alb,vec3(.8))*(L==5?vec3(1.05,.84,.9):vec3(1.05,1.1,.55));
    if(dot(N,V)<0.)N=normalize(N-1.4*dot(N,V)*V);
    #endif
  }
  #ifndef DEPTH
  else{
    int b=-L-1;
    #ifdef LIT
    if(b==7){gl_FragColor=vec4(vec3(1.,.5,.18)*(uLampOn*vI.y*0.+uLampOn*.9)+vec3(.25,.2,.14)*ambient(N),1.);return;}
    #endif
    bool scan=(b>8&&b<13)||b==4||b==16,stone=b==4||b==9||b==10||b==12||b==16;float bl=float(b>7?b-1:b);vec2 bu=vU;float cav=1.,bsh=1.;
    #ifdef LIT
    float bd=distance(vP,uCam),pk=smoothstep(15.,7.,bd);vec2 gx=dFdx(vU),gy=dFdy(vU);
    if(pk>0.&&b!=5&&!scan){ // parallax: step into the furrows so they have real depth
      vec3 px=dFdx(vP),py=dFdy(vP),q=cross(py,N),r=cross(N,px);vec3 Tn=q*gx.x+r*gy.x,Bn=q*gx.y+r*gy.y;float dt=dot(px,q);dt=abs(dt)<1e-12?1e-12:dt;Tn/=dt;Bn/=dt; // uv per metre
      float dep=(b==0?.055:b==14?.045:b==6?.035:b==1||b==13?.028:b==8?.03:.005)*pk;vec3 vt=vec3(dot(V,Tn),dot(V,Bn),max(dot(V,N),.28));vec2 st=-vt.xy/vt.z*dep/12.;float h=1.,ph=1.,pt=1.;
      for(int i=0;i<12;i++){float s=textureGrad(uBark,vec3(bu,bl),gx,gy).a;if(s>=h){float k=(s-h)/max(s-h+ph-pt,.001);bu-=st*k;break;}ph=h;pt=s;bu+=st;h-=1./12.;}
      float h0=textureGrad(uBark,vec3(bu,bl),gx,gy).a;vec2 lt=vec2(dot(uL,Tn),dot(uL,Bn))*dep/max(dot(uL,N),.3);
      for(int i=1;i<4;i++){float k=float(i)*.25;bsh=min(bsh,1.-sat((textureGrad(uBark,vec3(bu+lt*k,bl),gx,gy).a-h0-k*.8)*3.5)*pk);}}
    #endif
    vec4 t=textureGrad(uBark,vec3(bu,bl),dFdx(vU),dFdy(vU)),tn=textureGrad(uBarkN,vec3(bu,bl),dFdx(vU),dFdy(vU));barkSh=bsh;cav=scan?1.:smoothstep(-.34,.14,t.a-textureLod(uBark,vec3(bu,bl),5.).a);
    N=bumpN(vP,N,vU,(tn.rg*2.-1.)*(b==5?1.:1.3));
    float far=1.-exp(-max(distance(vP,uCam)-3.,0.)*.07);cav=mix(cav,.8,far*.6);
    alb=pow(t.rgb,vec3(2.2))*vCa*mix(.5,1.12,cav)*(.8+.4*vI.y)*(b==10?1.35:b==11?2.3:1.);
    ao*=mix(.4,1.,cav)*mix(1.,tn.a,.8);rough=mix(.45,1.,tn.b);
    #ifdef LIT
    float ms=textureLod(uNoise,vP*.11,0.).r,m2=texture(uNoise,vP*.9).r;
    alb*=mix(vec3(.80,.84,.9),vec3(1.2,1.1,.98),textureLod(uNoise,vP*vec3(.35,.09,.35),0.).r);
    if(uWet>.05&&!stone){float run=smoothstep(.52,.74,texture(uNoise,vec3(vP.xz*2.4,vP.y*.2+uTime*.3*step(.02,uRain))).g)*uWet*sat(1.3-t.a);alb*=1.-.4*run;rough=mix(rough,.1,run*.8);}
    vec4 bA=texture(uBA,bUV(vP.xz)),bB=texture(uBB,bUV(vP.xz));
    float up=stone?N.y*.9+.05:(b==5?0.:N.y*.5+.35*exp(-max(vF.z,0.)*.7)+.12*dot(N.xz,vec2(-.6,-.8)));
    float m=smoothstep(.5,.72,up+ms*.55-.28+bA.r*.12+bB.r*.1-bA.a*.25)*(b==2?.5:1.)*smoothstep(-.1,.5,m2+t.a*.6-.35)*(scan?.38:.85);
    alb=mix(alb,mix(vec3(.03,.052,.01),vec3(.13,.175,.032),t.a*.5+m2*.6),m*.9);rough=mix(rough,1.,m);N=normalize(N+(vec3(m2,texture(uNoise,vP*.9+.4).r,texture(uNoise,vP*.9+.7).r)-.5)*m*.9);
    if(vP.y<.4){float wl=smoothstep(.20,.03,vP.y+(m2-.5)*.14),ug=smoothstep(.02,-.25,vP.y);alb*=1.-.45*wl;rough=mix(rough,.34,wl*(1.-ug));alb=mix(alb,mix(vec3(.026,.032,.015),vec3(.058,.062,.028),t.a*.6+m2*.5),ug*(stone?.85:.6));} // a dark wet line at the water's edge, and algae below it
    #endif
  }
  #ifdef BAKE
    #if BAKE==1
      gl_FragColor=vec4(sqrt(alb*(L>=0?mix(.30,1.,smoothstep(.05,.55,ao)):mix(.5,1.,ao))),a);
    #else
      gl_FragColor=vec4((L>=0?normalize(N0+N*.6):N)*.5+.5,L>=0?.7+.3*top:.0);
    #endif
    if(a<.5)discard;
  #else
    ao*=mix(1.-.55*vF.w,1.,sat(vF.z/16.));
    float wt=uWet*(L==8?.5:1.);alb*=1.-.38*wt*(L>=0?.6:1.);rough=mix(rough,L>=0?.47:.28,wt*.75);
    float sn=0.,sl=smoothstep(.3,.95,vI.z);
    if(max(uSnow,sl)<.02){}else if(L>=0){sn=L==8||L==11?0.:snowLeaf(vP,N0,top,max(uSnow,sl*.60),smoothstep(.8,3.,lodL))*mix(.35,1.,lg);}else{int b=-L-1;sn=snowMask(vP,b==4||b==16||(b>8&&b<13)?normalize(mix(N0,N,.3)):N,sl*.75)*smoothstep(.06,.30,vP.y);}
    alb=mix(alb,vec3(.8,.84,.9),sn);tc=mix(tc,vec3(.6,.7,.8),sn);tr*=1.-.7*sn;rough=mix(rough,.7,sn);
    float vis=sunVis(vP,L>=0?uL:N,dz)*(L<0?barkSh:mix(.30,1.,smoothstep(.08,.55,vD.w)));
    if(L>=0)sheen=mix(.38,1.,uWet);
    gl_FragColor=vec4(shade(vP,N,alb,rough,tr,tc,ao,vis),a);
  #endif
  #else
  gl_FragColor=vec4(1.);
  #endif
}`;
const inc=(s,tex=true)=>s.replace('#include_common',COMMON);
export function floraMaterial(U,opt={}){
  const d={};if(opt.depth)d.DEPTH=1;else if(opt.bake)d.BAKE=opt.bake;else d.LIT=1;
  let f=inc(FLORA_F);
  return new THREE.ShaderMaterial({uniforms:{...U,...palette,uFade:{value:new THREE.Vector4(...(opt.fade||[0,0,0,0]))}},vertexShader:inc(FLORA_V),fragmentShader:f,defines:d,side:THREE.DoubleSide,alphaToCoverage:!opt.depth&&!opt.bake,blending:THREE.NoBlending});
}

// ---------------------------------------------------------------- distant trees
export function impostorMaterial(U,tex,cells,types){ // cells: first of eight views of each kind in the atlas; types: radius, height, palette, self-shade
  return new THREE.ShaderMaterial({uniforms:{...U,uPal:palette.uPal,uImA:{value:tex[0]},uImN:{value:tex[1]},uCe:{value:cells},uTy:{value:types},uFade:{value:new THREE.Vector2(100,125)}},alphaToCoverage:true,blending:THREE.NoBlending,side:THREE.DoubleSide,
  vertexShader:inc(/*glsl*/`
attribute vec4 iA,iB;uniform vec4 uCe[${NT}],uTy[${NT}];uniform vec2 uFade;${PALS}
varying vec3 vP,vB,vCa,vCb;varying vec2 vU;varying vec4 vI,vCe;varying float vM,vF,vR,vT;
#include_common
void main(){
  vec3 to=uCam-iA.xyz;float d=length(to);int t=int(iB.w+.5);vec2 sz=uTy[t].xy*iA.w;sz.y*=stretch(iB.y);vCe=uCe[t];{int i=int(iB.y*2.999),b=int(uTy[t].z+.5)*3;vCa=uPal[b+i];vCb=uPal[b+(i+1)%3];}
  vF=smoothstep(uFade.x,uFade.y,d);vI=vec4(iB.xy,fract(iB.z),uTy[t].w);vB=iA.xyz;vR=iB.x;
  vec2 f=normalize(to.xz+1e-4);vec3 side=vec3(f.y,0.,-f.x);
  float tilt=clamp(to.y/d,0.,.8);vec3 up=normalize(vec3(-f.x*tilt*.75,1.,-f.y*tilt*.75));
  vec3 p=iA.xyz+side*position.x*sz.x+up*(position.y*sz.y-.4*iA.w);p.xz+=vec2(cos(iB.x),-sin(iB.x))*floor(iB.z)*.01*position.y*sz.y;vT=tilt;
  p.xz+=uWind.xy*gust(iA.xz)*swayK()*position.y*position.y*sz.y*.012;
  p+=normalize(to)*sz.x*.4;vP=p;vU=vec2(position.x*.5+.5,position.y);
  float az=atan(f.y,f.x)+iB.x;float k=az/(2.*PI)*8.;vM=mod(k,8.);
  gl_Position=projectionMatrix*viewMatrix*vec4(p,1.);if(vF<=0.)gl_Position=vec4(2.,2.,2.,0.);
}`),fragmentShader:inc(/*glsl*/`
uniform sampler2D uImA,uImN;varying vec3 vP,vB,vCa,vCb;varying vec2 vU;varying vec4 vI,vCe;varying float vM,vF,vR,vT;
#include_common
void main(){
  float dz=ign(gl_FragCoord.xy);if(dz>=vF)discard;
  float k0=floor(vM);k0=ign(gl_FragCoord.yx+7.)<smoothstep(.4,.6,vM-k0)?mod(k0+1.,8.):k0; // nearest of the eight views
  vec2 u=vCe.xy+(clamp(vU,.01,.99)+vec2(k0,0.))*vCe.zw,g=dFdx(vU)*vCe.zw,h=dFdy(vU)*vCe.zw,ts=vec2(textureSize(uImA,0));vec4 t=textureGrad(uImA,u,g,h);
  float a=sat(t.a*1.18+(fract(dz*7.+vI.y*5.)-.5)*.25);if(a<.08)discard;
  t.rgb/=max(t.a,.04);vec4 nt=textureGrad(uImN,u,g,h)/max(t.a,.04);vec3 n=nt.xyz*2.-1.;float cs=cos(vR),sn=sin(vR);
  vec3 N=normalize(mat3(cs,0.,-sn,0.,1.,0.,sn,0.,cs)*n+vec3(0.,.12,0.));
  vec3 alb=t.rgb*t.rgb*(.82+.36*fract(vI.y*7.));float leaf=smoothstep(.12,.32,nt.a),top=(nt.a-.7)/.3;
  alb=mix(alb,alb*4.*mix(vCa,vCb,sat(.35+(fract(vI.y*2.999)-.5)*.7+(textureLod(uNoise,vP*.12,0.).g-.5)*.6)),leaf);
  float hh=vP.y-hAt(vB.xz);float snw=snowLeaf(vP,N,mix(.3,top,leaf)+vT*.7,max(uSnow,vI.z*.60),1.)*mix(.6,.9,leaf);
  alb=mix(alb,vec3(.8,.84,.9),snw)*(1.-.2*uWet);
  float vis=cloudSh(vP)*terrSh(vP)*mix(.45,1.,sat(hh/12.))*mix(1.,crownSun(N)*.88*vI.w,leaf);
  float ao=mix(.35,1.,sat(hh/11.))*mix(1.,.64*vI.w,leaf);
  sheen=1.-.62*leaf;
  gl_FragColor=vec4(shade(vP,N,alb,.9,leaf*.8,alb*vec3(1.1,1.1,.6),ao,vis),a);
}`)});
}

// ---------------------------------------------------------------- ground
const GROUND=/*glsl*/`
uniform highp sampler2DArray uGr,uGrN;uniform float uParallax;
const vec3 GA[6]=vec3[6](vec3(.10,.115,.03),vec3(.19,.15,.035),vec3(.16,.18,.04),vec3(.12,.13,.06),vec3(.10,.13,.035),vec3(.12,.19,.035));
const vec3 LA[6]=vec3[6](vec3(.17,.075,.035),vec3(.38,.13,.03),vec3(.32,.22,.06),vec3(.14,.09,.05),vec3(.10,.075,.04),vec3(.42,.22,.22));
vec3 mixB(vec3 a[6],vec4 A,vec4 B){return a[0]*A.r+a[1]*A.g+a[2]*A.b+a[3]*A.a+a[4]*B.r+a[5]*B.g;}
`;
export function terrainMaterial(U,far){
  return new THREE.ShaderMaterial({uniforms:U,defines:far?{FAR:1}:{},side:far?THREE.DoubleSide:THREE.FrontSide,blending:THREE.NoBlending,
  vertexShader:inc(/*glsl*/`
attribute vec3 iO;varying vec3 vP,vG;
#include_common
void main(){
  #ifdef FAR
  vP=position;vG=normal;
  #else
  vec2 q=iO.xy+position.xz*96.;float h=hAt(q);vP=vec3(q.x,h-position.y*iO.z*2.5,q.y);vG=vec3(0.,1.,0.);
  #endif
  gl_Position=projectionMatrix*viewMatrix*vec4(vP,1.);
}`),fragmentShader:inc(/*glsl*/`
varying vec3 vP,vG;
#include_common
${GROUND}
vec4 lay(vec2 u,int i){vec4 t=texture(uGr,vec3(u,float(i)));return vec4(pow(t.rgb,vec3(2.2)),t.a);} // colour, height
float lum(vec3 c){return dot(c,vec3(.3,.59,.11));}
void main(){
  vec3 P=vP;float dist=distance(P,uCam);float dz=ign(gl_FragCoord.xy);
  float n1=texture(uNoise,vec3(P.xz*.011,.2)).r,n2=texture(uNoise,vec3(P.xz*.09,.6)).r;
  #ifdef FAR
  vec3 N=normalize(vG);vec4 A=vec4(0.,0.,0.,.5),B=vec4(0.);
  float sl=1.-N.y+n1*.3-.15;
  vec3 alb=mix(vec3(.035,.055,.028),vec3(.05,.07,.03),n2);alb=mix(alb,vec3(.17,.16,.15),smoothstep(.32,.5,sl));
  float sn=max(smoothstep(105.,190.,P.y+n1*90.-45.),uSnow)*smoothstep(.62,.35,sl);alb=mix(alb,vec3(.78,.82,.88),sn);
  gl_FragColor=vec4(shade(P,N,alb,1.,0.,alb,1.,cloudSh(P)),1.);return;
  #else
  vec4 nt=texture(uNr,nUV(P.xz));vec2 nn=nt.xy*2.-1.;vec3 N=vec3(nn.x,sqrt(max(.02,1.-dot(nn,nn))),nn.y);
  vec4 A=texture(uBA,bUV(P.xz)),B=texture(uBB,bUV(P.xz));
  float slope=1.-N.y,path=nt.z,can=B.b;
  vec2 u2=mat2(.8,.6,-.6,.8)*P.xz*.115;float fm=smoothstep(6.,38.,dist);
  // weights
  float rock=smoothstep(.25,.40,slope+(n2-.5)*.18);
  float mud=smoothstep(1.05,.45,P.y+(n2-.5)*.7);
  float trail=smoothstep(.72,.86,path+(n2-.5)*.22);
  float lit=sat(can*1.5+A.r*.6+A.g*.3-.25+(n2-.5)*.9);
  float moss=sat((A.r*.8+B.r*.6)*smoothstep(.5,.72,n1+(n2-.5)*.4))*.9;
  vec4 w0=vec4(lit,(1.-lit),moss*1.2,rock*3.);float w4=max(mud*3.,trail*2.6);
  float duff=sat((A.r+A.a)*1.3-.1);vec2 g0=dFdx(P.xz),g1=dFdy(P.xz),Q=P.xz;float gsh=1.;
  // parallax: march into whichever scan dominates here, so leaves, stones and roots stand up from the soil
  float pk=smoothstep(13.,6.,dist)*(1.-rock)*step(.5,uParallax);bool tr=w4>1.2;pk*=tr?smoothstep(1.2,1.9,w4):smoothstep(.02,.25,abs(lit-.5))*smoothstep(1.2,.6,w4);
  if(pk>.01){float li=tr?4.:lit>.5?(duff>.5?5.:0.):1.,sc=tr?.40:lit>.5?(duff>.5?.55:.5):.5,dep=(tr?.045:lit>.5?.06:.035)*pk;vec3 V=normalize(uCam-P);vec2 st=-V.xz/max(V.y,.22)*dep/10.;float h=1.,ph=1.,pt=1.;
    for(int i=0;i<10;i++){float s=textureGrad(uGr,vec3(Q*sc,li),g0*sc,g1*sc).a;if(s>=h){Q-=st*((s-h)/max(s-h+ph-pt,.001));break;}ph=h;pt=s;Q+=st;h-=.1;}
    float h0=textureGrad(uGr,vec3(Q*sc,li),g0*sc,g1*sc).a;vec2 lt=uL.xz/max(uL.y,.25)*dep;for(int i=1;i<4;i++){float k=float(i)*.28;gsh=min(gsh,1.-sat((textureGrad(uGr,vec3((Q+lt*k)*sc,li),g0*sc,g1*sc).a-h0-k)*3.)*pk);}}
  #define LQ(k,i) pow(textureGrad(uGr,vec3(Q*k,i),g0*k,g1*k),vec4(2.2,2.2,2.2,1.))
  vec2 ru=(abs(N.x)>abs(N.z)?P.zy:P.xy)*.21;
  vec4 t0=mix(LQ(.5,0.),LQ(.55,5.),duff),t1=LQ(.5,1.),t2=LQ(.6,2.),t4=LQ(.4,4.),t3=mix(lay(ru,3),lay(ru*.31+.3,3),.4);
  t0=mix(t0,mix(lay(u2,0),lay(u2,5),duff),fm*.6);t1=mix(t1,lay(u2,1),fm*.6);t4=mix(t4,lay(u2,4),fm*.5);
  // height blend
  vec4 hh=vec4(t0.a,t1.a,t2.a+.1,t3.a)*.55+w0;float h4=t4.a*.55+w4;
  float mx=max(max(max(hh.x,hh.y),max(hh.z,hh.w)),h4)-.28;hh=max(hh-mx,0.);h4=max(h4-mx,0.);float s=hh.x+hh.y+hh.z+hh.w+h4;hh/=s;h4/=s;
  float H=t0.a*hh.x+t1.a*hh.y+t2.a*hh.z+t3.a*hh.w+t4.a*h4;
  vec4 nr=vec4(0.);
  #define NR(w,k,l) if(w>.02)nr+=w*textureGrad(uGrN,vec3(Q*(k),l),g0*(k),g1*(k));
  vec2 r0=dFdx(ru),r1=dFdy(ru);NR(hh.x,(duff>.5?.55:.5),(duff>.5?5.:0.)) NR(hh.y,.5,1.) NR(hh.z,.6,2.) NR(h4,.4,4.) if(hh.w>.02)nr+=hh.w*textureGrad(uGrN,vec3(ru,3.),r0,r1);
  nr/=max(hh.x*step(.02,hh.x)+hh.y*step(.02,hh.y)+hh.z*step(.02,hh.z)+hh.w*step(.02,hh.w)+h4*step(.02,h4),.01);
  vec3 gc=mixB(GA,A,B),lc=mixB(LA,A,B);float hv=texture(uNoise,vec3(P.xz*.7,.1)).g;
  lc*=mix(vec3(.75,.8,.9),vec3(1.2,1.08,.8),hv);
  vec3 lt3=clamp(lc/(lum(lc)+.005)/vec3(1.5,.89,.32),vec3(.35),vec3(2.2));
  vec3 a0=t0.rgb*.72*mix(vec3(1.),lt3,.4),a1=mix(t1.rgb*.36,gc*(lum(t1.rgb)*4.),.62)*mix(.75,1.4,smoothstep(12.,110.,dist)),a2=mix(t2.rgb*.42,vec3(.075,.12,.022)*lum(t2.rgb)*5.,.55);
  vec3 a3=mix(t3.rgb,vec3(lum(t3.rgb)),.5)*1.05*mix(vec3(1.),vec3(.42,.46,.30),sat(can*.7+A.r*.6+B.r*.4));
  vec3 mudc=mix(vec3(.10,.08,.055),vec3(.2,.17,.12),smoothstep(.2,1.,P.y)*.6)*lum(t4.rgb)*4.,a4=mix(mudc,t4.rgb*.62,trail*(1.-mud));
  vec3 alb=hh.x*a0+hh.y*a1+hh.z*a2+hh.w*a3+h4*a4;
  alb*=.82+.36*n1;
  {float pe=B.g*smoothstep(.06,.55,can+(n2-.5)*.5)*(1.-rock);if(pe>.02){float k=texture(uNoise,vec3(P.xz*2.9,.3)).g*.45+texture(uNoise,vec3(P.xz*11.3,.6)).g*.55;alb=mix(alb,vec3(.70,.44,.50)*(.65+.6*k),smoothstep(.60-.24*pe,.74-.22*pe,k)*.9);}} // a drift of petals under the cherries
  vec2 d=(nr.xy*2.-1.)*mix(1.,.45,fm);vec3 M=normalize(N+(hh.w>.5?(abs(N.x)>abs(N.z)?vec3(0.,d.y,d.x):vec3(d.x,d.y,0.)):vec3(d.x,0.,d.y))*1.05);
  float ao=mix(1.,nr.a*(.55+.6*H),.85*(1.-fm*.5))*(1.-.62*sat(can));
  float rough=mix(.5,1.,nr.b);
  // wet ground and standing puddles
  float wt=max(uWet,smoothstep(.75,.15,P.y));
  float pud=smoothstep(.0,.07,uPool*.50-.42+(n2-.54)*.9+(n1-.54)*.7+(.5-H)*.2-slope*7.+trail*.06)*(1.-hh.w)*step(.06,P.y);
  alb*=1.-.5*wt*(1.-hh.w*.4);rough=mix(rough,.5,wt*.8);
  if(pud>.01){vec2 rp=uRain>.02&&dist<40.?rings(P.xz,uRain).xy*.5:vec2(0.);M=normalize(mix(M,vec3(-rp.x,1.,-rp.y),pud));alb*=1.-.5*pud;rough=mix(rough,.07,pud);ao*=1.-.68*pud;}
  float loc=smoothstep(.3,.75,A.a+(n1-.5)*.4)*smoothstep(.45,1.35,P.y+(n2-.5)*1.7+(hv-.5)*.9);float sn=snowMask(P,normalize(N+vec3(d.x,1.4,d.y)),max(loc,smoothstep(70.,115.,P.y+n1*30.)))*(1.-mud*.8)*(1.-trail*.4*(1.-t4.a))*smoothstep(.5,.2,slope);pud*=1.-smoothstep(.1,.6,sn);
  float sp=pow(texture(uNoise,P*4.1).g,6.);
  alb=mix(alb,vec3(.82,.86,.93),sn);rough=mix(rough,.62-sp*.3,sn);M=normalize(mix(M,normalize(N+vec3(n2-.5,0.,texture(uNoise,vec3(P.xz*.09,.1)).r-.5)*.35),sn));ao=mix(ao,1.-.4*sat(can),sn);
  float vis=sunVis(P,N,dz)*mix(gsh,1.,sn);if(dist>150.)vis*=mix(1.,1.-.75*sat(can),smoothstep(150.,190.,dist));
  if(P.y<0.){vec2 q=P.xz*.55;float c1=texture(uNoise,vec3(q*.23+uTime*.012,uTime*.05)).g,c2=texture(uNoise,vec3(q*.31-uTime*.01,uTime*.043+.5)).g;vis*=.55+pow(sat(1.-abs(c1-c2)*4.5),4.)*2.6*exp(P.y*.35);alb*=.7;}
  gl_FragColor=vec4(shade(P,M,alb,rough,0.,alb,ao,vis),1.+pud);
  #endif
}`)});
}

// ---------------------------------------------------------------- grass and flowers
// Blades grow in clumps that share height, lean and tint. Each blade is a bent curve with a rounded cross-section,
// a midrib, a dry tip, and light glowing through it.
// Plants scattered round the camera: the three quarters of them that are out of view stop here, before any real work
const OFF=/*glsl*/`{float m=1.4;vec4 q=projectionMatrix*viewMatrix*vec4(b.x,hAt(b),b.y,1.);if(q.w<-m||abs(q.x)>q.w+projectionMatrix[0][0]*m||abs(q.y)>q.w+projectionMatrix[1][1]*m){gl_Position=vec4(2.,2.,2.,0.);return;}}`;
export function grassMaterial(U,o){
  return new THREE.ShaderMaterial({uniforms:{...U,uR:{value:o.radius},uIn:{value:o.inner||0},uW:{value:o.width}},defines:o.flower?{FLOWER:1}:{},side:THREE.DoubleSide,blending:THREE.NoBlending,
  vertexShader:inc(/*glsl*/`
attribute vec4 iS;uniform float uR,uIn,uW;varying vec3 vP,vN,vS,vC,vC2;varying vec4 vT;varying float vX,vD0;
#include_common
const vec3 GC[6]=vec3[6](vec3(.075,.115,.028),vec3(.17,.155,.045),vec3(.135,.175,.042),vec3(.13,.14,.07),vec3(.085,.135,.035),vec3(.085,.165,.032));
void main(){
  vec2 b=uCam.xz+(fract(iS.xy-uCam.xz/(2.*uR))-.5)*2.*uR;vec3 r=hash32(iS.xy*917.),r2=hash32(iS.yx*531.+3.);
  ${OFF}
  // nearest clump centre
  const float CS=.62;vec2 g0=floor(b/CS),cc=b;float cd=9.;vec3 ch=vec3(.5);for(int j=-1;j<=1;j++)for(int i=-1;i<=1;i++){vec2 id=g0+vec2(i,j);vec3 h=hash32(id);vec2 c=(id+.15+.7*h.xy)*CS;float d2=dot(c-b,c-b);if(d2<cd){cd=d2;cc=c;ch=hash32(id+91.7);}}
  #ifndef FLOWER
  b=mix(b,cc,.30*(.4+ch.x));
  #endif
  float d=distance(b,uCam.xz);
  vec4 A=textureLod(uBA,bUV(b),0.),B=textureLod(uBB,bUV(b),0.);vec4 nt=textureLod(uNr,nUV(b),0.);
  float y=hAt(b);vec3 gn=nAt(b);float bo=A.a,cl=textureLod(uNoise,vec3(b*.035,.5),0.).r,dry=textureLod(uNoise,vec3(b*.019+.3,.8),0.).r;
  float den=dot(A,vec4(.26,.42,.95,.22))+B.r*.8+B.g*1.05;
  #ifdef FLOWER
  den=(A.b*.5+B.g*.75+A.g*.08)*smoothstep(.45,.62,cl);
  #else
  den*=mix(.85,1.3,smoothstep(.3,.6,cl))*(.85+.55*ch.y);
  #endif
  den*=1.-.6*B.b*(1.-B.g*.6);den*=smoothstep(.93,.6,nt.z)*smoothstep(.35,.95,y)*smoothstep(.76,.88,gn.y)*smoothstep(90.,60.,y);
  float ed=smoothstep(uR,uR*.72,d)*(uIn>0.?smoothstep(uIn*.72,uIn,d):1.);
  float snw=max(uSnow,smoothstep(.3,.75,bo)*.8);den*=1.-.8*smoothstep(.3,.8,snw);float keep=step(iS.z,den)*step(.02,ed)*step(snw*.93,fract(iS.z*37.)*.55+smoothstep(.45,.62,textureLod(uNoise,vec3(b*.21,.7),0.).r)*.6);
  float ht=(A.r*.26+A.g*.36+A.b*.50+A.a*.26+B.r*.72+B.g*mix(.31,.17,B.b))*(.45+.55*iS.w+.5*ch.z)*(.6+.8*cl)*ed*(1.-.45*snw);
  float dead=step(.90-.12*dry,r2.x),stalk=step(.955,r2.y)*step(.25,A.b+B.g+B.r+A.g);
  float a=(ch.x*6.283)+(r.x-.5)*3.6;vec2 dir=vec2(cos(a),sin(a));dir=normalize(dir+normalize(b-cc+1e-4)*.7);
  float g=gust(b),st=uWind.z;float t=position.y;
  #ifdef FLOWER
  ht=(ht*.8+.12)*1.05;float fl=step(1.5,abs(position.z));t=fl>.5?1.:t;stalk=1.;dead=0.;
  #endif
  ht*=mix(1.,1.5,stalk);keep*=1.-step(d,1.05)*step((uCam.y-y)*.6,ht); // no blade right in front of the lens
  float bend=mix(.25+.85*r.y*r.y+.35*ch.y,.18,stalk)+dead*.35+snw*.5;
  float flut=sin(uTime*(2.6+r.z*2.8)+r.x*20.+b.x*1.7)*.10*(.3+g);
  vec2 lean=dir*bend+uWind.xy*st*(g*1.15+.10)+(uWind.xy+dir.yx*.4)*st*flut*1.4;
  float ll=length(lean);vec2 ld=lean/max(ll,.001);ll=min(ll,1.5);
  vec3 p1=vec3(ld.x*ll*.18,.62,ld.y*ll*.18),p2=vec3(ld.x*sin(min(ll,1.45)),max(cos(min(ll,1.45)*.95),.12),ld.y*sin(min(ll,1.45)));
  vec3 cu=(2.*(1.-t)*t*p1+t*t*p2)*ht,tn=normalize(2.*(1.-t)*p1+2.*t*(p2-p1)+vec3(0.,.001,0.));
  vec3 p=vec3(b.x,y-.02,b.y);vec3 vw=normalize(uCam-p);vec2 sd=normalize(vec2(-ld.y,ld.x)+vec2(-dir.y,dir.x)*.5),vs=normalize(vec2(vw.z,-vw.x));
  sd=normalize(mix(sd,vs*sign(dot(sd,vs)+.001),.35));vec3 S=vec3(sd.x,0.,sd.y);
  float prof=mix((1.-pow(t,2.2))*(.72+.5*t),.22+1.5*smoothstep(.68,.80,t)*smoothstep(1.03,.9,t),stalk);
  #ifdef FLOWER
  prof=.35;
  #endif
  float wd=uW*prof*(.65+.7*r.y),mw=d*uPix*.55*step(t,.97);wd=max(wd,mw);
  p+=cu+S*position.x*wd;
  vec3 N=normalize(cross(S,tn));if(N.y<0.)N=-N;
  vN=normalize(mix(N,gn,smoothstep(10.,55.,d)*.8+.12));vS=S;vX=position.x;
  vC=GC[0]*A.r+GC[1]*A.g+GC[2]*A.b+GC[3]*A.a+GC[4]*B.r+GC[5]*B.g;
  vC*=mix(vec3(.72,.86,.85),vec3(1.32,1.10,.82),sat(ch.z*.55+r.z*.3+(dry-.5)*1.1+.1));vC=mix(vC,vec3(.24,.185,.085),max(dead*.85,stalk*.55*t));
  vC2=mix(vC*vec3(1.25,1.2,1.),vec3(.30,.24,.10),.18+.35*r2.z*smoothstep(.45,.7,dry));
  if(r2.z<.34*B.g*smoothstep(.06,.5,B.b))vC2=vec3(.74,.50,.57); // petals caught in the grass
  vT=vec4(t,snw,B.b,stalk*.5);vD0=smoothstep(.15,.75,den);
  #ifdef FLOWER
  if(fl>.5){vec2 q=position.xy;p=vec3(b.x,y-.02,b.y)+cu;p+=vec3(q.x,abs(q.x)*abs(q.y)*.3+length(q)*.22,q.y)*.036*(.7+r.y*.7);
    vC=r.z<.5?vec3(.85,.82,.75):r.z<.78?vec3(.82,.48,.03):vec3(.42,.18,.68);if(length(q)<.1)vC=vec3(.75,.38,.02);vC2=vC;vT.w=1.;vX=0.;vN=normalize(vec3(q.x*.4,1.,q.y*.4));}
  #endif
  vP=p;gl_Position=projectionMatrix*viewMatrix*vec4(p,1.);if(keep<.5)gl_Position=vec4(2.,2.,2.,0.);
}`),fragmentShader:inc(/*glsl*/`
varying vec3 vP,vN,vS,vC,vC2;varying vec4 vT;varying float vX,vD0;
#include_common
void main(){
  float t=vT.x,fl=step(.75,vT.w),d=distance(vP,uCam),nr=smoothstep(16.,5.,d);
  vec3 N=normalize(vN+vS*vX*.75*(1.-fl)),V=normalize(uCam-vP);if(dot(N,V)<-.15)N=normalize(N+V*.6);
  vec3 alb=mix(mix(vec3(.16,.13,.07),vC*vec3(.62,.60,.55),vD0),mix(vC,vC2,t),smoothstep(0.,.55,t));alb=mix(alb,vec3(.30,.235,.12),smoothstep(.82,1.,t)*.45*(1.-fl));
  float rib=smoothstep(.22,.0,abs(vX))*(1.-fl)*nr;alb*=1.-.28*rib;alb*=1.+.10*nr*sin(vX*16.);
  alb=mix(alb,vec3(.78,.83,.9),vT.y*smoothstep(.15,.9,t)*.85)*(1.-.25*uWet);
  float rt=mix(.55,.16,vD0),ao=mix(rt,1.,smoothstep(0.,.75,t))*(1.-.5*vT.z);ao=mix(ao,1.,fl);
  float vis=sunVis(vP,uL,ign(gl_FragCoord.xy))*mix(rt+.14,1.,smoothstep(0.,.65,t));
  sheen=mix(.5,1.,uWet);
  gl_FragColor=vec4(shade(vP,N,alb,mix(mix(.50,.62,vT.z),.47,uWet),.95*(1.-.35*rib),alb*vec3(1.25,1.35,.48),ao,vis),1.);
}`)});
}

// ---------------------------------------------------------------- fallen leaves: curled, overlapping, a few afloat
const SPOT=/*glsl*/`vec2 b=uCam.xz+(fract(iS.xy-uCam.xz/(2.*uR))-.5)*2.*uR;${OFF}vec3 r=hash32(iS.xy*733.),r2=hash32(iS.yx*419.+7.);float d=distance(b,uCam.xz);
  vec4 A=textureLod(uBA,bUV(b),0.),B=textureLod(uBB,bUV(b),0.);vec4 nt=textureLod(uNr,nUV(b),0.);float y=hAt(b);vec3 gn=nAt(b);float ed=smoothstep(uR,uR*.75,d)*(uIn>0.?smoothstep(uIn*.75,uIn,d):1.),snw=max(uSnow,smoothstep(.3,.75,A.a)*.9);
  vec3 T=normalize(vec3(gn.y,-gn.x,0.)),Bt=cross(T,gn);`;
export function litterMaterial(U,o){
  return new THREE.ShaderMaterial({uniforms:{...U,uR:{value:o.radius},uIn:{value:o.inner||0}},side:THREE.DoubleSide,alphaToCoverage:true,blending:THREE.NoBlending,
  vertexShader:inc(/*glsl*/`
attribute vec4 iS;uniform float uR,uIn;varying vec3 vP,vN,vC;varying vec2 vU;varying float vL,vA;
#include_common
void main(){${SPOT}
  float n=textureLod(uNoise,vec3(b*.11,.25),0.).r,can=B.b;
  float k=r.x,L,ce=floor(r2.y*15.99);vec3 c=vec3(1.);float sz,den;float pm=A.g,pb=pm+A.b,pr=pb+A.r+A.a,pw=pr+B.r;
  if(k<pm){L=r2.z<.62?12.:r2.z<.8?13.:23.;sz=.085;den=1.15;}
  else if(k<pb){if(r2.z<.5){L=14.;sz=.08;den=.7;}else{L=13.;sz=.046;den=.8;ce=floor(r2.y*(r2.z<.85?5.99:12.99));c=vec3(.95,.95,1.);}}
  else if(k<pr){L=14.;sz=.085;den=.62*A.r/(A.r+A.a+.01)+.18;}
  else if(k<pw){L=13.;sz=.055;den=.5;ce=6.+floor(r2.y*5.99);}
  else{L=15.;ce=-1.;sz=.015;den=1.5;c=mix(vec3(.72,.40,.47),vec3(.86,.66,.70),r.y);}
  den*=smoothstep(.02,.42,can+(n-.45)*.55)*mix(1.,.72,smoothstep(.7,.9,nt.z))*smoothstep(.62,.8,gn.y);
  float wat=step(y,.0);den*=mix(smoothstep(.0,.35,y),.16*smoothstep(-2.6,-.4,y),wat);
  float keep=step(iS.z,den)*step(.02,ed)*step(snw,.55+.2*r.z);
  sz*=(.65+.7*r2.x)*(uIn>0.?1.5:1.);float a=r.z*6.283,ca=cos(a),sa=sin(a);vec2 q=position.xz;
  float cu=(r2.y-.25)*.95*(1.-wat),cv=(r2.x-.4)*.7*(1.-wat);float h=cu*q.x*q.x*.55+cv*q.y*q.y*.4+q.x*(r.y-.5)*.75*(1.-wat)+q.y*(r2.z-.5)*.75*(1.-wat);
  vec3 ln=normalize(vec3(-(cu*1.1*q.x+(r.y-.5)*.75),1.,-(cv*.8*q.y+(r2.z-.5)*.75)));
  vec2 w=mat2(ca,sa,-sa,ca)*q;vec2 ln2=mat2(ca,sa,-sa,ca)*ln.xz;vec3 X=T,Z=Bt;
  if(wat>.5){X=vec3(1.,0.,0.);Z=vec3(0.,0.,1.);gn=vec3(0.,1.,0.);b+=uWind.xy*sin(uTime*.2+r.x*30.)*.25;}
  float lift=.006+.028*r2.z*r2.z+sz*.30*(abs(r.y-.5)+abs(r2.z-.5));vec3 p=vec3(b.x,wat>.5?.012:y+lift,b.y)+(X*w.x+Z*w.y+gn*h)*sz;
  float g=gust(b);p+=(gn*.6+vec3(uWind.x,0.,uWind.y))*pow(max(g-.62,0.)*2.6,2.)*uWind.z*sz*(q.y+1.)*.5*step(.7,r2.x)*(.6+.4*sin(uTime*13.+r.x*40.));
  vN=normalize(X*ln2.x+Z*ln2.y+gn*ln.y);vP=p;vC=c*(.6+.6*r2.x);if(ce>=0.){vC*=mix(vec3(.75),vec3(.34,.25,.2),step(r.y,.38));vU=(vec2(mod(ce,4.),3.-floor(ce/4.))+q*.48+.5)/4.;}else vU=q*.5+.5;vL=L;vA=mix(1.,.45,sat(can*.8))*mix(.55,1.,sat(lift*28.));
  gl_Position=projectionMatrix*viewMatrix*vec4(p,1.);if(keep<.5)gl_Position=vec4(2.,2.,2.,0.);
}`),fragmentShader:inc(/*glsl*/`
uniform highp sampler2DArray uLeaf,uLeafN;varying vec3 vP,vN,vC;varying vec2 vU;varying float vL,vA;
#include_common
${bump}
void main(){float L=floor(vL+.5);vec4 t=texture(uLeaf,vec3(vU,L));vec2 q=vU*float(textureSize(uLeaf,0).x);float lod=max(0.,.5*log2(max(dot(dFdx(q),dFdx(q)),dot(dFdy(q),dFdy(q)))));
  float a=t.a*(1.+lod*.15);a=clamp((a-.45)/max(fwidth(a),.0001)+.5,0.,1.);if(a<.08)discard;vec4 rl=texture(uLeafN,vec3(vU,L));
  vec3 N=normalize(vN),V=normalize(uCam-vP);N=normalize(mix(N,bumpN(vP,N,vU,(rl.rg*2.-1.)*1.2),exp(-lod*.2)));if(dot(N,V)<0.)N=normalize(N-1.2*dot(N,V)*V);
  vec3 alb=L==15.?vC*mix(.45,1.45,t.r):vC*pow(t.rgb,vec3(2.2));alb=mix(alb,vec3(.10,.06,.03),smoothstep(.55,.75,texture(uNoise,vP*2.3).r)*.45);
  alb*=1.-.45*uWet;float vis=sunVis(vP,normalize(vec3(0.,1.,0.)),ign(gl_FragCoord.xy));
  sheen=mix(.25,1.,uWet);
  gl_FragColor=vec4(shade(vP,N,alb,mix(.55,.38,uWet),.45*rl.b,alb*vec3(1.3,1.,.6),vA,vis),a);}`)});
}
// ---------------------------------------------------------------- twigs, stones, mushrooms, cones, clover
export function debrisMaterial(U,o){
  return new THREE.ShaderMaterial({uniforms:{...U,uR:{value:o.radius},uIn:{value:0}},defines:{K:o.k},side:THREE.DoubleSide,blending:THREE.NoBlending,
  vertexShader:inc(/*glsl*/`
attribute vec4 iS;attribute float aC;uniform float uR,uIn;varying vec3 vP,vN,vC,vO;varying float vK,vA;
#include_common
void main(){
  ${SPOT}float n=textureLod(uNoise,vec3(b*.07+.2,.45),0.).r,n2=textureLod(uNoise,vec3(b*.31,.15),0.).r,can=B.b,den=0.,sz=1.;vec3 c=vec3(.1),c2=c;vec3 s3=vec3(1.);
#if K==0
  den=.12+can*1.1;sz=.12+.42*r.x*r.x;s3=vec3(1.,.8+.5*r.y,1.);c=mix(vec3(.10,.07,.05),vec3(.24,.19,.14),r.z);den*=smoothstep(.95,.7,nt.z);
#elif K==1
  den=(.10+smoothstep(.52,.66,n)*.8+smoothstep(1.8,.4,abs(y-.6))*.6)*(1.-B.r*.8);sz=.012+.075*pow(r.x,4.)+.012*r.y;c=mix(vec3(.55,.5,.44),vec3(1.1,1.05,.95),r.z);
#elif K==2
  den=smoothstep(.56,.66,n)*smoothstep(.5,.62,n2)*(A.r+A.g+A.b*.6+B.r*.5)*sat(can*1.6+.2)*smoothstep(.8,.5,nt.z);sz=.045+.075*r.x;float ty=hash12(floor(b*.22));c=vec3(.50,.44,.34);c2=ty<.35?vec3(.48,.05,.025):ty<.7?vec3(.36,.19,.075):vec3(.55,.42,.24);
#elif K==3
  den=(A.r*.7+A.a*.9)*sat(can*1.4);sz=.035+.03*r.x;c=vec3(.055,.03,.018);c2=vec3(.26,.14,.07);
#else
  den=smoothstep(.44,.58,n)*(A.r*1.15+A.b*.6+B.r*.35+A.g*.25+B.g*.3)*smoothstep(.75,.45,nt.z);sz=.045+.055*r.x;s3.y=.8+.6*r.y;c=mix(vec3(.045,.085,.018),vec3(.075,.125,.028),r.z);c2=c*1.45;
#endif
  den*=smoothstep(.4,.8,y)*smoothstep(.6,.82,gn.y);float keep=step(iS.z,den)*step(.02,ed)*step(snw,K==1||K==0?.8:.35);
  float a=r2.x*6.283;mat2 Ro=mat2(cos(a),sin(a),-sin(a),cos(a));vec3 q=position*s3,m=normal;
#if K==3
  q=vec3(q.y-.5,q.x+.3,q.z);m=vec3(m.y,m.x,m.z);
#elif K==2
  q.x+=q.y*q.y*(r.z-.5)*.35;
#elif K==4
  q.xz+=uWind.xy*q.y*uWind.z*(gust(b)*.35+.06*sin(uTime*3.+r.x*20.));
#endif
  q.xz=Ro*q.xz;m.xz=Ro*m.xz;vec3 p=vec3(b.x,y,b.y)+(T*q.x+gn*q.y+Bt*q.z)*sz*mix(.3,1.,ed);
#if K==2||K==4
  p=vec3(b.x,y-.004,b.y)+(T*q.x*.0+vec3(q.x,q.y,q.z))*sz*mix(.3,1.,ed);vN=normalize(m);
#else
  vN=normalize(T*m.x+gn*m.y+Bt*m.z);
#endif
  vC=mix(c,c2,aC);vK=aC;vO=position*(K==1?1.3:3.)+r*9.;vA=mix(1.,.5,sat(can*.8))*mix(.35,1.,sat(q.y*(K==0?14.:K==4?1.1:1.8)+.15));vP=p;gl_Position=projectionMatrix*viewMatrix*vec4(p,1.);if(keep<.5)gl_Position=vec4(2.,2.,2.,0.);
}`),fragmentShader:inc(/*glsl*/`
uniform highp sampler2DArray uBark;varying vec3 vP,vN,vC,vO;varying float vK,vA;
#include_common
void main(){vec3 N=normalize(vN),V=normalize(uCam-vP);float n=texture(uNoise,vO*.7).r;vec3 alb=vC*(.55+.9*n);float ro=.85,tr=0.;
#if K==1
  vec4 st=texture(uBark,vec3(vO.xz*.35+vO.y*.3,8.));st=mix(st,texture(uBark,vec3(vO.xy*.3,4.)),.5);alb=vC*pow(st.rgb,vec3(2.2))*1.15;
#endif
#if K==2
  if(dot(N,V)<0.)N=-N;ro=mix(.8,.35,vK);alb=mix(alb,vec3(.7,.66,.55),smoothstep(.60,.66,texture(uNoise,vO*1.9).g)*step(.8,vK)*step(vC.g,.1)*.9);tr=.15;
#elif K==4
  if(dot(N,V)<0.)N=normalize(N-1.4*dot(N,V)*V);tr=.85;ro=.5;
#elif K==1
  N=normalize(N+(vec3(n,texture(uNoise,vO*.7+.3).r,texture(uNoise,vO*.7+.6).r)-.5)*.9);
#endif
  alb*=1.-.45*uWet;float vis=sunVis(vP,N,ign(gl_FragCoord.xy));gl_FragColor=vec4(shade(vP,N,alb,mix(ro,.3,uWet*.7),tr,alb*vec3(1.2,1.3,.5),vA,vis),1.);}`)});
}
