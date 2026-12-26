uniform sampler2D tR; out vec4 o; // cut the traced rivers into the terrain
void main(){ vec4 t=texelFetch(tT,ivec2(gl_FragCoord.xy),0); float v=textureLod(tR,gl_FragCoord.xy/2048.,0.).r; float h=t.r; if(h>.0) h=max(min(h,.0022),h-.011*smoothstep(.12,.55,v)); o=vec4(h,t.g,v,t.a); }
