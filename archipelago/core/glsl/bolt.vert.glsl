// Lightning: one jagged ribbon from cloud to ground and two short branches
uniform vec4 uB; out vec2 vU; out float vZ; const int NS=26;
float h1(float n){ return fract(sin(n*127.1)*43758.5453); }
float zig(float y,float s){ float o=0.,a=.17,f=5.; for(int i=0;i<4;i++){ float x=y*f+s*7.3+float(i)*3.1, k=floor(x); o+=a*(mix(h1(k+s),h1(k+1.+s),fract(x))-.5)*2.; a*=.5; f*=2.3; } return o; }
void main(){ int b=gl_InstanceID, sg=gl_VertexID/6; vec2 Q[6]=vec2[6](vec2(0,-1),vec2(1,-1),vec2(1,1),vec2(0,-1),vec2(1,1),vec2(0,1)), q=Q[gl_VertexID%6];
  float u=(float(sg)+q.x)/float(NS), top=CB+.30, s=uB.w, y0=b==0?top:top*(b==1?.72:.48), len=b==0?top:top*.34, y=y0-u*len;
  float X=zig(y0,s)*step(.5,float(b))+(b==0?zig(y,s):(b==1?1.:-1.)*u*.26+zig(y+9.*float(b),s)-zig(y0+9.*float(b),s));
  vec2 f=normalize(uB.xy-uCam.xz), g=vec2(-f.y,f.x); vec3 w=vec3(uB.x+g.x*X,y,uB.y+g.y*X)-uCam; float z=dot(w,uF), W=max(.034,z*uTan.y*2.*.0055)*(b==0?1.:.55*(1.-u*.6)); w+=vec3(g.x,0,g.y)*q.y*W; z=dot(w,uF);
  vU=vec2(u,q.y); vZ=length(w); gl_Position=vec4(vec2(dot(w,uR),dot(w,uU))/uTan,ZA*z+ZB,z); }
