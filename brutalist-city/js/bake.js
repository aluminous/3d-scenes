// Source textures, painted once on the graphics card at start-up. They only hold detail finer
// than about half a metre. Anything larger comes from world-space noise in materials.js, so no
// texture is ever seen twice in the same way.
export const HEAD = `#version 300 es
precision highp float; precision highp int; precision highp sampler2D; precision highp sampler2DShadow; precision highp sampler2DArray;
#define PI 3.14159265
#define sat(x) clamp(x,0.,1.)
float h11(float p){p=fract(p*.1031);p*=p+33.33;p*=p+p;return fract(p);}
float h21(vec2 p){vec3 q=fract(vec3(p.xyx)*.1031);q+=dot(q,q.yzx+33.33);return fract((q.x+q.y)*q.z);}
vec2 h22(vec2 p){vec3 q=fract(vec3(p.xyx)*vec3(.1031,.1030,.0973));q+=dot(q,q.yzx+33.33);return fract((q.xx+q.yz)*q.zy);}
float ign(vec2 p,float f){p+=5.588238*f;return fract(52.9829189*fract(dot(p,vec2(.06711056,.00583715))));}
float lum(vec3 c){return dot(c,vec3(.2126,.7152,.0722));}
float pow2(float x){return x*x;} // pow() must not be given negative numbers
`;
export const FSQ = `#version 300 es
out vec2 vT; void main(){vec2 p=vec2((gl_VertexID<<1)&2,gl_VertexID&2);vT=p;gl_Position=vec4(p*2.-1.,0,1);}`;

const NOISE = `
uint uh(uvec2 q){q=1103515245U*((q>>1U)^(q.yx));return 1103515245U*((q.x)^(q.y>>3U));}
vec2 g2(ivec2 i,ivec2 per,int s){i=((i%per)+per)%per;uint n=uh(uvec2(i.x+s*131,i.y+s*317+7));float a=float(n&0xffffU)/65535.*6.2831853;return vec2(cos(a),sin(a));}
float r1(ivec2 i,ivec2 per,int s){i=((i%per)+per)%per;return float(uh(uvec2(i.x+s*157,i.y+s*211+3))&0xffffU)/65535.;}
float pn(vec2 p,ivec2 per,int s){ivec2 i=ivec2(floor(p));vec2 f=fract(p),u=f*f*f*(f*(f*6.-15.)+10.);
 return mix(mix(dot(g2(i,per,s),f),dot(g2(i+ivec2(1,0),per,s),f-vec2(1,0)),u.x),mix(dot(g2(i+ivec2(0,1),per,s),f-vec2(0,1)),dot(g2(i+ivec2(1,1),per,s),f-vec2(1,1)),u.x),u.y);}
float fbm(vec2 t,ivec2 per,int o,int s){float a=.5,r=0.;for(int i=0;i<o;i++){r+=a*pn(t*vec2(per),per,s+i);per*=2;a*=.5;}return r;}
vec3 wor(vec2 p,ivec2 per,int s){ivec2 i=ivec2(floor(p));vec2 f=fract(p);float a=9.,b=9.,id=0.;for(int y=-1;y<=1;y++)for(int x=-1;x<=1;x++){ivec2 q=ivec2(x,y);vec2 o=vec2(q)+vec2(r1(i+q,per,s),r1(i+q,per,s+9))-f;float d=dot(o,o);if(d<a){b=a;a=d;id=r1(i+q,per,s+5);}else if(d<b)b=d;}return vec3(sqrt(a),sqrt(b),id);}
`;
const BAKE = body => HEAD + NOISE + `in vec2 vT; out vec4 o; uniform float uL;` + body;

