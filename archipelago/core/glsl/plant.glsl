// One candidate per cell: rg jitter, b size, a kind and hue. Read back once per archipelago and turned into instances.
out vec4 o; uniform int uLy;
void main(){ ivec2 c=ivec2(gl_FragCoord.xy); vec3 r=h3(ivec3(c,7+uLy*10)), q=h3(ivec3(c,8+uLy*10)); vec2 p=(vec2(c)+r.xy)/PN*TP;
  float h=H(p,0.), m=h*1000.; o=vec4(0); if(m<-7.) return;
  const float e=.03; vec2 g=vec2(H(p+vec2(e,0),0.)-H(p-vec2(e,0),0.),H(p+vec2(0,e),0.)-H(p-vec2(0,e),0.))/(2.*e); float sl=1.-inversesqrt(1.+dot(g,g));
  vec4 L=landUse(p,m,sl); float k=-1.,s=0.;
  if(uLy==1){ // second layer, drawn only near the camera: undergrowth, saplings and stones that soften the forest edge
    float town=textureLod(tT,p/TP,2.).g;
    if(town>.30&&sl<.16&&((L.w>.35&&m>2.&&q.z<.62)||(m>1.6&&m<4.2&&q.z<.55*smoothstep(.35,.7,town)))){ o=vec4(r.xy,.5,(6.*32.+floor(q.y*31.))/255.); return; } // 6: lamp
    if(m<2.5||L.w>.4||L.y>.5||L.z>.8) return; float edge=L.x*(1.-L.x)*4.;
    if(sl>.24){ if(q.z<.16){ k=r.z<.5?4.:0.; s=.12+.16*q.x; } }
    else if(m<14.&&q.z<.16){ k=r.z<.6?2.:0.; s=k>1.?.34+.2*q.x:.16+.1*q.x; }
    else if(q.z<max(.45*edge,max(L.x*.40,.10*smoothstep(4.,9.,m)))){ k=0.; s=.16+.24*q.x*q.x+.10*L.x; } }
  else if(m<1.2){ if(r.z<.010+.05*smoothstep(.25,.5,sl)) { k=4.; s=.25+.6*q.x*q.x; } }                   // rocks in the surf
  else if(m>3.&&m<18.&&sl<.14&&r.z>.95){ k=5.; s=.75; }                                             // a lighthouse here and there
  else if(r.z<L.z*.34){ k=3.; s=.35+.3*q.x; }                                                       // houses
  else if(m<20.&&m>2.2&&q.z<smoothstep(24.,5.,m)*.42*smoothstep(.2,.08,sl)){ k=2.; s=.45+.35*q.x; } // palms along the beach
  else if(q.z<max(L.x*.97,.045*smoothstep(3.,8.,m)*smoothstep(.3,.2,sl)*(1.-L.y*.7))){ float up=smoothstep(170.,420.,m+(q.y-.5)*200.); k=r.z*1.1>1.02-up*.75?1.:0.; s=mix(.42,.85,q.x*q.x)*mix(1.,.8,up); }
  else if(sl>.27&&q.z<.05){ k=4.; s=.25+.35*q.x; }
  if(k<0.) return; o=vec4(r.xy,s,(k*32.+floor(q.y*31.))/255.); }
