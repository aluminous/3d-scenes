/* ───────────────────────── the other places: cliff, stones, tarn, swing, poppies ───────────────────────── */
// a block of rock in its own frame (x along, y up, z out), before it is turned: half sizes, and how much of each corner is gone
function hewn(R,a,b,c,{taper=.12,cut=.80,top=.35,bow=.25}={}){
  const pl=[],P=(x,y,z,k=1)=>{const l=Math.hypot(x,y,z);x/=l;y/=l;z/=l;pl.push([x,y,z,(Math.abs(x)*a+Math.abs(y)*b+Math.abs(z)*c)*k]);},r=k=>(R()-.5)*k;
  for(const[x,z]of[[1,0],[-1,0],[0,1],[0,-1]])P(x+r(bow),taper+r(taper),z+r(bow));
  for(const[x,z]of[[1,1],[-1,1],[1,-1],[-1,-1]])P(x/a+r(.3/a),taper*.6/a+r(.1/a),z/c+r(.3/c),cut+r(.14));
  P(r(top),1,r(top));P(top+r(.2),1,r(top),.93+r(.08));P(-top+r(.2),1,.2+r(top),.90+r(.10));
  for(const[x,z]of[[1,.2],[-1,.3],[.1,1],[.6,.8],[-.6,.8]])P(x+r(.4),.9+r(.5),z+r(.4),cut+.02+r(.10));
  P(.1,-1,.1);return pl;
}
// set it in the world: yaw turns its face, l and t are the run and the normal of its grain in the same frame
function setBlock(x,y,z,yaw,pl,{l=[1,-.3,0],t=[.3,1,.25],...o}){
  const c=Math.cos(yaw),s=Math.sin(yaw),T=v=>[v[0]*c+v[2]*s,v[1],-v[0]*s+v[2]*c,...v.slice(3)],e=recipe({pl:pl.map(T),l:T(l),t:T(t),...o});
  // carved as finely as it will be seen from its own place
  if(o.from)o.sub=clamp(Math.round(Math.log2(e.Rm*264/Math.max(6,Math.hypot(x-o.from.x,z-o.from.z)-e.Rm*.6))),4,6);
  const r={hero:1,x,y,z,o:e,R:e.Rm,h:y+e.Rm-H(x,z),pal:o.pal??.4,moss:o.moss??.4,b:o.b||1,sub:o.sub,far:o.far,wade:o.wade};rocks.push(r);return r;
}
function placeMore(){
  const R=rng(303),r=k=>(R()-.5)*k,CL=VIEWS[3];
  // chance put a few things where there is now water, air or a path
  const off=pathPts.slice(loopN).filter((_,i)=>i%5==0),clear=(b,s)=>tarnAt(b.x,b.z)<3+s||pastCliff(b.x,b.z)>-5-s||off.some(p=>Math.hypot(b.x-p[0],b.z-p[1])<1.7+s*1.2)||Math.hypot(b.x-45,b.z-10)<19||VIEWS.slice(3).some(v=>!v.fly&&Math.hypot(b.x-v.x,b.z-v.z)<9+s*2);
  const sieve=(L,f)=>{const k=L.filter(f);L.length=0;for(const b of k)L.push(b);};
  sieve(rocks,b=>b.hero||!clear(b,b.R));sieve(BUSHES,b=>b.y!=null||!clear(b,b.s));
  // the cliff: buttresses shoulder to shoulder along the edge, blocks fallen at their feet. Beds of slate, some thin, some massive, all dipping the same way
  let z=82,n=0;const face=Z=>{const x=cliffEdge(Z),k=(cliffEdge(Z+3)-cliffEdge(Z-3))/6,q=Math.sqrt(1+k*k);return{x,z:Z,nx:1/q,nz:-k/q,q};};
  while(z>-470){
    const near=z>-150,w=(near?6.5:10)+R()*R()*(near?7:9),e=face(z),up=H(e.x-e.nx*7,e.z-e.nz*7),top=up+(R()<.25?1.5+R()*2.5:-.5-R()*4),b=(top-SEA+7)/2,c=6+R()*5,out=c-7+r(5),yaw=Math.atan2(e.nx,e.nz)+r(.5),T=[1.05,1.5,2.3,1.35,2.9][n*3%5]*(.9+R()*.25);
    setBlock(e.x+e.nx*out,top-b,e.z+e.nz*out,yaw,hewn(R,w,b,c,{taper:.10+R()*.05,cut:.78,top:.26,bow:.34}),{l:[1,-.32+r(.10),.05],t:[.32,1,.30+r(.3)],S:[5.2+T*2.4,T,3.4+T*.9],pal:.26+r(.34),moss:.36+r(.3),step:.12+R()*.06,crack:.03,relief:.72,tilt:.62,seed:900+n,from:CL,far:1});
    // a lower shoulder in front of some, with a ledge on it
    if(R()<.55){const h=9+R()*24,a=w*(.5+R()*.4),o=out+c*.75+R()*2,k=r(w);setBlock(e.x+e.nx*o+e.nz*k,SEA+h/2-3,e.z+e.nz*o-e.nx*k,yaw+r(.5),hewn(R,a,h/2+3,4+R()*3,{taper:.14,cut:.76,top:.3}),{l:[1,-.32+r(.12),.05],t:[.32,1,.3],S:[4+T*2,T*.85,3+T*.7],pal:.28+r(.3),moss:.4,step:.14,seed:930+n,from:CL,far:1,wade:1});}
    if(R()<.8){const D=out+c+1+R()*6,h=2.5+R()*R()*11,a=3+R()*4,k=r(16);setBlock(e.x+e.nx*D+e.nz*k,SEA+h*.5-2,e.z+e.nz*D-e.nx*k,yaw+r(1.2),hewn(R,a,h*.5+2,a*.9,{taper:.2,cut:.76}),{l:[1,-.4+r(.4),.05],t:[.4,1,.3],S:[4.6,1.1,2.8],pal:.35+r(.3),moss:.15,step:.12,seed:960+n,from:CL,far:1,wade:1});}
    z-=w*1.6/e.q;n++;
  }
  // the same south of the point, for those who look back or come by air
  {const Q=rng(404),r=k=>(Q()-.5)*k;let z=338,n=0;while(z>84){
    const pt=z<140,w=9+Q()*Q()*8,e=face(z),up=H(e.x-e.nx*7,e.z-e.nz*7),top=up-(pt?1.9+Q()*1.5+(n===16?1.7:0):Q()<.3?-1.5:.5+Q()*4),b=(top-SEA+7)/2,c=6+Q()*5,out=c-7+r(4),yaw=Math.atan2(e.nx,e.nz)+r(.5),T=[1.5,2.6,1.2,1.9][n%4]*(.9+Q()*.25),from={x:e.x+70,z};
    setBlock(e.x+e.nx*out,top-b,e.z+e.nz*out,yaw,hewn(Q,w,b,c,{taper:.10+Q()*.05,cut:.78,top:.26,bow:.34}),{l:[1,-.32+r(.10),.05],t:[.32,1,.30+r(.3)],S:[5.2+T*2.4,T,3.4+T*.9],pal:.26+r(.34),moss:.36+r(.3),step:.12+Q()*.06,crack:.03,relief:.72,tilt:.62,seed:1000+n,from,far:1});
    if(Q()<.7){const D=out+c+Q()*5,h=3+Q()*Q()*12,a=3+Q()*4,k=r(14);setBlock(e.x+e.nx*D+e.nz*k,SEA+h*.5-2,e.z+e.nz*D-e.nx*k,yaw+r(1.2),hewn(Q,a,h*.5+2,a*.9,{taper:.2,cut:.76}),{l:[1,-.4+r(.4),.05],t:[.4,1,.3],S:[4.6,1.1,2.8],pal:.35+r(.3),moss:.15,step:.12,seed:1030+n,from,far:1,wade:1});}
    z-=w*1.6/e.q;n++;}}
  // under the turf of the point itself the rock comes out in slabs
  for(const[Z,o,a,h,c,s]of[[93,-1.6,3.4,2.4,2.6,1],[101,-1.2,3.0,3.0,2.4,2],[109,-.8,2.6,2.2,2.2,3],[117,-.6,3.6,2.6,2.4,4],[128,-.8,3.2,2.2,2.4,5]]){const e=face(Z),y=H(e.x-e.nx*4,e.z-e.nz*4);
    setBlock(e.x+e.nx*o,y-h+.15+R()*.5,e.z+e.nz*o,Math.atan2(e.nx,e.nz)+r(.5),hewn(R,a,h,c,{taper:.06,cut:.78,top:.2}),{l:[1,-.32,.05],t:[.32,1,.2],S:[2.6,.62,1.5],pal:.45+r(.3),moss:.5,step:.05,relief:.46,tilt:.55,crack:.02,seed:860+s,sub:6});}
  // stacks out in the water, one of them with a door in it
  const stack=(x,z,h,a,c,yaw,sd,o={})=>setBlock(x,SEA+h/2-5,z,yaw,hewn(R,a,h/2+5,c,{taper:.09,cut:.80,top:.3,...o}),{l:[1,-.34,.05],t:[.34,1,.3],S:[7.4,o.T||1.6,4],pal:.32,moss:.4,step:.16,crack:.035,relief:.75,tilt:.62,seed:sd,from:CL,far:1,wade:1});
  stack(404,-46,60,9.5,8,.7,980,{T:2.3});stack(418,-34,27,7,6.5,.4,981);stack(391,-60,19,6,6,1.2,982);
  stack(487,-128,40,10,9,.6,983);stack(508,-120,18,8,7,.9,984);
  stack(452,20,14,7,5.5,.5,985);stack(440,34,8,5,4,.2,986);
  stones(R);
  // the great oak with the swing, high over the tarn: its long bough reaches south, across the view
  TREES.push({x:-160.5,z:202.6,s:1.28,k:88,yaw:Math.PI/2+.08,up:.05,o:{fork:2.7,w:4.7,h:8.8,n:34,low:-.40,lean:-.10,per:215,size:.185,arm:4.6,puff:.70}});
  // round the tarn: an old tree that leans out over the water, scrub, and a few boulders at the edge
  TREES.push({x:-282.5,z:201.6,s:1.12,k:57,yaw:-2.3,up:.1,o:{fork:1.9,w:4.3,n:23,low:-.75,lean:.95,h:7.6}});TREES.push({x:-333,z:196,s:.8,k:64,yaw:.4,up:.1,o:{fork:2.2,w:3.3,h:7.4,low:-.5}});
  for(const[x,z,s,k]of[[-277,205,1.6,0],[-287.5,197.5,1.3,1],[-322,196.5,1.5,2],[-328,203,2.0,0],[-337,202,1.7,1],[-305,192,1.1,2],[-262,222,1.8,1],[-322,235,1.5,0]])BUSHES.push({x,z,s,k,yaw:R()*TAU});
  for(const[a,T,s]of[[-1.2,.2,.8],[-1.32,-.5,.45],[-1.05,-.3,.55],[2.75,.1,.9],[2.9,-.6,.5],[-2.2,.3,.7],[2.05,.2,.6],[1.93,-.4,.35],[.95,.3,.75],[-.25,.1,.9]]){const[x,z]=shoreAt(a,T);rocks.push({x,z,y:Math.max(H(x,z),TARN.y-.25)+s*.10,s:[s*1.3,s*.8,s],yaw:R()*TAU,dip:r(.4),roll:r(.4),va:R()*VAR|0,pal:.5+r(.4),moss:.6,R:s*.95,h:s*1.1});}
}
// tilt a set of planes: a leans it to its left, b away from its face
const tip=(L,a,b)=>L.map(v=>{const x=v[0]*Math.cos(a)-v[1]*Math.sin(a),y=v[0]*Math.sin(a)+v[1]*Math.cos(a),z=v[2],c=Math.cos(b),s=Math.sin(b);return[x,y*c-z*s,y*s+z*c,...v.slice(3)];});
// the ring on the summit: tall slabs of gneiss, split along their length, each leaning its own way. One has come down
const RING={x:45,z:10,r:9};
function stones(R){
  const r=k=>(R()-.5)*k,set=(az,out,h,a,c,turn,la,lb,sd,o={})=>{
    h*=1.34;a*=1.22;c*=1.2;const t=az*Math.PI/180,x=RING.x+Math.sin(t)*(RING.r+out),z=RING.z-Math.cos(t)*(RING.r+out),b=h/2+.7,D=[[.04,1,.02],[.18,.03,1]],pl=[],P=(x,y,z,k)=>{const l=Math.hypot(x,y,z);pl.push([x/l,y/l,z/l,k]);};
    // broad faces, narrow sides that draw in toward the top, a slanting crown
    for(const s of[-1,1]){P(r(.10),.05+r(.05),s,c*(.92+R()*.16));P(.34*s+r(.1),.06,s,c*1.10+a*.25);P(-.34*s+r(.1),.04,s,c*1.12+a*.24);P(s,.07+R()*.07,r(.16),a*(.88+R()*.2));P(s,.42+r(.2),r(.3),a*.80+b*.30+r(.1));}
    const cr=(o.cr??(R()<.5?-1:1))*(.35+R()*.5);P(cr,1,r(.3),b*.96);P(-cr*1.6,1,r(.4),b*.86+Math.abs(cr)*a*.8);P(cr*.4,1,.8,b*.84);P(cr*.3,1,-.8,b*.86);P(.6,1,.5+r(.4),b*.80+a*.36);P(-.5,1,-.5+r(.4),b*.82+a*.34);P(0,-1,0,b);
    const g=v=>tip(v,la,lb),q=setBlock(x,H(x,z)+b-1.4*(o.sunk??1),z,Math.atan2(-Math.sin(t),Math.cos(t))+turn,g(pl),{l:g([D[0]])[0],t:g([D[1]])[0],S:[1.5,.30,.62],pal:.62+r(.3),moss:.5+r(.2),step:.07,crack:.03,relief:.66,tilt:.55,seed:700+sd,sub:6,...o});q.ring=1;return q;};
  // azimuth, height, half width, half thickness, turn, leans
  set(12,.3,3.3,.74,.30,.10,.05,-.03,1);set(47,-.2,2.7,.86,.28,-.12,-.07,.04,2);set(86,.2,3.7,.80,.34,.2,.10,.02,3);set(122,.2,2.5,.70,.30,-.2,-.05,.08,4);
  set(232,.4,4.4,.84,.36,.35,.045,-.05,5,{cr:1});set(268,-.3,3.1,.80,.30,-.1,-.05,.03,6);set(302,.2,2.9,.95,.28,.1,.16,-.02,7);set(336,0,3.9,.66,.32,-.15,-.03,-.05,8);
  // the fallen one, half sunk in the turf
  {const x=38.6,z=20.4,T=tip,P=[[0,0,1,.30],[0,0,-1,.32],[1,.05,.1,.78],[-1,.04,.05,.74],[.3,1,.1,2.1],[-.5,1,-.2,1.9],[0,-1,.1,1.9],[.7,.7,.2,1.5],[-.8,.5,.1,1.2],[.8,-.5,.1,1.3],[.4,.2,1,.55],[-.4,-.1,1,.52]].map(p=>{const l=Math.hypot(p[0],p[1],p[2]);return[p[0]/l,p[1]/l,p[2]/l,p[3]];}),g=v=>T(T(v,1.45,0),0,-1.38);
   const q=setBlock(x,H(x,z)+.20,z,.55,g(P),{l:g([[.04,1,0]])[0],t:g([[.15,.03,1]])[0],S:[1.3,.24,.6],pal:.6,moss:.75,step:.06,crack:.03,relief:.6,tilt:.5,seed:712,sub:6});q.ring=1;}
  // packing stones at their feet
  for(let i=0;i<34;i++){const a=R()*TAU,k=RING.r+r(2.6),x=RING.x+Math.sin(a)*k,z=RING.z-Math.cos(a)*k,s=.12+R()*R()*.34;if(pathPts.some((p,j)=>j>=loopN&&j%4==0&&Math.hypot(p[0]-x,p[1]-z)<1.3+s))continue;
    rocks.push({x,z,y:H(x,z)+s*.1,s:[s*(1+R()*.6),s*(.6+R()*.4),s*(.8+R()*.4)],yaw:R()*TAU,dip:r(.5),roll:r(.4),va:R()*VAR|0,pal:.55+r(.4),moss:.4+R()*.3,R:s*.95,h:s});}
}
