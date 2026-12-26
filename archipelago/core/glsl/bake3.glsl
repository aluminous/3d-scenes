uniform float uZ; out vec4 o;
void main(){ vec3 p=vec3(gl_FragCoord.xy/N3,uZ); o=vec4(puff3(p,4,1),puff3(p,8,2),puff3(p,16,3),puff3(p,32,4)); }
