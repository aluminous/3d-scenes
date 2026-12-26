in vec3 vN,vP,vO; in float vY,vShd,vRel,vTone,vGust,vLm; flat in float vK,vHue; out vec4 o;
void main(){
  if(SHP){ vec3 am=uShade*.8; o=vec4(am/(am+uSun*vShd*1.2),1); return; }
  vec3 n=normalize(vN), l=normalize(vec3(uL.x,max(uL.y,.36),uL.z)), d=vP-uCam; float t=length(d), nl=dot(n,l), hu=vHue; vec3 a;
  // leafy clumps: a dappled pattern wrapped round each crown, fading out with distance
  float px=uTan.y*2./uRes.y, leaf=0.; if(vK<1.5||abs(vK-4.)<.5){ float f=t*px/.03*.085*512.; leaf=textureLod(tN,vec2(vO.x+vO.y*.35,vO.z-vO.y*.6)*.085+vec2(hu*3.7,hu*9.1),max(0.,log2(f)-.6)).g-.70; nl+=leaf*(vK<1.5?1.15:.7); }
  if(vK<.5){ float w=smoothstep(.38,.70,vTone+(hu-.5)*.16); // stands drift from blue-green through leaf green to olive gold, with the odd tree in blossom
    a=mix(lin(vec3(.13,.36,.27)),lin(vec3(.30,.55,.24)),smoothstep(0.,.55,w)); a=mix(a,lin(vec3(.47,.60,.27)),smoothstep(.55,1.,w)*.85);
    a*=.90+.2*fract(hu*7.); if(hu>.96) a=vTone>.5?lin(vec3(.98,.62,.60)):lin(vec3(.99,.80,.42)); }
  else if(vK<1.5) a=mix(lin(vec3(.12,.31,.25)),lin(vec3(.22,.44,.30)),hu);
  else if(vK<2.5) a=vY<.2?lin(vec3(.52,.42,.32)):mix(lin(vec3(.34,.60,.27)),lin(vec3(.55,.74,.32)),hu);
  else if(vK>4.5) a=vY>.8?lin(vec3(.90,.32,.26)):abs(vY-.42)<.10?lin(vec3(.90,.36,.30)):lin(vec3(.99,.97,.93));
  else if(vK<3.5) a=vY>.8?mix(lin(vec3(.86,.44,.32)),lin(vec3(.95,.62,.42)),fract(hu*7.)):lin(vec3(.98,.94,.86));
  else a=mix(lin(vec3(.44,.40,.40)),lin(vec3(.66,.60,.55)),hu)*(.7+.3*vY);
  // two painted tones and a dark foot, so crowns separate from one another
  float c0=step(2.5,vK)*step(vK,3.5), band=.35*smoothstep(-.25,.25,nl)+.65*smoothstep(.22,.48,nl); a*=1.+leaf*.5; float foot=vK>2.5?1.:mix(.34,1.12,smoothstep(.0,.95,vY));
  if(vK>4.5) c0=1.; float rl=c0>.5?1.:mix(.30,1.15,vRel); vec3 c=a*(leafAmb(uShade)*(.60+.40*n.y)*foot*mix(.72,1.,vRel)+uSun*vShd*band*rl*(1.8+(vK<2.5?.45*vGust:0.))*mix(.6,1.,foot));
  if(vK<1.5) c+=a*uSun*vShd*pow(max(dot(normalize(d),uL),0.),3.)*.35*vY;
  c+=(a*.7+dot(a,vec3(.33))*.3)*vec3(1.05,.45,.15)*vLm*uLamp*(vK<1.5?1.15-.95*vY:.8);                                                      // lamplight from below
  if(vK>2.5&&vK<3.5) c+=vGust*(vY<.8?mix(vec3(1.7,.80,.26),vec3(1.6,1.1,.62),fract(hu*5.)):vec3(.05,.03,.015));
  if(vK>4.5) c+=uNight*smoothstep(.72,.80,vY)*vec3(3.,2.2,1.1);
  o=vec4(aerial(c,t,normalize(d)),t);
}
