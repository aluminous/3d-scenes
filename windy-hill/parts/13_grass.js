/* grass: no vertex buffers, every blade is derived from its instance number */
S.grass = [COMMON+SHADOW+LATT+PAVE+`
uniform ivec4 uTile; uniform vec4 uLod; uniform vec4 uLod2; // size,rin,rout,width | height,rows
out vec3 vC;out vec2 vU;flat out vec3 vN;
void main(){
  gl_Position=vec4(2.,2.,2.,1.);vC=vec3(0.);vU=vec2(0.);vN=vec3(0.,1.,0.);
  vec3 r=rnd3(uvec3(gl_InstanceID,uTile.x+4096,uTile.y*8+32768+uTile.z));
  vec2 p=(vec2(uTile.xy)+r.xy)*uLod.x;
  if(abs(p.x)>HALF-2.||abs(p.y)>HALF-2.)return;
  vec3 hg=hGrad(p);float d=eyeTo(p,hg.x);
  float k=mix(.78,1.,r.z);
  float win=smoothstep(uLod.y*k,uLod.y*k*1.18+.001,d)*(1.-smoothstep(uLod.z*k,uLod.z*k*1.18,d));
  if(uLod.y<.01)win=1.-smoothstep(uLod.z*k,uLod.z*k*1.18,d);
  if(win<.02)return;
  vec3 s=rnd3(uvec3(gl_InstanceID+77777,uTile.x+99,uTile.y+uTile.z*512+5555));
  vec4 mk=mask4(p);vec4 N1=nz(p/(uLod.y>90.?61.:3.3)),N2=nz(p/21.);
  float edge=smoothstep(.70,1.12,roughPath(p,mk));   // the same roughened field as the path
  float h=uLod2.x*(.45+.75*s.x)*(.55+.55*N1.r+.45*N2.b)*mix(.16,1.,edge)*win*mix(.12,1.,smoothstep(396.,350.,rimOf(p)));
  if(edge<.12&&s.y>.10)return;
  if(mk.y<.03||(edge<.98&&onSlab(p)>.5))return;
  h*=mix(1.35,1.,smoothstep(.1,.9,mk.y))*smoothstep(.12,.60,distance(p,uCam.xz));             // longer against the rocks, and none in the lens
  float pf=smoothstep(9.5,4.3,distance(p,vec2(194.5,168.8)));if(uLod.x<8.)h*=(1.+.45*pf)*mix(1.,smoothstep(.42,.95,distance(p,uCam.xz)),pf);   // and among the poppies
  if(bare(p,hg))return;vec3 root=vec3(p.x,hg.x-.03,p.y);
  vec3 n=normalize(vec3(-hg.y,1.,-hg.z));
  vec3 w=windAt(p);
  float ph=s.z*6.283,fl=sin(uCam.w*(3.2+s.y*2.4)+ph+dot(p,vec2(.7,.4)))*(.05+.13*w.z)*(.4+uWind.z);
  float ca=(N1.b+s.y*.45)*9.;
  vec2 lean=w.xy+uWind.xy*fl+vec2(cos(ca),sin(ca))*(.22+.25*s.z)-n.xz*-.35;
  for(int i=0;i<8;i++){vec2 v=p-uTouch[i].xy;float q=uTouch[i].z*exp(-dot(v,v)*1.6);lean+=v/(length(v)+.05)*q*1.5;h*=1.-.35*q;}
  float L=length(lean);lean*=min(1.,1.5/(L+.001));L=min(L,1.5);
  int row=gl_VertexID/2,rows=int(uLod2.y);float t=float(row)/float(rows);
  float side=row==rows?0.:float(gl_VertexID&1)*2.-1.;
  float up=1./sqrt(1.+L*L*.8);
  vec3 tip=root+vec3(lean.x*h*up,h*up,lean.y*h*up),mid=root+vec3(lean.x*h*.12,h*.62,lean.y*h*.12);
  vec3 P=mix(mix(root,mid,t),mix(mid,tip,t),t);
  vec3 V=normalize(root-uCam.xyz);
  vec3 sd=normalize(cross(V,vec3(0,1,0))+vec3(cos(ph),0.,sin(ph))*.55);
  float wd=max(uLod.w*(.6+.8*s.y),d*uRight.w*.55)*(1.-pow(t,1.7)*.86)*min(1.,win*2.);
  P+=sd*side*wd;
  gl_Position=uVP*vec4(P,1.);
  float lit=smoothstep(-.06,.14,dot(n,uSun.xyz))*shadowAt(root+vec3(0.,h*.55,0.))*mix(mix(.25,.50,smoothstep(60.,240.,d)),1.,cloudShadeV(p));
  vec3 b=grassCol(nz(p/170.).r,nz(p/43.).r,nz(p/170.).b);
  b=strokes(b,p,hg.x,smoothstep(70.,210.,d)*grazing(root));
  float tone=mix(floor(s.z*4.)/3.,.6,smoothstep(90.,240.,d)*.7);
  b*=mix(.80,1.16,tone);
  b=mix(b,vec3(.86,.80,.34),step(.955,s.y)*.75);
  float dark=step(s.x,.13);                            // some blades are pen strokes, not lights
  float farK=smoothstep(12.,150.,d);
  vec3 rootC=b*mix(vec3(.40,.52,.48),vec3(.84,.90,.8),farK);
  vec3 tipC=b*(1.12+.34*w.z)+vec3(.05,.045,.0)*w.z;
  // backlit translucency when the sun is low and ahead
  float bk=pow(sat(dot(V,uSun.xyz)),5.)*(1.-uSun.w);tipC*=1.+bk*.7*lit;
  vec3 c=mix(rootC,tipC,smoothstep(.02,.85,t));
  c=mix(c,c*vec3(.42,.52,.50),dark*(1.-.45*farK));
  c*=mix(.62,1.,smoothstep(.0,1.1,mk.y));
  vC=fogIt(light(c,lit),root);vU=vec2(side,d);vN=n;
}`, COMMON+GBUF+`
in vec3 vC;in vec2 vU;flat in vec3 vN;
void main(){
  float e=smoothstep(.55,.95,abs(vU.x))*smoothstep(9.,2.,vU.y);
  put(vC*(1.-.42*e),vN,0.);
}`];

