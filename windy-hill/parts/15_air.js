/* gulls */
S.bird = [COMMON+`
layout(location=0) in vec3 aP;layout(location=3) in vec4 i0;layout(location=4) in vec4 i1; // pos,size | heading,phase,flap,bank
out vec3 vC;out vec3 vW;
void main(){
  float s=sign(aP.x),r=abs(aP.x),f=sin(i1.y)*i1.z;
  float a1=f*.75+.18,a2=f*.55*cos(.7)-.30*i1.z*cos(i1.y)-.12;
  vec3 p=vec3(0.,0.,aP.z);float in1=min(r,.5),o=max(0.,r-.5);
  p.x=s*(in1*cos(a1)+o*cos(a1+a2));p.y=in1*sin(a1)+o*sin(a1+a2)+aP.y;
  float b=i1.w;p.xy=mat2(cos(b),sin(b),-sin(b),cos(b))*p.xy;
  float h=i1.x;p.xz=mat2(cos(h),sin(h),-sin(h),cos(h))*p.xz;
  vW=i0.xyz+p*i0.w;gl_Position=uVP*vec4(vW,1.);
  vC=mix(vec3(1.,.99,.95),vec3(.22,.27,.34),smoothstep(.80,.86,r));
  vC=mix(vC,vC*vec3(.72,.82,.92),step(.0,-f)*.8);
}`, COMMON+GBUF+`
in vec3 vC;in vec3 vW;void main(){put(fogIt(light(vC,.95),vW),vec3(0,1,0),.0);}`];

/* seed fluff by day, fireflies by night */
S.mote = [COMMON+`
out vec2 vU;flat out vec2 vK;
void main(){
  vec3 r=rnd3(uvec3(gl_InstanceID,7,3)),s=rnd3(uvec3(gl_InstanceID,17,9));
  float nt=smoothstep(.08,.18,uSun.w);vec3 box=vec3(46.,9.,46.);
  vec3 p=r*box;p.xz+=uWind.xy*uWind.w*(.35+.3*s.x)*mix(1.,.08,nt);
  p+=vec3(sin(uCam.w*(.3+s.y)+s.z*6.),sin(uCam.w*(.5+s.x)+s.y*6.)*.6,cos(uCam.w*(.35+s.z)+s.x*6.))*mix(.6,1.3,nt);
  p.xz=mod(p.xz-uCam.xz,box.xz)-box.xz*.5+uCam.xz;
  vec2 tq=p.xz-vec2(-296.,216.);p.y=max(hGrad(p.xz).x,dot(tq,tq)<900.?7.6:-40.)+.3+mod(p.y,box.y)*mix(1.,.28,nt);
  vec2 q=vec2[6](vec2(-1,-1),vec2(1,-1),vec2(1,1),vec2(-1,-1),vec2(1,1),vec2(-1,1))[gl_VertexID];
  float bl=pow(sat(sin(uCam.w*(.8+s.x)+s.y*30.)*.5+.5),3.);
  float sz=mix(.009+.012*s.z,.10,nt),d=distance(p,uCam.xyz),s0=sz;
  sz=max(sz,d*uRight.w*1.5);
  float lo=smoothstep(.45,.25,uSun.y)*(1.-nt)*pow(sat(dot(normalize(p-uCam.xyz),uSun.xyz)),3.);sz*=1.+lo*.8;
  vK=vec2(mix((.9+lo*.6)*smoothstep(1.,3.,d)*smoothstep(15.+lo*12.,9.+lo*8.,d)*smoothstep(.12*(1.-lo),.75*(1.-lo*.5),s0/sz),bl,nt),nt);vU=q;
  gl_Position=uVP*vec4(p+(uRight.xyz*q.x+uUp.xyz*q.y)*sz,1.);
}`, COMMON+GBUF+`
in vec2 vU;flat in vec2 vK;
void main(){float r=length(vU);if(r>1.)discard;
  float a=mix(smoothstep(1.,.3,r),pow(1.-r,2.)*1.6,vK.y)*vK.x;
  oC=vec4(mix(vec3(1.,.99,.94)*cSun.rgb,vec3(.95,1.,.45),vK.y),a);oN=vec4(0.);
}`];

