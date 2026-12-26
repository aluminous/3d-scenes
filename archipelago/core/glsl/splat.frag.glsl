in float vW; out vec4 o; void main(){ vec2 q=gl_PointCoord*2.-1.; float d=dot(q,q); o=vec4(vW*max(0.,exp(-d*4.)-.018),0,0,1); }
