/* post */
const FS=COMMON+`out vec2 vU;`+TRI.replace('ZZ','0.');
S.bright=[FS,COMMON+`uniform sampler2D tCol;in vec2 vU;out vec4 o;void main(){vec2 e=uRes.zw*1.5;
  vec3 c=(texture(tCol,vU+e*vec2(-1,-1)).rgb+texture(tCol,vU+e*vec2(1,-1)).rgb+texture(tCol,vU+e*vec2(-1,1)).rgb+texture(tCol,vU+e).rgb)*.25;
  float l=dot(c,vec3(.3,.59,.11));o=vec4(c*smoothstep(.62,1.,l),1.);}`];
// shafts of light: the open sky round a low sun, smeared away from it in two passes of ten steps each
S.rays=[FS,COMMON+`uniform sampler2D tDep,tCol,tSrc;uniform vec4 uS;in vec2 vU;out vec4 o; // the sun on the page, strength, which pass
void main(){
  vec2 D=uS.xy-vU,a=vec2(uRes.x/uRes.y,1.);float s=0.,j=texture(tNoise,gl_FragCoord.xy/256.).a;
  for(int i=0;i<10;i++){vec2 u=vU+D*.88*(uS.w<.5?(float(i)+j)*.01:float(i)*.1);float in_=step(abs(u.x-.5),.5)*step(abs(u.y-.5),.5);
    if(uS.w<.5){vec2 q=(uS.xy-u)*a;s+=in_*step(.999999,texture(tDep,u).r)*exp(-dot(q,q)*5.)*smoothstep(.55,.85,dot(texture(tCol,u).rgb,vec3(.3,.59,.11)));}else s+=in_*texture(tSrc,u).r*(1.-.055*float(i));}
  o=vec4(vec3(s*.1),1.);
}`];
S.blur=[FS,COMMON+`uniform sampler2D tSrc;uniform vec2 uD;in vec2 vU;out vec4 o;void main(){vec3 c=texture(tSrc,vU).rgb*.2;
  for(int i=1;i<=5;i++){float w=exp(-float(i*i)/9.)*.2*.78;c+=(texture(tSrc,vU+uD*float(i)*1.4).rgb+texture(tSrc,vU-uD*float(i)*1.4).rgb)*w;}o=vec4(c,1.);}`];
