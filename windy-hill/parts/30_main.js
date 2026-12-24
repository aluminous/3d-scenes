/* ───────────────────────── renderer ───────────────────────── */
const $=i=>document.getElementById(i),OPT=window.__OPT||{};
const cv=$('c'),gl=cv.getContext('webgl2',{antialias:false,alpha:false,depth:false,stencil:false,powerPreference:'high-performance'});
const calm=matchMedia('(prefers-reduced-motion:reduce)').matches,touchy=matchMedia('(pointer:coarse)').matches;
const small=touchy||Math.min(screen.width,screen.height)<700;
const Q={pano:OPT.pano||(small?4096:6144),dens:OPT.dens||(small?.45:.8),dpr:OPT.dpr||(small?1.5:1.6),msaa:OPT.msaa??4};
const yieldUI=()=>new Promise(r=>setTimeout(r,0));
const say=(t,p)=>{$('loadt').textContent=t;$('loadb').style.width=(p*100).toFixed(1)+'%';};
const UNIT={tNoise:0,tHeight:1,tMask:2,tSh0:3,tSh1:4,tPA:5,tPB:6,tN3:7,tLeaf:8,tLobes:9,tCol:10,tNrm:11,tDep:12,tGlow:13,tSrc:14,tV:15,tIA:16,tIB:17,tShore:18,tRays:19,tRefl:20,tSoft:21};
const P={};
function program(name,src,sh){
  const pre=sh?'#define SHADOWPASS\nprecision highp float;uniform mat4 uSP;uniform vec3 uLR,uLU;\n':'';
  const mk=(t,s)=>{const o=gl.createShader(t);gl.shaderSource(o,s.replace('#version 300 es\n','#version 300 es\n'+pre));gl.compileShader(o);return o;};
  const fs=sh?(name==='leaf'?`#version 300 es
precision highp float;uniform sampler2D tLeaf;in vec2 vU;void main(){if(texture(tLeaf,vU).a<.5)discard;}`:`#version 300 es
precision mediump float;void main(){}`):src[1];
  const v=mk(gl.VERTEX_SHADER,src[0]),f=mk(gl.FRAGMENT_SHADER,fs),p=gl.createProgram();gl.attachShader(p,v);gl.attachShader(p,f);if(src[2])gl.transformFeedbackVaryings(p,src[2],gl.INTERLEAVED_ATTRIBS);gl.linkProgram(p);
  return{name:name+(sh?'·shadow':''),p,v,f};
}
function finishProgram(o){
  if(!gl.getProgramParameter(o.p,gl.LINK_STATUS)){const e=o.name+': '+(gl.getShaderInfoLog(o.v)||'')+(gl.getShaderInfoLog(o.f)||'')+(gl.getProgramInfoLog(o.p)||'');console.error(e);throw new Error(e);}
  gl.useProgram(o.p);o.u={};const n=gl.getProgramParameter(o.p,gl.ACTIVE_UNIFORMS);
  for(let i=0;i<n;i++){const a=gl.getActiveUniform(o.p,i),l=gl.getUniformLocation(o.p,a.name);if(!l)continue;o.u[a.name]=l;if(a.name in UNIT)gl.uniform1i(l,UNIT[a.name]);}
  const b=gl.getUniformBlockIndex(o.p,'F');if(b!==gl.INVALID_INDEX)gl.uniformBlockBinding(o.p,b,0);
  return o;
}
function tex(unit,target,{w,h,d,int,fmt,type,data=null,filter=gl.LINEAR,wrap=gl.CLAMP_TO_EDGE,mip=false,wrapT}){
  const t=gl.createTexture();gl.activeTexture(gl.TEXTURE0+unit);gl.bindTexture(target,t);gl.pixelStorei(gl.UNPACK_ALIGNMENT,1);
  if(target===gl.TEXTURE_3D)gl.texImage3D(target,0,int,w,h,d,0,fmt,type,data);else gl.texImage2D(target,0,int,w,h,0,fmt,type,data);
  gl.texParameteri(target,gl.TEXTURE_MIN_FILTER,mip?gl.LINEAR_MIPMAP_LINEAR:filter);gl.texParameteri(target,gl.TEXTURE_MAG_FILTER,filter);
  gl.texParameteri(target,gl.TEXTURE_WRAP_S,wrap);gl.texParameteri(target,gl.TEXTURE_WRAP_T,wrapT??wrap);if(target===gl.TEXTURE_3D)gl.texParameteri(target,gl.TEXTURE_WRAP_R,wrap);
  if(mip){gl.generateMipmap(target);const a=gl.getExtension('EXT_texture_filter_anisotropic');if(a)gl.texParameterf(target,a.TEXTURE_MAX_ANISOTROPY_EXT,Math.min(8,gl.getParameter(a.MAX_TEXTURE_MAX_ANISOTROPY_EXT)));}
  return t;
}
const bindT=(u,t,g=gl.TEXTURE_2D)=>{gl.activeTexture(gl.TEXTURE0+u);gl.bindTexture(g,t);};
function mesh(m,layout,stride,inst){
  const vao=gl.createVertexArray();gl.bindVertexArray(vao);if(m.vb)gl.bindBuffer(gl.ARRAY_BUFFER,m.vb);else{gl.bindBuffer(gl.ARRAY_BUFFER,gl.createBuffer());gl.bufferData(gl.ARRAY_BUFFER,m.data,gl.STATIC_DRAW);}
  let o=0;layout.forEach((n,i)=>{gl.enableVertexAttribArray(i);gl.vertexAttribPointer(i,n,gl.FLOAT,false,stride*4,o*4);o+=n;});
  if(m.eb)gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER,m.eb);else{gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER,gl.createBuffer());gl.bufferData(gl.ELEMENT_ARRAY_BUFFER,m.idx,gl.STATIC_DRAW);}
  const r={vao,n:m.n||m.idx.length,c:0};
  if(inst){r.ib=gl.createBuffer();gl.bindBuffer(gl.ARRAY_BUFFER,r.ib);r.c=inst.length/20;gl.bufferData(gl.ARRAY_BUFFER,inst instanceof Float32Array?inst:new Float32Array(inst),gl.STATIC_DRAW);
    for(let i=0;i<5;i++){gl.enableVertexAttribArray(3+i);gl.vertexAttribPointer(3+i,4,gl.FLOAT,false,80,i*16);gl.vertexAttribDivisor(3+i,1);}}
  gl.bindVertexArray(null);return r;
}
// carve a rock: S.bake runs once over the points of a sphere and leaves the finished mesh in a buffer
const ball_={};
function carve(q,sub,near=[]){
  const s=ball_[sub]||(()=>{const g=ico(sub),r=mesh({data:g.v,idx:g.f},[3],3);gl.bindVertexArray(r.vao);r.eb=gl.getParameter(gl.ELEMENT_ARRAY_BUFFER_BINDING);r.nv=g.v.length/3;gl.bindVertexArray(null);return ball_[sub]=r;})();
  const p=P.bake,u=p.u,vb=gl.createBuffer(),oc=[],ob=new Float32Array(24),on=[0];gl.useProgram(p.p);stoneUniforms(u,q.o.U);
  for(let j=0;j<6;j++){const b=near[j];if(b&&oc.length/4+b.o.pl.length<=130)for(const l of b.o.pl.map(l=>[l[0],l[1],l[2],l[3]+(b.x-q.x)*l[0]+(b.y-q.y)*l[1]+(b.z-q.z)*l[2]]).sort((a,c)=>a[3]-c[3]))oc.push(...l);if(b)ob.set([b.x-q.x,b.y-q.y,b.z-q.z,b.o.Rx**2],j*4);on.push(oc.length/4);}
  if(oc.length)gl.uniform4fv(u['uOc[0]'],oc);gl.uniform4fv(u['uOb[0]'],ob);gl.uniform1iv(u['uOn[0]'],on);gl.uniform1f(u.uEd,1.107/2**sub);gl.uniform4f(u.uCe,q.x||0,q.y||0,q.z||0,q.hero?(Math.max(Math.abs(q.x),Math.abs(q.z))<HALF-8?1:0):-1);
  gl.bindBuffer(gl.ARRAY_BUFFER,null);gl.bindBuffer(gl.TRANSFORM_FEEDBACK_BUFFER,vb);gl.bufferData(gl.TRANSFORM_FEEDBACK_BUFFER,s.nv*40,gl.STATIC_DRAW);gl.bindBufferBase(gl.TRANSFORM_FEEDBACK_BUFFER,0,vb);
  gl.enable(gl.RASTERIZER_DISCARD);gl.bindVertexArray(s.vao);gl.beginTransformFeedback(gl.POINTS);gl.drawArrays(gl.POINTS,0,s.nv);gl.endTransformFeedback();gl.disable(gl.RASTERIZER_DISCARD);
  gl.bindVertexArray(null);gl.bindBufferBase(gl.TRANSFORM_FEEDBACK_BUFFER,0,null);gl.bindBuffer(gl.TRANSFORM_FEEDBACK_BUFFER,null);
  return{vb,eb:s.eb,n:s.n,R:q.o.Rx};
}
const stoneUniforms=(u,U)=>{gl.uniform4fv(u['uPl[0]'],U.pl);gl.uniform4fv(u['uBk[0]'],U.bk);gl.uniform4fv(u.uRk,U.rk);gl.uniform4fv(u.uRm,U.rm);gl.uniformMatrix3fv(u.uBd,false,U.bd);};
const draw=m=>{gl.bindVertexArray(m.vao);if(m.c)gl.drawElementsInstanced(gl.TRIANGLES,m.n,gl.UNSIGNED_INT,0,m.c);else gl.drawElements(gl.TRIANGLES,m.n,gl.UNSIGNED_INT,0);};