/* sky: reads the painted cloud panorama as fields and cuts the flat tones here, at screen resolution */
const TRI=`void main(){vec2 p=vec2((gl_VertexID<<1)&2,gl_VertexID&2);vU=p;gl_Position=vec4(p*2.-1.,ZZ,1.);}`;
S.sky = [COMMON+`out vec2 vU;`+TRI.replace('ZZ','1.'), COMMON+GBUF+`
uniform sampler2D tPA,tPB;in vec2 vU;
const float E0=-.035,E1=1.05;
vec4 pano(vec2 uv){return mix(textureLod(tPA,uv,0.),textureLod(tPB,uv,0.),uMisc.w);}
void main(){
  vec4 h=uIVP*vec4(vU*2.-1.,1.,1.);vec3 d=normalize(h.xyz/h.w-uCam.xyz);
  float el=asin(clamp(d.y,-1.,1.)),az=atan(d.x,-d.z);
  // wash, with the faint banding of a brushed gradient
  float br=(texture(tNoise,vec2(az*.6,el*3.)).b-.5)*.05;
  float e=max(0.,el)+br*smoothstep(0.,.2,el);
  vec3 c=mix(cHor.rgb,cMid.rgb,smoothstep(-.01,.24,e));c=mix(c,cTop.rgb,smoothstep(.14,.72,e));
  float sd=max(0.,dot(d,uDisc.xyz));
  c+=cSun.rgb*vec3(1.,.8,.55)*(pow(sd,8.)*.10+pow(sd,60.)*.22)*uDisc.w;
  c=mix(c,vec3(1.,.98,.86),smoothstep(.99935,.99955,sd)*uDisc.w);
  // stars
  if(uSun.w>.01&&el>0.){
    vec2 g=vec2(az*cos(el),el)*46.;vec2 id=floor(g);vec3 r=rnd3(uvec3(ivec3(id,3)+9000));
    float tw=.6+.4*sin(uCam.w*(1.+r.z*3.)+r.x*40.);
    float q=length(fract(g)-.2-.6*r.xy);c+=vec3(.85,.92,1.)*smoothstep(.055*r.z+.012,.0,q)*tw*uSun.w*step(.35,r.z)*smoothstep(.02,.3,el);
    float mw=texture(tNoise,vec2(az*.35+el*.3,el*.4)).r;c+=vec3(.10,.13,.22)*smoothstep(.5,.8,mw)*uSun.w*.5;
  }
  float ra=az-uMisc.z,line=0.;
  // torn cirrus, two flat values
  float hi=smoothstep(.10,.30,el);
  if(el>.03){
    vec2 s=d.xz/(d.y+.22);float R=.5;s=mat2(cos(R),sin(R),-sin(R),cos(R))*s;s.x-=uCam.w*.0011;
    float wa=texture(tNoise,s*.13).r;
    float w1=texture(tNoise,s*vec2(.17,1.05)+wa*.10).b,w2=texture(tNoise,s*vec2(.75,2.9)+.4).r;
    float w=w1*.50+w2*.30+wa*.20,fw=fwidth(w)+.003;
    c=mix(c,mix(cMid.rgb,cC2.rgb,.62),smoothstep(.635-fw,.635+fw,w)*hi*.62);
    c=mix(c,mix(cC2.rgb,cC1.rgb,.45),smoothstep(.69-fw,.69+fw,w)*hi*.72);
  }
  vec2 uv=vec2(ra/6.2831853+.5,(el-E0)/(E1-E0));
  if(uv.y>.002&&uv.y<.998){
    vec2 jig=(texture(tNoise,vec2(ra*7.,el*7.)).rb-.5)*.0016;   // dry-brush wobble on every contour
    vec4 k=pano(uv+jig*vec2(.35,1.));
    float a=smoothstep(.40,.60,k.a);
    if(a>0.){
      float n=texture(tNoise,vec2(ra,el)*9.).b-.5,n2=texture(tNoise,vec2(ra,el)*2.3).r-.5;
      float v=k.r+n*.055+n2*.05,fw=clamp(fwidth(v)*.7,.004,.03);
      vec3 q=cC4.rgb;
      q=mix(q,cC3.rgb,smoothstep(.27-fw,.27+fw,v));
      q=mix(q,cC2.rgb,smoothstep(.41-fw,.41+fw,v));
      q=mix(q,mix(cC2.rgb,cC1.rgb,.55),smoothstep(.53-fw,.53+fw,v));
      q=mix(q,cC1.rgb,smoothstep(.62-fw,.62+fw,v));
      q=mix(q,cC0.rgb,smoothstep(.72-fw,.72+fw,v));
      // broken pen line where a billow turns away
      float pen=smoothstep(.25,.09,k.b)*smoothstep(.47,.60,texture(tNoise,vec2(ra,el)*5.+.5).r);
      if(uUp.w<.5||uUp.w>1.5)q=mix(q,mix(cInk.rgb,cC4.rgb,.55),pen*.62*(1.-k.g));
      vec3 air=mix(cHor.rgb,cC2.rgb,.35);
      q=mix(q,air,smoothstep(.05,1.,k.g)*.92);
      float rimS=pow(sd,14.)*uDisc.w;q+=cSun.rgb*vec3(.30,.20,.08)*rimS*(1.-k.b);
      if(uUp.w>4.5)q=k.rgb;
      c=mix(c,q,a);line=max(pen,smoothstep(.5,.0,abs(k.a-.5)*2.)*smoothstep(.45,.55,texture(tNoise,vec2(ra,el)*4.).b))*a*(1.-k.g*.8);
    }else if(uUp.w>4.5)c=vec3(0.);
  }
  c=mix(c,mix(cFog.rgb,cHor.rgb,.5),smoothstep(.045,-.01,el));
  if(uUp.w>1.5&&uUp.w<2.5)c=mix(vec3(1.,.985,.93),cInk.rgb,line*.8);
  oC=vec4(c,1.);oN=vec4(.5,.5,.5,0.);
}`];

