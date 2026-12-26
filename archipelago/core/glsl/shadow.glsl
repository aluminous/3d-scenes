out vec4 o;
void main(){
  vec2 q=uShC+(gl_FragCoord.xy/SHN*2.-1.)*SHR; vec3 l=normalize(vec3(uL.x,max(uL.y,.2),uL.z)); vec3 l1=vec3(uL.xz/max(uL.y,.2),1.).xzy;
  // marched from the sun's side: r light reaching the ground, g height where the ray enters cloud, b where it leaves, a depth of cloud crossed
  int N=uL.y<.34?44:uL.y<.6?28:18; float od=0.,ds=(CT-CB)/float(N),top=CB,bot=CB,pr=-.3;
  for(int i=0;i<N;i++){ float y=CT-ds*(float(i)+.5); vec3 p=vec3(q.x,0,q.y)+l1*y; float d=field(p,0,1.);
    if(d>0.){ if(top<=CB) top=y+ds*clamp(d/(d-pr),0.,1.); bot=y-ds*.5; od+=min(d,.25)*ds; } pr=min(d,-.001); }
  o=vec4(exp(-od*34.),top,bot,od); }
