in vec3 vC; in float vA; out vec4 o;
void main(){ vec2 q=gl_PointCoord*2.-1.; float d=dot(q,q); if(d>1.) discard; o=vec4(vC*vA*(max(0.,exp(-d*4.)-.018)*.50+vec3(1.,.92,.78)*exp(-d*22.)*.85),0); }
