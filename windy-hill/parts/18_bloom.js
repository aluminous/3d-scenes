/* flowers near enough to have petals. The page picks them with the same dice as S.flower, so one turns into the other */
S.bloom=[COMMON+SHADOW+LATT+`
layout(location=3) in vec4 i0;layout(location=4) in vec4 i1; // x, z, height, seed | size, tint, openness, base height or -1000
uniform int uKind;                                           // 0 poppy, 1 daisy or cornflower, 2 bud or seed head, 3 water lily
out vec3 vW;out vec3 vN;out vec3 vP;flat out vec4 vK;flat out float vL;
const float PI=3.14159;
vec3 q0;float op,sd;
// a point of a petal in the frame of the flower: y up its axis, sizes in radii. u across, v outward, a its bearing, w its whorl
vec3 petal(float u,float v,float a,float w){
  vec3 s=h3(ivec3(int(a*50.),int(w),int(sd*999.)),3);float r,y,b;
  if(uKind==0){
    v*=1.-.17*pow(abs(u),3.)+.030*sin(u*8.+s.x*20.)+.018*sin(u*21.+s.y*30.);b=a+u*mix(.98,.86,w)*(1.-.12*v);
    float cup=mix(1.55,.50,op)*(1.+.25*(s.z-.5));r=v*mix(.70,1.,op);y=cup*(.10*v+.52*v*v)+.03*w+v*v*(.030*sin(b*15.+s.x*9.)+.022*sin(b*27.+s.y*9.))+.10*v*v*u*u*(s.x-.3);
  }else if(uKind==3){
    float l=mix(1.,.62,w/2.);b=a;float wd=.34*l*pow(max(sin(PI*pow(v,.72)),0.),.75);r=v*l*mix(.95,.55,w/2.);y=.05+l*(mix(.12,.75,w/2.)*v+mix(.10,.32,w/2.)*v*v)+u*u*wd*.45;return vec3(sin(b)*r+cos(b)*u*wd,y,cos(b)*r-sin(b)*u*wd);
  }else if(i1.y>.72){                                        // cornflower: trumpets with toothed mouths
    v*=1.-.20*(.5+.5*cos(u*9.42))*smoothstep(.5,1.,v);b=a+(s.x-.5)*.25;float wd=mix(.05,.30,pow(v,1.6));r=v*(.85+.3*s.y);y=.30*v+.12*(s.z-.3)*v;return vec3(sin(b)*r+cos(b)*u*wd,y-u*u*wd*.35,cos(b)*r-sin(b)*u*wd);
  }else{                                                     // daisy
    b=a+(s.x-.5)*.10;float wd=.125*pow(sin(PI*(.10+.78*v)),.55);r=.16+v*(.80+.10*s.y);y=.10+mix(.55,.02,op)*v-.16*v*v*s.z;return vec3(sin(b)*r+cos(b)*u*wd,y-u*u*.02,cos(b)*r-sin(b)*u*wd);
  }
  return vec3(sin(b)*r,y,cos(b)*r);
}
vec3 dome(float a,float v,float rc,float hc){float t=v*PI*.5;return vec3(sin(a)*sin(t)*rc,hc*cos(t),cos(a)*sin(t)*rc);}
vec3 urn(float a,float v,float pod){float r,y;if(pod<.5){r=.34*pow(sin(PI*clamp(v,0.,1.)),.72);y=mix(-.05,1.05,v);}else{r=v<.78?.10+.27*sin(PI*pow(v/.78,1.25)*.86):v<.86?.20:.36;y=v<.86?v*1.0:.90+(v-.86)*.4;if(v>.97)r=0.;}return vec3(sin(a)*r,y,cos(a)*r);}
void main(){
  gl_Position=vec4(2.,2.,2.,1.);vW=vN=vP=vec3(0.);vK=vec4(0.);vL=0.;
  sd=i0.w;op=i1.z;vec3 s=h3(ivec3(int(sd*4096.),7,uKind),5),hg=hGrad(i0.xy),w=windAt(i0.xy);bool water=i1.w>-999.;
  float d=eyeTo(i0.xy,hg.x),win=water?1.:1.-smoothstep(6.2,7.2,d);if(win<.02)return;
  float h=i0.z*win,R=i1.x*win;vec3 up=vec3(0,1,0),root=vec3(i0.x,water?i1.w:hg.x-.02,i0.y);
  vec3 C=vec3(i0.x,root.y+h,i0.y);if(!water){C.xz+=(w.xy*.55+sin(uCam.w*2.6+s.z*6.28)*.05)*h;C.y-=dot(w.xy,w.xy)*.16*h;}else C.xz+=.02*vec2(sin(uCam.w*.5+s.x*9.),cos(uCam.w*.4+s.y*9.));
  bool bud=uKind==2&&i1.y<.55;
  vec3 A=water?normalize(up+vec3(s.x-.5,0.,s.y-.5)*.25):normalize(up+vec3(w.x,0.,w.y)*.55+uSun.xyz*.38+vec3(s.x-.5,0.,s.y-.5)*.85);
  if(bud){A=normalize(-up+vec3(s.x-.5,0.,s.y-.5)*.7+vec3(w.x,0.,w.y)*.3);C+=vec3(cos(s.z*6.28),0.,sin(s.z*6.28))*.035;}
  vec3 E1=normalize(cross(A,abs(A.y)<.95?up:vec3(1,0,0))),E2=cross(E1,A);
  int id=gl_VertexID,k=id%6;vec2 c=vec2(k==1||k==2||k==4?1.:0.,k==2||k==4||k==5?1.:0.);
  vec3 P,N;
  if(id<72){                                                 // the stem
    if(water)return;float t=1.-pow(1.-(float(id/6)+c.y)/12.,1.5),q=1.-t;vec3 a=root,b=root+up*h*.55,e=bud?C+up*.12:C-A*h*.24,g=C;
    P=q*q*q*a+3.*q*q*t*b+3.*q*t*t*e+t*t*t*g;vec3 T=normalize(q*q*(b-a)+2.*q*t*(e-b)+t*t*(g-e)+1e-5),V=normalize(P-uCam.xyz),S_=normalize(cross(V,T));
    float r=max(.0019*(1.2-.35*t)*(uKind==1?.75:1.),distance(P,uCam.xyz)*uRight.w*.5),fz=uKind==1?1.:2.6;P+=S_*(c.x*2.-1.)*r*fz;N=S_*(c.x*2.-1.)*.8-V*.6;vP=vec3((c.x*2.-1.)*fz,t*h/.0022,0.);
  }else{
    id-=72;int q=id/6;vec3 L,L1,L2;const float e=.012;
    int np=uKind==0?720:uKind==1?252:uKind==3?1152:0;
    if(id<np){
      float a,u,v,wh=0.,m;
      if(uKind==0){int p=q/30,i=q%30;u=(float(i%6)+c.x)/3.-1.;v=(float(i/6)+c.y)/5.;wh=float(p/2);a=float(p%2)*PI+wh*1.5708+s.z*6.28;}
      else if(uKind==3){int p=q/8,i=q%8;u=float(i%2)+c.x-1.;v=(float(i/2)+c.y)/4.;wh=float(p/8);a=float(p%8)*.7854+wh*.39+s.z;}
      else{int p=q/3,i=q%3;float n=i1.y>.72?9.:14.;if(float(p)>=n)return;u=c.x*2.-1.;v=(float(i)+c.y)/3.;a=float(p)*6.28318/n+s.z;}
      v=max(v,.004);L=petal(u,v,a,wh);L1=petal(u+e,v,a,wh)-L;L2=petal(u,v+e,a,wh)-L;vP=vec3(u,v,1.);
    }else{
      id-=np;q=id/6;int nv=uKind==2?6:3;if(q>=8*nv)return;float a=(float(q%8)+c.x)*.785398,v=(float(q/8)+c.y)/float(nv);
      #define BODY(a,v) (uKind==2?urn(a,v,i1.y<.55?0.:1.):uKind==0?dome(a,v,.17,.30)+vec3(0.,.02,0.):uKind==3?dome(a,v,.22,.22)+vec3(0.,.08,0.):i1.y>.72?dome(a,v,.20,.40):dome(a,v,.25,.20)+vec3(0.,.05,0.))
      L=BODY(a,v);L1=BODY(a+e,v)-L;L2=BODY(a,min(v+e,1.))-L;if(dot(L1,L1)<1e-9)L1=vec3(cos(a),0.,-sin(a))*e;vP=vec3(a,v,uKind==2?3.:2.);
    }
    vec3 n=normalize(cross(L2,L1)+vec3(0.,1e-7,0.));mat3 M=mat3(E1,A,E2);P=C+M*L*R;N=M*n;
  }
  gl_Position=uVP*vec4(P,1.);vW=P;vN=N;vK=vec4(float(uKind),i1.y,s.x,R);
  vL=shadowAt(C+up*.05)*mix(.3,1.,cloudShadeV(i0.xy));
}`,COMMON+GBUF+LATT+`
in vec3 vW;in vec3 vN;in vec3 vP;flat in vec4 vK;flat in float vL;
void main(){
  vec3 n=normalize(vN),V=normalize(uCam.xyz-vW);if(dot(n,V)<0.)n=-n;
  float d=distance(vW,uCam.xyz),px=d*uRight.w/vK.w,u=vP.x,v=vP.y,line=0.,thin=0.;int part=int(vP.z+.5),kd=int(vK.x+.5);vec3 c;   // px: a pixel, in radii of the flower
  float al=1.;
  if(part==0){c=mix(vec3(.38,.48,.19),vec3(.54,.62,.27),step(.1,dot(n,uSun.xyz)));thin=.45;
    float s=abs(u)-1.;if(s>0.){float sd=u>0.?0.:.5,k=v*.55+sd-s*.35,w=(1.-s/1.6)*(.5+.5*h3(ivec3(int(floor(k)),int(sd*2.),3),8).x);al=cov(abs(fract(k)-.5)*1.8,.16*step(.12,w),fwidth(v)+.08)*step(s,w*1.6);c=vec3(.62,.66,.40);thin=1.;if(al<.05)discard;}}   // the stem of a poppy is hairy, and the hairs catch the light
  else if(part==1){thin=1.;
    float fan=abs(fract(u*(kd==0?6.5:kd==3?2.5:1.5)+.5)-.5)/(kd==0?6.5:kd==3?2.5:1.5)*v;
    if(kd==0){c=mix(vec3(.74,.10,.07),vec3(.93,.24,.11),smoothstep(.20,.62,v));c=mix(c,vec3(.98,.43,.18),step(.80,vK.y)*.75);
      float wv=sin(u*8.+vK.z*9.)*.6+sin(u*17.+v*3.+vK.z*20.)*.4;c*=mix(.80,1.06,smoothstep(-.12,.02,wv+(v-.55)*.9));c=mix(c,c*1.16+vec3(.03,.06,.03),smoothstep(.02,.05,v-.86-.035*sin(u*11.+vK.z*30.)));   // crumpled silk, in two tones, with a pale hem
      float bl=smoothstep(.27,.22,v+.05*sin(u*7.)+.02*sin(u*19.));c=mix(c,vec3(.13,.05,.11),bl);thin*=1.-bl*.8;line=cov(fan,.0032,px)*smoothstep(.02,.008,px)*.42*smoothstep(1.,.55,v)+.30*cov(1.-v,.010,px)*smoothstep(.03,.01,px);}
    else if(kd==3){c=mix(vec3(.97,.70,.74),vec3(.99,.95,.92),smoothstep(.95,.35,v+vK.z*.4));line=cov(fan,.004,px)*.25;}
    else if(vK.y>.72){c=mix(vec3(.25,.28,.68),vec3(.36,.47,.88),smoothstep(.3,.6,v));line=cov(fan,.006,px)*.35;}
    else{c=mix(vec3(.90,.90,.80),vec3(.99,.99,.95),smoothstep(.1,.35,v));line=cov(abs(abs(u)-.42),.05,px*7.)*.20*smoothstep(.95,.6,v);thin=.8;}
  }else if(part==2){
    if(kd==0){c=mix(vec3(.46,.50,.26),vec3(.15,.09,.14),smoothstep(.45,.55,v+.10*sin(u*8.)));line=smoothstep(.6,.9,cos(u*8.))*step(v,.45)*.7;}
    else if(kd==3)c=mix(vec3(.96,.76,.22),vec3(.90,.55,.14),step(.4,fract(u*2.5+v*3.)));
    else if(vK.y>.72)c=mix(vec3(.30,.20,.52),vec3(.44,.32,.70),step(.5,fract(u*2.6+v*2.)));
    else{c=mix(vec3(.90,.62,.10),vec3(1.,.80,.20),step(.5,fract(u*2.55+floor(v*5.)*.5)));c*=mix(1.,.80,smoothstep(.7,1.,v));}
  }else if(vK.y<.55){c=mix(vec3(.33,.43,.18),vec3(.50,.58,.27),smoothstep(.4,.45,.5+.5*sin(u*2.+1.)));line=cov(abs(fract(u*2.2+v*1.7)-.5)*.3,.006,px)*.5+cov(abs(sin(u*.5))*.3,.012,px)*.8;c=mix(c,vec3(.93,.28,.13),smoothstep(.10,.05,abs(sin(u*.5)))*step(.62,vK.z)*step(.25,v));}   // some buds have begun to split
  else{c=mix(vec3(.55,.54,.33),vec3(.70,.67,.44),step(.5,fract(u*1.2732)));c=mix(c,vec3(.45,.38,.26),step(.86,v));line=cov(abs(fract(u*1.2732)-.5)*.25,.006,px)*.6;}
  // petals let the light through: from below they glow
  float nl=dot(n,uSun.xyz),front=smoothstep(.0,.05,nl),tl=smoothstep(.0,.30,-nl)*thin*(1.-uSun.w);
  vec3 col=light(c*mix(1.,.86,smoothstep(.5,.45,nl)*front),front*vL);col+=c*c*vec3(1.35,1.05,.80)*cSun.rgb*tl*vL*.95;
  if(part==0){float s=smoothstep(.35,.95,abs(u))*smoothstep(-.25,.35,nl);col=mix(col,vec3(.66,.74,.34)*cSun.rgb*mix(.55,1.,vL),s*.8*(1.-uSun.w));}
  col=mix(col,cInk.rgb*.4+col*.25,line);
  put(fogIt(col,vW),n,part==0?.10:part==1?.62:.7);oC.a=al;
}`];