// Sixteen planks, each .14 m by 3 m, as they print into concrete. Height in metres, brightness, pores
export const BAKE_PLANK = BAKE(`
void main(){int J=int(uL+.5),s=J*37+5;ivec2 b=ivec2(64,1);float x=vT.x,y=vT.y;vec4 h=vec4(r1(ivec2(J,0),ivec2(64),1),r1(ivec2(J,1),ivec2(64),1),r1(ivec2(J,2),ivec2(64),1),r1(ivec2(J,3),ivec2(64),1));
 float wv=pn(vec2(.37,y*2.),ivec2(64,2),s),w2=pn(vec2(x*1.6,y*6.),ivec2(64,6),s+1),w3=pn(vec2(x*3.,y*17.),ivec2(64,17),s+2);
 // growth rings: flat sawn boards show arches, quarter sawn ones run straight
 float c=.5+(h.x-.5)*1.1+wv*.25,H;
 if(J%4==1)H=x*mix(1.,1.7,h.y)+wv*.12+w2*.10;
 else H=(x-c)*(x-c)*mix(1.6,4.6,h.y)+pn(vec2(.61,y*3.),ivec2(64,3),s+3)*mix(.5,2.,h.z)+w2*.34;
 float kn=0.,kr=0.;
 for(int k=0;k<2;k++){if((J+k)%3!=0)continue;vec2 q=vec2(x-mix(.2,.8,r1(ivec2(J,4+k),ivec2(64),2)),fract(y-r1(ivec2(J,6+k),ivec2(64),2)+.5)-.5)*vec2(.14,3.);q.y*=.72;float R=mix(.007,.017,h.w),d=length(q)*(1.+.25*w3);H+=1.1*exp(-d*d/(R*R*5.));kn=max(kn,smoothstep(R,R*.72,d));kr+=(.5+.5*cos(d*2100.))*smoothstep(R,R*.5,d);}
 float cl=r1(ivec2(J,8),ivec2(64),3),po=r1(ivec2(J,9),ivec2(64),3);
 float rg=H*mix(5.,10.,h.w),lw=fract(rg);lw=smoothstep(.1,.88,lw)*(1.-smoothstep(.92,1.,lw));float vis=mix(.3,1.,smoothstep(-.25,.3,pn(vec2(x*2.,y*4.),ivec2(64,4),s+4)))*mix(.5,2.,cl);
 float f1=pn(vec2(x*34.,y*16.),ivec2(64,16),s+5),f2=pn(vec2(x*17.,y*7.),ivec2(64,7),s+6),f3=pn(vec2(x*60.,y*60.),ivec2(64,60),s+7);
 float sp=smoothstep(.030,.0,abs(x-mix(.15,.85,h.z)-wv*.06-w2*.02))*smoothstep(.02,.22,pn(vec2(.2,y*5.),ivec2(64,5),s+8));
 vec3 w=wor(vec2(x*6.,y*128.),ivec2(64,128),s+9);float bug=smoothstep(.34*w.z-.06,.12*w.z,w.x)*step(mix(.99,.86,po*po),w.z);
 vec3 v=wor(vec2(x*12.,y*256.),ivec2(64,256),s+10);bug=max(bug,.6*smoothstep(.3,.12,v.x)*step(mix(1.,.90,po),v.z));
 float saw=J%5==2?.5+.5*sin((y*3.+x*.012+w3*.004)*6.2831/.0165):.5;
 float ed=min(x,1.-x)*.14,cr=smoothstep(.0055,.0,ed+w3*.004+f3*.003);
 float ht=-lw*vis*.00055+f1*.0011+f2*.0010+f3*.0004-sp*.0016-kn*.0008+kr*.0003+(saw-.5)*.00022-bug*.0032-cr*.0018+(x-.5)*(x-.5)*.0014*(h.x-.4);
 float gr=mix(1.25,.55,cl);float al=.55-lw*vis*.125+(f1*.30+f2*.30)*gr+f3*.14-sp*.26-kn*.12-kr*.06+(saw-.5)*.035-bug*.30-cr*.16+w2*.10;
 o=vec4(ht,al,bug,1);}`);

// Smooth cast face, 3 m: sand, a trace of plywood grain, air pores in two sizes
export const BAKE_CAST = BAKE(`
void main(){vec2 t=vT;float mid=fbm(t,ivec2(11),5,9),sand=fbm(t,ivec2(120),3,17),fib=pn(t*vec2(210,12),ivec2(210,12),31)*.6+pn(t*vec2(420,30),ivec2(420,30),32)*.4;
 vec2 q=t+vec2(pn(t*70.,ivec2(70),51),pn(t*70.,ivec2(70),52))*.0035;
 vec3 a=wor(q*52.,ivec2(52),5),b=wor(q*130.,ivec2(130),6);
 float ra=mix(.04,.17,a.z*a.z),bug=smoothstep(ra,ra*.55,a.x)*step(.70,fract(a.z*7.3));bug=max(bug,.7*smoothstep(.24,.1,b.x)*step(.86,b.z));
 float ht=mid*.0024+sand*.0017+fib*.00035-bug*.0042;
 o=vec4(ht,.54+mid*.30+sand*.34+fib*.10-bug*.34,bug,1);}`);