/* textures that are computed once */
function noiseTex(){
  const N=256,d=new Uint8Array(N*N*4),ch=[new Float32Array(N*N),new Float32Array(N*N)];
  const pf=(x,y,per,o,s)=>{let a=.5,r=0,n=0;for(let i=0;i<o;i++){r+=a*vn(x*per,y*per,s+i,per);n+=a;a*=.52;per*=2;}return r/n;};
  for(let y=0;y<N;y++)for(let x=0;x<N;x++){ch[0][y*N+x]=pf(x/N,y/N,5,5,1);ch[1][y*N+x]=pf(x/N,y/N,7,5,51);}
  // equalise so thresholds mean the same share of the picture in both channels
  const eq=a=>{const s=Float32Array.from(a).sort(),lo=s[N*N*.02|0],hi=s[N*N*.98|0];return a.map(v=>clamp((v-lo)/(hi-lo),0,1));};
  const A=eq(ch[0]),B=eq(ch[1]),C=14,pt=[];for(let i=0;i<C*C;i++)pt.push([hsh(i,3,5),hsh(i,9,6)]);
  for(let y=0;y<N;y++)for(let x=0;x<N;x++){const u=x/N*C,v=y/N*C,i=Math.floor(u),j=Math.floor(v);let m1=9,m2=9;
    for(let b=-1;b<=1;b++)for(let a=-1;a<=1;a++){const q=pt[((j+b+C)%C)*C+(i+a+C)%C],D=Math.hypot(i+a+q[0]-u,j+b+q[1]-v);if(D<m1){m2=m1;m1=D;}else if(D<m2)m2=D;}
    const k=(y*N+x)*4;d[k]=A[y*N+x]*255;d[k+1]=clamp(m1*.62+ (1-clamp(m2-m1,0,1))*.0,0,1)*255;d[k+2]=B[y*N+x]*255;d[k+3]=hsh(x,y,77)*255;}
  NOISE_=d;tex(UNIT.tNoise,gl.TEXTURE_2D,{w:N,h:N,int:gl.RGBA8,fmt:gl.RGBA,type:gl.UNSIGNED_BYTE,data:d,wrap:gl.REPEAT,mip:true});
}
function noise3(){ // inverted Worley: domes with sharp valleys, the shape of a billow
  const N=64,C=6,d=new Float32Array(N*N*N*2),pt=[];for(let i=0;i<C*C*C;i++)pt.push([hsh(i,1,91),hsh(i,2,92),hsh(i,3,93)]);
  const w=k=>(k+C)%C;let o=0;
  for(let z=0;z<N;z++)for(let y=0;y<N;y++)for(let x=0;x<N;x++){const u=x/N*C,v=y/N*C,s=z/N*C,i=u|0,j=v|0,k=s|0;let m=9;
    for(let c=-1;c<=1;c++)for(let b=-1;b<=1;b++)for(let a=-1;a<=1;a++){const q=pt[(w(k+c)*C+w(j+b))*C+w(i+a)],p=i+a+q[0]*.86+.07-u,r=j+b+q[1]*.86+.07-v,t=k+c+q[2]*.86+.07-s,D=p*p+r*r+t*t;if(D<m)m=D;}
    d[o++]=Math.sqrt(Math.max(0,1-m*.95));
    d[o++]=.5+.25*(Math.sin(TAU*(2*u/C+Math.sin(TAU*v/C)*.3))+Math.sin(TAU*(2*s/C+Math.cos(TAU*u/C)*.3+v/C)));}
  tex(UNIT.tN3,gl.TEXTURE_3D,{w:N,h:N,d:N,int:gl.RG16F,fmt:gl.RG,type:gl.FLOAT,data:d,wrap:gl.REPEAT});
}
function maskTex(){ // distances, not coverage, so every edge cut from them stays sharp up close
  const N=1024,d=new Uint8Array(N*N*4).fill(255),c=2*HALF/N,put=(x,z,rad,f,ch,kind)=>{const i0=clamp(Math.floor((x-rad+HALF)/c),0,N-1),i1=clamp(Math.ceil((x+rad+HALF)/c),0,N-1),j0=clamp(Math.floor((z-rad+HALF)/c),0,N-1),j1=clamp(Math.ceil((z+rad+HALF)/c),0,N-1);
    for(let j=j0;j<=j1;j++)for(let i=i0;i<=i1;i++){const D=f(Math.hypot((i+.5)*c-HALF-x,(j+.5)*c-HALF-z)),k=(j*N+i)*4;if(D<d[k+ch]){d[k+ch]=D;if(kind!==undefined)d[k+2]=kind*255;}}};
  for(const p of pathPts)put(p[0],p[1],9,D=>Math.min(254,D/8*255),0,p[2]);
  for(const r of rocks){if(!r.hero){put(r.x,r.z,r.R*.8+4,D=>clamp((D-r.R*.8)/4*255,0,255),1);continue;}
    const W=r.o.Rx+4.5,i0=clamp(Math.floor((r.x-W+HALF)/c),0,N-1),i1=clamp(Math.ceil((r.x+W+HALF)/c),0,N-1),j0=clamp(Math.floor((r.z-W+HALF)/c),0,N-1),j1=clamp(Math.ceil((r.z+W+HALF)/c),0,N-1);
    for(let j=j0;j<=j1;j++)for(let i=i0;i<=i1;i++){const x=(i+.5)*c-HALF,z=(j+.5)*c-HALF,D=clamp(gapTo(r,x,H(x,z),z).d/4*255,0,255),k=(j*N+i)*4+1;if(D<d[k])d[k]=D;}}
  for(const t of TREES)put(t.x,t.z,4,D=>clamp((D-.5)/4*255,0,255),1);
  MASK_=d;tex(UNIT.tMask,gl.TEXTURE_2D,{w:N,h:N,int:gl.RGBA8,fmt:gl.RGBA,type:gl.UNSIGNED_BYTE,data:d});
}
function shoreTex(){ // how far the open water is from the nearest thing that breaks it: the foot of the cliff, a stack, a fallen block
  const w=256,h=384,d=new Uint8Array(w*h),wet=rocks.filter(r=>r.hero&&r.x>250&&r.y-r.o.Rx<SEA);
  for(let j=0;j<h;j++)for(let i=0;i<w;i++)d[j*w+i]=clamp(-(8.5-pastCliff(280+(i+.5)*2,-470+(j+.5)*2))*4,0,255);
  for(const r of wet){const W=r.o.Rx+40,i0=clamp(((r.x-W-280)/2)|0,0,w-1),i1=clamp(((r.x+W-280)/2)|0,0,w-1),j0=clamp(((r.z-W+470)/2)|0,0,h-1),j1=clamp(((r.z+W+470)/2)|0,0,h-1);
    for(let j=j0;j<=j1;j++)for(let i=i0;i<=i1;i++){const x=281+i*2,z=-469+j*2;if(Math.hypot(x-r.x,z-r.z)-r.o.Rx>d[j*w+i]/4)continue;const g=clamp(gapTo(r,x,SEA,z).d*4,0,255);if(g<d[j*w+i])d[j*w+i]=g;}}
  tex(UNIT.tShore,gl.TEXTURE_2D,{w,h,int:gl.R8,fmt:gl.RED,type:gl.UNSIGNED_BYTE,data:d});
}
function leafTex(){ // four clusters, each leaf inked, the whole cluster with a heavier line along its underside
  const c=document.createElement('canvas');c.width=c.height=1024;const g=c.getContext('2d'),R=rng(5);
  for(let q=0;q<4;q++){
    const L=[];for(let i=0;i<54;i++){const a=R()*TAU,r=172*Math.pow(R(),.62),l=40+R()*26,w=(.40+R()*.16)*l;L.push({x:Math.cos(a)*r*(1+.12*Math.sin(a*3+q)),y:Math.sin(a)*r*.90,a:Math.atan2(Math.sin(a)*.7+.25,Math.cos(a))+(R()-.5)*1.3,l,w,t:R()});}
    for(const o of L)o.z=o.y+(R()-.5)*64;L.sort((a,b)=>b.z-a.z);   // the lower ones first, more or less
    const path=(o,gr)=>{g.beginPath();g.moveTo(-o.l*.62-gr,0);g.bezierCurveTo(-o.l*.3,-o.w*1.05-gr,o.l*.42,-o.w*.95-gr,o.l+gr,0);g.bezierCurveTo(o.l*.42,o.w*.95+gr,-o.l*.3,o.w*1.05+gr,-o.l*.62-gr,0);};
    const each=f=>L.forEach(o=>{g.save();g.translate((q%2)*512+256+o.x,(q>>1)*512+256+o.y);f(o);g.restore();});
    each(o=>{g.translate(0,7);g.rotate(o.a);path(o,5);g.fillStyle='rgb(22,22,22)';g.fill();});
    each(o=>{const v=clamp(.50-o.y/172*.22+o.t*.24,.2,1)*255|0;g.rotate(o.a);path(o,0);g.fillStyle=`rgb(${v},${v},${v})`;g.fill();
      g.save();g.clip();g.beginPath();g.rect(-90,0,200,60);g.fillStyle=`rgba(0,0,0,.17)`;g.fill();g.restore();
      g.lineWidth=3.4;g.strokeStyle='rgb(26,26,26)';path(o,0);g.stroke();g.lineWidth=2;g.strokeStyle='rgba(20,20,20,.55)';g.beginPath();g.moveTo(-o.l*.5,0);g.lineTo(o.l*.7,0);g.stroke();});}
  const t=gl.createTexture();bindT(UNIT.tLeaf,t);gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL,true);gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL,true);gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA8,gl.RGBA,gl.UNSIGNED_BYTE,c);gl.generateMipmap(gl.TEXTURE_2D);
  gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL,false);gl.pixelStorei(gl.UNPACK_PREMULTIPLY_ALPHA_WEBGL,false);
  gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.LINEAR_MIPMAP_LINEAR);gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAX_LOD,6);
}
function stoneNoise(){ // S.vol, one slice per draw
  const N=96,t=tex(UNIT.tV,gl.TEXTURE_3D,{w:N,h:N,d:N,int:gl.RGBA8,fmt:gl.RGBA,type:gl.UNSIGNED_BYTE,wrap:gl.REPEAT}),f=gl.createFramebuffer(),p=P.vol;
  gl.bindFramebuffer(gl.FRAMEBUFFER,f);gl.viewport(0,0,N,N);gl.disable(gl.DEPTH_TEST);gl.useProgram(p.p);gl.bindVertexArray(null);
  for(let z=0;z<N;z++){gl.framebufferTextureLayer(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT0,t,0,z);gl.uniform1f(p.u.uZ,(z+.5)/N);gl.drawArrays(gl.TRIANGLES,0,3);}
  gl.deleteFramebuffer(f);bindT(UNIT.tV,t,gl.TEXTURE_3D);gl.generateMipmap(gl.TEXTURE_3D);gl.texParameteri(gl.TEXTURE_3D,gl.TEXTURE_MIN_FILTER,gl.LINEAR_MIPMAP_LINEAR);
}
const boxes=new Float32Array(64);
function shootTrees(){ // photograph the sixteen models into the atlas: normals in one plate, tone and height in the other
  const C=256,w=C*8,h=C*2,o={w,h,int:gl.RGBA8,fmt:gl.RGBA,type:gl.UNSIGNED_BYTE},A=tex(UNIT.tIA,gl.TEXTURE_2D,o),B=tex(UNIT.tIB,gl.TEXTURE_2D,o),f=gl.createFramebuffer(),z=gl.createRenderbuffer();
  gl.bindRenderbuffer(gl.RENDERBUFFER,z);gl.renderbufferStorage(gl.RENDERBUFFER,gl.DEPTH_COMPONENT24,w,h);gl.bindFramebuffer(gl.FRAMEBUFFER,f);
  gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT0,gl.TEXTURE_2D,A,0);gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT1,gl.TEXTURE_2D,B,0);gl.framebufferRenderbuffer(gl.FRAMEBUFFER,gl.DEPTH_ATTACHMENT,gl.RENDERBUFFER,z);gl.drawBuffers([gl.COLOR_ATTACHMENT0,gl.COLOR_ATTACHMENT1]);
  gl.viewport(0,0,w,h);gl.clearColor(0,0,0,0);gl.clear(gl.COLOR_BUFFER_BIT|gl.DEPTH_BUFFER_BIT);gl.enable(gl.DEPTH_TEST);gl.depthMask(true);gl.depthFunc(gl.LEQUAL);gl.disable(gl.BLEND);
  spriteModels().forEach((m,i)=>{const x=i%8,y=i>>3;gl.viewport(x*C+3,y*C+3,C-6,C-6);boxes.set([m.W/1.0,x/8,y/2,0],i*4);
    for(const[k,g,l,s]of[['shootWood',m.wood,[3,3],6],['shootLeaf',m.leaf,[3,3,4],10]]){if(!g)continue;const q=mesh(g,l,s),p=P[k];gl.useProgram(p.p);gl.uniform4f(p.u.uBox,0,-.05,m.W/2,m.H+.05);draw(q);gl.deleteVertexArray(q.vao);}});
  gl.deleteFramebuffer(f);gl.deleteRenderbuffer(z);
  for(const[u,t]of[[UNIT.tIA,A],[UNIT.tIB,B]]){bindT(u,t);gl.generateMipmap(gl.TEXTURE_2D);gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.LINEAR_MIPMAP_LINEAR);gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAX_LOD,5);}
}