/* cloud painter: sphere-traced towers of metaballs with cauliflower displacement, baked tile by tile */
S.cloud = [`#version 300 es
out vec2 vU;`+TRI.replace('ZZ','0.'), `#version 300 es
precision highp float;precision highp int;precision highp sampler2D;precision highp sampler3D;
in vec2 vU;out vec4 o;
uniform sampler2D tLobes;uniform sampler3D tN3;uniform vec4 uB;uniform vec3 uL; // time, clouds, px angle
const int NL=16;const float E0=-.035,E1=1.05;
vec4 L[NL];vec4 I;vec3 SD;
float bump(vec3 p){return clamp((textureLod(tN3,p,0.).r-.52)*2.1,0.,1.);}
float smin(float a,float b,float k){float h=max(k-abs(a-b),0.)/k;return min(a,b)-h*h*k*.25;}
float body(vec3 p){
  float d=1e9;for(int i=0;i<NL;i++){vec4 s=L[i];if(s.w<=0.)break;d=smin(d,length(p-s.xyz)-s.w,I.y*.045);}
  return d;
}
float map(vec3 p,int oct){
  float S=I.y;vec3 q=p+I.z*937.;                          // S = cloud size in metres
  float g=textureLod(tN3,q/(S*2.1),0.).g-.5,d=body(p+SD*g*S*.30);   // the towers lean this way and that on their way up
  if(d>S*.24)return d-S*.16;
  q.y-=uB.x;q+=g*S*.10;
  d-=S*.098*(bump(q/(S*1.30))-.45);
  d-=S*.074*(bump(q.zxy/(S*.60)+.31)-.45);
  if(oct>2)d-=S*.030*(bump(q.yzx/(S*.31)+.57)-.45);
  if(oct>3)d-=S*.009*(bump(q/(S*.145)+.13)-.45);
  float fl=I.x-p.y+S*.10*(bump(q/(S*.8))-.5);              // soft flat base
  float k=S*.10,h=max(k-abs(d-fl),0.)/k;
  return max(d,fl)+h*h*k*.25;
}
// tetrahedral gradient in a loop: one inlined copy of map() keeps Direct3D compile times sane
vec3 nrm(vec3 p,float e,int oct){vec3 n=vec3(0.);
  for(int i=0;i<4;i++){vec3 k=2.*vec3(float(((i+3)>>1)&1),float((i>>1)&1),float(i&1))-1.;n+=k*map(p+k*e,oct);}return normalize(n);}
void main(){
  float az=(vU.x-.5)*6.2831853,el=mix(E0,E1,vU.y);
  vec3 rd=vec3(sin(az)*cos(el),sin(el),-cos(az)*cos(el));
  o=vec4(.5,1.,1.,0.);int nc=int(uB.y);
  for(int c=0;c<nc;c++){
    vec4 B=texelFetch(tLobes,ivec2(0,c),0);
    float b=dot(B.xyz,rd),q=dot(B.xyz,B.xyz)-b*b;if(b<0.||q>B.w*B.w)continue;
    float hh=sqrt(B.w*B.w-q),t=max(0.,b-hh),t1=b+hh;
    I=texelFetch(tLobes,ivec2(1,c),0);SD=normalize(vec3(-B.z,0.,B.x));
    for(int i=0;i<NL;i++)L[i]=texelFetch(tLobes,ivec2(i+2,c),0);
    float best=1e9,bt=t;bool hit=false;
    for(int i=0;i<84;i++){
      float d=map(rd*t,4),r=d/(t*uB.z);
      if(r<best){best=r;bt=t;}
      if(r<.35){hit=true;break;}
      t+=max(d*.62,t*uB.z*.5);if(t>t1)break;
    }
    if(!hit&&best>2.5)continue;
    vec3 p=rd*bt;float S=I.y;
    vec3 n=nrm(p,S*.006,4),m=nrm(p,S*.05,2);
    float occ=0.;for(int i=1;i<=4;i++){float s=S*.075*float(i*i)*.62;occ+=sat_(1.-map(p+uL*s+m*S*.02,2)/(s*.55))*.25;}
    float ao=sat_(map(p+n*S*.05,3)/(S*.05));
    float hy=sat_((p.y-I.x)/(S*.9));
    float lam=dot(normalize(n*.75+m*.45),uL);
    float v=.37+.38*lam-.27*occ+.20*(ao-.62)+.10*hy+.05*n.y;
    // light bleeding through thin edges when the sun stands behind
    v+=.16*pow(sat_(dot(rd,uL)),6.)*(1.-sat_(-dot(n,rd)));
    float dist=length(p.xz);
    float hz=sat_(1.-exp(-max(0.,dist-6500.)/16000.));
    hz=max(hz,smoothstep(.17,.0,asin(rd.y))*.75*(.35+.65*hz));
    hz+=.42*(1.-smoothstep(.0,.30,hy));
    float cov=hit?1.:.5*(1.-best/2.5);
    if(cov>o.a)o=vec4(sat_(v),sat_(hz),sat_(-dot(normalize(n+m*.9),rd)),cov);
    if(hit)break;
  }
}`.replace(/sat_/g,'sat').replace('float bump(','float sat(float x){return clamp(x,0.,1.);}\nfloat bump(')];

