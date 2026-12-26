layout(location=0) in vec4 aT; uniform vec2 uOff,uJit; uniform float uCnt; uniform vec2 uRng; uniform int uSeg; uniform sampler2D tSh;
out vec3 vN,vP,vO; out float vY,vShd,vRel,vTone,vGust,vLm; flat out float vK,vHue;
float hs(float n){ return fract(sin(n*12.9898)*43758.5453); }
float awake(float id){ return smoothstep(0.,.10,uNight-.18-.55*hs(id+11.))*smoothstep(-.03,.03,hs(id+4.)-uLate*.62); } // windows light up one by one at dusk and go dark towards midnight
void main(){
  vec2 b=aT.xy+uOff; float kind=floor(aT.w), hue=fract(aT.w), id=aT.x*91.7+aT.y*37.3, dist=length(vec3(b.x,0.,b.y)-uCam), lod=max(0.,log2(dist*uTan.y*2./uRes.y/.027)+.3);
  float h=H(b,lod), S=aT.z*.052, keep=clamp(uRng.x-dist/uRng.y,0.,1.), u=float(gl_InstanceID)/uCnt; // distant groves thin out gradually, the survivors grow to fill in
  S*=smoothstep(0.,.12,keep-u+.12*step(.999,keep))*(1.+.35*(1.-keep));
  if(abs(kind-4.)>.5&&h<.0016) S=0.;
  int v=gl_VertexID%54, lobe=gl_VertexID/54, seg=v/9, c=v%9; vec3 q=vec3(0),n=vec3(0,1,0); float y=0.;
  if(kind<1.5||kind>3.5){ // crown, conifer or rock: a cap and a skirt, six sides, uneven rings
    int ring=c==0?0:(c==1||c==2||c==3||c==6||c==8)?1:2, st=(c==2||c==5||c==7||c==8)?1:0; float j=float((seg+st)%uSeg), a=j*6.2832/float(uSeg)+hue*6.28+(ring==2?.5:0.), w=.80+.40*hs(j+id+float(ring)*7.);
    if(kind>4.5) w=1.;
    vec2 R=kind<.5?vec2(.86,.92):kind<1.5?vec2(.44,.72):vec2(.80,1.20), Y=kind<.5?vec2(.86,.20):kind<1.5?vec2(.95,.16):vec2(.62,-.25); float top=kind<.5?1.22:kind<1.5?2.1:.95+hs(id)*.3;
    if(kind>4.5){ R=vec2(.20,.30); Y=vec2(2.1,0.); top=2.75; }
    y=ring==0?top:ring==1?Y.x*(abs(kind-4.)<.5?w*1.1:1.):Y.y; float rr=ring==0?0.:(ring==1?R.x:R.y)*w; q=vec3(cos(a)*rr,y,sin(a)*rr);
    n=normalize(vec3(q.x,ring==0?1.:ring==1?.62:-.15,q.z)); y=y/top;
  } else if(kind<2.5){ // palm: six drooping fronds, two of the spare triangles make the trunk
    float a=(float(seg)+hs(float(seg)+id)*.5)*1.0472+hue*6.; vec2 d=vec2(cos(a),sin(a)), s=vec2(-d.y,d.x); float H0=1.55+.5*hue; vec2 lean=vec2(hs(id)-.5,hs(id+3.)-.5)*.7;
    if(c<6){ int k=c==0?0:(c==1||c==3)?1:(c==2||c==4)?2:3; vec2 f=k==0?vec2(0):k==3?d*1.15:d*.62+s*(k==1?.24:-.24); q=vec3(f.x+lean.x,H0+(k==0?0.:k==3?-.42:.10),f.y+lean.y); n=normalize(vec3(d.x*.5,1.,d.y*.5)+vec3(s.x,0,s.y)*(k==1?.5:k==2?-.5:0.)); y=k==3?.6:.95; }
    else { float w=.07*float(c-7); vec2 t=seg%2==0?vec2(uR.x,uR.z):vec2(-uR.z,uR.x); q=c==8?vec3(lean.x,H0,lean.y):vec3(t.x*w*2.+.035,0.,t.y*w*2.); if(c==6) q.xz-=.07; n=vec3(0,.3,0); y=.1; }
  } else { // house: four walls, a pitched roof, two gables
    float a=hue*6.28; vec2 Q[6]=vec2[6](vec2(0),vec2(1,0),vec2(1),vec2(0),vec2(1),vec2(0,1)); vec3 p=vec3(0); const vec3 E=vec3(.62,.5,.42);
    if(v<24){ int w=v/6; vec2 f=Q[v%6]; float x=f.x*2.-1.; p=w==0?vec3(x,f.y,1):w==1?vec3(-x,f.y,-1):w==2?vec3(1,f.y,-x):vec3(-1,f.y,x); p*=E; n=w==0?vec3(0,0,1):w==1?vec3(0,0,-1):w==2?vec3(1,0,0):vec3(-1,0,0); y=.3; }
    else if(v<36){ vec2 f=Q[(v-24)%6]; float s=v<30?1.:-1.; p=vec3((f.x*2.-1.)*E.x*1.12,mix(.44,.92,f.y),s*mix(E.z*1.2,0.,f.y)); n=normalize(vec3(0,1.,s*.95)); y=1.; }
    else if(v<42){ int k=(v-36)%3; float s=v<39?1.:-1.; p=vec3(s*E.x,k==2?.9:.5,k==0?E.z:k==1?-E.z:0.); n=vec3(s,0,0); y=.3; }
    mat2 M=mat2(cos(a),sin(a),-sin(a),cos(a)); q=p; q.xz=M*p.xz; n.xz=M*n.xz; }
  if(lobe==1){ // a second, smaller form beside the first: twin crowns, upper conifer tier, sister palm, house annexe
    float g=smoothstep(6.6,5.4,dist)*(kind>4.5?0.:1.), a=hs(id+5.)*6.28; vec3 of=kind<.5?vec3(cos(a)*.62,.30+.35*hs(id+2.),sin(a)*.62):kind<1.5?vec3(0,-.10,0):vec3(cos(a)*.95,0,sin(a)*.95);
    q=q*(kind>.5&&kind<1.5?vec3(1.42,.66,1.42):vec3(.60+.15*hs(id+8.)))+of; q=mix(vec3(0,.3,0),q,g); }
  vO=q; q*=S;
  float gust=smoothstep(.48,.72,textureLod(tN,b/3.7-uT*vec2(.022,.010),1.).r); q.xz+=vec2(.86,.5)*gust*max(q.y,0.)*.16*(kind<2.5?1.:0.);  // lean with the gust that is brushing the grass
  float gh=abs(kind-4.)<.5?max(h,-.002):h; vec3 wp=vec3(b.x,gh-.0015,b.y)+q; float zb=0.;
  if(SHP){ wp.xz-=uL.xz/max(uL.y,.28)*max(q.y,0.); wp.y=max(H(wp.xz,lod),0.)+.001; zb=.016; }
  vec3 d=wp-uCam, bd=vec3(b.x,h,b.y)-uCam; float z=dot(d,uF), bz=max(dot(bd,uF),.1); vec2 bu=vec2(dot(bd,uR),dot(bd,uU))/uTan/bz*.5+.5;
  vec2 sr=textureLod(tSh,bu,0.).rg; vShd=sr.r; vRel=sr.g; vGust=kind<2.5?gust:kind<3.5?awake(id):0.; vLm=uLamp>.01?1.-exp(-textureLod(tL,b/TP,0.).r*.8):0.; vTone=textureLod(tN,b/3.1+.4,0.).r*.6+textureLod(tN,b/.9,0.).r*.4; vN=n; vP=wp; vY=clamp(y,0.,1.); vK=kind; vHue=hue;
  gl_Position=vec4(vec2(dot(d,uR),dot(d,uU))/uTan-2.*uJit/uRes*z,ZA*(z-zb)+ZB,z);
}
