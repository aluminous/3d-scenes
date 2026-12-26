out vec4 o; // today's weather: r coverage field, g tower height
void main(){ vec2 p=gl_FragCoord.xy/1024.;
  vec4 a=textureLod(tW0,p,0.), b=textureLod(tW0,p+vec2(.37,.61)+uT*vec2(.00055,-.0004),0.), e=textureLod(tW0,p*2.+vec2(.13,.29)-uT*vec2(.0005,.0007),0.);
  float c=.475+.44*(a.r+b.r)+.42*(a.g-.72)+.13*(mix(a.b,e.g,.5)-.72)+.06*e.r;
  float core=smoothstep(.62,.80,c), g=.20+.80*core*smoothstep(-.30,.28,b.a+a.a*.6)+.22*(a.a+.1);
  c=c<.80?c:.80+.4*(c-.80);  // convection is strongest at the heart of a cluster
  float dk=0.; if(uSquall>0.) for(int i=0;i<5;i++){ vec2 d=p*WP+uW1-uSq[i].xy-uSl[i].zw; d-=WP*floor(d/WP+.5); float q=length(d)/uSr[i].x; c-=uSr[i].y*.34*smoothstep(1.1,1.7,q)*smoothstep(4.0,2.3,q); } // clear air sinks round each one
  if(uSquall>0.) for(int i=0;i<5;i++) if(uSr[i].y>.004){ vec2 d=p*WP+uW1-uSq[i].xy-uSl[i].zw; d-=WP*floor(d/WP+.5); // squall clusters: tall heart, ragged skirt, dark base
    float R=uSr[i].x, n=(textureLod(tN,p*9.,1.).r-.5), dm=0., tp=0., rg=length(d)/R; d+=vec2(n,textureLod(tN,p*9.+.4,1.).r-.5)*R*.34;
    for(int j=0;j<5;j++){ float t=uSr[i].w*2.1+float(j)*2.4; vec2 q=j==0?vec2(0):vec2(cos(t),sin(t))*R*(.46+.08*float(j)); float x=length(d-q)/(R*(j==0?1.55:1.20-.09*float(j))), u=max(0.,1.-x); dm=max(dm,u); tp=max(tp,(j==0?.50:.42-.05*float(j))*sqrt(min(1.,u*2.6))); } // overlapping domes, the middle one tallest; a gentle falloff lets the billows shape the flanks
    float y=uSr[i].y; c=mix(c,.665+.20*dm-uCover+n*.17,y*smoothstep(2.05,1.55,rg)); g=mix(g,max(g*.8,.12+tp),y*smoothstep(0.,.18,dm)); vec2 e0=p*WP+uW1-uSq[i].xy; e0-=WP*floor(e0/WP+.5); dk=max(dk,uSq[i].w*max(.6*smoothstep(.1,.5,dm),smoothstep(1.55,.75,length(e0)/uSq[i].z+n*.9))); }  // darkest where the rain leaves it
  o=vec4(clamp(c,0.,1.5),clamp(g,.06,1.),dk,1); }