// Dirt, 3 m. R ragged cloud, G short broken vertical dashes, B spots, A distance to a crack
export const BAKE_GRUNGE = BAKE(`
void main(){vec2 t=vT;float r=fbm(t,ivec2(6),7,1);
 vec2 q=t+vec2(pn(t*vec2(14,8),ivec2(14,8),71)*.006+pn(t*vec2(60,30),ivec2(60,30),72)*.0014,0);
 float a=pn(q*vec2(64,5),ivec2(64,5),3),b=pn(q*vec2(140,13),ivec2(140,13),4),c=pn(q*vec2(290,31),ivec2(290,31),5),k=fbm(t,ivec2(26),4,61);
 float d=a*.52+b*.62+c*.48+k*.55;
 vec2 p=t+vec2(pn(t*90.,ivec2(90),21),pn(t*90.,ivec2(90),22))*.003;vec3 w=wor(p*38.,ivec2(38),23),v=wor(p*100.,ivec2(100),24);
 float s=smoothstep(.30*w.z,.13*w.z,w.x)*step(.55,w.z);s=max(s,.75*smoothstep(.26,.1,v.x)*step(.78,v.z));
 vec2 m=t+vec2(fbm(t,ivec2(9),5,41),fbm(t,ivec2(9),5,47))*.10;vec3 e=wor(m*6.,ivec2(6),33);
 o=vec4(sat(r*1.15+.5),sat(d*.80+.5),sat(s),sat((e.y-e.x)*6.));}`);

// Stones, 1.5 m: roof ballast as it is, asphalt and exposed aggregate at a smaller scale
export const BAKE_STONE = BAKE(`
void main(){vec2 t=vT+vec2(fbm(vT,ivec2(30),3,1),fbm(vT,ivec2(30),3,2))*.018;float H=0.,A=.3,K=0.;
 for(int l=0;l<3;l++){int n=l==0?30:l==1?56:104;vec3 w=wor(t*float(n),ivec2(n),11+l*7);float R=mix(.36,.62,fract(w.z*5.1)),e=min((w.y-w.x)*1.5,1.-w.x/R)*step(l==0?.30:.12,w.z);float g=sat(e*2.2);float h=sqrt(g*(2.-g))*(l==0?1.:l==1?.62:.36)*.021*(.7+.5*fract(w.z*3.3));if(g>0.&&h>H){H=h;A=fract(w.z*17.7);K=1.;}}
 float f=fbm(vT,ivec2(150),2,40);
 o=vec4(H+f*.0010,mix(.22,.32+.52*A+f*.3,K)*mix(.45,1.,smoothstep(0.,.009,H)),K,1);}`);

// Road surface, 1.2 m: stones rolled flat into a dark binder, most of them small, and a few large chippings.
// The mask is 0 in the binder, .5 on a small stone, 1 on a chipping
export const BAKE_TAR = BAKE(`
void main(){vec2 t=vT+vec2(fbm(vT,ivec2(40),2,1),fbm(vT,ivec2(40),2,2))*.010;float H=0.,A=0.,K=0.;
 for(int l=0;l<3;l++){int n=l==0?27:l==1?84:176;vec3 w=wor(t*float(n),ivec2(n),31+l*11);float r=l==0?mix(.15,.25,fract(w.z*7.3)):mix(.34,.56,fract(w.z*5.1)),e=min((w.y-w.x)*1.4,1.-w.x/r)*step(l==0?.22:.10,w.z),g=smoothstep(0.,.36,e),h=g*(l==0?1.:l==1?.74:.46)*(.80+.30*fract(w.z*3.3));if(g>.02&&h>H){H=h;A=fract(w.z*17.7);K=l==0?1.:.5;}}
 float f=fbm(vT,ivec2(160),2,40);
 o=vec4(H*.0034+f*.0009,mix(.17+f*.16,.34+.42*A+f*.24,smoothstep(.05,.5,H)),K,1);}`);

