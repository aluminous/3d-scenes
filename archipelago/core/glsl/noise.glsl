// Tileable noise used only by the bake passes
uvec3 pcg(uvec3 v){ v=v*1664525u+1013904223u; v.x+=v.y*v.z; v.y+=v.z*v.x; v.z+=v.x*v.y; v^=v>>16u; v.x+=v.y*v.z; v.y+=v.z*v.x; v.z+=v.x*v.y; return v; }
vec3 h3(ivec3 p){ return vec3(pcg(uvec3(p+4096)))/4294967295.; }
int md(int a,int n){ return ((a%n)+n)%n; }
float perlin(vec2 p,int per,int s){
  ivec2 i=ivec2(floor(p)); vec2 f=fract(p),u=f*f*f*(f*(f*6.-15.)+10.); float v[4];
  for(int k=0;k<4;k++){ ivec2 o=ivec2(k&1,k>>1); float a=h3(ivec3(md(i.x+o.x,per),md(i.y+o.y,per),s)).x*6.2832; v[k]=dot(vec2(cos(a),sin(a)),f-vec2(o)); }
  return mix(mix(v[0],v[1],u.x),mix(v[2],v[3],u.x),u.y)*1.5;
}
float pfbm(vec2 p,int per,int oct,int s){ float a=.5,r=0.; for(int i=0;i<oct;i++){ r+=a*perlin(p*float(per),per,s+i); per*=2; a*=.5; } return r; }
float puff2(vec2 p,int per,int s){ // rounded domes with creases between them
  p*=float(per); ivec2 i=ivec2(floor(p)); vec2 f=fract(p); float m=9.;
  for(int y=-1;y<2;y++)for(int x=-1;x<2;x++){ vec3 h=h3(ivec3(md(i.x+x,per),md(i.y+y,per),s)); vec2 d=vec2(x,y)+h.xy-f; m=min(m,dot(d,d)); }
  return 1.-min(m,1.);
}
float puff3(vec3 p,int per,int s){
  p*=float(per); ivec3 i=ivec3(floor(p)); vec3 f=fract(p); float m=9.;
  for(int z=-1;z<2;z++)for(int y=-1;y<2;y++)for(int x=-1;x<2;x++){ vec3 h=h3(ivec3(md(i.x+x,per),md(i.y+y,per),md(i.z+z,per)+s*64)); vec3 d=vec3(x,y,z)+h-f; m=min(m,dot(d,d)); }
  return 1.-min(m,1.);
}