/* frame block */
const FB=new Float32Array(16*4+4*29),ubo=gl&&gl.createBuffer();
const slot={cam:64,right:68,up:72,sun:76,disc:80,wind:84,res:88,misc:92,cSun:96};

/* targets */
let W=0,Hh=0,RT={};
function allocTargets(w,h){
  for(const k in RT)for(const o of RT[k].del||[])o();RT={};W=w;Hh=h;
  const colT=(u,w,h)=>tex(u,gl.TEXTURE_2D,{w,h,int:gl.RGBA8,fmt:gl.RGBA,type:gl.UNSIGNED_BYTE});
  const fbo=(ts,dep)=>{const f=gl.createFramebuffer();gl.bindFramebuffer(gl.FRAMEBUFFER,f);ts.forEach((t,i)=>gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT0+i,gl.TEXTURE_2D,t,0));
    if(dep)gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.DEPTH_ATTACHMENT,gl.TEXTURE_2D,dep,0);gl.drawBuffers(ts.map((_,i)=>gl.COLOR_ATTACHMENT0+i));return f;};
  const c=colT(UNIT.tCol,w,h),n=colT(UNIT.tNrm,w,h),z=tex(UNIT.tDep,gl.TEXTURE_2D,{w,h,int:gl.DEPTH_COMPONENT24,fmt:gl.DEPTH_COMPONENT,type:gl.UNSIGNED_INT,filter:gl.NEAREST});
  RT.g={f:fbo([c,n],z),c,n,z};
  const parts=[c,n,z];const one=(att,t)=>{const f=gl.createFramebuffer();gl.bindFramebuffer(gl.FRAMEBUFFER,f);gl.framebufferTexture2D(gl.FRAMEBUFFER,att,gl.TEXTURE_2D,t,0);return f;};
  let ms=Q.msaa;const mx=gl.getParameter(gl.MAX_SAMPLES);ms=Math.min(ms,mx);
  if(ms>1){const f=gl.createFramebuffer(),rb=[gl.RGBA8,gl.RGBA8,gl.DEPTH_COMPONENT24].map((fm,i)=>{const r=gl.createRenderbuffer();gl.bindRenderbuffer(gl.RENDERBUFFER,r);gl.renderbufferStorageMultisample(gl.RENDERBUFFER,ms,fm,w,h);return r;});
    gl.bindFramebuffer(gl.FRAMEBUFFER,f);[gl.COLOR_ATTACHMENT0,gl.COLOR_ATTACHMENT1,gl.DEPTH_ATTACHMENT].forEach((a,i)=>gl.framebufferRenderbuffer(gl.FRAMEBUFFER,a,gl.RENDERBUFFER,rb[i]));gl.drawBuffers([gl.COLOR_ATTACHMENT0,gl.COLOR_ATTACHMENT1]);
    // attachments resolve one at a time, through single-attachment framebuffers
    const src=[0,1].map(i=>{const s=gl.createFramebuffer();gl.bindFramebuffer(gl.FRAMEBUFFER,s);gl.framebufferRenderbuffer(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT0,gl.RENDERBUFFER,rb[i]);if(!i)gl.framebufferRenderbuffer(gl.FRAMEBUFFER,gl.DEPTH_ATTACHMENT,gl.RENDERBUFFER,rb[2]);return s;});
    const d0=fbo([c],z),d1=one(gl.COLOR_ATTACHMENT0,n);
    RT.ms={f,src,dst:[d0,d1],del:[()=>{rb.forEach(r=>gl.deleteRenderbuffer(r));[f,...src,d0,d1].forEach(x=>gl.deleteFramebuffer(x));}]};}
  const gw=Math.max(8,w>>2),gh=Math.max(8,h>>2),b0=colT(UNIT.tGlow,gw,gh),b1=colT(UNIT.tGlow,gw,gh),s=colT(UNIT.tSrc,w,h);
  const y0=colT(UNIT.tRays,gw,gh),y1=colT(UNIT.tRays,gw,gh),mw=w>>1,mh=h>>1,mt=colT(UNIT.tRefl,mw,mh),md=gl.createRenderbuffer(),dt=colT(UNIT.tSoft,mw,mh);RT.d={f:fbo([dt]),t:dt};
  RT.m={f:fbo([mt]),t:mt,w:mw,h:mh};gl.bindRenderbuffer(gl.RENDERBUFFER,md);gl.renderbufferStorage(gl.RENDERBUFFER,gl.DEPTH_COMPONENT24,mw,mh);gl.framebufferRenderbuffer(gl.FRAMEBUFFER,gl.DEPTH_ATTACHMENT,gl.RENDERBUFFER,md);
  RT.b0={f:fbo([b0]),t:b0,w:gw,h:gh};RT.b1={f:fbo([b1]),t:b1,w:gw,h:gh};RT.s={f:fbo([s]),t:s};RT.y0={f:fbo([y0]),t:y0};RT.y1={f:fbo([y1]),t:y1};
  const ts=[...parts,b0,b1,s,y0,y1,mt,dt],fs=[RT.g,RT.b0,RT.b1,RT.s,RT.y0,RT.y1,RT.m,RT.d].map(q=>q.f);RT.g.del=[()=>{gl.deleteRenderbuffer(md);ts.forEach(t=>gl.deleteTexture(t));fs.forEach(f=>gl.deleteFramebuffer(f));}];
}
const SM=2048,shadow=[];
function shadowTargets(){for(let i=0;i<2;i++){const t=tex(UNIT.tSh0+i,gl.TEXTURE_2D,{w:SM,h:SM,int:gl.DEPTH_COMPONENT24,fmt:gl.DEPTH_COMPONENT,type:gl.UNSIGNED_INT});
  gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_COMPARE_MODE,gl.COMPARE_REF_TO_TEXTURE);gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_COMPARE_FUNC,gl.LEQUAL);
  const f=gl.createFramebuffer();gl.bindFramebuffer(gl.FRAMEBUFFER,f);gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.DEPTH_ATTACHMENT,gl.TEXTURE_2D,t,0);gl.drawBuffers([gl.NONE]);gl.readBuffer(gl.NONE);shadow.push({t,f,m:new Float32Array(16)});}}

/* ───────── cloud painter: three panoramas in rotation. Two are shown (their fields are interpolated,
   so contours slide instead of cross-fading) while the third is painted a few tiles at a time ───────── */
const pano={t:[],f:[],a:0,b:1,c:2,i:0,w:0,h:0,nx:32,ny:6,mix:0,sim:0,step:26,order:[],hurry:0};
function panoInit(){
  pano.w=Math.min(Q.pano,gl.getParameter(gl.MAX_TEXTURE_SIZE));pano.h=Math.round(pano.w*(1.05+.035)/TAU);
  for(let i=0;i<3;i++){const t=tex(UNIT.tPA,gl.TEXTURE_2D,{w:pano.w,h:pano.h,int:gl.RGBA8,fmt:gl.RGBA,type:gl.UNSIGNED_BYTE,wrap:gl.REPEAT,wrapT:gl.CLAMP_TO_EDGE}),f=gl.createFramebuffer();
    gl.bindFramebuffer(gl.FRAMEBUFFER,f);gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT0,gl.TEXTURE_2D,t,0);pano.t.push(t);pano.f.push(f);}
  const cols=18,n=CLOUDS.length,d=new Float32Array(cols*n*4);CLOUDS.forEach((c,j)=>{d.set(c.b,j*cols*4);d.set([...c.i,0],j*cols*4+4);c.L.slice(0,16).forEach((l,i)=>d.set(l,(j*cols+2+i)*4));});
  tex(UNIT.tLobes,gl.TEXTURE_2D,{w:cols,h:n,int:gl.RGBA32F,fmt:gl.RGBA,type:gl.FLOAT,data:d,filter:gl.NEAREST});
  for(let y=0;y<pano.ny;y++)for(let x=0;x<pano.nx;x++)pano.order.push([x,y]);
  pano.total=pano.order.length;
}
function panoTile(k,which,sim,L){
  const[x,y]=pano.order[k],x0=Math.round(x*pano.w/pano.nx),x1=Math.round((x+1)*pano.w/pano.nx),y0=Math.round(y*pano.h/pano.ny),y1=Math.round((y+1)*pano.h/pano.ny);
  gl.bindFramebuffer(gl.FRAMEBUFFER,pano.f[which]);gl.viewport(0,0,pano.w,pano.h);gl.enable(gl.SCISSOR_TEST);gl.scissor(x0,y0,x1-x0,y1-y0);gl.disable(gl.DEPTH_TEST);
  const p=P.cloud;gl.useProgram(p.p);gl.uniform4f(p.u.uB,sim,CLOUDS.length,TAU/pano.w,0);
  const r=-state.rot,c=Math.cos(r),s=Math.sin(r);          // the panorama turns, so the light is turned back
  gl.uniform3f(p.u.uL,L[0]*c-L[2]*s,L[1],L[0]*s+L[2]*c);
  gl.bindVertexArray(null);gl.drawArrays(gl.TRIANGLES,0,3);gl.disable(gl.SCISSOR_TEST);
}

