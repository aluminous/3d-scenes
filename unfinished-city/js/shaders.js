'use strict';
/* ---------------------------------------------------------------------------
   shaders.js : how the city becomes a drawing
     SURFACE  what each pixel is, plus the pencil strokes lying on its surface
     LINE     every edge as a drawn stroke: wobble, pressure, overshoot, taper
     PEOPLE   the crowd, straight from the sketchbook sheet
     AO/MIST  soft occlusion; haze and light shafts lifted out with an eraser
     PAGE     light -> tone -> graphite catching on paper tooth
--------------------------------------------------------------------------- */
{
  const COMMON = /* glsl */`
uint pcg(uint v){uint s=v*747796405u+2891336453u;uint w=((s>>((s>>28u)+4u))^s)*277803737u;return (w>>22u)^w;}
float h1(int a){return float(pcg(uint(a)))*2.3283064e-10;}
float h2(ivec2 c,int s){return float(pcg(uint(c.x)+pcg(uint(c.y)+pcg(uint(s)))))*2.3283064e-10;}
float n1(float x){float i=floor(x),f=x-i;f=f*f*(3.-2.*f);int k=int(i);return mix(h1(k),h1(k+1),f);}
uvec4 pcg4(uvec4 v){uvec4 s=v*747796405u+2891336453u;uvec4 w=((s>>((s>>28u)+4u))^s)*277803737u;return (w>>22u)^w;}
/* h2 at four corners at once: they share most of the sum */
float n2(vec2 p,int s){vec2 i=floor(p),f=p-i;f=f*f*(3.-2.*f);ivec2 c=ivec2(i);uint k=uint(c.y)+pcg(uint(s)),x=uint(c.x);
  vec4 h=vec4(pcg4(uvec4(x,x+1u,x,x+1u)+uvec4(uvec2(pcg(k)),uvec2(pcg(k+1u)))))*2.3283064e-10;vec2 m=mix(h.xz,h.yw,f.x);return mix(m.x,m.y,f.y);}
float sat(float x){return clamp(x,0.,1.);}
uniform vec2 uNF;uniform vec3 uAir;
/* haze pools low between the towers and thins with height; returns what survives */
float airT(float w,float y){float a=exp(-max(uAir.z,0.)/430.),b=exp(-max(y,0.)/430.),d=(y-uAir.z)/430.;
  return exp(-w*w/(w+170.)*(uAir.x*(abs(d)<.02?.5*(a+b):(a-b)/d)+uAir.y));}
float lin(float d){return uNF.x*uNF.y/(uNF.y-d*(uNF.y-uNF.x));}
/* the last stretch before the edge of the world, where towers would otherwise pop up */
float edgeOf(float w){return smoothstep(uNF.y,uNF.y*.92,w);}
/* when, in the making of the drawing, something this far away gets drawn */
float turnOf(float w){return sat(log2(max(w,24.)/24.)/7.2);}
`;

  const PACK = /* glsl */`
vec2 octE(vec3 n){n/=abs(n.x)+abs(n.y)+abs(n.z);vec2 e=n.y>=0.?n.xz:(1.-abs(n.zx))*vec2(n.x>=0.?1.:-1.,n.z>=0.?1.:-1.);return e*.5+.5;}
vec3 octD(vec2 e){e=e*2.-1.;vec3 n=vec3(e.x,1.-abs(e.x)-abs(e.y),e.y);if(n.y<0.)n.xz=(1.-abs(n.zx))*vec2(n.x>=0.?1.:-1.,n.z>=0.?1.:-1.);return normalize(n);}
`;

  /* The city is one table of numbers. An instance is a group of 64 faces,
     strokes, people or leaves: which copy of the tile, and where its rows begin. */
  const TABLE = /* glsl */`
uniform usampler2D uCity;uniform vec3 uOrg;uniform float uPeriod;layout(location=0) in vec3 iG;
uvec4 row(int i){return texelFetch(uCity,ivec2(i&2047,i>>11),0);}
vec3 here(){return vec3(iG.x,0.,iG.y)*uPeriod+uOrg;}
vec4 four(uint a){return vec4(a&255u,(a>>8)&255u,(a>>16)&255u,a>>24);}
vec4 fourS(uint a){return max(vec4(ivec4(a<<24,a<<16,a<<8,a)>>24)/127.,-1.);}
`;
  /* only what crosses the border may run on past it: does what reaches from here to there lie wholly beyond? */
  const BORDER = /* glsl */`
uniform vec4 uFrame;uniform vec2 uRes;uniform float uPx;
bool outside(vec2 lo,vec2 hi){return uFrame.x>0.&&(any(lessThan(hi,uFrame.xy*uPx))||any(greaterThan(lo,uRes-uFrame.zw*uPx)));}
`;

  /* ---------------- surfaces ---------------- */
  const SURFACE_VS = COMMON + '\n#ifdef INST\n' + /* glsl */`
layout(location=0) in vec3 aP;layout(location=1) in vec2 aUV;layout(location=2) in vec4 aN;layout(location=3) in vec4 aM;
layout(location=4) in vec4 iP;layout(location=5) in vec4 iR;
vec3 rot(vec3 p){p=vec3(p.x,p.y*iR.w-p.z*iR.z,p.y*iR.z+p.z*iR.w);return vec3(p.x*iR.x+p.z*iR.y,p.y,-p.x*iR.y+p.z*iR.x);}
` + '#else\n' + TABLE + '#endif\n' + /* glsl */`
uniform mat4 uVP;out vec2 vUV;out vec3 vN;out vec3 vR;flat out vec4 vM;
void main(){
#ifdef INST
  vec3 r=rot(aP*iP.w)+iP.xyz;vN=rot(aN.xyz);
#else
  int i=int(iG.z+.5)+gl_VertexID*2;uvec4 a=row(i),b=row(i+1);
  vec3 r=uintBitsToFloat(a.xyz)+here();vN=fourS(a.w).xyz;vec2 aUV=uintBitsToFloat(b.xy);vec4 aM=four(b.z);
#endif
  vR=r;vUV=aUV;vM=aM;gl_Position=uVP*vec4(r,1.);
}`;

  /* The pattern book. p is metres across/up the surface, f is metres per
     reference pixel. Returns ink, extra tone, and a mask for glowing windows. */
  const FACADE = /* glsl */`
uniform float uPx,uTime,uNight;uniform sampler2D uStrokes,uSigns;
float ln(float d,float f,float w){float a=.5/uPx;return 1.-smoothstep(w*.5-a,w*.5+a,abs(d)/f);}
float vis(float s,float f){return smoothstep(4.,11.,s/f);}
float rep(float x,float s,float f,float w){return ln((fract(x/s+.5)-.5)*s,f,w)*vis(s,f);}
/* uneven divisions: id, low edge, high edge */
vec3 cells(float x,float s,int k){float q=x/s,i=floor(q+.5),b=i+.6*(h1(int(i)*7+k)-.5);
  if(q<b){float a=i-1.+.6*(h1((int(i)-1)*7+k)-.5);return vec3(i-1.,a*s,b*s);}
  float c=i+1.+.6*(h1((int(i)+1)*7+k)-.5);return vec3(i,b*s,c*s);}
float inBox(vec2 q,vec2 a,vec2 b,vec2 f){vec2 e=min(q-a,b-q)/f;return smoothstep(-.6,.6,min(e.x,e.y));}
float boxLine(vec2 q,vec2 a,vec2 b,vec2 f,float w){vec2 lo=q-a,hi=b-q;float inx=step(0.,min(lo.x,hi.x)+f.x),iny=step(0.,min(lo.y,hi.y)+f.y);
  return max(max(ln(lo.x,f.x,w),ln(hi.x,f.x,w))*iny,max(ln(lo.y,f.y,w),ln(hi.y,f.y,w))*inx);}

vec3 panels(vec2 p,int S,vec2 f,vec2 big,float busy){
  float ink=0.,add=0.,win=0.;
  vec3 cy=cells(p.y,big.y,S);int R=int(cy.x)*31+S*17;
  float w=mix(.55,1.7,h1(R+5))*big.x;vec3 cx=cells(p.x+h1(R)*200.,w,R);
  vec2 lo=vec2(cx.y-h1(R)*200.,cy.y),hi=vec2(cx.z-h1(R)*200.,cy.z),sz=hi-lo,q=p-lo;
  vec2 e=min(q,sz-q);ink=max(ln(e.x,f.x,.95)*vis(sz.x,f.x),ln(e.y,f.y,.95)*vis(sz.y,f.y))*.75;
  int C=int(cx.x)*131+R*7;float c=h1(C)/busy;add=(h1(C+1)-.5)*.1;
  if(c<.16){float n=2.+floor(h1(C+2)*4.);ink=max(ink,rep(q.y,sz.y/n,f.y,.8)*.55);}
  else if(c<.3){ink=max(ink,rep(q.x,3.2,f.x,.8)*.6);add+=.05;}
  else if(c<.44){vec2 a=sz*vec2(.18+.2*h1(C+3),.2+.3*h1(C+4)),b=a+sz*vec2(.3+.2*h1(C+5),.16+.2*h1(C+6));
    float m=inBox(q,a,b,f),v=vis(min(b.x-a.x,b.y-a.y),max(f.x,f.y));ink=max(ink,boxLine(q,a,b,f,1.)*v);
    float s=rep(q.y-a.y,1.7,f.y,.9);ink=max(ink,s*m*.8);add+=m*.22*v;}
  else if(c<.56){vec2 g=vec2(3.4,4.4),u=q/g;ivec2 k=ivec2(floor(u));vec2 t=fract(u);float on=step(.35,h2(k,C));
    vec2 lim=step(g*.5,q)*step(q,sz-g*.5);float m=inBox(t*g,g*vec2(.22,.24),g*vec2(.78,.72),f)*on*lim.x*lim.y,v=vis(3.4,max(f.x,f.y));
    ink=max(ink,m*v*.82);win=m*v;add+=.08*(1.-v);}
  else if(c<.66){float o=min(sz.x,sz.y)*.09+.6;ink=max(ink,boxLine(q,vec2(o),sz-o,f,.85)*vis(o*3.,max(f.x,f.y))*.6);}
  else if(c<.73){vec2 a=vec2(sz.x*(.2+.5*h1(C+3)),sz.y*.12),b=a+vec2(min(2.6,sz.x*.2),sz.y*(.3+.4*h1(C+4)));
    ink=max(ink,inBox(q,a,b,f)*.85*vis(5.,f.x));}
  else if(c<.79){ink=max(ink,ln((q.y-q.x*sz.y/sz.x)*.7,max(f.x,f.y),.8)*.6);}
  return vec3(ink,add,win);
}

vec3 facade(int t,vec2 p,int S,vec2 f){
  float ink=0.,add=0.,win=0.,fm=max(f.x,f.y);
  if(t==13)return vec3(0.);
  if(t==1){vec3 a=panels(p,S,f,vec2(26.,30.),1.);ink=a.x;add=a.y;win=a.z;}
  else if(t==2){ /* lit floors in uneven groups */
    vec3 g=cells(p.y,46.,S);float y=p.y-g.y,H=g.z-g.y;vec2 c=vec2(3.6,4.4);ivec2 k=ivec2(floor(p/c));vec2 u=fract(p/c)*c;
    float band=step(6.,y)*step(y,H-5.),on=step(.22+.3*h1(int(g.x)+S),h2(k,S)),v=vis(3.6,fm);
    float m=inBox(u,c*vec2(.18,.22),c*vec2(.8,.74),f)*band;win=m*on*v;ink=m*on*v*.8;add=band*.13*(1.-v*.7);
    ink=max(ink,max(ln(y,f.y,1.),ln(H-y,f.y,1.))*.7*vis(H,f.y));ink=max(ink,rep(p.x,14.4,f.x,.8)*band*.4);
  }else if(t==3){ /* fluting: each rib has its own shaded side */
    float s=f.x>1.1?21.:5.25,x=fract(p.x/s);add=(smoothstep(.0,.12,x)-smoothstep(.42,.5,x))*.17;
    ink=rep(p.x,s,f.x,.85)*.7;vec3 g=cells(p.y,58.,S);ink=max(ink,max(ln(p.y-g.y,f.y,1.),ln(p.y-g.y-2.4,f.y,.8)*vis(2.4,f.y))*.8);
    if(h1(int(g.x)*3+S)>.6)add+=.07;
  }else if(t==4){ /* deep concrete grid */
    vec2 c=vec2(7.2,5.8);ivec2 k=ivec2(floor(p/c));vec2 u=fract(p/c)*c;float v=vis(5.8,fm);
    float m=inBox(u,vec2(1.),c-vec2(1.),f);float d=smoothstep(c.y,1.,u.y)*.35+smoothstep(1.,c.x,u.x)*.15;
    ink=boxLine(u,vec2(1.),c-vec2(1.),f,.8)*v*.8;add=m*(.62-d)*v+(1.-v)*.2;win=m*v*step(.62,h2(k,S));
  }else if(t==5){ /* storeys, with runs of dark glass */
    float s=f.y>.9?20.:5.;float j=floor(p.y/s),y=fract(p.y/s)*s;vec3 g=cells(p.x,17.,int(j)*13+S);
    float on=step(.62,h2(ivec2(int(g.x),int(j)),S));vec2 q=vec2(p.x-g.y,y);
    float m=inBox(q,vec2(.6,s*.24),vec2(g.z-g.y-.6,s*.74),f)*on*vis(s,f.y);
    ink=max(rep(p.y,s,f.y,.8)*.55,m*.72);win=m;add=on*.05;ink=max(ink,rep(p.x,51.,f.x,.8)*.4);
  }else if(t==6){ /* coffered underside */
    float u=fract(p.x/9.)*9.,v=fract(p.y/7.5)*7.5,a=vis(7.5,fm);vec2 q=vec2(u,v);
    float m=inBox(q,vec2(.9),vec2(8.1,6.6),f);ink=boxLine(q,vec2(.9),vec2(8.1,6.6),f,.9)*a*.85;
    add=m*(.1+.16*h2(ivec2(floor(p/vec2(9.,7.5))),S))*a;ink=max(ink,rep(p.x,54.,f.x,1.4)*.9);
  }else if(t==7){ /* strata and fractures */
    vec2 a=vec2(p.x*.86+p.y*.5,p.y*.86-p.x*.5);float wob=n2(p*.06,S)*9.;vec3 g=cells(a.x+wob,15.,S);
    float r=n2(a*vec2(.09,.045)+7.,S+3);ink=max(ln(a.x+wob-g.y,fm,1.)*smoothstep(.45,.62,r),0.)*vis(15.,fm)*.9;
    vec3 h=cells(a.y-wob*.7,9.,S+9);ink=max(ink,ln(a.y-wob*.7-h.y,fm,.9)*smoothstep(.55,.7,n2(a*vec2(.05,.12),S+5))*vis(9.,fm)*.7);
    add=(h1(int(g.x)*3+int(h.x)*5+S)-.4)*.16;
  }else if(t==8){ /* paving, left nearly bare */
    vec3 g=cells(p.x,17.,S);ink=ln(p.x-g.y,f.x,.8)*vis(17.,f.x)*.42*step(.3,h1(int(g.x)+S*3));
    vec3 h=cells(p.y,9.,S+4+int(g.x));ink=max(ink,ln(p.y-h.y,f.y,.75)*vis(9.,f.y)*.3*step(.45,h1(int(h.x)*3+int(g.x)*5+S)));
  }else if(t==9){ /* coachwork: u along the car, v up its side */
    float y=p.y;float x=fract(p.x/2.7)*2.7;float dr=fract(p.x/13.5)*13.5;
    float band=smoothstep(-.5,.5,(y-2.35)/f.y)*smoothstep(-.5,.5,(3.75-y)/f.y);float v=vis(2.7,f.x);
    float post=ln(x-1.35,f.x,1.6)*v*.8;ink=band*(.86-post*.7);win=band*(1.-post);
    ink=max(ink,max(ln(y-1.35,f.y,.8),ln(y-4.35,f.y,.7))*.7*vis(1.5,f.y));
    float d=inBox(vec2(dr,y),vec2(5.6,.75),vec2(7.5,4.),f);ink=max(ink*(1.-d),boxLine(vec2(dr,y),vec2(5.6,.75),vec2(7.5,4.),f,.9)*vis(2.,fm));
    ink=max(ink,inBox(vec2(dr,y),vec2(5.95,2.3),vec2(7.15,3.6),f)*vis(2.,fm)*.8);
  }else if(t==10){ /* great plain slabs crossed by a few long lines */
    vec3 cy=cells(p.y,120.,S);int R=int(cy.x)*37+S;vec3 cx=cells(p.x,74.,R);vec2 lo=vec2(cx.y,cy.y),sz=vec2(cx.z,cy.z)-lo,q=p-lo;
    int C=int(cx.x)*113+R*5;ink=max(ln(q.x,f.x,.9)*vis(sz.x,f.x),ln(q.y,f.y,.9)*vis(sz.y,f.y)*.8)*.62;
    for(int i=0;i<3;i++){float a=h1(C+i*4),b=h1(C+i*4+1),bend=(h1(C+i*4+2)-.5)*sz.x*.22;float yy=q.y/sz.y;
      float x0=mix(a,b,yy)*sz.x+bend*(1.-abs(yy*2.-1.));float sl=abs((b-a)*sz.x/sz.y);
      if(h1(C+i*4+3)>.34)ink=max(ink,ln((q.x-x0)/sqrt(1.+sl*sl),fm,.9)*vis(40.,fm)*.6*smoothstep(.0,.08,yy)*smoothstep(1.,.75,yy+h1(C+i)*.4));}
    add=(h1(C+9)-.5)*.05;
    if(h1(C+20)>.72){vec2 a=sz*vec2(.3,.25+.4*h1(C+21)),b=a+vec2(9.,5.);float v=vis(6.,fm);ink=max(ink,max(boxLine(q,a,b,f,.8),rep(q.y-a.y,1.25,f.y,.8)*inBox(q,a,b,f))*v*.7);}
  }else if(t==11){ /* the river: bare paper and a few current lines */
    float y=p.y+7.*sin(p.x*.021+float(S))+3.*sin(p.x*.057+p.y*.03);vec3 g=cells(y,11.,S);
    float r=n2(vec2(p.x*.012,g.x*3.7),S);ink=ln(y-g.y,f.y,.8)*vis(11.,f.y)*smoothstep(.5,.72,r)*.6;
  }else if(t==12){ /* louvres and dark plant */
    ink=rep(p.y,2.1,f.y,1.)*.85;add=.24;ink=max(ink,rep(p.x,8.4,f.x,1.)*.7);
  }else if(t==14){ /* roofs: hatches, vents, a few seams */
    vec3 a=panels(p,S,f,vec2(24.,20.),.9);return vec3(a.x*.7,a.y*.6,0.);
  }else if(t==15){ add=.5;ink=rep(p.x,3.,f.x,1.)*.5;
  }else if(t==16){ add=-.6;ink=rep(p.x,12.,f.x,.8)*.55;
  }else if(t==17){ vec2 c=vec2(float(S&7),float((S>>3)&1));ink=textureLod(uSigns,(c+vec2(p.x,1.-p.y))/vec2(8.,2.),max(0.,log2(fm*128./uPx))).r*.85;
  }else if(t==18){ vec3 g=cells(p.x,16.,S);ink=max(ln(p.x-g.y,f.x,.9),ln(p.x-g.y-1.3,f.x,.9)*vis(1.3,f.x))*vis(16.,f.x)*.8;
  }else if(t==19){ /* plated hull with ribs */
    vec3 a=panels(p,S,f,vec2(12.,15.),1.);float x=fract(p.x/15.)*15.;float r=max(ln(x-1.,f.x,1.),ln(x-3.2,f.x,1.))*vis(6.,f.x);
    ink=max(a.x*.8,r*.9);add=a.y-.08*step(1.,x)*step(x,3.2)+.06;win=a.z*.5;
  }else if(t==20){ /* permanent way */
    ink=rep(p.x,1.9,f.x,1.)*.55*step(1.2,abs(fract(p.y/7.)-.5)*7.*-1.+3.5);float y=(fract(p.y/7.)-.5)*7.;
    ink=max(ink,max(ln(abs(y)-1.1,f.y,1.2),ln(abs(y)-1.5,f.y,.8)*vis(1.,f.y))*vis(2.,f.y));add=.08;
  }else if(t==22){ /* falling water: paper, with threads of current */
    float y=p.y-uTime*34.,x=p.x+1.6*sin(p.y*.031+float(S))+.7*sin(p.y*.11+p.x*.4);vec3 g=cells(x,2.3,S),h=cells(x,9.,S+5);
    ink=ln(x-g.y,f.x,.85)*smoothstep(.46,.74,n2(vec2(g.x*3.7,y*.016),S))*.7*vis(2.3,f.x);
    ink=max(ink,ln(x-h.y,f.x,1.25)*smoothstep(.38,.7,n2(vec2(h.x*2.3,y*.008),S+2))*.8*vis(9.,f.x));
    /* ropes of water, each with a shaded flank, and long dark rents between them */
    float k=(x-h.y)/(h.z-h.y),q=n2(vec2(h.x*1.7+k*.8,y*.011),S+3);
    float s=n2(vec2(x*.17,y*.0085),S+4)*.5+n2(vec2(x*.53,y*.019),S+8)*.36+n2(vec2(x*1.9,y*.05),S+9)*.24*vis(1.1,f.x);
    add=-.2+.26*smoothstep(.4,.0,k)*smoothstep(.3,.7,q)+.98*smoothstep(.47,.86,s)+.34*smoothstep(60.,2.,p.y)*q;
  }else if(t==23){ /* stairs, as many treads as the pencil can hold */
    ink=max(rep(p.y,.62,f.y,.75)*.55,max(rep(p.y,2.48,f.y,.8)*.55,rep(p.y,9.92,f.y,.95)*.6));add=-.08;
  }else if(t==24){ /* banners: a dark field, a pale border, the ring of the Gate */
    vec2 q=vec2(p.x-2.7,p.y-18.5);float e=min(p.x,5.4-p.x),k=float(S%3),a=max(f.x,f.y);float paper=smoothstep(-.6,.6,(.17-abs(e-.62))/a);
    float R=length(q);paper=max(paper,smoothstep(-.6,.6,(.24-abs(R-1.5))/a));paper=max(paper,smoothstep(-.6,.6,(.16-abs(q.x))/a)*step(q.y,-2.6)*step(-9.+k*2.,q.y));
    if(k>.5)paper=max(paper,smoothstep(-.6,.6,(.5-R)/a));if(k>1.5)paper=max(paper,smoothstep(-.6,.6,(.2-abs(fract((p.y-22.4)/.9)-.5)*.9)/a)*step(22.2,p.y)*step(1.,e));
    add=mix(.4,-.75,paper);add+=.16*(n2(vec2(p.x*1.7,p.y*.06),S)-.5)*(1.-paper);
  }else if(t==21){ /* glazing */
    ink=max(rep(p.x,4.2,f.x,.85),rep(p.y,3.1,f.y,.75))*.7;vec2 k=floor(p/vec2(4.2,3.1));float q=h2(ivec2(k),S);
    add=(q-.35)*.42*vis(3.1,fm);win=step(.55,q)*vis(3.1,fm);
    ink=max(ink,ln((fract((p.x+p.y)*.07)-.5)*14.,fm,.7)*step(.6,q)*.35*vis(5.,fm));
  }
  /* lit windows, only used at night: past the scale of real ones, one stands for many */
  if(uNight>.5&&win<.5&&(t==1||t==2||t==4||t==5||t==10||t==19||t==14)){float l=max(0.,ceil(log2(fm*4.6/3.6)));vec2 c=vec2(3.6,4.4)*exp2(l);ivec2 k=ivec2(floor(p/c));
    vec2 u=abs(fract(p/c)-.5)*c;if(l>0.&&h2(k,S+int(l)*7)>(t==10?.84:t==2||t==4||t==5?.5:.7)&&u.x<max(fm*.7,.7)&&u.y<max(fm*.9,.9))win=1.;}
  /* weather runs down every wall; close to, the shuttering shows */
  if(t<=5||t==10||t==16||t==19){float v=vis(2.4,f.x);
    if(v>0.&&t!=0&&t!=16)add+=smoothstep(.6,.95,n2(vec2(p.x*.42,p.y*.017),S+11))*.15*v;
    float c=vis(1.25,fm);if(c>0.&&t!=2&&t!=4){vec2 u=(fract(p/vec2(1.25,1.2))-.5)*vec2(1.25,1.2);
      ink=max(ink,max((1.-smoothstep(.05,.05+fm,length(u)))*.5,rep(p.y,3.6,f.y,.7)*.34)*c*step(.55,h2(ivec2(floor(p/vec2(7.5,3.6))),S)));}
  }
  return vec3(ink,add,win);
}

/* Strokes lie on the surface and follow its perspective. Spacing is kept
   constant on the page by moving between octaves; whole strokes come and go. */
vec2 octave(vec2 uv,vec2 mpp,float jitter){
  mpp*=vec2(.62,.8)*(uPx>1.?pow(uPx,-.5):1.);float lx=log2(max(mpp.x,1e-5)),i=floor(lx),fx=lx-i;
  float col=h1(int(floor(uv.x*exp2(-i)*.22))*3+int(i));
  float iy=floor(log2(max(mpp.y,1e-5))+.5+(col-.5)*.8);
  vec4 a=texture(uStrokes,uv*exp2(-vec2(i+1.,iy+1.))/512.+jitter),b=texture(uStrokes,uv*exp2(-vec2(i+2.,iy+1.))/512.+jitter+.37);
  float ka=1.-smoothstep(a.y-.12,a.y+.12,fx*1.24-.12),kb=smoothstep(b.y-.12,b.y+.12,fx*1.24-.12);
  float ka2=1.-smoothstep(a.w-.12,a.w+.12,fx*1.24-.12),kb2=smoothstep(b.w-.12,b.w+.12,fx*1.24-.12);
  return vec2(max(a.x*ka,b.x*kb),max(a.z*ka2,b.z*kb2));
}
`;

  /* the hand never presses evenly: broad drifts of light and dark that lie on
     the surface, long down a wall, at whatever scale suits the page */
  const PRESS = /* glsl */`
float drift(vec2 uv,float mpp,int S){float l=log2(mpp*74.),i=floor(l),f=l-i;f=f*f*(3.-2.*f);
  float a=n2(uv*exp2(-i)*vec2(1.,.3),S),b=n2(uv*exp2(-i-1.)*vec2(1.,.3),S);return mix(a,b,f)-.5;}
`;

  const SURFACE_FS = COMMON + PACK + FACADE + PRESS + /* glsl */`
in vec2 vUV;in vec3 vN;in vec3 vR;flat in vec4 vM;
layout(location=0) out vec4 o0;layout(location=1) out vec4 o1;
void main(){
  vec3 N=normalize(vN);if(dot(N,vR)>0.)N=-N;
  int m=int(vM.x+.5),t=m&31,S=int(vM.w+.5);
  vec2 dx=dFdx(vUV),dy=dFdy(vUV);vec2 mpp=vec2(length(vec2(dx.x,dy.x)),length(vec2(dx.y,dy.y)))*uPx+1e-6;
  vec3 a=facade(t,vUV,S,mpp);
  vec2 r=vec2(vUV.x*.8+vUV.y*.6,vUV.y*.8-vUV.x*.6);vec2 rx=dFdx(r),ry=dFdy(r);
  vec2 mr=vec2(length(vec2(rx.x,ry.x)),length(vec2(rx.y,ry.y)))*uPx+1e-6;
  float j=float(S)*.0137;
  float tone=vM.y/255.+a.y+drift(vUV,max(mpp.x,mpp.y),S)*.28;if(t==21&&N.y<-.05){tone-=.42;a.z=0.;}
  o0=vec4(octave(vUV,mpp,j).x,octave(r,mr,j+.5).y,a.x,clamp(tone,0.,1.));
#ifdef INST
  m|=32; /* this one moves, so nothing should count on it to hide what is behind */
#endif
  o1=vec4(octE(N),vM.z/255.,float(m|(a.z>.5?128:0))/255.);
}`;

  const SHADOW_VS = TABLE + /* glsl */`
uniform mat4 uVP;uniform vec3 uSun;
void main(){uvec4 q=row(int(iG.z+.5)+gl_VertexID*2);gl_Position=uVP*vec4(uintBitsToFloat(q.xyz)+here(),1.);
  float f=float(q.w>>24);if(f>0.){float a=(f-1.)/126.*6.2831853;if(dot(vec2(sin(a),cos(a)),uSun.xz)<.08)gl_Position=vec4(2.,2.,2.,1.);}}`;
  const SHADOW_FS = `void main(){}`;

  /* bushes and trees: cards that always face the page */
  const GREEN_VS = COMMON + TABLE + /* glsl */`
uniform mat4 uVP;uniform float uPixA,uTime;
out vec2 vT;out vec2 vC;flat out float vId;out vec3 vR;flat out vec3 vF;
void main(){
  gl_Position=vec4(2.,2.,2.,1.);int i=int(iG.z+.5)+(gl_VertexID>>2)*2,q=gl_VertexID&3;q^=q>>1;uvec4 b=row(i+1);if(b.w==0u)return;
  vec4 aP=uintBitsToFloat(row(i)),aD=four(b.x)/255.;vec3 r=aP.xyz+here();float s=aP.w;vec2 c=vec2(q&1,q>>1);
  vec3 f=normalize(vec3(r.x,0.,r.z)),x=vec3(-f.z,0.,f.x);
  float flip=aD.z>.5?1.:-1.;float tree=step(3.5,aD.x*255.);
  float sway=sin(uTime*.9+aD.y*40.)*.012*c.y*(1.+tree);
  vec3 p=r+x*((c.x-.5)*s*1.05+sway*s)+vec3(0.,c.y*s-.04*s,0.);
  float px=s/(max(dot(r,r),1.)>0.?length(r)*uPixA:1.);
  gl_Position=px<3.?vec4(2.,2.,2.,1.):uVP*vec4(p,1.);
  float k=floor(aD.x*255.+.5);vT=vec2((mod(k,4.)+mix(.5,flip>0.?c.x:1.-c.x,.98))/4.,(floor(k/4.)+1.-c.y)*.5);
  vC=c;vId=aD.y;vR=p;vF=f;
}`;
  const GREEN_FS = COMMON + PACK + /* glsl */`
uniform sampler2D uGreen;in vec2 vT;in vec2 vC;flat in float vId;in vec3 vR;flat in vec3 vF;
layout(location=0) out vec4 o0;layout(location=1) out vec4 o1;
void main(){vec4 c=texture(uGreen,vT);if(c.g<.5)discard;
  vec3 x=vec3(-vF.z,0.,vF.x);vec2 q=vC*2.-1.;vec3 N=normalize(x*q.x*.8+vec3(0.,q.y*.7+.35,0.)-vF*.7);
  o0=vec4(.5,.5,c.r*.8,.42);o1=vec4(octE(N),vId,float(13|64)/255.);}`;

  /* ---------------- drawn lines ---------------- */
  const LINE_VS = COMMON + BORDER + /* glsl */`
uniform mat4 uVP;uniform float uPixA,uWob,uLod;uniform sampler2D uShut;
#ifdef INST
layout(location=0) in vec3 aA;layout(location=1) in vec3 aB;layout(location=2) in vec4 aM;layout(location=3) in float aC;
layout(location=4) in vec4 iP;layout(location=5) in vec4 iR;
vec3 rot(vec3 p){p=vec3(p.x,p.y*iR.w-p.z*iR.z,p.y*iR.z+p.z*iR.w);return vec3(p.x*iR.x+p.z*iR.y,p.y,-p.x*iR.y+p.z*iR.x);}
#else
` + TABLE + /* glsl */`
#endif
out float vIW;out vec2 vS;out float vX;out float vA;flat out float vL;flat out vec4 vM;flat out vec2 vNr;flat out float vSz;
void main(){
#ifdef INST
  vec3 a=rot(aA*iP.w)+iP.xyz,b=rot(aB*iP.w)+iP.xyz;int c=int(aC+.5);
#else
  int i=int(iG.z+.5)+(gl_VertexID>>2)*2,c=gl_VertexID&3;c^=c>>1;uvec4 q0=row(i),q1=row(i+1);
  vec3 a=uintBitsToFloat(q0.xyz)+here(),b=uintBitsToFloat(uvec3(q0.w,q1.xy))+here();vec4 aM=four(q1.z)/255.;
#endif
  gl_Position=vec4(2.,2.,2.,1.);vM=aM;
  float size=exp2((aM.z*255.-32.)/16.);vSz=size;
  vec4 ca=uVP*vec4(a,1.),cb=uVP*vec4(b,1.);float n=uNF.x*1.02,L3=length(b-a),s0=0.,s1=L3;
  if(ca.w<n&&cb.w<n)return;
  if(ca.w<n){float t=(n-ca.w)/(cb.w-ca.w);ca=mix(ca,cb,t);s0=L3*t;}
  else if(cb.w<n){float t=(n-cb.w)/(ca.w-cb.w);cb=mix(cb,ca,t);s1=L3*(1.-t);}
  if(size<5.*uLod*uPixA*min(ca.w,cb.w))return;
  vec2 sa=(ca.xy/ca.w*.5+.5)*uRes,sb=(cb.xy/cb.w*.5+.5)*uRes,d=sb-sa;float L=length(d);
  if(L<.35*uPx||outside(min(sa,sb),max(sa,sb)))return;
  d/=L;vec2 nr=vec2(-d.y,d.x);int fl=int(aM.w*255.+.5);
  bool corner=(fl&1)!=0;float over=corner?min(uPx*(2.+10.*fract(aM.y*7.31)*aM.x),L*.12):((fl&16)!=0?.6*uPx:0.);
  float over2=corner?min(uPx*(2.+12.*fract(aM.y*3.77)*aM.x),L*.12):over;
  /* a strip just wide enough for the widest swing of the hand, see LINE_FS */
  bool cable=(fl&8)!=0;float near=sat(90./min(ca.w,cb.w)),amp=uWob*uPx*(cable?.35:1.),wide=uPx*1.28*(cable?.95:mix(.8,2.15,near)*mix(.75,1.15,aM.x));
  float half_=max(1.425*amp+wide*.5,!cable&&aM.x>.62&&near>.12?1.8*amp+wide*.3:0.)+.57;
  /* draw no more of it than shows: first the stretch that is on the page, then,
     looking at the coarse map every few steps, what may not be behind something */
  float ia=1./ca.w,ib=1./cb.w,k=(ib-ia)/L,t0=-over,t1=L+over2;
  vec2 v=mix(d,vec2(1e-6),lessThan(abs(d),vec2(1e-6))),lo=(-half_-2.-sa)/v,hi=(uRes+half_+2.-sa)/v;
  float u0=max(t0,max(min(lo.x,hi.x),min(lo.y,hi.y))),u1=min(t1,min(max(lo.x,hi.x),max(lo.y,hi.y))),m=u1-u0;if(m<=0.)return;
  bool big=m>216.;int n8=int(ceil(m/(big?154.:27.)));
  if(n8<=16){float st=m/float(n8);int i0=-1,i1=-1;
    for(int i=0;i<n8;i++){float t=u0+float(i)*st,w=1./max(max(ia+k*t,ia+k*(t+st)),1e-6);
      vec4 z=texelFetch(uShut,ivec2(clamp(sa+d*(t+st*.5),vec2(0.),uRes-1.))>>4,0);
      if(log2(max(w-(w*.004+.12+w*uPixA*1.5),1.))<=dot(big?z.ba:z.rg,vec2(255.,65280.)/4095.9375)+.0005){if(i0<0)i0=i;i1=i;}}
    if(i0<0)return;if(i1<n8-1)u1=u0+float(i1+1)*st;if(i0>0)u0+=float(i0)*st;}
  bool e=(c>>1)==1;float sd=float(c&1)*2.-1.,t=e?u1:u0,u=(t-t0)/(t1-t0),ks=(s1*ib-s0*ia)/L;
  float y0=mix(a.y,b.y,s0/max(L3,1e-3)),y1=mix(a.y,b.y,s1/max(L3,1e-3));
  vIW=mix(max(ia-k*over,1e-6),max(ib+k*over2,1e-6),u);vS=mix(vec2(s0*ia-ks*over,y0*ia),vec2(s1*ib+ks*over2,y1*ib),u);
  vX=sd*half_;vA=t;vL=L;vNr=nr;
  gl_Position=vec4((sa+d*t+nr*sd*half_)/uRes*2.-1.,0.,1.);
}`;
  const LINE_FS = COMMON + /* glsl */`
uniform sampler2D uDepth,uMist,uTile;uniform vec2 uRes;uniform float uPx,uPixA,uWob,uBoil,uDraw,uGuide,uLod;
in float vIW;in vec2 vS;in float vX;in float vA;flat in float vL;flat in vec4 vM;flat in vec2 vNr;flat in float vSz;
out vec4 o;
float dep(vec2 p){return lin(texelFetch(uDepth,ivec2(clamp(p,vec2(0.),uRes-1.)),0).r);}
/* log2 of the farthest thing anywhere in this 16 px square */
float farthest(vec2 p){return dot(texelFetch(uTile,ivec2(clamp(p,vec2(0.),uRes-1.))>>4,0).rg,vec2(255.,65280.)/4095.9375);}
void main(){
  float w=1./vIW,mpp=w*uPixA;int fl=int(vM.w*255.+.5);bool poly=(fl&16)!=0,guide=(fl&4)!=0,cable=(fl&8)!=0;
  float vis=smoothstep(5.,14.,vSz/(mpp*uLod));if(vis<=0.)discard;
  /* most hidden strokes can be told from the coarse map alone */
  vec2 c=gl_FragCoord.xy-vNr*vX;float bias=w*.004+.12+mpp*1.5;if(log2(max(w-bias,1.))>max(farthest(c+vNr*1.3),farthest(c-vNr*1.3)))discard;
  /* the hand: slow drift, a faster tremor, and a little boil */
  float lg=log2(mpp*80.),i=floor(lg),f=lg-i,s=vS.x*w,sd=vM.y*511.+(poly?0.:0.);
  if(poly)sd=3.;
  float sa=poly?dot(gl_FragCoord.xy,vec2(.011,.0137))/uPx:s*exp2(-i),sb=poly?sa:s*exp2(-i-1.);
  float slow=poly?n1(sa+sd):mix(n1(sa+sd),n1(sb+sd+9.),f);
  float fast=n1(sa*4.3+sd*1.7+uBoil*13.7);
  float amp=uWob*uPx*(cable?.35:1.);
  float off=((slow-.5)*2.1+(fast-.5)*.75)*amp;
  float near=sat(90./w),weight=vM.x,wide=uPx*(cable?.95:mix(.8,2.15,near)*mix(.75,1.15,weight));bool twice=!cable&&weight>.62&&near>.12;
  if(!twice&&abs(vX-off)>wide*.64+.55)discard;
  float press=n1(sa*1.7+sd*2.3+4.)*.6+n1(sa*7.+sd+uBoil*3.1)*.4;
  /* near things are drawn harder */
  float wd=wide*(.72+.56*press);
  float aa=.55;float cov=1.-smoothstep(wd*.5-aa,wd*.5+aa,abs(vX-off));
  float al=weight*mix(.62,1.08,press);
  /* restate the big contours with a second, lighter pass */
  if(twice){float o2=((n1(sa*1.31+sd*3.+31.)-.5)*3.6)*amp;float c2=1.-smoothstep(wd*.3-aa,wd*.3+aa,abs(vX-o2));cov=max(cov,c2*.42);}
  if(!poly){float e0=smoothstep(-6.*uPx,5.*uPx,vA),e1=1.-smoothstep(vL-9.*uPx,vL+8.*uPx,vA);al*=mix(.35,1.,e0)*mix(.2,1.,e1);}
  if(cov*al<.004)discard;
  /* hidden-line removal, tested on the true edge rather than the wobbled one */
  float d0=dep(c),da=dep(c+vNr*1.3),db=dep(c-vNr*1.3),dm=max(d0,max(da,db));if(w>dm+bias)discard;
  /* leave a breath of paper where a line passes behind something nearer */
  float r=3.6*uPx,nr=min(min(dep(c+vNr*r),dep(c-vNr*r)),min(dep(c+vec2(vNr.y,-vNr.x)*r),dep(c-vec2(vNr.y,-vNr.x)*r)));
  float gap=smoothstep(.05,.16,(w-nr)/w-6.*mpp/w);al*=1.-.85*gap*(guide?0.:1.);
  vec4 ms=textureLod(uMist,gl_FragCoord.xy/uRes,0.);float sc=min(w/max(dm,1.),1.);
  float air=pow(airT(w,uAir.z+vS.y*w),cable?1.5:.8)*(1.-ms.r*sc*sc*.92)*edgeOf(w);
  al*=vis*air;if(guide)al*=uGuide;
  /* the drawing appears stroke by stroke */
  float t0=.06+turnOf(w)*.5+h1(int(vM.y*255.)*97+int(vM.z*255.)*13)*.2+(1.-sat(vM.z*1.25))*.22;if(guide)t0*=.25;
  al*=smoothstep(0.,.015,uDraw-t0-sat(vA/max(vL,1.))*.09);
  float q=cov*al;o=(fl&2)!=0?vec4(0.,q,0.,q):vec4(q,0.,0.,q);
}`;

  /* ---------------- the crowd ---------------- */
  const PEOPLE_VS = COMMON + BORDER + TABLE + /* glsl */`
uniform mat4 uVP;uniform vec3 uSun;uniform float uPixA,uTime,uShade;
out vec2 vT;out float vWs;out float vUp;flat out float vW;flat out float vY;flat out float vH;flat out float vSd;
void main(){
  gl_Position=vec4(2.,2.,2.,1.);vWs=-1e9; /* the distance tells to leave out what would be torn towards a corner behind the eye */
  int i=int(iG.z+.5)+(gl_VertexID>>2)*2,n=gl_VertexID&3;n^=n>>1;uvec4 b=row(i+1);if(b.w==0u)return;
  vec4 aP=uintBitsToFloat(row(i)),aD=four(b.x)/255.;vec3 r=aP.xyz+here();float sp=aD.y*2.55,sd=aD.z,d=length(r);
  float h=mix(1.62,1.95,aD.w)*1.12,px=h/(d*uPixA);if(px<(uShade>0.?9.:2.2))return;
  float k=floor(aD.x*255.+.5);bool hero=k>7.5;float walk=0.;
  if(sp>.01){float T=2.*uintBitsToFloat(b.y),ph=fract(uTime*sp/(2.*T)+sd);float x=abs(ph*2.-1.)*T-T*.5;r+=vec3(sin(aP.w),uintBitsToFloat(b.z),cos(aP.w))*x;walk=1.;}
  /* half of them has to be in the picture, or six pixels: what is left of anyone else beyond the border would be no more than a blot */
  vec4 g=uVP*vec4(r+vec3(0.,h*.5,0.),1.);
  if(uShade<=0.&&g.w>uNF.x){vec2 m=(g.xy/g.w*.5+.5)*uRes,e=max(vec2(.15,.5)*px-6.,0.)*uPx;if(outside(m-e,m+e))return;}
  vec3 f=normalize(vec3(r.x,0.,r.z)),x=vec3(-f.z,0.,f.x);
  vec2 c=vec2(n&1,n>>1);float bob=walk*abs(sin(uTime*5.+sd*30.))*.035;
  float hh=h*256./236.;vec3 p=r+x*(c.x-.5)*hh*.5+vec3(0.,c.y*hh-h*.03+bob,0.);
  if(uShade>0.){vec2 l=-uSun.xz/uSun.y;l*=min(1.,2.2/length(l));vec2 a=normalize(l);p=r+vec3(l.x,0.,l.y)*(c.y*hh-h*.05)+vec3(a.y,0.,-a.x)*(c.x-.5)*hh*.42+vec3(0.,.04,0.);}
  vec4 q=uVP*vec4(p,1.);if(q.w<uNF.x)return;gl_Position=vec4(q.xyz/q.w,1.);
  float row=walk*step(0.,sin(uTime*5.+sd*30.));float fx=fract(sd*17.)>.5&&!hero?1.-c.x:c.x;
  vUp=c.y;vT=hero?vec2((k-8.+fx)/4.,(2.-c.y)*.5):vec2((k+mix(.5,fx,.97))/8.,(row+1.-c.y)*.25);
  vW=g.w;vWs=q.w;vY=r.y;vH=px;vSd=sd;
}`;
  const PEOPLE_FS = COMMON + /* glsl */`
uniform sampler2D uCast,uDepth,uMist;uniform vec2 uRes;uniform float uDraw,uPx,uShade;
in vec2 vT;in float vWs;in float vUp;flat in float vW;flat in float vY;flat in float vH;flat in float vSd;out vec4 o;
void main(){vec4 c=texture(uCast,vT);
  if(uShade>0.){float d=lin(texelFetch(uDepth,ivec2(gl_FragCoord.xy),0).r);if(c.g<.4||abs(vWs-d)>.5+d*.02)discard;
    vec2 q=gl_FragCoord.xy/uPx;float st=n2(vec2((q.x*.3+q.y)/1.7,(q.x-q.y*.3)/44.),4); /* a few quick slanting strokes */
    float a=(.2+.4*smoothstep(.25,.8,st))*smoothstep(9.,22.,vH)*pow(airT(vW,uAir.z+vY),.8)*smoothstep(0.,.05,uDraw-.4-turnOf(vW)*.35-vSd*.3)*(1.-.4*vUp);
    o=vec4(a,0.,0.,a);return;}
  float rim=max(.06,1.-40./vH),hal=smoothstep(rim-.05,rim+.07,c.b)*smoothstep(.02,.12,vUp);if(max(hal,c.g)<.05||vWs<0.)discard;
  float d=lin(texelFetch(uDepth,ivec2(gl_FragCoord.xy),0).r);if(vW>d*1.006+.6)discard;
  vec4 ms=textureLod(uMist,gl_FragCoord.xy/uRes,0.);float sc=min(vW/max(d,1.),1.);
  float small=1.-smoothstep(5.,24.,vH);
  float a=mix(c.r,c.g*.86,small)*pow(airT(vW,uAir.z+vY),.7)*(1.-ms.r*sc*sc*.9)*smoothstep(2.2,4.5,vH);
  float now=smoothstep(0.,.05,uDraw-.3-turnOf(vW)*.35-vSd*.3);a*=now;
  float seen=now*smoothstep(2.2,4.5,vH)*pow(airT(vW,uAir.z+vY),.5),big=smoothstep(9.,20.,vH);
  o=vec4(a,0.,c.g*seen*big,max(a,max(c.g*big,hal*.86)*seen));}`;

  /* ---------------- full-screen passes ---------------- */
  /* bands of cloud and tower shadow, one soft-edged bar at a time */
  const GOBO_VS = /* glsl */`
layout(location=0) in vec4 iA;layout(location=1) in vec3 iB;out vec2 vQ;flat out vec3 vB;
void main(){vec2 c=vec2(gl_VertexID&1,gl_VertexID>>1);vec2 q=mix(vec2(-1.,-iB.y*.5-1.),vec2(iB.x+1.,iB.y*.5+1.),c);vQ=q;vB=iB;
  vec2 p=iA.xy+iA.zw*q.x+vec2(-iA.w,iA.z)*q.y;gl_Position=vec4(p/256.-1.,0.,1.);}`;
  const GOBO_FS = /* glsl */`in vec2 vQ;flat in vec3 vB;out vec4 o;
void main(){vec2 e=clamp(vec2(min(vQ.x,vB.x-vQ.x),vB.y*.5-abs(vQ.y))+.5,0.,1.);o=vec4(vec3(vB.z),e.x*e.y);}`;

  const FULL_VS = /* glsl */`out vec2 vT;void main(){vec2 p=vec2(gl_VertexID&1,gl_VertexID>>1)*2.;vT=p;gl_Position=vec4(p*2.-1.,0.,1.);}`;

  const RAY = /* glsl */`uniform vec3 uRF,uRR,uRU;vec3 ray(vec2 t){t=t*2.-1.;return uRF+uRR*t.x+uRU*t.y;}`;

  /* The nearest and the farthest thing in every 16 px square. Strokes look here
     before they look closer, and the next frames use it to leave out whatever
     stands behind something else. */
  const TILE_FS = COMMON + /* glsl */`
uniform sampler2D uDepth,uG1;uniform vec2 uRes;out vec4 o;
void main(){
  ivec2 b=ivec2(gl_FragCoord.xy)*16,s=ivec2(uRes)-1;float far=0.,near=1.;
  for(int j=0;j<16;j++)for(int i=0;i<16;i++){ivec2 p=min(b+ivec2(i,j),s);float d=texelFetch(uDepth,p,0).r;near=min(near,d);if((int(texelFetch(uG1,p,0).a*255.+.5)&32)!=0)d=1.;far=max(far,d);}
  vec2 z=log2(max(vec2(far>=1.?65535.:lin(far),near>=1.?65535.:lin(near)),1.))*4095.9375;z=vec2(ceil(z.x),floor(z.y));
  o=vec4(mod(z.x,256.),floor(z.x/256.),mod(z.y,256.),floor(z.y/256.))/255.;
}`;

  /* The farthest thing within one square of here, and within five. */
  const SHUT_FS = COMMON + /* glsl */`
uniform sampler2D uTile;out vec4 o;
void main(){
  ivec2 b=ivec2(gl_FragCoord.xy),s=textureSize(uTile,0)-1;float a=0.,c=0.;
  for(int j=-5;j<6;j++)for(int i=-5;i<6;i++){vec2 q=texelFetch(uTile,clamp(b+ivec2(i,j),ivec2(0),s),0).rg;float z=q.x+q.y*256.;c=max(c,z);if(abs(i)<2&&abs(j)<2)a=max(a,z);}
  vec2 z=floor(vec2(a,c)*255.+.5);o=vec4(mod(z.x,256.),floor(z.x/256.),mod(z.y,256.),floor(z.y/256.))/255.;
}`;

  const AO_FS = COMMON + PACK + RAY + /* glsl */`
uniform sampler2D uDepth,uG1;uniform vec2 uRes;uniform float uPx,uPixA,uNight;in vec2 vT;out vec4 o;
float glow(){float g=0.,a=h2(ivec2(gl_FragCoord.xy)&3,5)*6.2832;for(int i=0;i<16;i++){float k=(float(i)+.5)/16.,b=a+k*17.6;g+=(int(textureLod(uG1,vT+vec2(cos(b),sin(b))*k*30.*uPx/uRes,0.).a*255.+.5)>>7)>0?1.-k*.8:0.;}return sat(g/7.);}
void main(){
  float gw=uNight>.5?glow():0.;float d=textureLod(uDepth,vT,0.).r;if(d>=1.){o=vec4(1.,1.,gw,1.);return;}
  float w=lin(d);vec3 P=ray(vT)*w,N=octD(textureLod(uG1,vT,0.).xy);float mpp=w*uPixA;
  float rot=h2(ivec2(gl_FragCoord.xy)&3,7)*6.2832,occ=0.,occ2=0.;
  float big=clamp(26./mpp,10.,90.)*uPx,sml=clamp(5./mpp,3.,26.)*uPx;
  for(int i=0;i<14;i++){
    float k=(float(i)+.5)/14.,a=rot+k*17.6;bool B=(i&1)==0;float R=B?big:sml;
    vec2 t=vT+vec2(cos(a),sin(a))*sqrt(k)*R/uRes;float ds=textureLod(uDepth,t,0.).r;vec3 v=ray(t)*lin(min(ds,.999999))-P;
    float rr=R/uPx*mpp,l=dot(v,v);float c=max(0.,dot(v,N)-.02*rr-mpp*.7)/(sqrt(l)+.02*rr)*sat(1.6-l/(rr*rr)*.9);
    if(B)occ+=c;else occ2+=c;
  }
  o=vec4(sat(1.-occ/7.*1.7),sat(1.-occ2/7.*1.9),gw,1.);
}`;

  /* march through haze; where the sun gets between towers it leaves shafts */
  const MIST_FS = COMMON + RAY + /* glsl */`
uniform sampler2D uDepth,uGobo;uniform sampler3D uNoise;uniform vec3 uCam,uSun;uniform float uTime,uPeriod,uHaze;uniform vec4 uPuff[24];uniform float uPuffA[24];in vec2 vT;out vec4 o;
void main(){
  float d=textureLod(uDepth,vT,0.).r,w=d>=1.?9000.:lin(d);vec3 r=ray(vT);float len=length(r);
  float jit=h2(ivec2(gl_FragCoord.xy)&7,3);float T=1.,sh=0.,sw=0.;const int N=20;float tp=0.;
  for(int i=0;i<N;i++){
    float t=pow((float(i)+jit)/float(N),2.)*min(w,7000.),dt=(t-tp)*len;tp=t;vec3 p=r*t;vec3 q=vec3(uCam.x+p.x,uCam.y+p.y,uCam.z+p.z);
    float n=textureLod(uNoise,vec3(q.x,q.y*1.9,q.z)*(9./uPeriod)+vec3(uTime*.0016,-uTime*.0009,0.),0.).r;
    float m=textureLod(uNoise,vec3(q.x,q.y*2.4,q.z)*(34./uPeriod)+vec3(uTime*.004,-uTime*.006,0.),0.).r;
    float lowr=exp(-max(q.y-20.,0.)/95.),bank=smoothstep(.52,.86,n*.72+m*.28);
    float den=(lowr*(.35+1.5*bank)*.0031+bank*.00042*exp(-max(q.y-420.,0.)/500.))*uHaze;
    float a=exp(-den*dt);
    vec2 g=(q.xz-uSun.xz/uSun.y*q.y)/uPeriod;float s=textureLod(uGobo,g,0.).r;
    float ws=dt*exp(-t*.0011)*smoothstep(900.,250.,q.y);sh+=s*ws*T;sw+=ws;T*=a;
  }
  /* steam and spray: soft balls crossed analytically, then torn by noise */
  vec3 rn=r/len;float D3=w*len;
  for(int i=0;i<24;i++){vec4 b=uPuff[i];if(uPuffA[i]<=0.)continue;float t=dot(b.xyz,rn);vec3 q=b.xyz-rn*t;float d2=dot(q,q)/(b.w*b.w);if(d2>5.||t<-b.w)continue;
    vec3 pw=(uCam+rn*min(t,D3))*(1./uPeriod);float n=textureLod(uNoise,pw*120.+vec3(0.,-uTime*.05,uTime*.01),0.).r;
    float th=exp(-d2*1.5)*smoothstep(-b.w,b.w,D3-t)*smoothstep(-b.w*.5,b.w,t);T*=1.-sat(uPuffA[i]*th*(.35+1.25*n));}
  float z=log2(w)/16.;o=vec4(1.-T,sw>0.?sh/sw:0.,floor(z*255.)/255.,fract(z*255.));
}`;

  const PAGE_FS = COMMON + PACK + RAY + /* glsl */`
uniform sampler2D uG0,uG1,uDepth,uAO,uMist,uInk,uPaper,uGobo;uniform sampler3D uNoise;uniform sampler2DShadow uSh0,uSh1;uniform mat4 uSM0,uSM1,uVP;
uniform vec2 uRes,uMRes;uniform vec3 uCam,uSun;uniform float uPx,uPixA,uPeriod,uDraw,uBoil,uWob,uNight,uTime,uDbg;uniform vec4 uFrame;uniform float uRule;uniform vec2 uVan;
in vec2 vT;out vec4 o;

float shadow(vec3 P,vec3 N,float mpp){
  vec3 q=P+N*(.35+mpp*1.2);vec4 a=uSM0*vec4(q,1.);vec3 s=a.xyz*.5+.5;vec2 e=abs(s.xy-.5);
  if(max(e.x,e.y)<.485&&s.z<1.){float t=.75/2048.;return (textureLod(uSh0,vec3(s.xy+vec2(-t,-t),s.z),0.)+textureLod(uSh0,vec3(s.xy+vec2(t,-t),s.z),0.)+textureLod(uSh0,vec3(s.xy+vec2(-t,t),s.z),0.)+textureLod(uSh0,vec3(s.xy+vec2(t,t),s.z),0.))*.25;}
  q=P+N*(1.6+mpp*1.2);a=uSM1*vec4(q,1.);s=a.xyz*.5+.5;e=abs(s.xy-.5);
  if(max(e.x,e.y)<.49&&s.z<1.)return textureLod(uSh1,s,0.);return 1.;
}
vec2 mistAt(vec2 t,float w){ /* pick the haze sample that belongs to this depth */
  vec2 p=t*uMRes-.5,i=floor(p),f=p-i;float z=log2(w)/16.;vec3 acc=vec3(0.);
  for(int k=0;k<4;k++){vec2 c=vec2(k&1,k>>1);vec4 m=texelFetch(uMist,ivec2(clamp(i+c,vec2(0.),uMRes-1.)),0);
    float dz=abs(m.b+m.a/255.-z);float b=mix(1.-f.x,f.x,c.x)*mix(1.-f.y,f.y,c.y)+.002;b/=1e-4+dz*dz*900.;acc+=vec3(m.rg,1.)*b;}
  return acc.xy/acc.z;
}

/* Still water gives back whatever stands over it. The strokes for that run
   level, and the darker the thing the longer they hold together. */
float mirror(vec3 P,vec2 rf){
  float rip=n2(vec2(rf.x/46.,rf.y/2.1),12)-.5,rip2=n2(vec2(rf.x/15.,rf.y/1.3),13)-.5;
  vec3 d=normalize(P);d.y=-d.y;d.x+=(rip*.05+rip2*.03)*uRR.x/length(uRR);d.z+=(rip*.05+rip2*.03)*uRR.z/length(uRR);d.y*=1.+rip*.5;d=normalize(d);
  float s=2.5,last=0.;
  for(int i=0;i<22;i++){
    vec4 q=uVP*vec4(P+d*s,1.);if(q.w<1.)break;vec2 t=q.xy/q.w*.5+.5;if(t.x<0.||t.x>1.||t.y>1.||t.y<0.)break;
    float z=textureLod(uDepth,t,0.).r,w=lin(z);
    if(z<1.&&q.w>w*1.004+.3&&q.w<w*1.12+(s-last)*1.3+4.){
      vec4 a=textureLod(uG0,t,0.),b=textureLod(uG1,t,0.);int ty=int(b.a*255.+.5)&31;if(ty==11)return 0.;vec3 N=octD(b.xy);float nl=dot(N,uSun);
      return sat((nl>.05?.2:.62)+(a.a-128./255.)*.9+a.b*.2-.2*smoothstep(.3,.9,N.y))*airT(w,uCam.y+P.y)*smoothstep(1.,.86,abs(t.x*2.-1.));}
    last=s;s*=1.36;}
  return 0.;
}

/* The sheet. A border is ruled first; tone stops at it, though never cleanly,
   and lines sometimes run past. x: tone allowed, y: lines allowed, z: the rule */
vec3 sheet(vec2 rf){
  if(uFrame.x<=0.)return vec3(1.,1.,0.);
  vec2 S=uRes/uPx,lo=uFrame.xy,hi=S-uFrame.zw;vec4 e=vec4(rf-lo,hi-rf); /* left bottom right top */
  if(min(min(e.x,e.y),min(e.z,e.w))>36.)return vec3(1.,1.,0.);
  /* columns of shading, each stroke lifted at its own height; a few run on */
  float u=rf.x/2.3+.5*n1(rf.y/9.),k=floor(u),v=abs(fract(u)-.5)*2.,cz=n2(vec2(rf.x/61.,e.y<e.w?3.5:5.5),5),cx=h1(int(k)+(e.y<e.w?0:777)),cy=n2(vec2(rf.y/34.,e.x<e.z?2.5:8.5),4),fast=n2(rf/vec2(5.,41.),6);
  float by=min(e.y,e.w),ty=by+pow(cx,4.)*(2.+12.*cz*cz)-2.4*(1.-cx)-v*v*.9,tx=min(e.x,e.z)+(cy-.5)*4.+(fast-.6)*3.;
  float tone=smoothstep(-.8,1.6,min(tx,ty))*mix(1.,.3,smoothstep(.5,-9.,by)); /* and the pressure goes as it leaves */
  float run=n2(rf/vec2(23.,17.),9),lines=smoothstep(-1.,1.,min(min(e.x,e.y),min(e.z,e.w))+max(0.,run-.5)*19.);
  vec4 d=abs(e+(vec4(n1(rf.y/90.),n1(rf.x/110.+9.),n1(rf.y/90.+31.),n1(rf.x/110.+47.))-.5)*1.5);
  /* the ruler overshoots at each corner */
  vec4 past=vec4(min(e.y,e.w),min(e.x,e.z),min(e.y,e.w),min(e.x,e.z))+vec4(11.,15.,9.,12.);
  vec4 press=.55+.45*vec4(n1(rf.y/23.),n1(rf.x/29.),n1(rf.y/31.+5.),n1(rf.x/19.+3.));
  vec4 r=(1.-smoothstep(.35,1.1,d))*smoothstep(0.,6.,past)*press;
  vec4 far=vec4(S.y-rf.y,rf.x,rf.y,S.x-rf.x)/vec4(S.y,S.x,S.y,S.x);r*=smoothstep(0.,.02,vec4(uRule)*1.02-far);
  return vec3(tone,lines,max(max(r.x,r.y),max(r.z,r.w)));
}

/* before anything else: a horizon and a fan of lines to the vanishing point */
float under(vec2 rf){
  float k=smoothstep(0.,.03,uDraw)*(1.-.86*smoothstep(.45,1.15,uDraw));if(k<.02||uVan.x<-9000.)return 0.;
  vec2 S=uRes/uPx,q=rf-uVan;float R=length(q),a=atan(q.y,q.x)/6.2831853*26.,i=floor(a+.5),j=mod(i,26.);
  float d=abs(a-i)/26.*6.2831853*R,ray_=0.,hz=0.; /* most of the page is nowhere near a line */
  if(d<1.71){float reach=(h1(int(j)+3)*.35+.0)*S.x*.3,t0=.02+.14*h1(int(j)*5+1);
    float grow=smoothstep(t0,t0+.13,uDraw)*S.x*1.1; /* each ray is pulled outward from the point */
    ray_=(1.-smoothstep(.35,1.05,abs(d+(n1(R/70.+j*7.)-.5)*1.3)))*step(R,grow)*smoothstep(reach,reach+30.,R)*step(.22,h1(int(j)*11+2))*(.5+.4*n1(R/31.+j));}
  if(abs(q.y)<1.76)hz=(1.-smoothstep(.35,1.05,abs(q.y+(n1(rf.x/80.)-.5)*1.4)))*step(rf.x,smoothstep(0.,.11,uDraw)*S.x*1.02)*(.6+.35*n1(rf.x/27.));
  return max(ray_,hz)*k;
}

void main(){
  vec2 px=vT*uRes,rf=px/uPx; /* rf: position on the sheet in reference pixels */
  vec4 pap=texture(uPaper,rf*(uPx>1.?pow(uPx,.8):1.)/512.); /* finer screens get a finer tooth */
  vec4 wv=texture(uPaper,rf/900.+uBoil*vec2(.37,.61)*.02),wf=texture(uPaper,rf/170.+uBoil*vec2(.13,.71));
  vec2 warp=((wv.ba-.5)*3.1+(wf.ba-.5)*1.2)*uWob*uPx;
  vec2 t=clamp(vT+warp/uRes,vec2(0.),vec2(1.));ivec2 ip=ivec2(min(t*uRes,uRes-1.));
  float zd=texelFetch(uDepth,ip,0).r;bool sky=zd>=1.;float w=sky?9000.:lin(zd),mpp=w*uPixA;
  vec4 g0=texelFetch(uG0,ip,0),g1=texelFetch(uG1,ip,0);int m=int(g1.a*255.+.5),ty=m&31;
  vec3 r=ray(t),P=r*w,N=octD(g1.xy);vec2 ms=mistAt(t,w);
  float H=sat((pap.r-.5)*(1.+.5*clamp(uPx-1.,0.,1.))+.5),D=0.,det=0.,edge=0.;

  if(!sky){
    /* light, broken along the direction of the strokes so no edge is clean */
    bool wall=abs(N.y)<.6;vec2 col=wall?vec2(rf.x/2.4,rf.y/80.):vec2(rf.x/80.,rf.y/2.4);
    float rag=n2(col+uBoil*7.,5)-.5;vec3 Q=P+(wall?vec3(0.,1.,0.):normalize(uRR))*rag*mpp*(4.+9.*n2(col*vec2(.11,.3)+3.,15));
    float nl=dot(N,uSun);vec2 gp=(uCam.xz+Q.xz-uSun.xz/uSun.y*(uCam.y+Q.y))/uPeriod;
    float gb=smoothstep(.3,.7,textureLod(uGobo,gp,0.).r);gb=mix(gb,.72,smoothstep(1500.,3600.,w));
    float sun=nl>0.?shadow(Q,N,mpp)*gb:0.;
    float lit=smoothstep(-.02,.42,nl)*sun;if(ty==22)lit=max(lit,.86);
    vec2 ao=textureLod(uAO,t,0.).rg;float up=N.y;
    float shade=mix(.57,.86,smoothstep(.05,-.7,up));shade=mix(shade,.25,smoothstep(.25,.9,up));
    shade+=.07*dot(N,normalize(vec3(-uSun.z,0.,uSun.x)));
    D=mix(shade,mix(.12,.01,sat(nl*1.6)),lit);
    float tone=g0.a-128./255.;D+=tone*(tone>0.?1.05-.45*D:1.)*1.0;
    if(ty==11){float k=mirror(P,rf),q=n2(vec2(rf.x/33.,rf.y/1.7),14);D=D*.55+k*smoothstep(.08,.5,q+k*.55)*.92;}
    D+=(1.-ao.x)*.36*(1.-.35*lit)+(1.-ao.y)*.42;
    /* bounce from the bright haze below lifts the feet of the towers */
    D-=.12*smoothstep(260.,40.,uCam.y+P.y)*(1.-lit);
    /* what is close to the eye is drawn darker, a frame for the rest */
    D+=.2*smoothstep(95.,18.,w)*(1.-lit)*(up>.6?.4:1.);
    det=g0.b;
    /* round and ragged things get their outline from the picture itself */
    vec2 o1=vec2(1.05*uPx,0.);float eD=0.,near=w;
    for(int k=0;k<4;k++){vec2 q=(k&1)==0?o1.xy:o1.yx;if(k>1)q=-q;ivec2 j=ivec2(clamp(vec2(ip)+q,vec2(0.),uRes-1.));
      float z=lin(texelFetch(uDepth,j,0).r);vec4 h=texelFetch(uG1,j,0);int mm=int(h.a*255.+.5);
      if(((m|mm)&64)!=0){float dz=abs(z-w)/min(z,w);float e=smoothstep(.012,.05,dz-2.5*mpp/w);
        vec3 M=octD(h.xy);e=max(e,smoothstep(.45,.9,1.-dot(M,N))*.75*step(dz,.05));
        if((m&31)==13&&(mm&31)==13)e*=.55;edge=max(edge,e*mix(1.,.55,step(z,w)));}
      vec2 q2=q*3.7;ivec2 j2=ivec2(clamp(vec2(ip)+q2,vec2(0.),uRes-1.));near=min(near,lin(texelFetch(uDepth,j2,0).r));}
    edge*=mix(.6,1.,sat(140./w))*(.6+.6*wf.r);
    /* a pale halo round nearer forms, so depth reads as in an ink drawing */
    float halo=smoothstep(.06,.4,(w-near)/w-5.*mpp/w);
    D*=1.-.62*halo;det*=1.-.8*halo;
    float air=airT(w,uCam.y+P.y)*edgeOf(w);D*=.07+.93*air;det*=air;edge*=pow(air,.8);
    float lift=ms.r;D*=1.-lift*.96;det*=1.-lift*.95;edge*=1.-lift*.9;
    /* shafts: drawn into the darks with the corner of an eraser */
    float sf=smoothstep(.42,.8,ms.g)*sat(w/700.)*.34;D*=1.-sf;
  }else{
    vec3 q=normalize(r);float c=textureLod(uNoise,vec3(q.xz/(abs(q.y)+.32)*.16+uTime*.0004,.3),0.).r;
    D=.075*smoothstep(.45,.95,c)*smoothstep(-.05,.25,q.y)+.02*(pap.g-.4);
  }
  /* the draughtsman lays in washes first and saves the darks for last */
  float done=1.;if(uDraw<1.6){float lay=uDraw-.2-(sky?1.:turnOf(w))*.44-.2*n2(rf/vec2(3.4,66.)+3.,2)-.12*n2(rf/vec2(120.,150.),8)-.12*D;
    done=smoothstep(0.,.05,lay);D*=done;det*=smoothstep(0.,.05,lay-.03);edge*=smoothstep(0.,.05,lay+.12);}

  /* even the darkest corner is still made of strokes */
  D=D<.66?max(D,0.):.66+.24*(1.-exp(-(D-.66)*3.4));
  float s1=g0.r,s2=g0.g;if(sky){vec4 k=textureLod(uPaper,rf*vec2(.02,.0016),0.);s1=k.r;s2=.5;}
  /* strokes vary the pressure, the tooth decides where the graphite lands */
  float str=(s1-.5)*.62+(s2-.5)*mix(.06,.5,smoothstep(.42,.8,D));
  float d=D+str*D*(1.24-D)*1.05+(pap.g-.5)*.05*D;
  float g=mix(.24,.76,H);
  float ink=smoothstep(-.42,.42,d-g)*smoothstep(0.,.16,d);
  ink=mix(ink,d,.58-.12*clamp(uPx-1.,0.,1.));
  vec4 li=texelFetch(uInk,ivec2(px),0);
  ink*=1.-li.b*.9;float hard=max(det*.92,edge*.95)*(1.-li.b);
  float L1=sat(li.r*1.25-.34*(1.-li.r)*(H-.25)),L2=sat(hard*1.2-.42*(1.-hard)*(H-.2))*step(.01,hard);
  vec3 sh=sheet(rf);float rule=sat(max(sh.z,under(rf)*.62*sh.y)*1.3-.55*(H-.1));L1*=mix(sh.y,sh.x,step(.02,li.b));L2*=sh.x;
  float all=1.-(1.-sat(ink)*.86*sh.x)*(1.-L2*.8)*(1.-L1*.92)*(1.-rule*.7);
  all*=1.-li.g*sh.y;

  if(uNight<.5){
    vec3 paper=vec3(.925,.921,.91)*(1.-.02*(pap.g-.5)-.024*(H-.5));
    vec2 v=vT-.5;paper*=1.-.10*smoothstep(.35,.78,length(v*vec2(1.,.92)));
    vec3 lead=vec3(.088,.088,.096);
    o=vec4(mix(paper,lead,all),1.);
  }else{
    float glow=(m&128)!=0&&!sky?1.:0.;
    vec3 paper=vec3(.082,.088,.105)*(1.+.25*(pap.g-.5)+.18*(H-.5));
    float up=sky?0.:1.;float B=sat((1.-D/max(done,.2))*.62-.12)*done*up*pow(airT(w,uCam.y+P.y),1.2)*(1.-.4*ms.r)+ms.r*.3*done+textureLod(uAO,t,0.).b*.55*done*pow(airT(w,uCam.y+P.y),.7);
    if(!sky&&ty==22)B=max(B,(.6-D*2.1)*done*pow(airT(w,uCam.y+P.y),.6));if(!sky&&ty==11)B+=.12*done*(1.-D);
    B=sat(B+str*B*(1.15-B)*2.3);float chalk=smoothstep(-.3,.34,B-g)*smoothstep(.03,.26,B);
    float l=max(max(L1*.85,L2*.4*(1.-glow)),max(chalk*.62*sh.x,rule*.6));l=max(l,sh.x*done*glow*pow(airT(w,uCam.y+P.y),.42)*(1.-ms.r*.6)*(.78+.3*(1.-H)));
    o=vec4(mix(paper,vec3(.93,.92,.88),sat(l)),1.);
  }
  if(uDbg>.5){int k=int(uDbg+.5);o=vec4(1.);if(k==1)o.rgb=vec3(D);if(k==2)o.rgb=N*.5+.5;if(k==3)o.rgb=vec3(g0.r);if(k==4)o.rgb=vec3(ms.r,ms.g,0.);if(k==5)o.rgb=vec3(li.r);if(k==6)o.rgb=vec3(textureLod(uAO,t,0.).rg,0.);if(k==7)o.rgb=vec3(g0.b);if(k==8)o.rgb=vec3(fract(log2(w)));if(k==9)o.rgb=vec3(H);if(k==10)o.rgb=vec3(ink);}
}`;

  UC.glsl = { SURFACE_VS, SURFACE_FS, SHADOW_VS, SHADOW_FS, GREEN_VS, GREEN_FS, LINE_VS, LINE_FS, PEOPLE_VS, PEOPLE_FS, GOBO_VS, GOBO_FS, FULL_VS, TILE_FS, SHUT_FS, AO_FS, MIST_FS, PAGE_FS };
}
