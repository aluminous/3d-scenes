out vec4 o; // r: soft fbm, g: tree canopy, b: billow, a: finer fbm
void main(){ vec2 p=gl_FragCoord.xy/512.;
  o=vec4(.5+.75*pfbm(p,5,6,10),puff2(p,56,20),.6*puff2(p,9,30)+.4*puff2(p,21,31),.5+.75*pfbm(p,17,4,40)); }
