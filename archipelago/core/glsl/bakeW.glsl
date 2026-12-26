out vec4 o; // weather ingredients: r broad fbm, g cluster domes, b smaller domes, a tower fbm
void main(){ vec2 p=gl_FragCoord.xy/1024., q=p+vec2(pfbm(p,6,3,70),pfbm(p,6,3,80))*.05;
  o=vec4(pfbm(q,4,4,50),puff2(q,8,60),puff2(q,19,61),pfbm(p,7,3,90)); }
