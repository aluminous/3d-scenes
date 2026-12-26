// Temporal upscaling: jittered low-resolution clouds, and the jittered ground, each accumulate into a sharp full-size image. The last target puts the two together and grades them.
uniform sampler2D tC,tD,tH,tG,tE; uniform vec3 pCam,pR,pU,pF; uniform vec2 pTan,uLow,uJit,uJitC,uMove; uniform float uReset,uKeep; // uKeep: the clouds were not drawn this time
layout(location=0) out vec4 oC; layout(location=1) out vec4 oG; layout(location=2) out vec4 o;
// NOW: this frame, low x low pixels, shifted by jit. OLD: what has built up, read with Catmull-Rom weights, which keep detail that plain bilinear reuse would blur away.
// z: distance, mv: how far it drifted, k: share of the new frame, or below 0 when there is nothing new and the old is only moved along
#define RESOLVE(NAME,NOW,OLD) vec4 NAME(vec2 uv,vec2 low,vec2 jit,float z,vec2 mv,float k){ \
  vec3 wp=uCam+ray(uv)*z; wp.xz-=mv; vec3 v=wp-pCam; float f=dot(v,pF); vec2 hu=vec2(dot(v,pR),dot(v,pU))/f/pTan*.5+.5; bool bad=uReset>.5||f<0.||any(greaterThan(abs(hu-.5),vec2(.5))); \
  vec2 p=hu*uRes, c=floor(p-.5)+.5, g=p-c, w0=g*(-.5+g*(1.-.5*g)), w1=1.+g*g*(-2.5+1.5*g), w2=g*(.5+g*(2.-1.5*g)), w3=g*g*(-.5+.5*g), w=w1+w2, a=(c-1.)/uRes, b=(c+w2/w)/uRes, e=(c+2.)/uRes; \
  vec4 old=(textureLod(OLD,b,0.)*w.x*w.y+textureLod(OLD,vec2(a.x,b.y),0.)*w0.x*w.y+textureLod(OLD,vec2(e.x,b.y),0.)*w3.x*w.y+textureLod(OLD,vec2(b.x,a.y),0.)*w.x*w0.y+textureLod(OLD,vec2(b.x,e.y),0.)*w.x*w3.y)/(w.x*w.y+(w0.x+w3.x)*w.y+w.x*(w0.y+w3.y)); \
  if(k<0.&&!bad) return max(old,0.); \
  vec2 lp=uv*low-jit; ivec2 ip=ivec2(floor(lp)); vec4 m1=vec4(0),m2=vec4(0),cur=vec4(0); float ws=0.; \
  for(int y=-1;y<2;y++)for(int x=-1;x<2;x++){ ivec2 q=clamp(ip+ivec2(x,y),ivec2(0),ivec2(low)-1); vec4 s=texelFetch(NOW,q,0); m1+=s; m2+=s*s; vec2 d=vec2(ip+ivec2(x,y))+.5-lp; float w=exp(-dot(d,d)*3.6); cur+=s*w; ws+=w; } \
  cur/=ws; m1/=9.; vec4 sg=sqrt(max(m2/9.-m1*m1,0.))*1.35+.004; return bad?cur:mix(clamp(old,m1-sg,m1+sg),cur,k); }
RESOLVE(clouds,tC,tH)
RESOLVE(ground,tG,tE)
void main(){
  vec2 uv=gl_FragCoord.xy/uRes, nd=fract(uv*uLow-uJitC)-.5; float za=texelFetch(tG,ivec2(gl_FragCoord.xy),0).a;
  oC=clouds(uv,uLow,uJitC,textureLod(tD,uv,0.).r,uMove,uKeep>.5?-1.:mix(.05,.16,exp(-dot(nd,nd)*5.)));
  oG=ground(uv,uRes,uJit,abs(za),vec2(0),za<0.?.34:za>499.?.14:.06);
  vec3 x=max(oG.rgb*(1.-oC.a)+oC.rgb,0.)*1.06; x=mix(x,.7+.3*(1.-exp(-(x-.7)/.3)),step(.7,x));  // gentle shoulder
  x=pow(x,vec3(1./2.2)); x=mix(vec3(dot(x,vec3(.3,.59,.11))),x,1.10); o=vec4(clamp(x,0.,1.),step(499.,oG.a)*(1.-oC.a)*(1.-.8*sat((oG.a-500.)/100.))); // alpha: how clearly the heavens show
}