S.ink=[FS,COMMON+`uniform sampler2D tCol,tNrm,tDep,tGlow,tRays;uniform vec4 uS;in vec2 vU;out vec4 o;
float lin(float z){return 2.*uMisc.x*uMisc.y/(uMisc.y+uMisc.x-(z*2.-1.)*(uMisc.y-uMisc.x));}
void main(){
  int md=int(uUp.w+.5);
  vec3 c=texture(tCol,vU).rgb;
  // hand wobble: the lines are sampled through slow noise so they never sit exactly on the edge
  vec2 px=uRes.zw*max(1.,uRes.y/900.);
  vec2 wb=(texture(tNoise,vU*uRes.xy/330.).rb-.5)*2.6*px;vec2 u=vU+wb;
  float th=.42+.62*texture(tNoise,vU*uRes.xy/210.+.4).r;   // a dip pen: the line swells and thins
  vec2 e=px*th;
  float z0=texture(tDep,u).r,z1=texture(tDep,u+e*vec2(-1,-1)).r,z2=texture(tDep,u+e).r,z3=texture(tDep,u+e*vec2(1,-1)).r,z4=texture(tDep,u+e*vec2(-1,1)).r;
  vec4 n0=texture(tNrm,u),n1=texture(tNrm,u+e*vec2(-1,-1)),n2=texture(tNrm,u+e),n3=texture(tNrm,u+e*vec2(1,-1)),n4=texture(tNrm,u+e*vec2(-1,1));
  // window depth is linear across any flat surface, so its Laplacian is zero except at a true silhouette
  float lap=abs(z1+z2-2.*z0)+abs(z3+z4-2.*z0);
  float zm=z0,wk=n0.a;
  if(z1<zm){zm=z1;wk=n1.a;}if(z2<zm){zm=z2;wk=n2.a;}if(z3<zm){zm=z3;wk=n3.a;}if(z4<zm){zm=z4;wk=n4.a;}
  float ez=smoothstep(.05,.16,lap/max(1.-zm,1e-7));
  float en=smoothstep(.22,.62,length(n1.xyz-n2.xyz)+length(n3.xyz-n4.xyz))*min(min(n0.a,min(n1.a,n2.a)),min(n3.a,n4.a));
  float ds=lin(zm);
  float k=max(ez*wk,en*.85*step(.8,n0.a))*(1.-fogAmt(ds)*.85)*smoothstep(9000.,1500.,ds);
  bool sky=distance(n0.xyz,vec3(.5))<.05;
  if(md==2)c=sky&&k<.2?c:mix(vec3(1.,.985,.93),cInk.rgb,max(k,smoothstep(.55,.15,dot(c,vec3(.3,.59,.11)))*.35*float(!sky&&z0<.99999)));
  else if(md==3)c=sky?vec3(.5,.5,1.):n0.xyz;
  else if(md==4)c=vec3(1.-pow(sat(log2(1.+lin(z0))/15.),1.))*vec3(1.,.97,.9);
  else{
    if(md!=1)c=mix(c,cInk.rgb*.55+c*.06,k*.92);
    vec3 g=texture(tGlow,vU).rgb;
    c+=g*(.16+.20*(1.-c))*(1.+uSun.w);
    if(uS.z>0.){float r=smoothstep(.015,.62,texture(tRays,vU).r);c=mix(c,cSun.rgb*vec3(1.,.84,.60),r*uS.z*(sky?.14:.60));}   // light shafts
    float l=dot(c,vec3(.3,.59,.11));
    c=mix(vec3(l),c,1.06);
    c=mix(c,c*c*(3.-2.*c),.22);
    vec2 q=vU-.5;c*=1.-dot(q,q)*.26;
    // tooth of the paper
    float pg=texture(tNoise,vU*uRes.xy/256.).a-.5;c*=1.+pg*.028;
  }
  o=vec4(c,md==2?1.:max(k,.6*step(.97,n0.a)));   // where ink went down, the last pass has an edge to smooth
}`];
// a lens, for the one place where the eye is down among the flowers. uDf: distance in focus, how fast it goes soft, widest circle in pixels
const LENS=`uniform vec4 uDf;uniform sampler2D tDep;float lin(float z){return 2.*uMisc.x*uMisc.y/(uMisc.y+uMisc.x-(z*2.-1.)*(uMisc.y-uMisc.x));}float circ(float z){float c=1.-uDf.x/z;c=sign(c)*max(abs(c)-.34,0.)*uDf.y;return (c>0.?min(c,1.)*.36:max(c,-1.))*uDf.z;}`;   // sharp for a hand's breadth on either side, gentle on the sky
S.lens=[FS,COMMON+LENS+`uniform sampler2D tSrc;in vec2 vU;out vec4 o;
void main(){float z=lin(texture(tDep,vU).r),c0=abs(circ(z)),r=.7,n=1.,near=0.;vec3 s=texture(tSrc,vU).rgb;vec2 e=uRes.zw;float a=texture(tNoise,gl_FragCoord.xy/256.).a*6.28;
  for(int i=0;i<64;i++){r=sqrt((float(i)+.6)/64.)*uDf.z;a+=2.39996;vec2 u=vU+vec2(cos(a),sin(a))*r*e;vec3 q=texture(tSrc,u).rgb;float zq=lin(texture(tDep,u).r),c=circ(zq),k=abs(c);if(zq>z)k=min(k,c0*2.);
    float m=smoothstep(r-1.5,r+1.5,k),l=1.+3.*smoothstep(.80,1.,dot(q,vec3(.3,.59,.11)));s+=mix(s/n,q,m)*l;n+=l;near+=m*step(c,-1.);}
  o=vec4(s/n,near/64.);}`];
// the picture itself is antialiased by multisampling; only drawn lines need this
S.fxaa=[FS,COMMON+LENS+`uniform sampler2D tSrc,tSoft;uniform float uAA;in vec2 vU;out vec4 o;float lm(vec3 c){return dot(c,vec3(.299,.587,.114));}
void aa(){vec2 e=uRes.zw;vec4 T=texture(tSrc,vU),t0=texture(tSrc,vU+e*vec2(-1,-1)),t1=texture(tSrc,vU+e*vec2(1,-1)),t2=texture(tSrc,vU+e*vec2(-1,1)),t3=texture(tSrc,vU+e);vec3 m=T.rgb;
  float a=lm(t0.rgb),b=lm(t1.rgb),c=lm(t2.rgb),d=lm(t3.rgb),M=lm(m),W=max(uAA,sat(max(T.a,max(max(t0.a,t1.a),max(t2.a,t3.a)))*2.-.3));
  if(W<.02){o=vec4(m,1.);return;}
  float lo=min(M,min(min(a,b),min(c,d))),hi=max(M,max(max(a,b),max(c,d)));
  if(hi-lo<max(.04,hi*.11)){o=vec4(m,1.);return;}
  vec2 g=vec2(-((a+b)-(c+d)),(a+c)-(b+d));float r=max((a+b+c+d)*.03,.0078);
  g=clamp(g/(min(abs(g.x),abs(g.y))+r),-6.,6.)*e;
  vec3 A=.5*(texture(tSrc,vU+g*(1./3.-.5)).rgb+texture(tSrc,vU+g*(2./3.-.5)).rgb),B=A*.5+.25*(texture(tSrc,vU-g*.5).rgb+texture(tSrc,vU+g*.5).rgb);
  float lb=lm(B);o=vec4(mix(m,lb<lo||lb>hi?A:B,W),1.);}
void main(){aa();if(uDf.w>0.){vec4 b=texture(tSoft,vU);o.rgb=mix(o.rgb,b.rgb,max(smoothstep(.8,3.2,abs(circ(lin(texture(tDep,vU).r)))),sat(b.a*2.2))*uDf.w);}}`];
