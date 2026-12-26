uniform vec4 uK[6]; uniform vec4 uKd[6]; out float vZ; out vec2 vS; out float vL;
float hh(float n){ return fract(sin(n*91.345)*47453.5); }
void main(){
  int f=gl_InstanceID/9, b=gl_InstanceID%9; float id=float(gl_InstanceID), sd=float(gl_VertexID/9)*2.-1.; int v=gl_VertexID%9;
  // each wing: inner panel (2 triangles) and outer tip (1 triangle)
  vec2 w[9]=vec2[9](vec2(0,.28),vec2(0,-.34),vec2(.48,.30),vec2(.48,.30),vec2(0,-.34),vec2(.48,.02),vec2(.48,.30),vec2(.48,.02),vec2(1.,-.16));
  vec2 q=w[v]; vec2 hd=uKd[f].xy; float ph=uT*(5.+hh(id))+id*1.7, gl=smoothstep(-.2,.5,sin(uT*.35+float(f)*2.+hh(id)));
  float fl=sin(ph)*gl, y=q.x*fl*.55+max(0.,q.x-.48)*sin(ph-.9)*gl*.7+q.x*.12;
  float r=float((b+1)/2), sg=(b&1)==0?1.:-1.; vec2 of=vec2(sg*r*.05+(hh(id)-.5)*.02,-r*.042+(hh(id+9.)-.5)*.02);
  of+=.006*vec2(sin(uT*.6+id),cos(uT*.5+id*2.));
  float S=uK[f].w; vec3 lp=vec3((q.x*sd*S+of.x),y*S+(hh(id+3.)-.5)*.02,(q.y*S*.62+of.y));
  vec3 wp=uK[f].xyz+vec3(hd.y*lp.x+hd.x*lp.z,lp.y,-hd.x*lp.x+hd.y*lp.z), d=wp-uCam; float z=dot(d,uF); vZ=length(d);
  vec2 n=vec2(dot(d,uR),dot(d,uU))/uTan; gl_Position=vec4(n,0.,z); vL=.75+.25*fl*sd+(q.x>.7?-.45:0.); }
