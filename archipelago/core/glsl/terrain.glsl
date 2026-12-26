float H(vec2 p,float lod){ // baked height plus coastline-scale detail, km
  float h=textureLod(tT,p/TP,lod).r; if(h<-.031) return h; // deep water has no coastline detail to add
  vec4 a=textureLod(tN,p/1.9,max(0.,lod-1.)), b=textureLod(tN,p.yx/.53,lod+.5);
  float k=smoothstep(-.03,-.001,h);
  h+=smoothstep(.03,.22,h)*(.10-abs(a.a-.5))*.12; // gullies and spurs
  return h+k*((a.r-.5)*.0055+(b.r-.5)*.0026)+smoothstep(.02,.2,h)*((a.b-.6)*.05+(b.b-.6)*.022);
}
vec3 lin(vec3 c){ return c*c*(c*.3+.7); }
// Skylight on foliage: a violet dusk sky would turn greens to mud, so part of it is neutralised
vec3 leafAmb(vec3 a){ return mix(a,dot(a,vec3(.3,.55,.15))*vec3(.98,1.12,1.0),.55*(1.-.55*uNight))*(1.12-.34*uNight); }
vec3 aerial(vec3 c,float t,vec3 rd){ float f=1.-exp(-pow(t*.021,1.5)); return mix(c,mix(uHaze,uHor,smoothstep(-.25,0.,rd.y)*.35)+uSun*pow(max(dot(rd,uSunD),0.),6.)*.2,f); }
// Land use, shared by the ground colours and the planting pass. x: forest, y: farmland, z: hamlet
// w: footpath
vec4 landUse(vec2 p,float m,float sl){
  float a=textureLod(tN,p/7.3+.21,0.).r, b=textureLod(tN,p/2.6+.6,1.).r; vec4 T=textureLod(tT,p/TP,0.); float v=T.g, dry=smoothstep(.27,.10,T.b);
  float flat_=smoothstep(.13,.04,sl), farm=v*smoothstep(.19,.10,sl)*smoothstep(6.,12.,m)*smoothstep(210.,120.,m)*smoothstep(.40,.46,b*.6+a*.4)*dry;
  float ham=v*flat_*smoothstep(4.,8.,m)*smoothstep(75.,30.,m)*smoothstep(.40,.52,a*.4+b*.6)*dry;
  float f=smoothstep(.45,.56,a*.45+b*.55+.10*smoothstep(.02,.12,sl)+.05*smoothstep(60.,200.,m)+.12*smoothstep(.02,.2,T.b))*smoothstep(.31,.20,sl)*smoothstep(4.,9.,m)*smoothstep(620.,390.,m+(b-.5)*400.);
  float pn=abs(textureLod(tN,p/5.3+.13,2.2).r-.5), path=smoothstep(.0125,.006,pn)*smoothstep(.17,.09,sl)*smoothstep(3.,6.,m)*smoothstep(330.,200.,m);
  return vec4(f*(1.-farm)*(1.-path)*dry,farm,ham,path); }
