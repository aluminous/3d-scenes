layout(location=0) out vec4 o; layout(location=1) out vec4 oD; uniform vec2 uJit;
void main(){
  vec2 uv=(gl_FragCoord.xy+uJit)/uRes; vec3 rd=ray(uv); float jt=fract(ign(gl_FragCoord.xy)+uFrame*.61803399);
  float ta=(CT-uCam.y)/rd.y, tb=(CB-uCam.y)/rd.y, t0=min(ta,tb), t1=max(ta,tb);
  if(uCam.y<CT&&uCam.y>CB){ t0=0.; t1=rd.y>0.?ta:tb; if(abs(rd.y)<1e-3) t1=60.; }
  t0=max(t0,0.); t1=min(t1,60.);
  vec3 c=vec3(0),l=normalize(vec3(uL.x,max(uL.y,.07),uL.z)); float T=1.,dw=0.,ds=0.; float mu=dot(rd,uL);
  float ph=1.0+.35*pow(max(mu,0.),6.);
  if(t1>t0){ float t=t0+jt*.09, tl=t; bool inside=false;
    for(int i=0;i<STEPS;i++){
      if(t>t1||T<.02) break;
      vec3 p=uCam+rd*t; if(uLift<0.&&p.y<1.3&&p.y<textureLod(tT,p.xz/TP,1.).r) break; // low clouds: a mountain hides those behind it
      float lod=max(0.,log2(t*.055)-.4); float d=field(p,1,lod)-1.2*smoothstep(1.9,.7,t), mn=.026+t*.0052; // clouds part around the camera
      if(d>0.){
        if(!inside&&i>0){ float a=tl,b=t; for(int k=0;k<4;k++){ float m=(a+b)*.5; if(field(uCam+rd*m,1,lod)>1.2*smoothstep(1.9,.7,m)) b=m; else a=m; } t=b+.35*mn*jt; p=uCam+rd*t; d=max(field(p,1,lod)-1.2*smoothstep(1.9,.7,t),.004); }
        inside=true; float cr=smoothstep(.34,.74,gP); vec4 here=gW;
        float h=(p.y-CB)/(CT-CB), den=min(d*mix(170.,70.,smoothstep(.2,.6,gT)),1.)*mix(5.,60.,max(smoothstep(.03,.30,h),smoothstep(.06,.30,gH)))*mix(1.,smoothstep(-.004,.045,h),gR), a=1.-exp(-den*mn);
        // light: two close samples model each billow, the light-depth map adds the shade of everything further off
        float f1=field(p+l*.07,1,lod), f2=field(p+l*.23,0,lod), fu=fieldW(p+vec3(0,.2,0),here,0,lod);
        float od=max(f1,0.)*.10+max(f2,0.)*.25+cloudOD(p+l*.25)*min(1./max(uL.y,.2),2.2), s=exp(-od*26.);
        float up=smoothstep(-.03,.15,d-fu);                                                                 // skylight picks out upper surfaces inside the shade
        float L=s*mix(.30,1.,smoothstep(-.08,.13,d-f2))*mix(.60,1.,smoothstep(-.03,.035,d-f1))*mix(.45,1.,cr)*mix(.66,1.,up);
        float lt=.60*smoothstep(.08,.42,L)+.40*smoothstep(.42,.92,L);                                     // painted: shade, light, highlight
        vec3 sd=mix(uBase,uShade,sat(.10+.52*up+.50*smoothstep(0.,.55,h)))*mix(.80,1.07,cr)+uSun*.07*s;
        float bl=gR*smoothstep(.20,.015,h+(gP-.5)*.14), yb=CB+.42*sat(gR*5.); sd*=1.-gR*.50*smoothstep(1.,.15,h); sd=mix(sd,uBase*.74+uShade*.08,bl*.85); lt*=(1.-gR*.22*smoothstep(.7,.1,h))*(1.-.8*bl);   // the belly darkens into the rain below it
        vec3 q=mix(sd,uLit*ph,lt*uGlow); if(uFlash>.004) q+=flashAt(p)*(.5+.8*cr);
        q+=uSun*vec3(1.,.52,.42)*lt*(1.-lt)*.34;                                                            // warm bleed along the terminator
        if(mu>.1){ vec3 pt=p+rd*.32; pt.y=max(pt.y,yb); float thin=smoothstep(.03,-.10,field(pt,0,lod)); q+=uSun*thin*(.25+s)*pow(mu,5.)*1.1; } // silver lining against the light
        float fog=1.-exp(-pow(t*.021,1.5)); q=mix(q,uHaze,fog);
        c+=T*a*q; dw+=T*a*t; ds+=T*a; T*=1.-a; t+=mn;
      } else {
        // torn scud drifting round the bases
        float st=clamp(-d*1.05,mn,.48+t*.02), v=smoothstep(-.065,-.005,d)*smoothstep(.62,.80,gP)*smoothstep(.55,.10,gH)*smoothstep(.35,.65,gT);
        if(v>.02&&t>2.2){ st=min(st,.10+t*.006); float a=1.-exp(-v*2.2*st), s=exp(-cloudOD(p)*26.), fog=1.-exp(-pow(t*.021,1.5)); vec3 q=mix(mix(mix(uBase,uShade,.75),uLit,.62*s*uGlow),uHaze,fog); c+=T*a*q; dw+=T*a*t; ds+=T*a; T*=1.-a; }
        inside=false; tl=t; t+=st; }
    } }
  if(T<.02){ c/=1.-T; T=0.; }
  bool under=uCam.y<CB; // then the rain stands before the clouds, and reaches above the horizon
  vec3 c0=c, k0=vec3(T,dw,ds); if(under){ c=vec3(0); T=1.; dw=ds=0.; }
  if(uSquall>0.&&T>.02&&(under||rd.y<-.01)) for(int i=0;i<5;i++){ vec4 q=uSq[i]; if(q.w<.01) continue;
    // bounds: a leaning column, sheared so the ray meets a plain circle
    vec2 LEAN=uSl[i].xy, a2=uCam.xz-LEAN*(uCam.y-CB)-q.xy, v=rd.xz-LEAN*rd.y; float R=q.z*1.90+.08, A=dot(v,v), B=dot(a2,v), D=B*B-A*(dot(a2,a2)-R*R); if(D<=0.) continue; D=sqrt(D);
    float top=(CB+.30-uCam.y)/rd.y, ta=max(max((-B-D)/A,rd.y<0.?top:0.),.2), tb=min((-B+D)/A,rd.y<0.?-uCam.y/rd.y:top); if(tb<=ta) continue;
    float ds2=(tb-ta)/14., lo=max(0.,log2(ta*.06)), bow=degrees(acos(clamp(-mu,-1.,1.)));
    vec3 rb=smoothstep(vec3(1.7),vec3(0.),abs(vec3(bow)-vec3(42.4,41.0,39.6)))*(1.-uNight);                       // rainbow, 42 degrees round the point opposite the sun
    for(int k=0;k<14;k++){ float tt=ta+ds2*(float(k)+jt); vec3 p=uCam+rd*tt; if(p.y<textureLod(tT,p.xz/TP,1.).r) break;
      float u=(CB-p.y)/CB, uu=max(u,0.); vec2 s=p.xz-q.xy+lean(i,uu); vec3 f=shafts(i,s,uu,lo); if(f.x<.004) continue; if(T<.02) break; float x=dot(s,uR.xz);
      vec2 fx=textureLod(tN,vec2(x/1.9+f.y*.03+uSr[i].w,p.y*.055+uT*.016),lo).ra; float fine=fx.y, sheet=smoothstep(.38,.60,fx.x);  // sheets and streaks laid across the view, so depth cannot average them away
      f.x*=smoothstep(0.,.75,(1.46-f.z)*1.1+(fx.x-.51)*3.4)*mix(1.,mix(.66,1.22,sheet),smoothstep(-.05,.50,uu)); float reach=smoothstep(-.35,.55,f.x*2.6-uu*.80);  // light rain dries up on the way down
      float den=f.x*reach*(.60+.70*f.y)*mix(.62,1.38,smoothstep(.38,.62,fine))*q.w;
      float hem=smoothstep(.06,-.24,uu-.56*q.w*f.x*(.35+.65*smoothstep(.35,.65,fine))-.05)*smoothstep(.08,.85,f.x)*q.w;          // torn fringes under the base
      float mb=textureLod(tN,(p.xz-uT*vec2(.030,.016))/2.3+uSr[i].w,lo).a, mist=exp(-p.y/(.05+.24*smoothstep(.38,.62,mb)))*smoothstep(.10,.75,f.x)*(.55+.9*smoothstep(.40,.60,mb))*q.w;                                                         // spray and haze where it lands
      float al=1.-exp(-(den*4.2+hem*4.2+mist*2.7)*ds2); if(al<.002) continue;
      float sh=cloudSh(p)*smoothstep(-.05,.65,uu), fog=1.-exp(-pow(tt*.021,1.5)), core=sat(f.x);
      vec3 w=mix(uBase*.86+uShade*.06,mix(uShade,uHaze,.42)*1.06,smoothstep(-.02,.90,uu)); w=mix(w,vec3(dot(w,vec3(.25,.5,.25))),.38)*mix(1.08,.80,core*(1.-.5*uu));   // shaded by its own cloud above, open to the sky below
      w+=uLit*uGlow*sh*(.10+.17*f.y)+uSun*sh*(.05+.42*pow(max(mu,0.),5.)*(1.-.5*core)); w=mix(w,uShade*.72+uHaze*.30+uLit*uGlow*sh*.36,sat(mist*1.3)); w=mix(w,uBase*.80+uShade*.08,sat(hem*1.4)*.85);
      w+=uSun*sh*rb*.55; if(uFlash>.004) w+=flashAt(vec3(p.x,p.y+.8,p.z))*.8;
      c+=T*al*mix(w,uHaze,fog); dw+=T*al*tt; ds+=T*al; T*=1.-al; }
  }
  if(under){ c+=T*c0; dw+=T*k0.y; ds+=T*k0.z; T*=k0.x; }
  // light shafts between the cloud deck and the sea
  if(rd.y<-.02){ float g0=max(0.,(CB+.25-uCam.y)/rd.y), g1=min(-uCam.y/rd.y,45.); if(g1>g0&&T>.02){ float s=0.; for(int i=0;i<10;i++) s+=cloudSh(uCam+rd*mix(g0,g1,(float(i)+jt)/10.)); s*=.1;
    float k=1.-exp(-(g1-g0)*.10); c+=T*uSun*s*s*k*(.10+.62*pow(max(mu*.5+.5,0.),5.))*(1.15-.6*uL.y); } }
  o=vec4(c,1.-T); oD=vec4(ds>.01?dw/ds:-uCam.y/min(rd.y,-.02),0,0,1);
}