/* ───────────────────────── scene state ───────────────────────── */
const state={time:0,windT:0,wind:.5,tod:0,todT:0,rot:0,layer:0,play:!calm,tour:!calm,view:0,cam:{x:0,y:0,z:0,yaw:0,pitch:0},off:{y:0,p:0,ty:0,tp:0},zoom:1,zoomT:1,go:null,walk:false,idle:0,scale:1,keys:{},lens:0,focus:1,air:false,fs:0,fv:1,side:0,roll:0};
const touch=Array.from({length:8},()=>[0,0,0,0]);let ptr=null,lastT=[1e9,0],tI=0;
const M={};let pal=palette(0);
const GR=[ // size, rin, rout, width, height, rows, blades per tile
  [3,0,8,.0075,.40,4,2300],[7,8,24,.013,.44,3,3700],[17,24,62,.030,.50,2,5200],[42,62,155,.075,.62,2,7600],[95,155,290,.19,.85,1,8200]];
const SL=[[4,0,40,1,1,1,50]],TF=[[3,0,19,.0042,.1,2,2700]],WD=[[4,0,17,1,1,1,190]];
const FL=[[8,0,30,.026,1,1,220],[32,30,150,.055,1,1,420]];
const birds=[];
// Everything with many copies is culled per pass and drawn at a level of detail that suits its size on screen
function batch(lods,layout,stride,inst,o){
  const I=inst instanceof Float32Array?inst:new Float32Array(inst),n=I.length/20,b=Object.assign({n,I,c:new Float32Array(n*4),lim:[60,15],min:1.1},o);let R=lods[0].R||0;const d=lods[0].data||[];for(let i=0;i<d.length;i+=stride)R=Math.max(R,Math.hypot(d[i],d[i+1],d[i+2]));
  for(let i=0;i<n;i++){const k=i*20;b.c.set([I[k+12],I[k+13],I[k+14],R*Math.max(Math.hypot(I[k],I[k+1],I[k+2]),Math.hypot(I[k+4],I[k+5],I[k+6]),Math.hypot(I[k+8],I[k+9],I[k+10]))],i*4);}
  b.l=lods.map(m=>{const g=mesh(m,layout,stride,n===1?I:new Float32Array(20));g.buf=n===1?null:new Float32Array(n*20);g.c=0;return g;});return b;
}
function pick(b,vis,pix,bias,least){
  const L=b.l.length-1,c=state.cam,C=b.c,I=b.I;for(const g of b.l)g.c=0;
  for(let i=0;i<b.n;i++){const k=i*4,x=C[k],y=C[k+1],z=C[k+2],r=C[k+3];if(r<least||!vis(x,y,z,r))continue;const px=r/(Math.hypot(x-c.x,y-c.y,z-c.z)+.01)/pix;if(px<b.min)continue;
    const g=b.l[Math.min(L,(px>b.lim[0]?0:px>b.lim[1]?1:2)+bias)];if(g.buf){let o=g.c*20,q=i*20;for(let e=q+20;q<e;)g.buf[o++]=I[q++];}g.c++;}
  for(const g of b.l)if(g.c&&g.buf){gl.bindBuffer(gl.ARRAY_BUFFER,g.ib);gl.bufferData(gl.ARRAY_BUFFER,g.buf.subarray(0,g.c*20),gl.DYNAMIC_DRAW);}
}
function drawBatch(p,b){if(p.u.uRk&&b.U)stoneUniforms(p.u,b.U);for(const g of b.l)if(g.c)draw(g);}
const ranged=(m,bl)=>{gl.bindVertexArray(m.vao);for(const b of bl)if(!cull(...b.a))gl.drawElements(gl.TRIANGLES,b.n,gl.UNSIGNED_INT,b.o*4);};
const pathCell=new Uint8Array(201*201),onPath=(x,z,s)=>{for(let j=Math.floor((z+402)/4);j<=Math.floor((z+s+401.9)/4);j++)for(let i=Math.floor((x+402)/4);i<=Math.floor((x+s+401.9)/4);i++)if(pathCell[clamp(j,0,200)*201+clamp(i,0,200)])return true;return false;};   // which 4 m squares the path crosses
function buildScene(){
  // hill grid, cut in blocks so that what is behind you costs nothing
  const d=new Float32Array((HN+1)**2*2),ix=new Uint32Array(HN*HN*6),Bk=32;let o=0;for(let j=0;j<=HN;j++)for(let i=0;i<=HN;i++){d[o++]=i;d[o++]=j;}
  o=0;M.hillB=[];for(let J=0;J<HN;J+=Bk)for(let I=0;I<HN;I+=Bk){const s=o;let lo=1e9,hi=-1e9;for(let j=J;j<=J+Bk;j++)for(let i=I;i<=I+Bk;i++){const h=heights[j*(HN+1)+i];if(h<lo)lo=h;if(h>hi)hi=h;if(i<I+Bk&&j<J+Bk){const a=j*(HN+1)+i,b=a+1,c=a+HN+1,e=c+1;ix[o++]=a;ix[o++]=c;ix[o++]=b;ix[o++]=b;ix[o++]=c;ix[o++]=e;}}
    const w=k=>k/HN*2*HALF-HALF;M.hillB.push({o:s,n:o-s,a:[w(I),lo,w(J),w(I+Bk),hi,w(J+Bk)]});}
  M.hill=mesh({data:d,idx:ix},[2],2);
  // plain: rings that widen with distance, in blocks of bearing and range
  // (nineteen more rings run in under the hill on the cliff side: there they are the sea)
  const S=720,K0=19,K=228+K0,v=new Float32Array((K+1)*S*3),dp=new Float32Array((K+1)*S),f=new Uint32Array(K*S*6);
  for(let k=0;k<=K;k++){const r=k<K0?290+k*5:385*Math.pow(36000/385,Math.pow((k-K0)/(K-K0),1.10));for(let s=0;s<S;s++){const a=(s+(k%2)*.5)/S*TAU,x=Math.cos(a)*r,z=Math.sin(a)*r,q=k*S+s;const in_=Math.abs(x)<HALF+3&&Math.abs(z)<HALF+3;const deep=Math.max(Math.abs(x),Math.abs(z))<HALF-13;let y=in_&&(Math.abs(x)<HALF&&Math.abs(z)<HALF)?x>250&&(deep||H(x,z)<SEA+2)?SEA:H(x,z):k<K0?0:landRaw(x,z);dp[q]=y-SEA;y=Math.max(y,SEA);if(in_&&(y>SEA))y-=Math.max(Math.abs(x),Math.abs(z))>HALF-11?.32:1.6;v[q*3]=x;v[q*3+1]=y;v[q*3+2]=z;}}
  o=0;M.plainB=[];const sw=30;for(let k0=0,kw=K0;k0<K;k0+=kw,kw=38)for(let s0=0;s0<S;s0+=sw){const st=o,A=[1e9,1e9,1e9,-1e9,-1e9,-1e9];
    for(let k=k0;k<k0+kw;k++)for(let s=s0;s<s0+sw;s++){if(k<K0&&Math.cos((s+.5)/S*TAU)*385<250)continue;const a=k*S+s,b=k*S+(s+1)%S,c=a+S,e=b+S;f[o++]=a;f[o++]=b;f[o++]=c;f[o++]=b;f[o++]=e;f[o++]=c;for(const q of[a,b,c,e])for(let i=0;i<3;i++){const t=v[q*3+i];if(t<A[i])A[i]=t;if(t>A[i+3])A[i+3]=t;}}
    if(o>st)M.plainB.push({o:st,n:o-st,a:A});}
  M.plain=mesh(finish(v,f.subarray(0,o),dp,1),[3,3,1],7);
  // rocks: heroes are one of a kind, the rest are eight stones in many poses
  M.rocks=[];const R=rng(9),many=Array.from({length:VAR},()=>[]);
  const big=rocks.filter(r=>r.hero);
  for(const r of big){const near=big.filter(b=>b!==r&&Math.hypot(b.x-r.x,b.y-r.y,b.z-r.z)<b.o.Rx+r.o.Rx+r.R).sort((a,b)=>Math.hypot(a.x-r.x,a.z-r.z)-a.R-Math.hypot(b.x-r.x,b.z-r.z)+b.R),sub=r.sub||(r.R>.9?6:r.R>.4?5:4);
    M.rocks.push(batch([carve(r,sub,near),carve(r,r.far?Math.max(3,sub-1):3,near)],[3,3,4],10,[...pose(r.x,r.y,r.z,ONE,0,0,0),R(),r.pal,r.b,r.moss],{U:r.o.U,lim:[r.far?150:46,0]}));}
  for(const r of rocks)if(!r.hero)many[r.va].push(...pose(r.x,r.y,r.z,r.s,r.yaw,r.dip,r.roll),R(),r.pal,.95+R()*.1,r.moss);
  for(let i=0;i<VAR;i++){const q={o:boulder(50+i)};if(many[i].length)M.rocks.push(batch([5,4,2].map(k=>carve(q,k)),[3,3,4],10,many[i],{U:q.o.U}));}
  // oaks and shrubs
  M.leaf=[];M.bark=[];for(const t of TREES){const o=oak(t.k,t.o),m=[...pose(t.x,H(t.x,t.z)+t.up,t.z,[t.s,t.s,t.s],t.yaw,0,0),.2,0,0,0];if(o.hang)t.hang=o.hang.map(q=>[0,1,2].map(i=>m[i]*q[0]+m[4+i]*q[1]+m[8+i]*q[2]+m[12+i]));M.bark.push(batch([o.wood],[3,3,2],8,m));M.leaf.push(batch([o.leaf],[3,3,4],10,m));}
  const Rb=rng(77),shr=[0,1,2].map(k=>{const n=4+k*2,c=[];for(let i=0;i<n;i++){const a=i/n*TAU+Rb(),r=.45+Rb()*.25;c.push([Math.cos(a)*r,.26+Rb()*.38,Math.sin(a)*r,.36+Rb()*.2,.85]);}c.push([.05,.70,0,.46,.85],[-.3,.52,.2,.36,.85]);return sprays(c,k+60,330,.165);});
  shr.forEach((m,k)=>{const I=[];for(const b of BUSHES)if(b.k===k)I.push(...pose(b.x,b.y??H(b.x,b.z)-.05*b.s,b.z,[b.s,b.s,b.s],b.yaw,0,0),Rb(),Rb(),b.fl||0,0);if(I.length)M.leaf.push(batch([m],[3,3,4],10,I,{min:1.5}));});
  layRoute();placeLilies();{const vao=gl.createVertexArray(),b=gl.createBuffer();gl.bindVertexArray(vao);gl.bindBuffer(gl.ARRAY_BUFFER,b);for(let i=0;i<2;i++){gl.enableVertexAttribArray(3+i);gl.vertexAttribPointer(3+i,4,gl.FLOAT,false,32,i*16);gl.vertexAttribDivisor(3+i,1);}gl.bindVertexArray(null);M.bloom={vao,b};}
  placeThings();M.things=THINGS.map(q=>{let R=0;for(let i=0;i<q.m.data.length;i+=10)R=Math.max(R,Math.hypot(q.m.data[i],q.m.data[i+1],q.m.data[i+2]));return{g:mesh(q.m,[3,3,4],10,q.I),I:q.I,at:q.at,R};});
  // the country beyond
  M.far=plantCountry().map(b=>{const D=new Float32Array(b.d),A=[1e9,1e9,1e9,-1e9,-1e9,-1e9],n=D.length/8;for(let i=0;i<n;i++)for(let j=0;j<3;j++){const t=D[i*8+j],h=D[i*8+3]*2.3;A[j]=Math.min(A[j],t-h);A[j+3]=Math.max(A[j+3],t+h);}
    const vao=gl.createVertexArray();gl.bindVertexArray(vao);gl.bindBuffer(gl.ARRAY_BUFFER,gl.createBuffer());gl.bufferData(gl.ARRAY_BUFFER,D,gl.STATIC_DRAW);for(let i=0;i<2;i++){gl.enableVertexAttribArray(3+i);gl.vertexAttribPointer(3+i,4,gl.FLOAT,false,32,i*16);gl.vertexAttribDivisor(3+i,1);}gl.bindVertexArray(null);return{vao,n,a:A,band:b.band};});
  for(const[x,z]of pathPts)for(let j=-1;j<2;j++)for(let i=-1;i<2;i++)pathCell[clamp(Math.floor((z+j*2.4+402)/4),0,200)*201+clamp(Math.floor((x+i*2.4+402)/4),0,200)]=1;
  // gull: two jointed wings, a body and a tail
  const g=[0,0,.55, .07,0,.12, -.07,0,.12, .06,0,-.35, -.06,0,-.35, 0,-.03,-.62, .12,0,-.60, -.12,0,-.60, .5,0,.24,.5,0,-.10,1.0,0,-.16,.86,0,-.26,-.5,0,.24,-.5,0,-.10,-1.0,0,-.16,-.86,0,-.26,.05,0,.22,.05,0,-.14,-.05,0,.22,-.05,0,-.14];
  M.bird=mesh({data:new Float32Array(g),idx:new Uint32Array([0,1,2,1,3,2,2,3,4,3,6,5,4,5,7,3,5,4,16,8,17,8,9,17,8,10,9,9,10,11,18,19,12,12,19,13,12,13,14,13,15,14])},[3],3);
  gl.bindVertexArray(M.bird.vao);M.birdI=gl.createBuffer();gl.bindBuffer(gl.ARRAY_BUFFER,M.birdI);for(let i=0;i<2;i++){gl.enableVertexAttribArray(3+i);gl.vertexAttribPointer(3+i,4,gl.FLOAT,false,32,i*16);gl.vertexAttribDivisor(3+i,1);}gl.bindVertexArray(null);
  const Rg=rng(8);for(let i=0;i<58;i++){const fl=i%3,s=[Rg(),Rg(),Rg()];birds.push({fl,o:[(s[0]-.5)*46,(s[1]-.5)*20,(s[2]-.5)*46],p:Rg()*TAU,k:.8+Rg()*.5,s:.85+Rg()*.4});}
}
const birdData=new Float32Array(58*8);
function flyBirds(t){
  const c=state.cam;birds.forEach((b,i)=>{
    // each flock wheels on its own ring ahead of the viewer; members drift inside it
    const w=.050+.013*b.fl,cx=[-175,150,-10][b.fl],cz=[-120,-90,-190][b.fl],R=[52,62,95][b.fl],pos=s=>{const a=s*w*(b.fl==1?-1:1)*1.6+b.fl*2.1+b.o[0]*.012;return[cx+Math.cos(a)*(R+b.o[0]*.5)+Math.sin(s*.37*b.k+b.p)*5,0,cz+Math.sin(a)*(R*.8+b.o[2]*.5)+Math.cos(s*.31*b.k+b.p)*5];};
    const p=pos(t),q=pos(t+.25),y=[92,96,150][b.fl]+b.o[1]+Math.sin(t*.45*b.k+b.p)*3.5,h=Math.atan2(-(q[0]-p[0]),(q[2]-p[2]));
    const gl_=sstep(.1,.7,Math.sin(t*.35*b.k+b.p*3)*.5+.5),fa=mix(.12,.85,gl_);
    birdData.set([p[0],y,p[2],b.s*1.5,h,t*(6.5+b.k*2)+b.p,fa,Math.sin(t*.4+b.p)*.35],i*8);});
}

