// Lighthouse beams: two opposite shafts per lamp, turning slowly
uniform vec4 uLh[8]; out vec2 vU; out float vZ;
void main(){ int f=gl_InstanceID/2; vec4 L=uLh[f]; vec3 O=vec3(L.x,max(H(L.xy,1.),0.)+.097,L.y); float a=uT*.62+L.z+float(gl_InstanceID&1)*3.14159; vec3 d=vec3(cos(a),-.018,sin(a));
  vec2 Q[6]=vec2[6](vec2(0,-1),vec2(1,-1),vec2(1,1),vec2(0,-1),vec2(1,1),vec2(0,1)), q=Q[gl_VertexID]; vec3 c=O+d*q.x*3.2, s=normalize(cross(d,c-uCam)); vec3 w=c+s*q.y*mix(.045,.46,q.x)-uCam; float z=dot(w,uF);
  vU=q; vZ=length(w); gl_Position=L.w>.0?vec4(vec2(dot(w,uR),dot(w,uU))/uTan,ZA*z+ZB,z):vec4(2,2,0,1); }
