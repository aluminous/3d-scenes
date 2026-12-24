/* ───────────────────────── geometry ───────────────────────── */
const icoCache={};
function ico(sub){
  if(icoCache[sub])return icoCache[sub];
  const t=(1+Math.sqrt(5))/2,v=[[-1,t,0],[1,t,0],[-1,-t,0],[1,-t,0],[0,-1,t],[0,1,t],[0,-1,-t],[0,1,-t],[t,0,-1],[t,0,1],[-t,0,-1],[-t,0,1]].flatMap(V.norm);
  let f=[0,11,5,0,5,1,0,1,7,0,7,10,0,10,11,1,5,9,5,11,4,11,10,2,10,7,6,7,1,8,3,9,4,3,4,2,3,2,6,3,6,8,3,8,9,4,9,5,2,4,11,6,2,10,8,6,7,9,8,1];
  for(let s=0;s<sub;s++){const m=new Map(),g=[],mid=(a,b)=>{const k=a<b?a*1048576+b:b*1048576+a;let r=m.get(k);if(r===undefined){r=v.length/3;const x=v[a*3]+v[b*3],y=v[a*3+1]+v[b*3+1],z=v[a*3+2]+v[b*3+2],l=1/Math.hypot(x,y,z);v.push(x*l,y*l,z*l);m.set(k,r);}return r;};
    for(let i=0;i<f.length;i+=3){const a=f[i],b=f[i+1],c=f[i+2],x=mid(a,b),y=mid(b,c),z=mid(c,a);g.push(a,x,z,b,y,x,c,z,y,x,y,z);}f=g;}
  return icoCache[sub]={v:new Float32Array(v),f:new Uint32Array(f)};
}
// interleave positions with area-weighted normals; extra = further floats per vertex
function finish(p,f,extra,ne=0){
  const n=p.length/3,N=new Float32Array(n*3),o=new Float32Array(n*(6+ne));
  for(let i=0;i<f.length;i+=3){const a=f[i]*3,b=f[i+1]*3,c=f[i+2]*3,ux=p[b]-p[a],uy=p[b+1]-p[a+1],uz=p[b+2]-p[a+2],vx=p[c]-p[a],vy=p[c+1]-p[a+1],vz=p[c+2]-p[a+2],x=uy*vz-uz*vy,y=uz*vx-ux*vz,z=ux*vy-uy*vx;
    for(const k of[a,b,c]){N[k]+=x;N[k+1]+=y;N[k+2]+=z;}}
  for(let i=0;i<n;i++){const l=1/(Math.hypot(N[i*3],N[i*3+1],N[i*3+2])||1),k=i*(6+ne);for(let j=0;j<3;j++){o[k+j]=p[i*3+j];o[k+3+j]=N[i*3+j]*l;}for(let j=0;j<ne;j++)o[k+6+j]=extra[i*ne+j];}
  return{data:o,idx:f instanceof Uint32Array?f:new Uint32Array(f)};
}
/* The recipe of a rock: the planes that cut it, the way its grain runs, the blocks it has cracked into. S.bake does the carving */
const FIB=n=>Array.from({length:n},(_,i)=>{const y=1-2*(i+.5)/n,a=i*2.39996,r=Math.sqrt(1-y*y);return[Math.cos(a)*r,y,Math.sin(a)*r];});
// how far out a stone's faces lie along d. pl: normals and distances from its middle, in metres
const reach=(pl,d)=>{let s=0;for(const p of pl){const c=(d[0]*p[0]+d[1]*p[1]+d[2]*p[2])/p[3];if(c>0)s+=c**32;}return s**(-1/32);};
// o: pl, l and t (the grain's long and thin axes), S (a flake: long, thin, wide), seed, relief, tilt, crack, step
function recipe(o){
  const R=rng(o.seed*977+5),pl=o.pl.slice(0,NP).map(p=>{const l=1/V.len(p);return[p[0]*l,p[1]*l,p[2]*l,p[3]];}),dirs=FIB(60),rs=dirs.map(d=>reach(pl,d)),Rm=rs.reduce((a,b)=>a+b)/60;
  const l=V.norm(o.l),t=V.norm(V.sub(o.t,V.mul(l,V.dot(l,o.t)))),w=V.cross(l,t);
  const P=new Float32Array(NP*4),B=new Float32Array(NB*4);pl.forEach((p,i)=>P.set([p[0]/p[3]*Rm,p[1]/p[3]*Rm,p[2]/p[3]*Rm,0],i*4));
  const tw=R()*TAU;FIB(NB).forEach((d,i)=>{const c=Math.cos(tw),s=Math.sin(tw),e=V.norm([d[0]*c-d[2]*s+(R()-.5)*.7,d[1]+(R()-.5)*.7,d[0]*s+d[2]*c+(R()-.5)*.7]),r=reach(pl,e)*(.65+R()*.3);B.set([e[0]*r,e[1]*r,e[2]*r,(R()-.5)*(o.step??.16)*Rm],i*4);});
  return{...o,pl,Rm,Rx:Math.max(...rs)*1.12,U:{pl:P,bk:B,rk:[...o.S,o.seed],rm:[Rm,(o.relief??.62)*o.S[1],o.tilt??.72,(o.crack??.05)*Rm],bd:[l[0],t[0],w[0],l[1],t[1],w[1],l[2],t[2],w[2]]}};
}
// a loose stone: blunt, a little longer than wide, its grain at a slant
function boulder(seed){
  const R=rng(seed*131+7),e=[1,.50+R()*.22,.70+R()*.22],pl=FIB(13).map(d=>{const n=V.norm([d[0]+(R()-.5)*.7,d[1]+(R()-.5)*.5,d[2]+(R()-.5)*.7]);return[...n,Math.hypot(n[0]*e[0],n[1]*e[1],n[2]*e[2])*(.76+R()*.24)];}),a=(R()-.5)*1.1;
  return recipe({pl,l:[Math.cos(a),Math.sin(a),(R()-.5)*.5],t:[-Math.sin(a),Math.cos(a),(R()-.5)*.8],S:[.85,.26,.46],seed,step:.16,crack:.04,relief:.7});
}
// clusters of leaves: corners share a centre, and take their normal from the clump they sit in
function sprays(clumps,seed,per,size){
  const R=rng(seed),d=[],ix=[],mid=clumps.reduce((a,c)=>V.add(a,V.mul(c,1/clumps.length)),[0,0,0]);
  for(const c of clumps){const n=Math.round(per*c[3]*c[3]),m=c[5]||mid;for(let i=0;i<n;i++){
    const y=1-2*R(),a=R()*TAU,r=Math.sqrt(1-y*y),u=[Math.cos(a)*r,y,Math.sin(a)*r],k=.62+.40*Math.sqrt(R()),fl=c[4]||.62;
    const p=[c[0]+u[0]*c[3]*k,c[1]+u[1]*c[3]*k*fl,c[2]+u[2]*c[3]*k],o=V.norm(V.sub(p,m)),nn=V.norm([u[0]*.85+o[0]*.28,u[1]*1.05+o[1]*.28+.04,u[2]*.85+o[2]*.28]);
    const s=size*(.7+.6*R()),sd=R(),b=d.length/10;for(const[x,z]of[[-1,-1],[1,-1],[1,1],[-1,1]])d.push(...p,...nn,x,z,s,sd);ix.push(b,b+1,b+2,b,b+2,b+3);}}
  return{data:new Float32Array(d),idx:new Uint32Array(ix)};
}
function limbs(){ // tubes along bent paths
  const v=[],f=[],t=[];return{v,f,t,tube(pts,rad,K=8){const b=v.length/3;let len=0;pts.forEach((p,i)=>{if(i)len+=V.len(V.sub(p,pts[i-1]));const d=V.norm(V.sub(pts[Math.min(i+1,pts.length-1)],pts[Math.max(i-1,0)])),a=V.norm(V.cross(d,Math.abs(d[0])<.8?[1,0,0]:[0,0,1])),c=V.cross(d,a);
      for(let k=0;k<=K;k++){const w=k/K*TAU,r=rad[i]*(1+.16*Math.sin(w*3+i*.9)*(k%K?1:1));v.push(...V.add(p,V.add(V.mul(a,Math.cos(w)*r),V.mul(c,Math.sin(w)*r))));t.push(k/K,len);}});
    for(let i=0;i<pts.length-1;i++)for(let k=0;k<K;k++){const a=b+i*(K+1)+k,c=a+1,e=a+K+1,g=c+K+1;f.push(a,c,e,c,g,e);}},
    mesh(ne=2){return finish(new Float32Array(v),new Uint32Array(f),t,ne);}};
}
// an oak: the trunk twists up out of the ground, boughs reach for every clump, and the crown is clumps with sky between them
function oak(seed,{h=8,w=3.6,fork=2.5,n=19,lean=.5,low=-.42,per=64,size=.31,arm=0,puff=1}={}){
  const R=rng(seed),L=limbs(),C=[],T=[],tr=[],K=8,at=(a,b,t,j=0)=>a.map((q,i)=>mix(q,b[i],t)+(R()-.5)*j);let x=0,z=0;
  for(let i=0;i<=K;i++){const t=i/K;T.push([x,-1+(fork+1)*t,z]);tr.push(mix(.52,.29,t**.6)*(1+.10*Math.sin(i*2.1+seed)));x+=Math.sin(i*1.25+seed)*.26+lean*.13;z+=Math.cos(i*1.05+seed*2)*.12;}
  L.tube(T,tr,11);
  for(let i=0;i<6;i++){const a=i/6*TAU+R(),r=.8+R()*.7;L.tube([[0,.45,0],[Math.cos(a)*r*.42,-.02,Math.sin(a)*r*.42],[Math.cos(a)*r*.8,-.30,Math.sin(a)*r*.8],[Math.cos(a)*r*1.2,-.85,Math.sin(a)*r*1.2]],[.34,.22,.14,.06],7);}
  const F=T[K],m=[F[0]+lean*.7,mix(fork,h,.50),F[2]],B=[];
  for(let i=0;i<6;i++){const a=i/5*TAU+R()*.6,up=i==5,e=up?[m[0],h*.80,m[2]]:[m[0]+Math.cos(a)*w*.55,mix(fork,h,.30+R()*.26),m[2]+Math.sin(a)*w*.48],q=at(F,e,.5,.5);q[1]-=up?0:.25;
    const p=[F,at(F,q,.55,.22),q,at(q,e,.55,.22),e];L.tube(p,[.27,.21,.16,.11,.07],8);B.push(p);}
  let hang=null;if(arm){const b=T[K-1],q=[[b[0],b[1],b[2]],[b[0]-arm*.22,b[1]+.42,b[2]+.10],[b[0]-arm*.48,b[1]+.60,b[2]-.04],[b[0]-arm*.76,b[1]+.70,b[2]+.06],[b[0]-arm,b[1]+1.05,b[2]-.05]];
    L.tube(q,[.27,.20,.155,.11,.05],9);hang=[.05,.62].map(t=>at(q[2],q[3],t));
    for(const[u,y,z,r]of[[1.02,1.35,.1,.72],[.86,1.55,-.5,.85],[.80,1.45,.55,.78],[.62,1.9,.1,.95],[1.10,1.0,-.35,.55],[1.08,.9,.45,.50]]){const c=[b[0]-arm*u,b[1]+y,b[2]+z];C.push([...c,r,.8,[c[0]+.4,c[1]-1.2,c[2]]]);L.tube([q[u>.9?4:3],at(q[u>.9?4:3],c,.5,.25),c],[.05,.035,.015],5);}}
  FIB(n).forEach(d=>{if(d[1]<low)return;const k=.72+R()*.22,r=w*(.255+R()*.115)*(d[1]>.6?.95:1)*puff,c=[m[0]+d[0]*w*k,m[1]+d[1]*(h-m[1])*.80*k+.1,m[2]+d[2]*w*k*.9];C.push([...c,r,.82,[m[0],m[1]-.8,m[2]]]);
    let b=null,D=1e9;for(const p of B)for(let i=2;i<5;i++){const l=V.len(V.sub(p[i],c));if(l<D){D=l;b=p[i];}}const q=at(b,c,.5,.35);L.tube([b,q,[c[0],c[1]+r*.2,c[2]]],[.075,.05,.02],5);});
  C.push([m[0],m[1]+.3,m[2],w*.40*puff,.8,[m[0],m[1]-1.5,m[2]]]);
  return{wood:L.mesh(),leaf:sprays(C,seed+3,per,size),clumps:C,hang};
}
/* sixteen sprites for the far country, in tree heights: single trees, shrubs, hedge runs, copses, treelines */
const SPR=[];
function spriteModels(){
  const out=[],R=rng(404);
  const tree=(L,C,x,z,h,w,seed)=>{const Q=rng(seed),n=9+(Q()*4|0),th=h*(.20+.08*Q()),mid=[x,h*.62,z];
    for(let i=0;i<n;i++){const y=(i+.5)/n,a=i*2.39996+Q()*1.2,rr=w*.5*Math.sin(Math.PI*Math.pow(y*.86+.10,.8))*(.62+.35*Q()),cy=th+(h-th)*(y*.84+.05);
      const c=[x+Math.cos(a)*rr*.72,cy,z+Math.sin(a)*rr*.72,w*(.155+.075*Q())*(1.1-.25*y),.80,mid];C.push(c);if(i%2)L.tube([[x,th*.7,z],[mix(x,c[0],.5),mix(th,cy,.55),mix(z,c[2],.5)],[c[0],cy,c[2]]],[.022*h,.014*h,.005*h],5);}
    C.push([x,h*.60,z,w*.27,.95,mid],[x+w*.06,h*.80,z,w*.19,.8,mid]);L.tube([[x,-.03,z],[x+.01,th*.5,z],[x,th*1.2,z]],[.040*h,.028*h,.022*h],6);};
  const shrub=(C,x,z,h,w,seed)=>{const Q=rng(seed),n=5+(Q()*3|0),m=[x,h*.25,z];for(let i=0;i<n;i++){const u=(i+.5)/n*2-1;C.push([x+u*w*.38,h*(.30+.36*(1-u*u)*(.6+.6*Q())),z+(Q()-.5)*w*.25,h*(.26+.14*Q()),.85,m]);}};
  const add=(W,Hh,fn,per,size)=>{const L=limbs(),C=[];fn(L,C);out.push({W,H:Hh,wood:L.v.length?L.mesh(0):null,leaf:sprays(C,out.length+90,per,size)});};
  add(1.25,1.06,(L,C)=>tree(L,C,0,0,1,1.10,1),620,.088);add(.95,1.06,(L,C)=>tree(L,C,0,0,1,.76,2),760,.080);
  add(1.35,1.06,(L,C)=>{tree(L,C,-.24,0,.92,.74,3);tree(L,C,.27,.05,1,.72,4);},700,.082);add(1.20,1.06,(L,C)=>tree(L,C,.02,0,1,1.02,9),560,.092);
  add(1.55,1.06,(L,C)=>shrub(C,0,0,1,1.35,5),340,.125);add(1.9,1.06,(L,C)=>{shrub(C,-.35,0,.85,1.05,6);shrub(C,.42,.1,1,.95,7);},330,.125);
  add(3.2,1.06,(L,C)=>{for(let i=0;i<6;i++)shrub(C,-1.3+i*.52,R()*.2,.62+R()*.36,.85,20+i);},300,.13);add(3.2,1.06,(L,C)=>{for(let i=0;i<5;i++)shrub(C,-1.25+i*.62,R()*.2,.42+R()*.32,.9,30+i);tree(L,C,.35,.1,1,.72,41);},320,.12);
  for(let k=0;k<4;k++)add(2.5,1.06,(L,C)=>{const n=5+k%2;for(let i=0;i<n;i++)tree(L,C,(i/(n-1)-.5)*1.75+R()*.12,(R()-.5)*.8,.66+R()*.34,.62+R()*.2,50+k*9+i);for(let i=0;i<3;i++)shrub(C,-.8+i*.8,.5,.30+R()*.1,.6,90+k*5+i);},460,.10);
  for(let k=0;k<4;k++)add(4.4,1.06,(L,C)=>{const n=10;for(let i=0;i<n;i++)tree(L,C,(i/(n-1)-.5)*3.7+R()*.2,(R()-.5)*.9,.58+R()*.42,.58+R()*.26,130+k*17+i);for(let i=0;i<6;i++)shrub(C,-1.8+i*.72,.55,.26+R()*.12,.66,200+k*9+i);},300,.115);
  return out;
}
/* every tree, hedge and copse out to ten kilometres. Returned in sectors, so whole blocks can be skipped */
function plantCountry(){
  const R=rng(31),blocks=new Map();
  const put=(x,z,y,h,sp,band,gx=0,gz=0)=>{const k=(Math.floor((Math.atan2(z,x)/TAU+.5)*20)%20)+band*20;let b=blocks.get(k);if(!b)blocks.set(k,b={d:[],band});b.d.push(x,y,z,h,sp+(R()<.5?16:0),Math.floor(R()*8)+R()*.98,gx,gz);};
  const scan=(r0,r1,step,band,fn)=>{const n=Math.ceil(r1/step);for(let j=-n;j<=n;j++)for(let i=-n;i<=n;i++){const x=(i+R()-.5)*step,z=(j+R()-.5)*step,r=Math.hypot(x,z);if(r<r0||r>r1)continue;fieldAt(x,z);fn(x,z,r,woodAt(x,z));}};
  const ground=(x,z)=>{const y=landRaw(x,z);return y<SEA+3.5||pastCliff(x,z)>-11||x>520&&z<-1700||x>300&&z<-190&&z>-560&&x<680?null:y;};   // the skerries and the crest beyond Sea slope stay bare
  const slope=(x,z,y)=>[landRaw(x+5,z)-y,landRaw(x,z+5)-y].map(v=>clamp(v/5,-.6,.6));
  // near: single trees in the woods, hedges along the fields, thorn on the open slopes
  scan(428,1650,14,0,(x,z,r,w)=>{
    if(riverAt(x,z)<15)return;const e=PL.e;h3(Math.min(PL.x,PL.nx),Math.min(PL.z,PL.nz),3,9);const bank=q0>=.12,row=vn(x/95,z/95,65),old=vn(x/210,z/210,66);
    const tree=w>.5&&R()<.90,hedge=!tree&&bank&&e<7&&r>520&&row>.34,lone=!tree&&!hedge&&R()<(r<760?.034*sstep(.50,.66,vn(x/130,z/130,64)):.0040);
    if(!tree&&!hedge&&!lone)return;const y=ground(x,z);if(y===null)return;const g=slope(x,z,y),big=mix(1,1.45,old);
    if(tree)put(x,z,y-.3,(10+R()*7)*big,R()*4|0,0,...g);else if(hedge)row>.60&&R()<.8?put(x,z,y-.2,(8+R()*6)*big,R()*4|0,0,...g):put(x,z,y-.3,2.4+R()*2.2,R()<.55?6+(R()*2|0):4+(R()*2|0),0,...g);else R()<.5?put(x,z,y-.2,2+R()*2.4,4+(R()*2|0),0,...g):put(x,z,y-.2,(6+R()*7)*big,R()*4|0,0,...g);});
  // middle distance: copses
  scan(1650,3600,31,1,(x,z,r,w)=>{if(R()<sstep(2300,3600,r)*.85)return;const e=PL.e;h3(Math.min(PL.x,PL.nx),Math.min(PL.z,PL.nz),3,9);const tree=w>.5,hedge=!tree&&q0>=.12&&e<14&&vn(x/160,z/160,65)>.50;if(!tree&&!hedge||riverAt(x,z)<20)return;const y=ground(x,z);if(y===null)return;
    tree?put(x,z,y-.5,13+R()*7,8+(R()*4|0),1):put(x,z,y-.4,R()<.3?11+R()*4:4+R()*3,R()<.3?8+(R()*4|0):6+(R()*2|0),1);});
  return[...blocks.values()];
}
