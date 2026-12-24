/* a gull near enough to look at: body, tail and two jointed wings, all bent into shape by vertex number. uG holds three numbers of four for each */
S.gull=[COMMON+`
uniform vec4 uG[42];                                         // place, size | heading, climb, bank, beat | how hard it beats, seed, turn of the head
out vec3 vW;out vec3 vN;out vec3 vP;flat out vec4 vK;
const float PI=3.14159;
const float BR[15]=float[15](.003,.0085,.0125,.0235,.0325,.0335,.032,.0365,.046,.054,.057,.054,.045,.030,.013);
const float BY[15]=float[15](-.004,.002,.004,.007,.009,.009,.008,.004,-.002,-.006,-.008,-.007,-.003,.002,.004);
float amp,ph,hd;
float tab(float v,bool y){float t=clamp(v,0.,1.)*13.999;int i=int(t);float f=t-float(i);return y?mix(BY[i],BY[i+1],f):mix(BR[i],BR[i+1],f);}
vec3 body(float a,float v){float r=tab(v,false),z=mix(.305,-.245,v);vec3 p=vec3(sin(a)*r*mix(.72,1.,smoothstep(.05,.2,v)),cos(a)*r*(cos(a)<0.?1.08:.94)+tab(v,true),z);
  float t=hd*smoothstep(.36,.20,v),c=cos(t),s=sin(t);p.z-=.17;p.xz=mat2(c,-s,s,c)*p.xz;p.z+=.17;return p;}
// the wing: s from shoulder to tip, c from the leading edge back. Arm and hand bend at the wrist, the tips lag behind the stroke
vec3 wing(float s,float c){
  float beat=sin(ph),lag=sin(ph-1.05),a1=mix(.24,.10+.62*beat,amp),a2=mix(-.33,-.20+.46*lag,amp),x=.030,y=.034;
  for(int i=0;i<8;i++){float q=s*(float(i)+.5)/8.,g=a1+a2*smoothstep(.30,.58,q)-mix(-.10,.30*cos(ph),amp)*q*q;x+=cos(g)*s*.0875;y+=sin(g)*s*.0875;}
  float w=max(s-.42,0.)/.58,le=s<.42?mix(.062,.124,smoothstep(0.,.42,s)):.124-.306*pow(w,1.55),te=s<.42?mix(-.118,-.082,s/.42):mix(-.082,-.186,pow(w,1.12)),ch=le-te;
  float sw=mix(1.,.82,amp*smoothstep(-.2,.9,cos(ph+.5))*w);                                             // the hand folds a little on the way up
  y+=ch*(.34*c*(1.-c)*mix(1.,.5,w)-(c-.25)*mix(.05,.34*cos(ph)*s,amp));return vec3(x*sw,y,mix(le,te,c));}
void main(){
  vec4 A=uG[gl_InstanceID*3],B=uG[gl_InstanceID*3+1],C=uG[gl_InstanceID*3+2];amp=C.x;ph=B.w;hd=C.z;
  int id=gl_VertexID,k=id%6;vec2 q=vec2(k==1||k==2||k==4?1.:0.,k==2||k==4||k==5?1.:0.);vec3 P,U,V;const float e=.01;float sd=1.;
  if(id<1344){int i=id/6;float a=(float(i%16)+q.x)*PI/8.,v=(float(i/16)+q.y)/14.;P=body(a,v);U=body(a+e,v)-P;V=body(a,min(v+e,1.))-body(a,min(v+e,1.)-e);vP=vec3(a,v,0.);}
  else if(id<2784){id-=1344;int i=(id/6)%120;sd=id<720?1.:-1.;float s=(float(i%20)+q.x)/20.,c=(float(i/20)+q.y)/6.;s=mix(s,s*s*(3.-2.*s),.3);P=wing(s,c);U=wing(min(s+e,1.),c)-wing(min(s+e,1.)-e,c);V=wing(s,c+e)-P;vP=vec3(s,c,1.);}
  else{id-=2784;int i=id/6;float u=(float(i%8)+q.x)/4.-1.,v=(float(i/8)+q.y)/2.,a=u*mix(.20,.44,amp*.5+.2);P=vec3(sin(a)*(.05+v*.125),.006-.010*v-abs(u)*.012*v,-.175-cos(a)*(.05+v*.125));U=vec3(cos(a),0.,sin(a));V=vec3(sin(a),-.08,-cos(a));vP=vec3(u,v,2.);}
  vec3 N=normalize(cross(U,V)+vec3(0.,1e-7,0.));P.x*=sd;N.x*=sd;N*=sd;if(vP.z<.5)N=-N;if(vP.z>.5&&N.y*1.<0.&&false)N=-N;
  P.y-=amp*sin(ph)*.022;                                     // the body rises as the wings go down
  float cy=cos(B.x),sy=sin(B.x),cp=cos(B.y),sp=sin(B.y),cb=cos(B.z),sb=sin(B.z);
  vec3 F=vec3(sy*cp,sp,-cy*cp),R0=vec3(cy,0.,sy),U0=cross(R0,F),R=R0*cb+U0*sb,Up=U0*cb-R0*sb;
  vW=A.xyz+(R*P.x+Up*P.y+F*P.z)*A.w;vN=R*N.x+Up*N.y+F*N.z;vK=vec4(Up,C.y);gl_Position=uVP*vec4(vW,1.);
}`,COMMON+GBUF+`
in vec3 vW;in vec3 vN;in vec3 vP;flat in vec4 vK;
void main(){
  vec3 n=normalize(vN),V=normalize(uCam.xyz-vW);bool top=dot(vK.xyz,V)>0.;float d=distance(vW,uCam.xyz),px=d*uRight.w,line=0.,al=1.,thin=0.,ink=.75;vec3 c;
  int part=int(vP.z+.5);
  if(part==0){
    if(dot(n,V)<0.)n=-n;float a=vP.x,v=vP.y,sa=sin(a),ca=cos(a);c=vec3(.985,.985,.97);
    c=mix(c,vec3(.70,.75,.81),smoothstep(.02,.03,ca-.42-.30*smoothstep(.62,.40,v))*smoothstep(.43,.45,v)*smoothstep(.985,.93,v));     // the grey of the back
    if(v<.142+.02*ca){c=mix(vec3(.96,.72,.18),vec3(.88,.24,.12),smoothstep(.030,.026,length(vec2(v-.055,(ca+.75)*.045))));line=cov(abs(ca+.12)*.012,.0011,px)*.9*step(.012,v);}
    vec2 q=vec2((v-.212)*.55,(ca-.30)*.036);float r=length(q);if(abs(sa)>.5){c=mix(c,vec3(.93,.70,.16),smoothstep(.0098,.0088,r));c=mix(c,vec3(.07,.08,.10),smoothstep(.0072,.0062,r));c=mix(c,vec3(1.),smoothstep(.0024,.0016,length(q-vec2(-.0018,.0020))));}
  }else if(part==1){
    // whichever side we see, light falls on it
    float s=vP.x,k=vP.y,sm=vK.w;if(dot(n,V)<0.)n=-n;float w=max(s-.42,0.)/.58,N=s<.42?13.:11.,x=s<.42?s/.42*N:w*N+13.*step(9.,N),f=fract(x),fd=abs(f-.5)*2.,cw=.70/ (s<.42?31.:19.);
    float edge=1.-(s<.42?.055:.10*(.6+w))*fd*fd-(s>.42?.05*smoothstep(.8,1.,f):0.);al=clamp((edge-k)/max(fwidth(k),1e-4)+.5,0.,1.);if(al<.02)discard;
    float cv=.40+.05*sqrt(max(0.,1.-pow(abs(fract(x*1.6)-.5)*2.,2.)))-.10*w,tip=smoothstep(.775,.785,s-.035*(1.-k)+.012*fd);   // small feathers lie over the root of the long ones
    c=top?mix(vec3(.67,.72,.79),vec3(.74,.785,.84),step(k,cv)):mix(vec3(.93,.94,.95),vec3(.985,.985,.97),step(k,cv));
    c=mix(c,vec3(.99),smoothstep(.0,.01,k-.84+.03*fd)*step(s,.66));c=mix(c,vec3(.99),smoothstep(.075,.055,k)*step(s,.55));
    c=mix(c,top?vec3(.13,.14,.17):vec3(.24,.25,.29),tip);c=mix(c,vec3(.98),tip*smoothstep(.017,.013,length(vec2((s-.925)*.70,(k-.62)*.030))));c=mix(c,vec3(.97),smoothstep(.0,.02,k-edge+.055)*tip);
    float lw=min(f,1.-f)*cw;line=cov(lw,.0010,px)*smoothstep(cv+.02,cv+.10,k)*.62+cov(abs(k-cv)*.14,.0010,px)*.40*(1.-tip);line*=1.-.6*tip;thin=smoothstep(.30,.55,k)*(1.-tip*.8);
  }else{if(dot(n,V)<0.)n=-n;float f=fract((vP.x+1.)*3.5),ed=.985-.10*pow(abs(f-.5)*2.,2.);al=clamp((ed-vP.y)/max(fwidth(vP.y),1e-4)+.5,0.,1.);if(al<.02)discard;c=vec3(.985,.985,.97);line=cov(min(f,1.-f)*.022,.0009,px)*.5;thin=.8;}
  float nl=dot(n,uSun.xyz),lit=smoothstep(.02,.07,nl)*mix(.45,1.,cloudShade(vW.xz)),up=.5+.5*n.y;
  vec3 col=light(c,mix(.24,1.,lit));
  col+=c*cSun.rgb*vec3(1.,.93,.78)*(1.-uSun.w)*thin*.36*smoothstep(.0,.35,-nl);                          // the sun comes through the flight feathers
  col+=c*vec3(.05,.08,.07)*(1.-up)*(1.-lit)*cSun.rgb;                                                    // and sea and grass throw some back from below
  col=mix(col,cInk.rgb*.5+col*.2,line*smoothstep(26.,9.,d));put(fogIt(col,vW),n,ink*smoothstep(30.,9.,d));oC.a=al;
}`];