/* ───────────────────────── camera ───────────────────────── */
const ease=t=>{const a=.32,r=x=>a*(x*x*x-x*x*x*x/2);return t<a?r(t/a)/(1-a):t>1-a?1-r((1-t)/a)/(1-a):(t-a/2)/(1-a);};   // gather way, hold it, lose it
function setView(i,now){
  const v=VIEWS[i],c=state.cam,was=state.air&&!state.go;if(v.fly&&state.air&&!now&&state.view===i)return;state.view=i;state.walk=false;state.zoomT=1;
  document.querySelectorAll('#views button').forEach((b,k)=>{b.setAttribute('aria-pressed',k===i);if(k===i&&$('views').scrollWidth>$('views').clientWidth)$('views').scrollTo({left:b.offsetLeft-($('views').clientWidth-b.offsetWidth)/2,behavior:now||calm?'auto':'smooth'});});
  if(!state.ownTime&&state.todT!==(v.tod||0)){state.todT=v.tod||0;$('tod').value=state.todT;pano.hurry=3;}   // each place has its hour, until the visitor picks one
  let to={x:v.x,z:v.z,yaw:v.yaw,pitch:v.pitch,y:H(v.x,v.z)+v.eye,roll:0};
  if(now){state.off.ty=state.off.tp=0;state.air=!!v.fly;state.fs=0;Object.assign(c,v.fly?airPose(0):to);state.go=null;state.lens=v.focus?1:0;state.focus=v.focus||1;return;}
  // look round from where the visitor was looking, not from where the place faces
  c.yaw+=state.off.y;c.pitch+=state.off.p;const oy=was?state.off.y:0,op=was?state.off.p:0;state.off.y=state.off.p=state.off.ty=state.off.tp=0;
  const T0=d=>clamp(1.4+d/52,2.4,12);if(v.fly){const s=airNear(c.x,c.z),a=airAt(s),T=T0(Math.hypot(a[0]-c.x,a[2]-c.z)+30);state.fs=s-PACE*T*.35;state.fv=1;state.side=0;to=airPose(state.fs+PACE*T);}
  const d=Math.hypot(to.x-c.x,to.z-c.z),lift=clamp(d*.06,0,24),from={roll:0,...c};
  state.go={from,to,t:0,T:T0(d),d,lift,in_:!!v.fly,out:was,oy,op,E:planHop(from,to,lift),a:from.yaw,m:turn(Math.atan2(to.x-from.x,from.z-to.z),from.yaw),b:null};state.air=state.air&&was||!!v.fly;state.idle=0;
}
function moveCam(dt){
  const c=state.cam,o=state.off,K=state.keys,f=(K.w||0)-(K.s||0),s=(K.d||0)-(K.a||0);
  if(state.air){const free=!state.go,q=1-Math.exp(-dt*1.6);state.fv+=((free&&f?f>0?2:.35:1)-state.fv)*q;state.side+=((free?s*9:0)-state.side)*q;state.fs+=dt*PACE*state.fv*(state.play||state.go?1:0);if(f||s)state.idle=0;}
  if(state.go){const g=state.go;g.t+=dt/g.T;const q=clamp(g.t,0,1),k=ease(q),e=q*q*(3-2*q),L=(f,h)=>{const p=airPose(state.fs,state.side);return{...p,yaw:p.yaw+f,pitch:p.pitch+h};},A=g.out?L(g.oy,g.op):g.from,B=g.in_?L(0,0):g.to,far=sstep(60,130,g.d);
    c.x=mix(A.x,B.x,k);c.z=mix(A.z,B.z,k);
    // long ways are flown looking ahead, short ones looking from the one view to the other
    g.a=turn(A.yaw,g.a);g.b=turn(B.yaw,g.b??g.m);const near=g.a+(turn(g.b,g.a)-g.a)*e,S1=sstep(0,.36,q),S2=sstep(.60,1,q);c.yaw=far>0?mix(mix(g.a,g.m,S1),g.b,S2):near;c.pitch=mix(mix(mix(A.pitch,-.16,S1*far),B.pitch,mix(e,S2,far)),B.pitch,S2);
    c.y=mix(A.y,B.y,k)+Math.sin(Math.PI*k)*g.lift+hopAt(g.E,k);c.roll=mix(A.roll||0,B.roll||0,e);
    if(g.t>=1){state.go=null;state.air=g.in_;c.yaw=turn(c.yaw,0);}}
  else if(state.air)Object.assign(c,airPose(state.fs,state.side));
  else{
    if(f||s){state.walk=true;state.tour=false;const y=c.yaw+o.y,l=Math.hypot(f,s),v=(K.shift?11:4.6)*dt/l;let nx=c.x+(Math.sin(y)*f+Math.cos(y)*s)*v,nz=c.z+(-Math.cos(y)*f+Math.sin(y)*s)*v;
      for(const r of rocks){if(r.h<.9)continue;const dx=nx-r.x,dz=nz-r.z,D=Math.hypot(dx,dz);if(!r.hero){const R=r.R+.45;if(D<R){nx=r.x+dx/D*R;nz=r.z+dz/D*R;}continue;}if(D>r.o.Rx+1)continue;
        const y=H(nx,nz)+1,q=gapTo(r,nx,y,nz),l=Math.hypot(q.n[0],q.n[2]);if(q.d<.45&&y<r.y+r.o.Rx){const k=(.45-q.d)/Math.max(l,.35)/(l||1);if(l>.2){nx+=q.n[0]*k;nz+=q.n[2]*k;}}}
      for(const t of TREES){const dx=nx-t.x,dz=nz-t.z,D=Math.hypot(dx,dz),R=.55*t.s+.35;if(D<R){nx=t.x+dx/D*R;nz=t.z+dz/D*R;}}
      // dry feet and firm ground: not into the tarn except along the jetty, not over the edge of the cliff
      const keep=(F,m)=>{const v=F(nx,nz);if(v<m){const gx=F(nx+.2,nz)-F(nx-.2,nz),gz=F(nx,nz+.2)-F(nx,nz-.2),l=Math.hypot(gx,gz)||1;nx+=gx/l*(m-v);nz+=gz/l*(m-v);}};
      if(!onJetty(nx,nz)){if(onJetty(c.x,c.z)&&tarnAt(nx,nz)<.25)[nx,nz]=holdOn(nx,nz);else keep(tarnAt,.25);}keep((x,z)=>-pastCliff(x,z),1.4);
      const D=Math.hypot(nx,nz),R=mix(340,376,sstep(120,240,nx))+85*sstep(.950,.985,(nz*.5895-nx*.8078)/(D||1));if(D>R){nx*=R/D;nz*=R/D;}c.x=nx;c.z=nz;}
    if(state.walk){const h=(onJetty(c.x,c.z)?TARN.y+.48:H(c.x,c.z))+1.9;c.y+=(h-c.y)*(1-Math.exp(-dt*9));}}
  if(!state.air&&!state.go)c.roll=0;
  o.y+=(o.ty-o.y)*(1-Math.exp(-dt*9));o.p+=(o.tp-o.p)*(1-Math.exp(-dt*9));state.zoom+=(state.zoomT-state.zoom)*(1-Math.exp(-dt*8));
  state.idle+=dt;if(state.tour&&!state.go&&state.idle>(state.air?75:22))setView((state.view+1)%VIEWS.length);
}