// Rough grass, 1.5 m: tufts of bent blades lying over each other. The mask marks the dead, straw-coloured ones
export const BAKE_TURF = BAKE(`
void main(){float H=0.,A=0.,D=0.;float cl=fbm(vT,ivec2(5),3,60);
 for(int l=0;l<3;l++){int n=l==0?10:l==1?15:23;ivec2 per=ivec2(n);vec2 p=vT*float(n);ivec2 i=ivec2(floor(p));float cell=1.5/float(n);
  for(int y=-1;y<=1;y++)for(int x=-1;x<=1;x++){ivec2 c=i+ivec2(x,y);int s=71+l*40;vec2 o=(p-vec2(c)-vec2(r1(c,per,s),r1(c,per,s+1)))*cell;float dry=r1(c,per,s+2);if(dot(o,o)>.03)continue;
   for(int k=0;k<8;k++){float a=(float(k)+r1(c,per,s+4+k)*1.6)*.7854,q=r1(c,per,s+14+k),len=mix(.05,.155,q)*(l==2?.62:1.);vec2 d=vec2(cos(a),sin(a));float u=dot(o,d),v=dot(o,vec2(-d.y,d.x));if(u<0.||u>len)continue;
    float t=u/len,e=abs(v-(q-.5)*9.*u*u),w=.0034*(1.-t*t)*(.7+.6*r1(c,per,s+24+k));if(e>w)continue;
    float z=.006*float(2-l)+.052*q*sin(t*2.3)+.003*(1.-e/w)+.01*dry;if(z>H){H=z;A=(.30+.70*sqrt(t))*(.55+.75*r1(c,per,s+34+k))*(1.-.35*step(v,(q-.5)*9.*u*u));D=step(.60+cl*.9,dry*.55+.5*r1(c,per,s+44+k));}}}}
 float f=fbm(vT,ivec2(90),3,41);o=vec4(H*.55+f*.0015,H>0.?A*.80:.14+f*.16,D,1);}`);

// Height to slope. Red and green carry the slope, blue the brightness, alpha the mask
export const SLOPE = HEAD + `in vec2 vT; out vec4 o; uniform sampler2D uT; uniform vec2 uM; uniform float uR,uClampX;
void main(){ivec2 n=textureSize(uT,0),c=ivec2(gl_FragCoord.xy);ivec2 l=c-ivec2(1,0),r=c+ivec2(1,0);if(uClampX>.5){l.x=max(l.x,0);r.x=min(r.x,n.x-1);}l=(l+n)%n;r=r%n;
 float a=texelFetch(uT,l,0).r,b=texelFetch(uT,r,0).r,d=texelFetch(uT,(c-ivec2(0,1)+n)%n,0).r,u=texelFetch(uT,(c+ivec2(0,1))%n,0).r;vec4 k=texelFetch(uT,c,0);
 vec2 g=vec2(b-a,u-d)*vec2(n)/uM*.5;o=vec4(sat(g/uR*.5+.5),sat(k.g),sat(k.b));}`;

export const BAKE_CLOUD = BAKE(`
float wf(vec2 t,int p,int s){return 1.-(wor(t*float(p),ivec2(p),s).x*.6+wor(t*float(p*2),ivec2(p*2),s+20).x*.27+wor(t*float(p*4),ivec2(p*4),s+40).x*.13);}
void main(){float p=fbm(vT,ivec2(4),7,1)*1.1+.5,w=wf(vT,5,3);
 o=vec4(sat(p*.62+w*.5-.08),sat(wf(vT,14,90)),sat(fbm(vT,ivec2(3),5,55)*1.3+.5),r1(ivec2(gl_FragCoord.xy),ivec2(4096),9));}`);

