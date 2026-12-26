// Island height field. r: height (km, negative under water), g: settlement mask
uniform vec4 uI[40]; uniform vec4 uJ[40]; uniform int uN,uS; out vec4 o;
float ridge(vec2 p,int per,int s){ float a=.55,r=0.,w=1.; for(int i=0;i<6;i++){ float n=1.-abs(perlin(p*float(per),per,s+i))*1.5; n=max(n,0.); n*=n*w; w=clamp(n*1.6,0.,1.); r+=n*a; a*=.48; per*=2; } return r; }
float smax(float a,float b,float k){ float h=max(k-abs(a-b),0.)/k; return max(a,b)+h*h*k*.25; }
void main(){
  vec2 u=gl_FragCoord.xy/2048., p=u*TP; int s=uS*97;
  vec2 w=vec2(pfbm(u,14,5,s+1),pfbm(u,14,5,s+11))*2.6+vec2(pfbm(u,60,4,s+21),pfbm(u,60,4,s+31))*.5;
  float sd=-9.,hgt=0.;
  for(int i=0;i<uN;i++){
    vec2 d=p-uI[i].xy; d-=TP*round(d/TP); d+=w*min(1.,.25+uI[i].z*.45);
    float c=cos(uJ[i].x),sn=sin(uJ[i].x); d=mat2(c,sn,-sn,c)*d;
    d.y+=uJ[i].w*d.x*d.x/uI[i].z;              // bend into crescents
    float r=length(d*vec2(1.,uJ[i].y))/uI[i].z, k=(1.-r)*uI[i].z/mix(1.,uJ[i].y,.5);
    if(uJ[i].z>.5) k=(.13-abs(r-1.))*uI[i].z*.9+pfbm(u,30,3,s+41)*.9-.12; // atoll ring
    else hgt=max(hgt,uI[i].w*smoothstep(0.,1.05,1.-r));
    sd=smax(sd,k,.5);
  }
  float rg=ridge(u+w*.003,20,s+51), nz=pfbm(u,24,5,s+61);
  float land=sd*.05+.012*smoothstep(0.,.12,sd)+hgt*(.18+rg*1.15)*smoothstep(0.,.9,sd);
  land+=max(0.,nz)*.09*smoothstep(.02,.35,sd)*step(.01,hgt);
  float e=max(-sd,0.);
  // broad sandy shelf, then a drop-off
  float rw=pfbm(u,9,3,s+101), R0=.72+.9*rw+.30*nz, rm=smoothstep(-.16,.10,pfbm(u,15,3,s+111)), x=e-R0;          // reef distance offshore, and where a reef exists at all
  float open_=-(e*.013+.004*smoothstep(0.,.25,e)+.055*smoothstep(.5,1.9,e+nz*1.1)+.2*smoothstep(1.4,5.,e+nz*1.4));
  float lagoon=-(.0022+.0050*smoothstep(0.,.35,e)*smoothstep(.0,-.30,x)+.0022*(nz+.4)), slope=-(.0035+.017*smoothstep(.03,.55,x)+.045*smoothstep(.45,1.7,x)+.2*smoothstep(1.2,5.,x));
  float reefy=mix(slope,min(lagoon,-e*.012),smoothstep(.06,-.10,x));
  reefy=max(reefy,-.0017-.0010*rw-.0040*smoothstep(.02,.10,abs(x))-1.*step(.16,abs(x)));                                  // the crest itself, just awash
  float sea=mix(open_,reefy,rm*smoothstep(.10,.32,R0));
  float h=sd>0.?land:sea;
  // sinuous sandbanks and reef crests on the shelf
  vec2 bq=u+w*.006; float bar=1.-abs(perlin(bq*44.,44,s+71)+.4*perlin(bq*88.,88,s+72))*2.6;
  float shelf=smoothstep(2.5,.7,e+nz)*smoothstep(.12,.4,e);
  if(sd<0.) h=mix(h,-.0004+.0016*nz,smoothstep(.45,1.,bar)*shelf*smoothstep(-.25,.3,pfbm(u,12,3,s+81)));
  // drowned banks far from land
  float bank=smoothstep(.22,.55,pfbm(u,11,4,s+91)); h=max(h,mix(-.26,-.0062,smoothstep(0.,.8,bank))+min(0.,nz)*.02*(1.-bank)+.0042*smoothstep(.10,.02,abs(bank-.88)));
  o=vec4(h,smoothstep(.02,.3,pfbm(u,40,3,s+95)),0,sd); // a: signed distance to the shore, km
}