/* ───────────────────────── frame ───────────────────────── */
let planes=[];
function cull(x0,y0,z0,x1,y1,z1){for(const p of planes)if(p[0]*(p[0]>0?x1:x0)+p[1]*(p[1]>0?y1:y0)+p[2]*(p[2]>0?z1:z0)+p[3]<0)return true;return false;}
function tiles(p,L,verts,mode,dens,only,many){
  gl.useProgram(p.p);gl.bindVertexArray(null);const cx=state.cam.x,cy=state.cam.y,cz=state.cam.z;
  L.forEach((g,l)=>{const[S,r0,r1,w,h,rows,n]=g,R=r1*1.2,i0=Math.floor((cx-R)/S),i1=Math.floor((cx+R)/S),j0=Math.floor((cz-R)/S),j1=Math.floor((cz+R)/S),cnt=Math.round(n*dens);
    gl.uniform4f(p.u.uLod,S,r0,r1,w/Math.sqrt(Math.min(1,dens)));gl.uniform4f(p.u.uLod2,h,rows,0,0);
    for(let j=j0;j<=j1;j++)for(let i=i0;i<=i1;i++){const x=i*S,z=j*S;if(x>HALF||z>HALF||x+S<-HALF||z+S<-HALF||only&&!only(i,j))continue;
      const dx=Math.max(x-cx,0,cx-x-S),dz=Math.max(z-cz,0,cz-z-S);if(dx*dx+dz*dz>R*R)continue;
      const q=[H(x,z),H(x+S,z),H(x,z+S),H(x+S,z+S),H(x+S/2,z+S/2)],lo=Math.min(...q)-S*.12-1,hi=Math.max(...q)+S*.12+2,dy=Math.max(0,cy-hi),fy=Math.max(Math.abs(cy-lo),Math.abs(cy-hi));if(dx*dx+dy*dy+dz*dz>R*R)continue;
      const fx=Math.max(Math.abs(x-cx),Math.abs(x+S-cx)),fz=Math.max(Math.abs(z-cz),Math.abs(z+S-cz));if(r0>0&&fx*fx+fy*fy+fz*fz<r0*r0*.6)continue;
      if(cull(x-1,lo,z-1,x+S+1,hi,z+S+1))continue;
      gl.uniform4i(p.u.uTile,i,j,l,0);gl.drawArraysInstanced(mode,0,verts(rows),many&&!l?many(i,j):cnt);}});
}
function frustum(m){const r=i=>[m[i],m[4+i],m[8+i],m[12+i]],w=r(3),o=[];for(let i=0;i<3;i++){const a=r(i);if(i<2)o.push(a.map((v,k)=>w[k]+v),a.map((v,k)=>w[k]-v));}o.push(w);planes=o;ball=o.map(p=>{const l=1/Math.hypot(p[0],p[1],p[2]);return p.map(v=>v*l);});}
let ball=[],tick=0;const seen=(x,y,z,r)=>{for(const p of ball)if(p[0]*x+p[1]*y+p[2]*z+p[3]<-r)return false;return true;};

