in float vZ,vL; uniform sampler2D tC,tD; out vec4 o;
void main(){ vec2 uv=gl_FragCoord.xy/uCan; float a=textureLod(tC,uv,0.).a, d=textureLod(tD,uv,0.).r; float vis=d<vZ?1.-a:1.;
  vec3 c=mix(uShade*.9,uLit,uGlow)*vL; o=vec4(pow(c,vec3(1./2.2)),vis*.92); }