// Nine sheets of foliage, 512 pixels square: broad leaves, small leaves, pine, a fern frond, blossom,
// ivy strands, plumed grass, one long blade, flowers. R light and dark, G what it is (0 leaf, .5 stem,
// 1 petal), B which way the surface leans, A cut-out
export const LEAF_LAYERS = 9;
export const BAKE_LEAF = BAKE(`
float rn(int i,int s){return r1(ivec2(i,s),ivec2(4096),3);}
vec4 best;float zt;
void put(float d,float z,vec3 c){float a=sat(d*512.+.5);if(a>.02&&z>zt&&a>=min(.5,best.a+.02)||a>best.a){zt=z;best=vec4(c,max(a,best.a));}}
// a leaf from its stalk o along d, l long, w across, with n teeth
void leaf(vec2 p,vec2 o,vec2 d,float l,float w,float n,float z,float t){vec2 q=p-o;float u=dot(q,d)/l,v=dot(q,vec2(-d.y,d.x));if(u<-.02||u>1.02)return;float k=sat(u),e=w*sin(PI*pow(k,.62))*(1.-.35*k)*(1.+.16*cos(u*n)*step(.5,n)),r=abs(v)/w;
 float vein=1.-.30*smoothstep(.06,.0,r)-.10*smoothstep(.35,.0,abs(fract(u*6.-r*1.4)-.5));put(e-abs(v),z,vec3(sat((.42+.62*t)*vein*(.80+.30*u)),0.,.5+.5*clamp(v/w,-1.,1.)));}
void twig(vec2 p,vec2 a,vec2 b,float w,float t){vec2 d=b-a;float h=sat(dot(p-a,d)/dot(d,d));put(w*(1.-.6*h)-length(p-a-d*h),-1.,vec3(t,0.,.5));}
void main(){int K=int(uL+.5);vec2 p=vT;best=vec4(.5,K==4?1.:K==8?smoothstep(.36,.48,p.y):0.,.5,0.);zt=-9.; // the empty parts matter: they blend into the small mips
 if(K==0||K==1){int n=K==0?84:130;float L=K==0?.165:.110;
  for(int i=0;i<7;i++){float a=(float(i)/6.-.5)*2.4;twig(p,vec2(.5,.04),vec2(.5+sin(a)*.38,.30+cos(a)*.42),.007,0.);}
  for(int i=0;i<n;i++){float a=rn(i,1)*6.283,r=sqrt(rn(i,2))*(.5-L*.62);vec2 c=.5+r*vec2(cos(a),sin(a));float b=atan(c.x-.5,c.y-.32)+(rn(i,3)-.5)*1.9;vec2 d=vec2(sin(b),cos(b));float l=L*mix(.72,1.,rn(i,4));leaf(p,c-d*l*.5,d,l,l*mix(.27,.36,rn(i,5)),K==0?26.:0.,rn(i,6),rn(i,7));}}
 else if(K==2){twig(p,vec2(.5,.02),vec2(.5,.80),.012,0.);for(int i=0;i<18;i++){float a=rn(i,11)*6.283,r=sqrt(rn(i,12))*.30;vec2 c=.5+r*vec2(cos(a),sin(a)),q=p-c;float R=mix(.13,.19,rn(i,13)),l=length(q);if(l>R)continue;float g=atan(q.y,q.x)/6.283*46.+rn(i,14)*9.,k=floor(g),f=abs(fract(g)-.5),len=R*mix(.7,1.,rn(int(k)+60*i+500,15));if(l>len)continue;float w=.5*(1.-.55*l/R)-f;put(w*l*.136*1.5,rn(i,16)-l*2.,vec3(.40+.6*l/R*rn(int(k)+i*60+700,17)+.1,0.,.5+.5*q.x/R));}}
 else if(K==3){float x=p.x-.5,y=p.y,W=.47*pow(sin(PI*pow(sat(y*.93+.07),.72)),.8);twig(p,vec2(.5,0.),vec2(.5,.98),.010,0.);float s=(y-abs(x)*.45)*19.,f=fract(s)-.5;int k=int(floor(s))+(x>0.?40:0);float u=abs(x)/max(W*mix(.84,1.,rn(k,91)),.01),lw=.45*pow(max(0.,1.-u),.45)*(.66+.34*abs(cos(abs(x)*82.+sign(f)*.5)));if(y>.03&&u<1.)put((lw-abs(f))/19.,1.,vec3(.42+.30*u+.25*rn(k,92)-.22*(1.-smoothstep(0.,.09,abs(f))),0.,.5+.9*f));}
 else if(K==4){for(int i=0;i<5;i++){float a=(float(i)/4.-.5)*2.6;twig(p,vec2(.5,.02),vec2(.5+sin(a)*.38,.30+cos(a)*.45),.009,0.);}
  for(int i=0;i<10;i++){float a=rn(i,31)*6.283,r=sqrt(rn(i,32))*.42;vec2 c=.5+r*vec2(cos(a),sin(a)),d=vec2(sin(a*3.),cos(a*3.));leaf(p,c-d*.05,d,.085,.018,0.,-.5+rn(i,33)*.2,rn(i,34));}
  for(int i=0;i<170;i++){float a=rn(i,21)*6.283,r=sqrt(rn(i,22))*.455;vec2 c=.5+r*vec2(cos(a),sin(a)),q=p-c;float R=mix(.026,.041,rn(i,23)),l=length(q);if(l>R)continue;float g=atan(q.y,q.x)+rn(i,24)*6.;float e=R*(.70+.30*sqrt(abs(cos(g*2.5))));put(e-l,rn(i,25),vec3(sat(.55+.45*l/R-.3*step(l,R*.2)-.15*smoothstep(.25,.0,abs(cos(g*2.5)))),1.,.5+.4*q.x/R));}}
 else if(K==5){for(int s=0;s<6;s++){float x0=.10+.16*float(s)+(rn(s,41)-.5)*.06,h=mix(.0,.45,rn(s,42)*rn(s,42));float xs=x0+.022*sin(p.y*17.+float(s)*2.);if(p.y>h)put(.0045-abs(p.x-xs),-1.,vec3(0.,0.,.5));
   for(int i=0;i<15;i++){float y=1.-(float(i)+rn(i+s*20,43)*.6)/15.;if(y<h)continue;vec2 c=vec2(x0+.022*sin(y*17.+float(s)*2.),y);float m=(i&1)==0?1.:-1.,b=m*(1.5+.5*rn(i+s*20,44));leaf(p,c,vec2(sin(b),cos(b)),mix(.075,.105,rn(i+s*20,45)),.034,0.,rn(i+s*20,46),rn(i+s*20,47));}}}
 else if(K==6){for(int i=0;i<30;i++){float x0=.5+(rn(i,51)-.5)*.16,b=(rn(i,52)-.5)*.86,h=mix(.55,.97,rn(i,53)),t=p.y/h;if(t>1.)continue;float x=x0+b*t*t;put(.0085*(1.-t*t)-abs(p.x-x),rn(i,54),vec3(.35+.55*t*rn(i,55)+.1,rn(i,56)>.8?.8:0.,.5));}
  for(int i=0;i<6;i++){float b=(rn(i,61)-.5)*.62,h=mix(.80,.99,rn(i,62)),t=p.y/h;if(t>1.||t<.0)continue;float x=.5+b*t*t,k=sat((t-.66)/.34);put((.003+.019*sin(PI*sqrt(k)))*(.72+.5*pn(p*vec2(90.,40.),ivec2(90),i))-abs(p.x-x),2.,vec3(.30+.65*k,1.,.5));}}
 else if(K==7){float t=p.y,w=.47*smoothstep(-.02,.22,t)*pow(max(0.,1.-t),.62)*1.25,x=p.x-.5;put(min(w,.47)-abs(x),1.,vec3(.62-.26*smoothstep(.10,.0,abs(x))+.10*sin(x*90.)+.22*smoothstep(.30,.42,abs(x)),0.,.5+x));}
 else{for(int i=0;i<16;i++){float a=(rn(i,71)-.5)*1.5;vec2 o=vec2(.5+(rn(i,72)-.5)*.5,.0),d=vec2(sin(a),cos(a));leaf(p,o,d,mix(.28,.48,rn(i,73)),.022,0.,-.5+.3*rn(i,74),rn(i,75));}
  for(int i=0;i<13;i++){float x0=.5+(rn(i,81)-.5)*.42,h=mix(.42,.92,rn(i,82));vec2 c=vec2(clamp(x0+(rn(i,83)-.5)*.40,.09,.91),h);twig(p,vec2(x0,0.),c,.0062,.42);vec2 q=(p-c)*vec2(1.,1.25);float R=mix(.045,.080,rn(i,84)),l=length(q),g=atan(q.y,q.x)*4.+rn(i,85)*6.;if(l<R)put(R*(.76+.24*abs(cos(g)))-l,rn(i,86),vec3(sat(l<R*.26?.20:.55+.45*l/R-.20*smoothstep(.3,.0,abs(cos(g)))),1.,.5+.4*q.x/R));}}
 o=best;}`);

