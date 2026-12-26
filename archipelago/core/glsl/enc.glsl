out vec4 o; // height packed into 16 bits, for the river tracer
void main(){ float h=clamp((textureLod(tT,gl_FragCoord.xy/1024.,1.).r+.3)/1.8,0.,.9999)*255.; o=vec4(floor(h)/255.,fract(h),0,1); }
