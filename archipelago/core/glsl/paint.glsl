// Kuwahara filter: each pixel takes the calmest neighbouring patch, like a flat brush mark
uniform sampler2D tG; uniform float uBrush; uniform vec4 uMa,uMb; out vec4 o;
vec4 h4(vec3 p){ vec4 q=fract(vec4(p.xyzx)*vec4(.1031,.1030,.0973,.1099)); q+=dot(q,q.wzxy+33.33); return fract((q.xxyz+q.yzzw)*q.zywx); }
vec3 heavens(vec3 c,vec3 rd,float vis){
  float px=uTan.y*2./uCan.y, mn=max(1.,uCan.y/850.), mv=uNight*smoothstep(-.03,.02,uMoon.y); vec3 M=uMoon, mx=normalize(cross(vec3(0,1,0),M)), my=cross(M,mx);
  const float MR=.040; vec2 m=vec2(dot(rd,mx),dot(rd,my))/MR; float r=length(m), front=step(0.,dot(rd,M)), disc=front*smoothstep(1.+px/MR,1.-px/MR,r)*smoothstep(.0,.35,mv);
  if(uDark>.01){
    vec3 d=rotS(rd), sx=rotS(uR), sy=rotS(uU), a=abs(d); float f, band=galaxy(d).x; vec2 u; if(a.x>a.y&&a.x>a.z){ f=d.x>0.?0.:1.; u=d.yz/a.x; } else if(a.y>a.z){ f=d.y>0.?2.:3.; u=d.xz/a.y; } else { f=d.z>0.?4.:5.; u=d.xy/a.z; }
    float dens=pow(1.+dot(u,u),-1.5), ext=smoothstep(.0,.30,rd.y), wash=1.-.7*mv*exp(-acos(clamp(dot(rd,M),-1.,1.))*3.); vec3 st=vec3(0);
    for(int k=0;k<3;k++){ float N=k==0?10.:k==1?34.:92.; vec2 i=floor(u*N); vec4 h=h4(vec3(i+200.,f*7.+float(k)*31.)), g=h4(vec3(i.yx+300.,f*11.+float(k)*17.+3.));
      float pr=(k==0?.55:k==1?.60+.5*band:.34+1.6*band)*dens*1.7; if(h.z>pr) continue; vec2 v=(i+.22+.56*h.xy)/N; vec3 e=f<1.?vec3(1,v):f<2.?vec3(-1,v):f<3.?vec3(v.x,1,v.y):f<4.?vec3(v.x,-1,v.y):f<5.?vec3(v,1):vec3(v,-1); e=normalize(e)-d;
      vec2 w=vec2(dot(e,sx),dot(e,sy))/px/mn; float mag=pow(h.w,k==0?4.:2.4), b=k==0?.38+1.1*mag:k==1?.20+.62*mag:.10+.34*mag, sz=k==0?.72+.85*mag:k==1?.62+.28*mag:.56, r2=dot(w,w);   // a few brilliant ones, many faint, uncountable dust
      float tw=1.+mix(.75,.28,smoothstep(.1,.8,rd.y))*(k==2?.5:1.)*(.6*sin(uT*(2.3+5.*g.x)+g.y*40.)+.4*sin(uT*(6.1+7.*g.y)+g.x*40.));
      float s=exp(-r2/(sz*sz)); if(k==0) s+=mag*(.16*exp(-sqrt(r2)*.42)+.38*(exp(-abs(w.x)*2.2-abs(w.y)*.30)+exp(-abs(w.y)*2.2-abs(w.x)*.30))*smoothstep(.35,1.,mag));             // the brightest get a small cross of light
      vec3 tc=g.z<.55?mix(vec3(.66,.79,1.),vec3(.93,.96,1.),g.w):g.z<.85?vec3(1.,.95,.84):mix(vec3(1.,.80,.56),vec3(1.,.66,.50),g.w); float when=float(k)*.26+.22*(1.-mag); st+=tc*s*b*max(tw,.12)*smoothstep(when,when+.24,uDark); }
    c+=(1.-c)*min(st*1.3*ext*wash*(1.-disc)*vis,1.);
    if(uMa.w>.01){ vec3 e=uMb.xyz-uMa.xyz, w=rd-uMa.xyz; float q=clamp(dot(w,e)/dot(e,e),0.,1.), dd=length(w-e*q)/px/mn; c+=(1.-c)*vec3(1.1,1.15,1.2)*uMa.w*vis*pow(1.-q,1.4)*exp(-dd*dd/(2.2-1.6*q)); }  // now and then, a shooting star
  }
  if(disc>0.){ float z=sqrt(max(0.,1.-r*r)); vec3 nn=vec3(m,z); vec2 s=m/(1.+z*.55); // painted seas, a few rayed craters, a thin shadow on one limb
    float a1=textureLod(tN,s*.115+vec2(.31,.62),1.).r, a2=textureLod(tN,s*.42+.2,1.).a, sea=smoothstep(.47,.57,a1+(a2-.5)*.22+.05*s.x), cr=0.; for(int k=0;k<4;k++){ vec4 h=h4(vec3(float(k)+3.,7.,1.)); vec2 e=s-(h.xy-.5)*1.15; cr+=smoothstep(.16,.02,length(e))*(.4+.6*h.z); }
    float lt=smoothstep(-.12,.42,dot(nn,normalize(vec3(-.62,.30,.60)))); vec3 mc=mix(vec3(1.,.985,.93),vec3(.70,.75,.86),sea*.62)+cr*.10; mc*=(.90+.10*z)*mix(.30,1.,lt); mc=mix(mc,mc*vec3(1.,.80,.56),smoothstep(.22,.0,M.y));
    c=mix(c,min(mc,1.),disc*vis*smoothstep(.0,.05,rd.y)); }
  return c; }
// The sums of the colours along a spoke, and of their squares, as differences from the middle: small numbers, which short floats hold well.
mat2x3 spoke(int k,vec2 uv,vec3 mid){ float a=(float(k)+.35)*.3927; vec2 d=vec2(cos(a),sin(a))*1.15*(uBrush/uRes); mat2x3 s=mat2x3(0.); for(int i=1;i<4;i++){ float w=1.25-.2*float(i); vec3 c=textureLod(tG,uv+d*float(i),0.).rgb-mid; s+=mat2x3(c*w,c*c*w); } return s; }
void main(){ vec2 uv=gl_FragCoord.xy/uCan; vec3 best=vec3(0),av=vec3(0),mid=textureLod(tG,uv,0.).rgb; float tw=0.;
  mat2x3 last=spoke(15,uv,mid), a=last;
  for(int k=0;k<8;k++){ // eight round sectors, each made of three neighbouring spokes and sharing the outer two
    mat2x3 b=spoke(2*k,uv,mid), c=last; if(k<7) c=spoke(2*k+1,uv,mid); const float n=1.2+3.*2.55; vec3 m=(a[0]+b[0]+c[0])/n, s=abs((a[1]+b[1]+c[1])/n-m*m); a=c; av+=m; float v=s.r+s.g+s.b, w=1./(1e-5+pow(v*300.,3.)); best+=m*w; tw+=w; }
  vec3 c=mid+best/tw*.62+clamp(av*-.11875,-.15,.15); float vis=textureLod(tG,uv,0.).a; if(vis>.004&&uNight>.01){ vec3 rd=ray(uv); if(rd.y>0.) c=heavens(c,rd,vis); } vec2 q=uv-.5; c*=1.-dot(q,q)*.28;
  o=vec4(c+(ign(gl_FragCoord.xy)-.5)/200.,1); }