function render(){
  const s=state,c=s.cam,t=s.time;pal=palette(s.tod);
  const sway=calm||!s.play?0:1,yaw=c.yaw+s.off.y+Math.sin(t*.13)*.010*sway,pitch=clamp(c.pitch+s.off.p+Math.sin(t*.17+1)*.006*sway,-1.1,1.0);
  const f=[Math.sin(yaw)*Math.cos(pitch),Math.sin(pitch),-Math.cos(yaw)*Math.cos(pitch)],r0=[Math.cos(yaw),0,Math.sin(yaw)],u0=V.cross(r0,f),lean=(c.roll||0)*Math.cos(s.off.y),r=V.sub(V.mul(r0,Math.cos(lean)),V.mul(u0,Math.sin(lean))),u=V.cross(r,f);
  const p=[c.x+Math.sin(t*.21)*.10*sway,c.y+Math.sin(t*.33)*.05*sway,c.z];
  const asp=W/Hh,hf=1.30,vf=clamp(2*Math.atan(Math.tan(hf/2)/asp),.80,1.22)/s.zoom,near=.12,far=42000;
  const Pr=persp(vf,asp,near,far),VP=mul4(Pr,viewM(p,r,u,f)),IVP=inv4(VP);frustum(VP);
  // shadow cascades, snapped to their own texels so edges hold still
  const L=pal.dir,lr=V.norm(V.cross([0,1,0],L)),lu=V.cross(L,lr);
  const pix=vf/Hh,redo=[true,tick++%3===0||!shadow[1].done],cas=[];
  [[34,24],[210,150]].forEach(([S,ahead],i)=>{if(!redo[i])return;let q=V.add(p,V.mul(V.norm([f[0],0,f[2]]),ahead));q[1]=H(q[0],q[2]);const k=2*S/SM,a=Math.round(V.dot(q,lr)/k)*k,b=Math.round(V.dot(q,lu)/k)*k,d=V.dot(q,L);
    const o=V.add(V.add(V.mul(lr,a),V.mul(lu,b)),V.mul(L,d+400));shadow[i].m=mul4(orthoM(S,0,800),viewM(o,lr,lu,V.mul(L,-1)));shadow[i].done=1;
    cas[i]=(x,y,z,r)=>Math.abs(x*lr[0]+y*lr[1]+z*lr[2]-a)<S+r&&Math.abs(x*lu[0]+y*lu[1]+z*lu[2]-b)<S+r;});
  FB.set(shadow[0].m,32);FB.set(shadow[1].m,48);FB.set([...L,pal.night,...L,pal.disc,.86,-.51,s.wind,s.windT],76);FB.set([near,far,s.rot,pano.mix],92);
  [pal.sun,pal.shade,pal.fog,pal.top,pal.mid,pal.hor,...pal.c,pal.ink,pal.air].forEach((q,i)=>FB.set([...q,1],96+i*4));
  touch.forEach((q,i)=>FB.set(q,96+52+i*4));
  const tell=(VP,IVP,p,r,u,w,h,lay)=>{FB.set(VP,0);FB.set(IVP,16);FB.set([...p,t,...r,vf/h,...u,lay],64);FB.set([w,h,1/w,1/h],88);gl.bindBuffer(gl.UNIFORM_BUFFER,ubo);gl.bufferSubData(gl.UNIFORM_BUFFER,0,FB);};
  tell(VP,IVP,p,r,u,W,Hh,s.layer);
  for(const q of M.things)if(q.at){q.I.set(q.at(t));gl.bindBuffer(gl.ARRAY_BUFFER,q.g.ib);gl.bufferSubData(gl.ARRAY_BUFFER,0,q.I);}

  gl.disable(gl.BLEND);gl.enable(gl.DEPTH_TEST);gl.depthMask(true);gl.depthFunc(gl.LEQUAL);
  for(let i=0;i<2;i++){if(!redo[i])continue;gl.bindFramebuffer(gl.FRAMEBUFFER,shadow[i].f);gl.viewport(0,0,SM,SM);gl.clear(gl.DEPTH_BUFFER_BIT);
    for(const[k,ms]of[['rockS',M.rocks],['barkS',M.bark],['leafS',M.leaf]]){const q=P[k];gl.useProgram(q.p);gl.uniformMatrix4fv(q.u.uSP,false,shadow[i].m);if(q.u.uLR){gl.uniform3fv(q.u.uLR,lr);gl.uniform3fv(q.u.uLU,lu);}
      for(const b of ms){pick(b,cas[i],pix,1,i?.42:.10);drawBatch(q,b);}}
    gl.useProgram(P.craftS.p);gl.uniformMatrix4fv(P.craftS.u.uSP,false,shadow[i].m);for(const q of M.things)if(cas[i](q.I[12],q.I[13],q.I[14],q.R))draw(q.g);}

  bindT(UNIT.tSh0,shadow[0].t);bindT(UNIT.tSh1,shadow[1].t);bindT(UNIT.tPA,pano.t[pano.a]);bindT(UNIT.tPB,pano.t[pano.b]);
  const bl={o:[],c:[]};{let o=0;const L=[...gather(...p),LILIES];for(const l of L){bl.o.push(o);bl.c.push(l.length/8);o+=l.length;}gl.bindBuffer(gl.ARRAY_BUFFER,M.bloom.b);gl.bufferData(gl.ARRAY_BUFFER,new Float32Array(L.flat()),gl.DYNAMIC_DRAW);}
  const mates=flyGulls(t,p,s.air?s.fs:null);
  flyBirds(t);gl.bindBuffer(gl.ARRAY_BUFFER,M.birdI);gl.bufferData(gl.ARRAY_BUFFER,birdData,gl.DYNAMIC_DRAW);M.bird.c=birds.length;
  // everything there is to see. The mirror leaves out what only matters underfoot
  const paint=mir=>{
    gl.clearColor(0,0,0,0);gl.clear(gl.COLOR_BUFFER_BIT|gl.DEPTH_BUFFER_BIT);
    const go=(k,ms)=>{gl.useProgram(P[k].p);ms.forEach(draw);},herd=(k,ms)=>{const q=P[k];gl.useProgram(q.p);for(const b of ms){pick(b,seen,mir?pix*2:pix,0,mir?.3:0);drawBatch(q,b);}},soft=RT.ms&&!mir?v=>v?gl.enable(gl.SAMPLE_ALPHA_TO_COVERAGE):gl.disable(gl.SAMPLE_ALPHA_TO_COVERAGE):()=>{};
    herd('rock',M.rocks);herd('bark',M.bark);go('craft',M.things.filter(q=>seen(q.I[12],q.I[13],q.I[14],q.R)).map(q=>q.g));soft(1);herd('leaf',M.leaf);soft(0);
    soft(1);{const q=P.bloom;gl.useProgram(q.p);gl.bindVertexArray(M.bloom.vao);const lot=(k,n,o,c)=>{if(!c)return;gl.uniform1i(q.u.uKind,k);gl.bindBuffer(gl.ARRAY_BUFFER,M.bloom.b);for(let i=0;i<2;i++)gl.vertexAttribPointer(3+i,4,gl.FLOAT,false,32,o*4+i*16);gl.drawArraysInstanced(gl.TRIANGLES,0,n,c);};
      if(!mir)[936,468,360].forEach((n,k)=>lot(k,n,bl.o[k],bl.c[k]));if(pond)lot(3,1368,bl.o[3],LILIES.length/8);}soft(0);
    if(pond){gl.useProgram(P.reed.p);gl.bindVertexArray(null);gl.drawArraysInstanced(gl.TRIANGLE_STRIP,0,19,Math.round((mir?1500:3400)*Math.min(1,Q.dens*1.25)));}
    if(!mir){tiles(P.grass,GR,q=>q*2+1,gl.TRIANGLE_STRIP,Q.dens);tiles(P.slab,SL,()=>336,gl.TRIANGLES,1,(i,j)=>onPath(i*4,j*4,4));tiles(P.turf,TF,q=>q*2+1,gl.TRIANGLE_STRIP,Q.dens,(i,j)=>onPath(i*3,j*3,3));tiles(P.flower,FL,()=>6,gl.TRIANGLES,1,null,sowing);tiles(P.weed,WD,()=>72,gl.TRIANGLES,1);}
    gl.useProgram(P.hill.p);ranged(M.hill,M.hillB);
    const wood=(k,n)=>{const q=P[k];gl.useProgram(q.p);gl.uniform4fv(q.u['uBx[0]'],boxes);for(const b of M.far)if(b.band<n&&!cull(...b.a)){gl.bindVertexArray(b.vao);gl.drawArraysInstanced(gl.TRIANGLES,0,6,b.n);}};
    soft(1);wood('far',3);soft(0);
    gl.useProgram(P.plain.p);ranged(M.plain,M.plainB);
    if(!mir){gl.enable(gl.BLEND);gl.blendFunc(gl.ZERO,gl.SRC_COLOR);gl.depthMask(false);wood('farShade',1);gl.depthMask(true);gl.disable(gl.BLEND);}
    go('bird',[M.bird]);if(mates){soft(1);gl.useProgram(P.gull.p);gl.uniform4fv(P.gull.u['uG[0]'],GULLS);gl.bindVertexArray(null);gl.drawArraysInstanced(gl.TRIANGLES,0,2880,mates);soft(0);}
    if(pond&&!mir){gl.useProgram(P.tarn.p);gl.uniform1f(P.tarn.u.uMir,mirror?1:0);gl.bindVertexArray(null);gl.drawArrays(gl.TRIANGLES,0,6);}
    gl.bindVertexArray(null);gl.useProgram(P.sky.p);gl.drawArrays(gl.TRIANGLES,0,3);
    gl.enable(gl.BLEND);gl.blendFuncSeparate(gl.SRC_ALPHA,gl.ONE_MINUS_SRC_ALPHA,gl.ZERO,gl.ONE);gl.depthMask(false);gl.useProgram(P.mote.p);gl.drawArraysInstanced(gl.TRIANGLES,0,6,pal.night>.1?520:pal.dir[1]<.4?260:70);gl.depthMask(true);gl.disable(gl.BLEND);
  };
  // the tarn holds the world upside down: seen from as far below the water as we stand above it, with all that is under water cut away
  const pond=p[1]>TARN.y+.05&&seen(TARN.x,TARN.y,TARN.z,42),mirror=pond&&Math.hypot(p[0]-TARN.x,p[1]-TARN.y,p[2]-TARN.z)<230;
  bindT(UNIT.tRefl,null);
  if(mirror){const Y=TARN.y,m=[p[0],2*Y-p[1],p[2]],g=[f[0],-f[1],f[2]],h=[r[0],-r[1],r[2]],v=[-u[0],u[1],-u[2]],Vm=viewM(m,h,v,g),A=mul4(Pr,Vm),O=new Float32Array(Pr);
    const C=[h[1],v[1],-g[1],m[1]-Y+.03],q=[Math.sign(C[0])/Pr[0],Math.sign(C[1])/Pr[5],-1,(1+Pr[10])/Pr[14]],k=2/(C[0]*q[0]+C[1]*q[1]+C[2]*q[2]+C[3]*q[3]);O[2]=C[0]*k;O[6]=C[1]*k;O[10]=C[2]*k+1;O[14]=C[3]*k;
    tell(mul4(O,Vm),inv4(A),m,h,v,RT.m.w,RT.m.h,0);frustum(A);gl.bindFramebuffer(gl.FRAMEBUFFER,RT.m.f);gl.viewport(0,0,RT.m.w,RT.m.h);paint(1);
    tell(VP,IVP,p,r,u,W,Hh,s.layer);frustum(VP);bindT(UNIT.tRefl,RT.m.t);}
  gl.bindFramebuffer(gl.FRAMEBUFFER,(RT.ms||RT.g).f);gl.viewport(0,0,W,Hh);paint(0);gl.disable(gl.DEPTH_TEST);
  if(RT.ms)for(let i=0;i<2;i++){gl.bindFramebuffer(gl.READ_FRAMEBUFFER,RT.ms.src[i]);gl.bindFramebuffer(gl.DRAW_FRAMEBUFFER,RT.ms.dst[i]);gl.blitFramebuffer(0,0,W,Hh,0,0,W,Hh,gl.COLOR_BUFFER_BIT|(i?0:gl.DEPTH_BUFFER_BIT),gl.NEAREST);}
  // post: glow, ink, antialias
  bindT(UNIT.tCol,RT.g.c);bindT(UNIT.tNrm,RT.g.n);bindT(UNIT.tDep,RT.g.z);
  const full=(k,to,w,h)=>{gl.bindFramebuffer(gl.FRAMEBUFFER,to);gl.viewport(0,0,w,h);gl.useProgram(P[k].p);return P[k];},tri=()=>gl.drawArrays(gl.TRIANGLES,0,3);
  bindT(UNIT.tGlow,null);bindT(UNIT.tSrc,null);full('bright',RT.b0.f,RT.b0.w,RT.b0.h);tri();
  for(let i=0;i<2;i++){let q=full('blur',RT.b1.f,RT.b1.w,RT.b1.h);bindT(UNIT.tSrc,RT.b0.t);gl.uniform2f(q.u.uD,(1+i*1.6)/RT.b0.w,0);tri();q=full('blur',RT.b0.f,RT.b0.w,RT.b0.h);bindT(UNIT.tSrc,RT.b1.t);gl.uniform2f(q.u.uD,0,(1+i*1.6)/RT.b0.h);tri();}
  // where the sun stands on the page, if it is low and in front of us
  const sq=V.dot(L,f),sx=.5+.5*V.dot(L,r)/(sq*Math.tan(vf/2)*asp),sy=.5+.5*V.dot(L,u)/(sq*Math.tan(vf/2)),off=Math.max(0,Math.abs(sx-.5)-.5,Math.abs(sy-.5)-.5),ray=sq>.1?pal.disc*sstep(.60,.28,L[1])*sstep(.35,0,off):0,uS=[sx,sy,ray];
  bindT(UNIT.tRays,null);
  if(ray>.01){let q=full('rays',RT.y1.f,RT.b0.w,RT.b0.h);gl.uniform4f(q.u.uS,...uS,0);tri();bindT(UNIT.tSrc,RT.y1.t);full('rays',RT.y0.f,RT.b0.w,RT.b0.h);gl.uniform4f(q.u.uS,...uS,1);tri();bindT(UNIT.tRays,RT.y0.t);}
  bindT(UNIT.tSrc,null);bindT(UNIT.tGlow,RT.b0.t);{const q=full('ink',RT.s.f,W,Hh);gl.uniform4f(q.u.uS,...uS,0);}tri();
  bindT(UNIT.tSrc,RT.s.t);const lens=s.lens,Df=[s.focus,1.5,lens*Hh*.015,lens];
  if(lens>.01){bindT(UNIT.tSoft,null);const q=full('lens',RT.d.f,RT.m.w,RT.m.h);gl.uniform4f(q.u.uDf,...Df);tri();bindT(UNIT.tSoft,RT.d.t);}
  const aa=full('fxaa',null,W,Hh);gl.uniform1f(aa.u.uAA,RT.ms?0:1);gl.uniform4f(aa.u.uDf,Df[0],Df[1],Df[2],lens>.01?1:0);tri();
  frame.view={p,f,r,u,vf,asp};
}
function paintClouds(n){
  for(let k=0;k<n;k++){if(pano.i===0){pano.sim+=pano.step*(.35+state.wind);pano.L=pal.dir;}
    panoTile(pano.i,pano.c,pano.sim,pano.L);pano.i++;pano.mix=pano.i/pano.total;
    if(pano.i>=pano.total){const a=pano.a;pano.a=pano.b;pano.b=pano.c;pano.c=a;pano.i=0;pano.mix=0;if(pano.hurry)pano.hurry--;break;}}
}
let last=0,slow=0,fast=0,tl=2,ema=16;
function resize(force){
  const d=Math.min(devicePixelRatio||1,Q.dpr)*state.scale,w=Math.max(64,Math.round(cv.clientWidth*d)),h=Math.max(64,Math.round(cv.clientHeight*d));
  if(force||w!==W||h!==Hh){cv.width=w;cv.height=h;allocTargets(w,h);}
}
function stirGrass(dt){
  for(const q of touch)q[2]*=Math.exp(-dt*1.5);
  if(!ptr||!frame.view)return;const{p,f,r,u,vf,asp}=frame.view,th=Math.tan(vf/2),x=(ptr[0]/cv.clientWidth*2-1)*th*asp,y=(1-ptr[1]/cv.clientHeight*2)*th,d=V.norm(V.add(f,V.add(V.mul(r,x),V.mul(u,y))));
  let t=.5,hit=false;for(let i=0;i<70;i++){const q=V.add(p,V.mul(d,t)),g=q[1]-(tarnAt(q[0],q[2])<0?TARN.y-.02:H(q[0],q[2])+.25);if(g<.03){hit=true;break;}t+=Math.max(.04,g*.55);if(t>26)break;}
  if(!hit)return;const q=V.add(p,V.mul(d,t));if(Math.hypot(q[0]-lastT[0],q[2]-lastT[1])>.32){tI=(tI+1)%8;lastT=[q[0],q[2]];}touch[tI]=[q[0],q[2],1,0];
}
function step(dt){
  const s=state;if(s.play){s.time+=dt;s.windT+=dt*(1.5+15*s.wind);s.rot+=dt*.00035*(.4+s.wind*1.2);}
  s.tod+=(s.todT-s.tod)*(1-Math.exp(-dt*(s.go?.75:2.4)));if(Math.abs(s.tod-s.todT)<.0005)s.tod=s.todT;
  moveCam(dt);stirGrass(dt);
  // the lens opens only among the poppies, and only once we have arrived
  const v=VIEWS[s.view],on=v.focus&&!s.go&&Math.hypot(s.cam.x-v.x,s.cam.z-v.z)<2.5;s.lens+=((on?1:0)-s.lens)*(1-Math.exp(-dt*(on?1.6:5)));if(on)s.focus=v.focus;
}
function frame(now){
  requestAnimationFrame(frame);if(document.hidden){last=now;return;}
  const raw=now-last;last=now;const dt=Math.min(raw/1000,.1);ema=mix(ema,Math.min(raw,400),.06);
  step(dt);resize();
  if(state.play||pano.hurry)paintClouds(pano.hurry?Math.max(2,tl*3):tl);
  render();tickSound();
  // hold the frame rate: first paint fewer cloud tiles, then drop resolution, then blades
  if(state.time>2){if(ema>24){if(++slow>45){slow=0;fast=-600;if(tl>1)tl=1;else if(Q.dens>.55)Q.dens*=.75;else if(state.scale>.55)state.scale*=.85;else if(Q.dens>.25)Q.dens*=.7;}}else slow=Math.max(0,slow-2);
    if(ema<17.5){if(++fast>900&&state.scale<1){fast=-2400;state.scale=Math.min(1,state.scale/.85);}}else fast=Math.min(fast,0);}
}