/* flowers */
S.flower = [COMMON+SHADOW+`
uniform ivec4 uTile; uniform vec4 uLod; uniform vec4 uLod2;
out vec2 vU;flat out vec3 vC;flat out vec4 vK;flat out vec3 vW;
void main(){
  gl_Position=vec4(2.,2.,2.,1.);vU=vec2(0.);vC=vec3(0.);vK=vec4(0.);vW=vec3(0.);
  vec3 r=rnd3(uvec3(gl_InstanceID+31337,uTile.x+4096,uTile.y*8+32768+uTile.z));
  vec2 p=(vec2(uTile.xy)+r.xy)*uLod.x;
  if(abs(p.x)>HALF-4.||abs(p.y)>HALF-4.)return;
  vec3 hg=hGrad(p);float d=eyeTo(p,hg.x);
  float win=smoothstep(uLod.y*.85,uLod.y+.01,d)*(1.-smoothstep(uLod.z*.85,uLod.z,d));if(uLod.y<.01)win=smoothstep(6.,6.9,d)*(1.-smoothstep(uLod.z*.85,uLod.z,d));
  vec4 a=nz(p/31.),b=nz(p/12.+.21);
  float red=smoothstep(.50,.64,a.b*.6+b.r*.4),wht=smoothstep(.57,.72,a.r*.55+b.b*.45);
  int kind=uLod.y<.01&&gl_InstanceID>=220?-1:r.z<red*.75?0:(r.z>1.-wht*.45?1:-1);
  float dr=smoothstep(9.5,9.5*.45,distance(p,vec2(194.5,168.8)));if(uLod.y<.01&&kind<0&&dr>0.&&fract(r.z*7.13)<dr*.85)kind=fract(r.z*31.7)<.66?0:1;   // the poppy field
  if(kind<0||win<.02)return;
  vec2 mk=maskAt(p);if(mk.x<1.5||mk.y<.4)return;
  vec3 s=rnd3(uvec3(gl_InstanceID+555,uTile.x+9,uTile.y+uTile.z*64+777));
  if(bare(p,hg))return;vec3 w=windAt(p);
  float h=(.34+.30*s.x)*(.7+.6*nz(p/3.3).r)*win*(1.+.35*dr);
  float fl=sin(uCam.w*2.6+s.z*6.28)*.05;
  vec3 c=vec3(p.x,hg.x+h,p.y);c.xz+=(w.xy*.55+fl)*h;c.y-=dot(w.xy,w.xy)*.16*h;
  vec2 q=vec2[6](vec2(-1,-1),vec2(1,-1),vec2(1,1),vec2(-1,-1),vec2(1,1),vec2(-1,1))[gl_VertexID];
  float sz=max(uLod.w*(.7+.6*s.y),d*uRight.w*1.1)*win;
  gl_Position=uVP*vec4(c+(uRight.xyz*q.x+uUp.xyz*q.y*.82)*sz,1.);
  vU=q;vK=vec4(float(kind),s.z*6.28,d,s.y);
  vC=kind==0?mix(vec3(.90,.24,.12),vec3(.97,.55,.14),step(.68,s.y)):mix(vec3(.98,.97,.92),vec3(.98,.86,.30),step(.80,s.y));
  float lit=shadowAt(c)*mix(.3,1.,cloudShadeV(p));vC=light(vC,lit);vW=c;
}`, COMMON+GBUF+`
in vec2 vU;flat in vec3 vC;flat in vec4 vK;flat in vec3 vW;
void main(){
  float a=atan(vU.y,vU.x)+vK.y,r=length(vU),np=vK.x<.5?2.5:4.5;
  float near=smoothstep(26.,8.,vK.z);
  float R=mix(.8,.62+.34*abs(cos(a*np)),near);
  if(r>R)discard;
  vec3 c=vC;
  c*=1.-.45*smoothstep(R-.2,R-.05,r)*near;
  c=mix(c,vK.x<.5?c*.35:vec3(.95,.70,.12)*mix(cShade.rgb,cSun.rgb,.9),smoothstep(.30,.24,r)*near);
  c*=1.-.16*step(.0,-vU.y);
  put(fogIt(c,vW),vec3(0,1,0),0.);
}`];

S.turf[1]=S.grass[1];
