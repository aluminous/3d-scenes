// Highest ground in each 0.875 km cell and its neighbours: lets rays leap over open sea
out vec4 o;
void main(){ ivec2 c=ivec2(gl_FragCoord.xy); float m=-1.; for(int y=-32;y<64;y+=1)for(int x=-32;x<64;x+=1) m=max(m,texelFetch(tT,(c*32+ivec2(x,y)+2048)%2048,0).r); o=vec4(m>-.03?m+.045:0.,0,0,1); }
