layout(location=0) in vec4 aT; out float vW; // stamps every light into the light map
void main(){ float k=floor(aT.w); vW=k>5.5?.75:k>4.5?.8:.60; gl_Position=vec4(aT.xy/TP*2.-1.,0,1); gl_PointSize=k>5.5?7.:k>4.5?15.:9.; }
