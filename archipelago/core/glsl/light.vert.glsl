// Every window, street lamp and lighthouse as a small glowing point, drawn over the finished picture so it stays crisp
layout(location=0) in vec4 aT; uniform sampler2D tE,tC; uniform vec2 uCan; out vec3 vC; out float vA;
float hs(float n){ return fract(sin(n*12.9898)*43758.5453); }
float awake(float id){ return smoothstep(0.,.10,uNight-.18-.55*hs(id+11.))*smoothstep(-.03,.03,hs(id+4.)-uLate*.62); }
void main(){
  vec2 b=aT.xy+TP*floor((uCam.xz-aT.xy)/TP+.5); float kind=floor(aT.w), hue=fract(aT.w), id=aT.x*91.7+aT.y*37.3, rr=hs(id+7.); gl_PointSize=1.; gl_Position=vec4(2,2,0,1); vA=0.; vC=vec3(0);
  vec3 wp=vec3(b.x,max(H(b,1.),0.)+(kind>5.5?.012:kind>4.5?.097:.016),b.y), d=wp-uCam; float z=dot(d,uF), t=length(d); if(z<.3) return;
  vec2 n=vec2(dot(d,uR),dot(d,uU))/uTan/z; if(any(greaterThan(abs(n),vec2(1.05)))) return;
  float on=kind>5.5?smoothstep(0.,.12,uNight-.10-.25*rr):kind>4.5?smoothstep(.05,.3,uNight):awake(id); if(on<.01) return;
  vec2 u=n*.5+.5; float g=abs(texelFetch(tE,ivec2(u*uRes),0).a), vis=smoothstep(t-.13-.012*t,t-.05-.006*t,g)*(1.-textureLod(tC,u,0.).a); if(vis<.01) return;
  float k=uCan.y*.5/uTan.y/z, mn=max(1.,uCan.y/800.), R=(kind>5.5?.030:kind>4.5?.085:.036)*(.75+.6*rr)*k, ps=max(R*2.,3.6*mn); gl_PointSize=min(ps,90.);
  vA=on*vis*pow(min(1.,R*2./(3.6*mn)),.8)*exp(-pow(t*.021,1.5))*(1.+.10*sin(uT*(2.+4.*rr)+id)); // a slight flicker
  if(kind>4.5&&kind<5.5){ float a=uT*.62+id; vec2 bd=vec2(cos(a),sin(a)), tc=normalize(-d.xz); vA*=.75+2.6*pow(abs(dot(bd,tc)),50.); vC=vec3(1.,.95,.80); }
  else vC=kind>5.5?mix(vec3(1.,.66,.30),vec3(1.,.80,.50),hue):hue<.62?mix(vec3(1.,.58,.22),vec3(1.,.72,.36),rr):hue<.90?vec3(1.,.86,.62):vec3(.72,.92,.86);
  gl_Position=vec4(n,0,1); }