// ---------------------------------------------------------------- pieces shared by several shaders
export const VN = `
uniform sampler2D uWN; // 512 x 512 random values
vec4 vn(vec2 p){vec2 i=floor(p),f=p-i;f=f*f*f*(f*(f*6.-15.)+10.);return textureLod(uWN,(i+f+.5)/512.,0.);}
vec4 wn(vec2 i){return textureLod(uWN,(i+.5)/512.,0.);}
float fk(float c,float p){return sat(1.6-2.*p/c);}                      // fades a detail of size c out before a pixel p can alias it
vec4 vf(vec2 p,float c,float f){return mix(vec4(.5),vn(p),fk(c,f));}
// stretched along y, coming round after n cells
vec4 vl(vec2 p,float n){vec2 i=floor(p),f=p-i;f=f*f*(3.-2.*f);float x=(i.x+f.x+.5)/512.;return mix(textureLod(uWN,vec2(x,(mod(i.y,n)+.5)/512.),0.),textureLod(uWN,vec2(x,(mod(i.y+1.,n)+.5)/512.),0.),f.y);}
`;

// Posters and shop signs in the graphic taste of the time: flat shapes, few colours. Shared with the walls
export const GRAPHIC = `
vec3 ink(float h){int k=int(h*7.);return k==0?vec3(.72,.16,.05):k==1?vec3(.80,.47,.07):k==2?vec3(.05,.22,.24):k==3?vec3(.70,.66,.56):k==4?vec3(.06,.07,.09):k==5?vec3(.16,.30,.13):vec3(.17,.30,.48);}
vec3 poster(vec2 q,float s,float w){vec4 a=vec4(h11(s*3.1),h11(s*5.7+1.),h11(s*9.3+2.),h11(s*11.9+3.));vec3 g=mix(vec3(.74,.69,.58),ink(a.x),step(.55,a.y)),f=ink(fract(a.x+.33)),e=ink(fract(a.x+.63)),c=g;
 int k=int(a.z*5.);vec2 p=q-vec2(.5,.60);p.y*=1.35;w*=1.5;
 if(k==0){for(int i=0;i<4;i++){float r=.40-.10*float(i);c=mix(c,(i&1)==0?f:g,1.-smoothstep(-w,w,length(p-vec2(0.,-.05*float(i)))-r));}}
 else if(k==1){vec2 t=q*vec2(4.,5.),i=floor(t),u=t-i;float h=h21(i+s*31.);bool d=h<.5?length(h<.25?u:1.-u)<1.:u.x+u.y<1.;if(q.y>.22)c=d?f:mix(g,e,step(.7,h));}
 else if(k==2){float b=smoothstep(-w,w,sin((q.x+q.y*(a.w-.5)*2.)*34.));if(q.y>.25)c=mix(c,f,b);c=mix(c,e,1.-smoothstep(-w,w,length(p)-.20));}
 else if(k==3){for(int i=0;i<6;i++){float x=.12+.13*float(i),h=.28+.5*h11(s+float(i)*7.);if(abs(q.x-x)<.052&&q.y>.22&&q.y<h)c=mix(f,e,step(.5,h11(s*3.+float(i))));}c=mix(c,f,1.-smoothstep(-w,w,length(q-vec2(.70,.82))-.09));}
 else{vec2 r=abs(p-vec2(0.,.03));c=mix(c,f,step(max(r.x,r.y),.34));c=mix(c,g,step(max(r.x,r.y),.24));c=mix(c,e,step(abs(p.x+p.y),.07)*step(max(r.x,r.y),.34));}
 float li=q.y<.17&&q.y>.05?step(fract(q.y*24.),.55)*step(q.x,.55+.35*h11(floor(q.y*24.)+s))*step(.10,q.x):0.;c=mix(c,k==4||a.y<.55?vec3(.07):vec3(.70,.66,.58),li*.85);
 if(min(min(q.x,1.-q.x),min(q.y,1.-q.y))<.035)c=vec3(.72,.70,.64);return c;}
`;
