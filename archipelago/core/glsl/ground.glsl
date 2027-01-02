layout(location=0) out vec4 o; layout(location=1) out vec4 oS; uniform sampler2D tC; uniform vec2 uLow; uniform vec2 uJit; // alpha: distance for the temporal pass, negative on water
void main(){
  vec2 uv=(gl_FragCoord.xy+uJit)/uRes; vec3 rd=ray(uv);
  oS=vec4(1);
  { // solid cloud in front of this pixel and all around it: nothing below can show
    vec2 q=2.5/uLow, u=gl_FragCoord.xy/uRes; float a=textureLod(tC,u,0.).a; if(a>.9999){ a=min(min(textureLod(tC,u+q,0.).a,textureLod(tC,u-q,0.).a),min(textureLod(tC,u+vec2(q.x,-q.y),0.).a,textureLod(tC,u+vec2(-q.x,q.y),0.).a)); if(a>.9999){ gl_FragDepth=0.; o=vec4(uShade,min(500.,-uCam.y/min(rd.y,-.01))); return; } } }
  if(rd.y>-.004){ gl_FragDepth=1.; vec3 sk=sky(rd); o=vec4(sk,500.+100.*gCi); return; } // sky: the alpha above 500 says how veiled it is
  const float HM=1.25; float tp=-uCam.y/rd.y, t=max(0.,(HM-uCam.y)/rd.y), px=uTan.y*2./uRes.y, h=0.; bool land=false;
  float dist0=(t+tp)*.5, lod=max(0.,log2(dist0*px/.027)+.3), told=t;
  if(tp<70.) for(int i=0;i<72;i++){ vec3 p=uCam+rd*t; if(p.y<=0.) break;
    float mx=textureLod(tX,p.xz/TP,0.).r; if(p.y>mx+.0005){ told=t; t+=max(min((p.y-mx)/-rd.y,.86/length(rd.xz)),.0016*t); if(t>=tp) break; continue; }
    h=H(p.xz,lod); float d=p.y-h; if(d<.0006*t*.5){ land=h>0.; break; } told=t; t+=max(d*.5,.0016*t); if(t>=tp) break; }
  if(land){ float a=told,b=t; for(int i=0;i<5;i++){ float m=(a+b)*.5; vec3 p=uCam+rd*m; if(p.y<H(p.xz,lod)) b=m; else a=m; } t=b; }
  else { t=tp; }
  vec3 p=uCam+rd*t; h=H(p.xz,lod); if(!land&&h>0.) land=true;
  float cs=cloudSh(p);
  // relief shadow: march the height field towards the light, so islands darken their own valleys and the sea when the light is low
  float is=1.; if(t<60.){ float s=.035; vec3 l=normalize(vec3(uL.x,max(uL.y,.045),uL.z)); float y0=max(h,0.)+.004;
    bool need=false; for(int i=0;i<7;i++){ float a=.86*float(i), b=a+.86, y=y0+l.y*a; if(y>HM) break; if(textureLod(tX,(p.xz+l.xz*(a+.43))/TP,0.).r>y-.5*(b*.045+.004)){ need=true; break; } } // anything tall enough on the way to the light?
    if(need) for(int i=0;i<24;i++){ vec3 q=vec3(p.x,y0,p.z)+l*s; if(q.y>HM) break; float g=textureLod(tT,q.xz/TP,max(0.,lod-.5)).r; is=min(is,.5+(q.y-g)/(s*.045+.004)); if(is<0.) break; s*=1.235; } is=smoothstep(0.,1.,is); }
  float wet=uSquall>0.?rainAt(p.xz):0.;
  float sh=cs*is; vec3 amb=uShade, col; if(uFlash>.004) amb+=flashAt(vec3(p.x,1.6,p.z))*.8; oS=vec4(sh,1,1,1); gl_FragDepth=zwin(t*dot(rd,uF));
  vec4 n1=textureLod(tN,p.xz/2.7,max(0.,log2(t*px*512./2.7)-.6)), n2=textureLod(tN,p.xz/.62+.37,max(0.,log2(t*px*512./.62)-.6)), n3=textureLod(tN,p.xz/11.,0.);
  if(!land) { // slightly refracted, noise-broken depth so shelves read as edges
    h*=1.+(n1.a-.5)*.42+(n2.r-.5)*.16; }
  if(land){
    float e=max(.022,t*px*1.5); vec2 g=vec2(H(p.xz+vec2(e,0),lod)-H(p.xz-vec2(e,0),lod),H(p.xz+vec2(0,e),lod)-H(p.xz-vec2(0,e),lod))/(2.*e);
    vec3 n=normalize(vec3(-g.x,1.,-g.y)); float sl=1.-n.y, m=h*1000.;
    vec2 ld=normalize(uL.xz+1e-4); float cl=max(0.,log2(t*px*512./1.9)-.7);
    float g0=textureLod(tN,p.xz/1.9,cl).g, g1=textureLod(tN,(p.xz+ld*.013)/1.9,cl).g, tree=clamp((g0-g1)*1.5,-1.,1.);  // sunlit and shaded side of each clump
    float cav=clamp((h-textureLod(tT,p.xz/TP,3.6).r)*14.,-1.,1.);                                                   // valleys against ridges
    float lush=sat(n1.r*1.5-.3+(n3.r-.5));
    vec3 a=mix(lin(vec3(.20,.40,.24)),lin(vec3(.52,.68,.33)),smoothstep(.3,.8,lush));
    a=mix(a,lin(vec3(.28,.50,.27)),.5*n2.r); a*=(.50+.62*g0)*(1.+.42*tree)*(.85+.3*n2.g);
    vec4 U=landUse(p.xz,m,sl); float rv=textureLod(tT,p.xz/TP,0.).b;
    a=mix(a,lin(vec3(.20,.33,.19))*(.6+.6*g0),U.x*.8);                                     // shaded forest floor
    a=mix(a,mix(lin(vec3(.60,.73,.35)),lin(vec3(.44,.64,.33)),smoothstep(.35,.65,n1.r))*(.95+.10*n2.g),(1.-U.x)*(1.-U.y)*.55); // open meadow
    { vec2 fp=mat2(.89,.45,-.45,.89)*p.xz+(n3.rb-.5)*.25, fs=vec2(.105,.066); fp.x+=.05*step(.5,fract(floor(fp.y/fs.y)*.5)); vec2 fi=floor(fp/fs), ff=abs(fract(fp/fs)-.5); float fh=fract(sin(dot(fi,vec2(41.3,289.1)))*4375.5);
      vec3 crop=fh<.3?lin(vec3(.90,.80,.45)):fh<.55?lin(vec3(.70,.80,.36)):fh<.78?lin(vec3(.45,.68,.36)):lin(vec3(.70,.55,.38));
      float w=t*px; crop*=1.-.16*step(.5,fract(fp.y/.0165))*smoothstep(.012,.004,w); float hedge=max(smoothstep(.5-(.006+w*.6)/fs.x,.5,ff.x),smoothstep(.5-(.006+w*.6)/fs.y,.5,ff.y));
      vec3 plot=mix(crop,lin(vec3(.22,.36,.20)),hedge*.75);
      float tk=(m+(n1.r-.5)*5.)/9., tf=fract(tk), th=fract(sin(floor(tk)*37.7+fi.x*3.1)*913.7); // terraces: one step every 9 m of height
      vec3 step_=mix(th<.35?lin(vec3(.66,.82,.36)):th<.7?lin(vec3(.86,.82,.44)):lin(vec3(.50,.76,.62)),lin(vec3(.30,.36,.20)),smoothstep(.72,.86,tf)*.8);
      a=mix(a,mix(plot,step_,smoothstep(.012,.03,sl)),smoothstep(.35,.6,U.y));
      // wildflowers scattered through the meadows
      float fl=smoothstep(.86,.97,textureLod(tN,p.xz/1.05,max(0.,log2(t*px*488.)-.8)).g)*smoothstep(.60,.68,n1.b*.5+n3.b*.5)*smoothstep(.50,.56,n2.a)*(1.-U.x)*(1.-U.y)*smoothstep(.16,.08,sl)*smoothstep(6.,12.,m);
      a=mix(a,fract(floor(n3.r*24.)*.37)<.5?lin(vec3(.98,.80,.42)):lin(vec3(.95,.66,.74)),fl*.6); }
    a=mix(a,lin(vec3(.60,.62,.42)),smoothstep(480.,900.,m+n1.r*250.)*.6);
   
    a=mix(a,lin(vec3(.60,.54,.49))*(.42+.75*n2.b)*(1.-.5*smoothstep(.07,.0,abs(n1.a-.5)))*(.84+.30*smoothstep(.25,.6,abs(fract((m+n1.r*46.)/27.)-.5)*2.)*(.6+.4*fract(floor((m+n1.r*46.)/27.)*.618))),smoothstep(.22,.29,sl+(n2.r-.5)*.14));
    a*=1.+.42*cav; a*=mix(1.,.62,smoothstep(3.,5.5,m)*smoothstep(11.,6.5,m));  // dark undergrowth line behind the beach
    float sand=smoothstep(7.5,3.,m+(n1.r-.5)*7.)*smoothstep(.12,.04,sl); a=mix(a,lin(vec3(.96,.88,.70)),sand);
    a=mix(a,lin(vec3(.74,.66,.52)),smoothstep(1.2,.2,m)*.6);
    a=mix(a,lin(vec3(.84,.74,.54)),U.w*.8*step(3.,m));                                     // sandy footpaths
    a=mix(a,a*lin(vec3(.72,.86,.70)),smoothstep(.10,.36,rv)*.8);                         // damp, lush banks
    a=mix(a,lin(vec3(.80,.72,.54)),smoothstep(.45,.9,U.z)*.45*(1.-U.y)); // trodden yards
    a*=1.-.38*wet;
    float nl=max(dot(n,normalize(vec3(uL.x,max(uL.y,.36),uL.z))),0.);
    col=a*(leafAmb(amb)*(.55+.45*n.y)*.95+uSun*sh*smoothstep(.08,.72,nl)*1.7); 
    float rw=clamp(t*px*5.,.03,.3), riv=smoothstep(.5-rw,.5+rw,rv+(n2.r-.5)*.08)*smoothstep(.1,.9,m);
    if(riv>.01){ // the pattern is indexed by height, so it always runs downhill; steep water turns white
      float rap=smoothstep(.05,.17,sl+(n2.a-.5)*.06), run=textureLod(tN,vec2(h*7.+uT*.05,dot(p.xz,vec2(1.3,.9))),max(0.,log2(t*px*600.))).b;
      vec3 rc=mix(lin(vec3(.12,.50,.62)),lin(vec3(.95,1.,1.)),clamp(rap*(.35+run)+smoothstep(.70,.85,run)*.35,0.,1.));
      col=mix(col,rc*(amb*.75+uSun*sh*.95)+uHor*.05,riv); }
    // gusts of wind brushing over grass
    float gust=smoothstep(.52,.70,textureLod(tN,p.xz/3.7-uT*vec2(.022,.010),1.).r); col*=1.+.16*gust*(1.-riv)*sh;
    oS.g=clamp(smoothstep(-.05,.75,nl)*(1.+.6*cav),0.,1.);
    if(uLamp>.01) col+=uLamp*(a*vec3(1.05,.46,.15)*(1.-exp(-textureLod(tL,p.xz/TP,lod).r*.8))*(.6+.8*n2.g)+vec3(.10,.046,.018)*textureLod(tL,p.xz/TP,4.).r);
  } else {
    float m=max(-h*1000.,0.), e=max(-textureLod(tT,p.xz/TP,0.).a,0.), fp=t*px;                                   // depth in metres, distance offshore in km, pixel footprint
    const vec2 wd=vec2(.864,.503), sd=vec2(.50,-.866); vec2 wp=vec2(dot(p.xz,wd),dot(p.xz,vec2(-wd.y,wd.x))); vec2 ls=normalize(uL.xz+1e-4); float up=max(uL.y,0.);
    // --- wind: long slicks and ruffled lanes, and the same gusts that bend the trees
    float lane=textureLod(tN,vec2(wp.x/11.+uT*.003,(wp.y+(n3.r-.5)*2.4)/1.9),max(0.,log2(fp*270.))).r, gust=smoothstep(.50,.70,textureLod(tN,p.xz/3.7-uT*vec2(.022,.010),1.).r), ruf=mix(.35,1.15,smoothstep(.36,.60,lane))+.45*gust+.8*wet;
    // --- surface tilt: two crossing wavelet fields
    vec2 wn=(vec2(textureLod(tN,mat2(.8,.6,-.6,.8)*p.xz/1.13+uT*vec2(.021,.009),max(0.,log2(fp*450.)+.8)).a,textureLod(tN,mat2(.28,.96,-.96,.28)*p.xz/.97-uT*vec2(.013,.024),max(0.,log2(fp*520.)+.8)).a)-.5)*.30*mix(.6,1.1,ruf);
    float gl=log2(fp*512./1.3), c1=1., c2=1.; if(m<13.){ c1=textureLod(tN,mat2(.8,.6,-.6,.8)*p.xz/1.9+uT*vec2(.017,.006),max(0.,gl-1.1)).g; c2=textureLod(tN,mat2(.28,.96,-.96,.28)*p.xz/1.55-uT*vec2(.009,.021),max(0.,gl-.8)).g; }
    // --- seabed, seen through the moving surface
    vec2 bp=p.xz+wn*min(m,14.)*.006; float see=exp(-m/11.), bs=.6, coral=0., halo=0., grass=0.;
    if(m<42.){ float lb=max(0.,log2(fp*512./1.9)-.5), bv=textureLod(tN,bp/1.9+.17,lb).b; bs=textureLod(tN,bp/.71,max(0.,lb+1.4)).b;
    float cv=bv*.68+bs*.32; coral=smoothstep(.755,.785,cv+.035*smoothstep(1.,3.,m)+.075*smoothstep(5.,2.6,m)*smoothstep(.28,.42,e))*smoothstep(1.1,2.2,m); halo=smoothstep(.69,.755,cv)*(1.-coral); grass=smoothstep(.55,.68,textureLod(tN,bp/4.3+.5,max(0.,lb-1.)).r+(bs-.65)*.34)*smoothstep(2.2,4.,m); }
    vec3 a=mix(lin(vec3(.95,.93,.78)),lin(vec3(.50,.91,.84)),smoothstep(0.,2.8,m));
    a=mix(a,lin(vec3(.18,.76,.79)),smoothstep(2.,9.,m)); a=mix(a,lin(vec3(.09,.53,.73)),smoothstep(8.,24.,m));
    a=mix(a,lin(vec3(.07,.36,.65)),smoothstep(20.,70.,m)); a=mix(a,lin(vec3(.055,.235,.52)),smoothstep(60.,240.,m));
    a*=1.+see*(.22*halo+.10*(bs-.6));                                                                              // pale sand aprons
    a=mix(a,a*lin(vec3(.50,.76,.74)),grass*(1.-coral)*sat(see*1.5)*.70);                                           // seagrass meadows
    a=mix(a,mix(mix(lin(vec3(.50,.54,.38)),lin(vec3(.55,.46,.48)),smoothstep(.58,.72,n1.b)),lin(vec3(.08,.46,.54)),smoothstep(1.5,9.,m))*(.70+.75*bs),coral*sat(see*1.9)*.70);  // coral heads
    a*=.86+.28*n3.r+.10*(lane-.5)-.13*gust*smoothstep(3.,20.,m); if(wet>.01) a=mix(a,mix(a,vec3(dot(a,vec3(.2,.5,.3))),.35)*.72,wet);                                                   // currents, slicks, cat's-paws
    // --- swell: long crests marching downwind in groups, dying out inshore where the shore break takes over
    float off=smoothstep(.35,1.6,e)*smoothstep(8.,40.,m), g1=smoothstep(.42,.62,textureLod(tN,p.xz/9.+.3-uT*wd*.0016,2.).r), q1=dot(p.xz,sd)/.290+(n3.r-.5)*2.2+(n1.r-.5)*.55-uT*.105, q2=dot(p.xz,vec2(.80,-.60))/.185+(n3.b-.5)*1.3+(n1.b-.5)*.4-uT*.15;
    float toSun=.45+.55*abs(dot(sd,ls)), sgn=dot(sd,ls)<0.?-1.:1., sw=(sin(q1*6.2832)*g1*smoothstep(.10,.035,fp)+.55*sin(q2*6.2832)*(1.-.6*g1)*smoothstep(.065,.022,fp))*off;
    a*=1.+.20*sw*sgn*toSun*mix(.4,1.,sh);
    // --- chop: short crests lying across the wind, lit on the sunward face
    vec2 el=ls*max(.013,fp*1.1), w0=wp+(n1.rb-.5)*vec2(.26,.20), w1=w0+vec2(dot(el,wd),dot(el,vec2(-wd.y,wd.x))); const vec2 sc=vec2(1./2.1,1./3.9); vec2 dr=vec2(-uT*.019,uT*.004), d2=vec2(-uT*.052,uT*.013); float lw=max(0.,log2(fp*512./2.1)-.4);
    float a0=textureLod(tN,w0*sc+dr,lw).a, b0=textureLod(tN,w0*sc*2.9+d2,lw+1.5).b, hw=a0-b0*.42, hx=textureLod(tN,w1*sc+dr,lw).a-textureLod(tN,w1*sc*2.9+d2,lw+1.5).b*.42;
    float rel=clamp((hw-hx)*4.6,-1.,1.), calm=smoothstep(.5,12.,m), far=smoothstep(26.,9.,t); a*=1.+rel*ruf*mix(.06,.25,calm)*mix(.35,1.,sh);
    float crest=smoothstep(.024,.004,abs(a0-.5+(.62-b0)*.16))*smoothstep(.55,1.2,ruf)*far; a=mix(a,a*1.45+vec3(.015,.06,.07),crest*mix(.30,.42,calm));
    // --- shore break: wave fronts follow the coastline inwards; the weather side takes the brunt, the lee stays quiet
    float surf=0., swash=0.;
    if(m<9.){ vec2 ge=vec2(textureLod(tT,(p.xz+vec2(.12,0))/TP,1.).a,textureLod(tT,(p.xz+vec2(0,.12))/TP,1.).a)+e; float ex=mix(.30,1.,smoothstep(-.35,.6,dot(ge/(length(ge)+1e-4),sd)));
      float ph=(e+(n1.r-.5)*.06+(n3.r-.5)*.22)/.115+uT*.17, id=floor(ph), f=ph-id, seg=textureLod(tN,p.xz/1.9+id*vec2(.37,.21),2.).r, fw=smoothstep(.055,.020,fp);
      float en=ex*smoothstep(.36,.54,seg+.10*ex)*smoothstep(6.5,2.2,m), lace=smoothstep(.78,.50,min(c1,c2)+f*.35);
      surf=en*(smoothstep(0.,.05,f)*smoothstep(.21,.09,f)+.85*lace*smoothstep(.02,.12,f)*smoothstep(.85,.20,f))*fw+en*.28*(1.-fw);
      a*=1.+fw*smoothstep(9.,3.,m)*ex*(.16*smoothstep(.0,.08,f)*smoothstep(.40,.08,f)-.13*smoothstep(.80,.98,f)); swash=sin(f*6.2832)*ex;
      float roll=smoothstep(3.4,1.9,m)*smoothstep(.28,.42,e)*ex*fw; surf=max(surf,roll*smoothstep(.44,.60,n2.a*.5+seg*.5)*(.35+.65*lace)); }  // the reef crest is never quite still
    col=a*(amb*.60+uSun*sh*(.42+.95*sqrt(up)));
    // --- light: nets of it on the sand, glow through the crests when the sun is ahead
    float net=m>12.?0.:smoothstep(.66,.20,min(c1,c2))*smoothstep(.15,1.2,m)*smoothstep(12.,2.5,m)*(1.-.7*coral); col+=a*uSun*sh*net*.80;
    col+=uSun*sh*lin(vec3(.10,.72,.62))*max(rel,0.)*pow(max(dot(rd,uL)*.5+.5,0.),4.)*.22*calm*ruf;
    // --- reflection: sky, and the clouds standing in it
    vec3 n=normalize(vec3(wn.x,1.,wn.y)), rf=reflect(rd,n); rf.y=max(abs(rf.y),.03); float fr=.025+.80*pow(1.-max(dot(-rd,vec3(0,1,0)),0.),3.6);
    vec2 cp=p.xz+rf.xz/rf.y*(2.+uLift); float cl=smoothstep(.60,.74,textureLod(tW,(cp-uW1)/WP,0.).r+uCover)*smoothstep(.05,.16,rf.y); vec3 rs=mix(mix(uHor,uZen,sat(rf.y*1.5)),mix(uShade,uLit,.55*uGlow),cl*.75);
    col=mix(col,rs,fr*.62*mix(.6,1.,cs)*mix(1.12,.88,sat(ruf)));
    // --- sun glitter: a wavelet flashes when its tilt matches the angle between us and the sun. Dense in the sun's path, scattered beyond; sparks flare and die as two drifting patterns cross
    vec3 hv=normalize(normalize(vec3(uL.x,max(uL.y,.12),uL.z))-rd); vec2 tl=hv.xz/hv.y; float cov=exp(-dot(tl-wn*.5,tl-wn*.5)/mix(.028,.055,sat(ruf))), wide=exp(-dot(tl,tl)/.16);
    cov*=1.-.8*wet; wide*=1.-.8*wet; float lit=max(cov,wide*.5), mg=1.+1.7*uNight; col+=uSun*sh*(cov*.24+wide*.07)*mg;
    if(lit>.02&&sh>.01){ vec2 gq=vec2(dot(p.xz,uR.xz),dot(p.xz,vec2(-uR.z,uR.x))*1.9);  // strokes lie across the view, as reflections do
      float s1=abs(textureLod(tN,gq/1.35+uT*vec2(.013,.040),max(0.,gl+.2)).a-.5), s2=abs(textureLod(tN,gq.yx/1.02+vec2(.4)-uT*vec2(.032,.019),max(0.,gl+.5)).a-.5), wdt=.012+.10*lit*lit;
      col+=uSun*sh*smoothstep(wdt,wdt*.35,s1+s2*.8)*smoothstep(mix(.02,.16,uNight),mix(.22,.50,uNight),lit)*1.05*(1.+.8*uNight); }
    // --- foam: whitecaps where gusts pass, breakers, and the swash on the sand
    float cap=smoothstep(.022,.008,abs(a0-.5+(.62-b0)*.16))*smoothstep(.715,.76,b0*.55+n1.a*.45)*smoothstep(.45,.95,gust)*smoothstep(8.,40.,m)*far*smoothstep(.50,.62,n2.r);
    if(wet>.01) col=mix(col,amb*.72+uSun*sh*.42,wet*(.12+.30*smoothstep(.44,.66,textureLod(tN,p.xz/.34+uT*vec2(.05,-.035),max(0.,log2(fp*1506.)-.4)).a)));  // a skin of splashes, matt and pale
    float foam=max(surf,smoothstep(1.15,.55,m+(n2.r-.5)*1.1-.45*swash));
    col=mix(col,amb*.75+uSun*sh*.85,sat(cap*.85+foam*.94));
    if(uLamp>.01&&textureLod(tL,p.xz/TP,5.).r>.002){ vec2 v=normalize(rd.xz), sd2=vec2(-v.y,v.x); float g=0.,s=.02; // look along the view for lamps standing behind this patch of water
      for(int i=0;i<8;i++){ g+=textureLod(tL,(p.xz+v*s+sd2*wn.x*s*.9)/TP,.4+float(i)*.22).r*exp(-s*5.2); s*=1.55; }
      float br=smoothstep(.40,.62,textureLod(tN,vec2(dot(p.xz,sd2)/.9,dot(p.xz,v)/.34)+uT*vec2(.004,.03),max(0.,log2(fp*1500.))).a+.10*g);
      col+=uLamp*vec3(1.35,.60,.19)*(1.-exp(-g*.40))*(.03+.97*br)*smoothstep(.0,1.5,m); }
    if(uNight>.01) col+=uNight*vec3(.05,.62,.80)*smoothstep(.48,.62,textureLod(tN,p.xz/13.+.7,1.).r)*(surf*.62+foam*.10+smoothstep(.70,.86,n2.g)*smoothstep(8.,1.,m)*.10);  // plankton glowing where waves break
  }
  o=vec4(aerial(col,t,rd),land?t:-t);
}
