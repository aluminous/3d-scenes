in vec2 vU; in float vZ; uniform sampler2D tE,tC; uniform vec2 uCan; out vec4 o;
void main(){ vec2 uv=gl_FragCoord.xy/uCan; float g=abs(textureLod(tE,uv,0.).a), v=smoothstep(vZ-.10,vZ+.02,g)*(1.-textureLod(tC,uv,0.).a);
  float x=vU.x, w=1.-vU.y*vU.y, k=(exp(-vU.y*vU.y*7.)*.55+.45*w)*w*pow(1.-x,1.9)/(1.+x*3.)*exp(-pow(vZ*.021,1.5)); o=vec4(vec3(1.,.93,.74)*k*v*.85*smoothstep(.1,.5,uNight),0); }