/* ───────────────────────── wind you can hear ───────────────────────── */
let au=null;
function toggleSound(){
  if(!au){const C=new(window.AudioContext||window.webkitAudioContext)(),n=C.createBuffer(1,C.sampleRate*4,C.sampleRate),d=n.getChannelData(0);let b=0;for(let i=0;i<d.length;i++){b=(b+.03*(Math.random()*2-1))/1.03;d[i]=b*9;}
    const src=(type,f,q,g)=>{const s=C.createBufferSource();s.buffer=n;s.loop=true;s.playbackRate.value=.9+Math.random()*.2;const F=C.createBiquadFilter();F.type=type;F.frequency.value=f;F.Q.value=q;const G=C.createGain();G.gain.value=g;s.connect(F).connect(G).connect(M_);s.start();return{F,G};};
    const M_=C.createGain();M_.gain.value=0;M_.connect(C.destination);au={C,M:M_,on:false,lo:src('lowpass',320,.4,.5),hi:src('bandpass',2600,.6,.25)};}
  au.on=!au.on;au.C.resume();au.M.gain.setTargetAtTime(au.on?.55:0,au.C.currentTime,.4);$('sound').setAttribute('aria-pressed',au.on);
}
function tickSound(){if(!au||!au.on)return;const T=state.windT,g=sstep(.4,.7,fbm((state.cam.x-T*.86)/34,(state.cam.z+T*.51)/34,3,3)),n=au.C.currentTime,w=state.play?state.wind:0;
  au.lo.G.gain.setTargetAtTime(.12+w*(.35+.6*g),n,.3);au.hi.G.gain.setTargetAtTime(w*(.10+.9*g),n,.25);au.lo.F.frequency.setTargetAtTime(220+500*g*w,n,.3);}

/* ───────────────────────── input ───────────────────────── */
function wire(){
  $('views').innerHTML=VIEWS.map((v,i)=>`<button id="view${i}" aria-pressed="false">${v.name}</button>`).join('');
  VIEWS.forEach((v,i)=>$('view'+i).onclick=()=>{state.tour=false;setView(i);});
  if(touchy)$('hint').textContent='Drag to look, pinch to zoom. Touch the grass to part it, or the water to stir it.';
  const hint=()=>{$('hint').style.opacity=0;};setTimeout(hint,14000);
  const pts=new Map();let pinch=0;
  cv.addEventListener('pointerdown',e=>{cv.setPointerCapture(e.pointerId);pts.set(e.pointerId,[e.clientX,e.clientY]);cv.classList.add('drag');state.tour=false;hint();ptr=[e.clientX,e.clientY];});
  cv.addEventListener('pointermove',e=>{const o=pts.get(e.pointerId);ptr=[e.clientX,e.clientY];if(!o)return;const n=[e.clientX,e.clientY];
    if(pts.size===2){pts.set(e.pointerId,n);const[a,b]=[...pts.values()],d=Math.hypot(a[0]-b[0],a[1]-b[1]);if(pinch)state.zoomT=clamp(state.zoomT*d/pinch,.8,4);pinch=d;return;}
    const k=(frame.view?frame.view.vf:.9)/cv.clientHeight;state.off.ty-=(n[0]-o[0])*k;state.off.tp=clamp(state.off.tp+(n[1]-o[1])*k,-1,.8);pts.set(e.pointerId,n);});
  const up=e=>{pts.delete(e.pointerId);pinch=0;if(!pts.size)cv.classList.remove('drag');if(e.pointerType!=='mouse')ptr=null;};
  cv.addEventListener('pointerup',up);cv.addEventListener('pointercancel',up);cv.addEventListener('pointerleave',()=>ptr=null);
  cv.addEventListener('wheel',e=>{e.preventDefault();state.zoomT=clamp(state.zoomT*Math.exp(-e.deltaY*.0012),.8,4);},{passive:false});
  const map={KeyW:'w',KeyS:'s',KeyA:'a',KeyD:'d',ArrowUp:'w',ArrowDown:'s',ArrowLeft:'a',ArrowRight:'d',ShiftLeft:'shift',ShiftRight:'shift'};
  const field=e=>/INPUT|SELECT/.test(e.target.tagName);
  addEventListener('keydown',e=>{if(e.ctrlKey||e.metaKey||e.altKey)return;if(e.code==='KeyH'&&e.target.tagName!=='SELECT'){document.body.classList.toggle('bare');return;}if(field(e))return;
    if(map[e.code]){state.keys[map[e.code]]=1;if(e.code.startsWith('Arrow'))e.preventDefault();}else if(/^Digit[1-9]$/.test(e.code)&&VIEWS[+e.code[5]-1]){state.tour=false;setView(+e.code[5]-1);}else if(e.code==='Space'&&e.target.tagName!=='BUTTON'){e.preventDefault();$('play').click();}});
  addEventListener('keyup',e=>{if(map[e.code])state.keys[map[e.code]]=0;});addEventListener('blur',()=>state.keys={});
  const lab=()=>{$('play').textContent=state.play?'Pause':'Play';};lab();
  $('play').onclick=()=>{state.play=!state.play;lab();};$('sound').onclick=toggleSound;$('hide').onclick=()=>{document.body.classList.add('bare');cv.focus();};
  cv.addEventListener('dblclick',()=>document.body.classList.remove('bare'));
  cv.addEventListener('pointerdown',e=>{if(e.pointerType!=='mouse')document.body.classList.remove('bare');});
  $('toggle').onclick=()=>{const p=$('panel');p.hidden=!p.hidden;$('toggle').setAttribute('aria-expanded',!p.hidden);};if(innerWidth<=700||innerHeight<=480){$('panel').hidden=true;$('toggle').setAttribute('aria-expanded',false);}
  $('tod').oninput=e=>{state.ownTime=true;state.todT=+e.target.value;pano.hurry=3;};$('wind').oninput=e=>{state.wind=+e.target.value;};$('layer').onchange=e=>{state.layer=+e.target.value;};
  cv.addEventListener('webglcontextlost',e=>{e.preventDefault();$('load').classList.remove('done');say('The graphics driver stopped. Reload the page to start again.',0);});
}

/* ───────────────────────── start ───────────────────────── */
async function start(){
  if(!gl){say('This page needs WebGL 2, which this browser or device does not offer.',0);return;}
  say('Raising the hill',.03);await yieldUI();bakeHeights();tex(UNIT.tHeight,gl.TEXTURE_2D,{w:HN+1,h:HN+1,int:gl.R32F,fmt:gl.RED,type:gl.FLOAT,data:heights,filter:gl.NEAREST});
  say('Setting the stones',.08);await yieldUI();placeRocks();maskTex();shoreTex();noiseTex();await yieldUI();noise3();makeClouds();
  say('Mixing the shaders',.16);await yieldUI();
  gl.bindBuffer(gl.UNIFORM_BUFFER,ubo);gl.bufferData(gl.UNIFORM_BUFFER,FB.byteLength,gl.DYNAMIC_DRAW);gl.bindBufferBase(gl.UNIFORM_BUFFER,0,ubo);
  const par=gl.getExtension('KHR_parallel_shader_compile');
  for(const k in S)P[k]=program(k,S[k]);for(const k of['rock','bark','leaf','craft'])P[k+'S']=program(k,S[k],true);await yieldUI();
  const ks=Object.keys(P);for(let i=0;i<ks.length;i++){while(par&&!gl.isContextLost()&&!gl.getProgramParameter(P[ks[i]].p,par.COMPLETION_STATUS_KHR))await new Promise(r=>setTimeout(r,16));finishProgram(P[ks[i]]);if(i%3==0){say('Mixing the shaders',.16+.14*i/ks.length);await yieldUI();}}
  say('Planting the oak',.32);await yieldUI();leafTex();stoneNoise();shootTrees();buildScene();shadowTargets();panoInit();wire();setView(OPT.view||0,true);
  if(OPT.tod!=null){state.todT=OPT.tod;$('tod').value=OPT.tod;}state.tod=state.todT;pano.hurry=0;pal=palette(state.tod);
  // the first panorama is painted twice, a moment apart, so there is movement from the first frame
  for(let pass=0;pass<(OPT.fast?1:2);pass++){pano.sim=pass*pano.step;for(let k=0;k<pano.total;k++){panoTile(k,pass?pano.b:pano.a,pano.sim,pal.dir);if(k%6===5){gl.finish();say('Painting the clouds',.36+.64*(pass+k/pano.total)/2);await yieldUI();}}}
  if(OPT.fast)pano.b=pano.a;
  resize(true);
  if(OPT.manual){window.__w={P,state,air,airPose,airAt,GULLS,flyGulls,CLOUDS,setViewNow:i=>setView(i,true),step,render,setView,pano,paintClouds,resize,gl,H,VIEWS,Q,cam:()=>frame.view};$('load').remove();window.__ready=true;return;}
  last=performance.now();requestAnimationFrame(t=>{last=t;frame(t);$('load').classList.add('done');setTimeout(()=>$('load').remove(),1600);});
}
start().catch(e=>{console.error(e);say('The scene could not start: '+e.message.slice(0,160),0);});
