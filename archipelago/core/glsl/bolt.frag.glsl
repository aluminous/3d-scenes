in vec2 vU; in float vZ; uniform vec4 uB; uniform sampler2D tE,tC; uniform vec2 uCan; out vec4 o;
void main(){ vec2 uv=gl_FragCoord.xy/uCan; float g=abs(textureLod(tE,uv,0.).a), a=textureLod(tC,uv,0.).a, v=smoothstep(vZ-.08,vZ,g)*(1.-.55*smoothstep(.5,.95,a)-.45*smoothstep(.975,.998,a)), d=abs(vU.y);
  o=vec4((vec3(1.,.98,1.)*smoothstep(.26,.10,d)+vec3(.55,.62,1.)*exp(-d*d*7.)*(1.-d)*.8)*v*min(uB.z*1.3,1.),0); }
