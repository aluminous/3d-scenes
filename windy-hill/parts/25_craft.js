/* ───────────────────────── things made by hand ───────────────────────── */
// a heap of boards, posts and ropes that ends up as one mesh. Each corner: place, normal, [along, across, seed, stuff]
function joiner(seed){
  const d=[],ix=[],R=rng(seed);
  const face=(p,uv,s,k)=>{const n=V.norm(V.cross(V.sub(p[1],p[0]),V.sub(p[3],p[0]))),o=d.length/10;p.forEach((q,i)=>d.push(...q,...n,uv[i][0],uv[i][1],s,k));ix.push(o,o+1,o+2,o,o+2,o+3);};
  const J={R,d,ix,
    // a board: middle, then its three half axes, the longest first
    board(c,x,y,z,k=0){const s=R(),P=(i,j,l)=>[0,1,2].map(q=>c[q]+x[q]*i+y[q]*j+z[q]*l),X=V.len(x),Y=V.len(y),Z=V.len(z);
      for(const e of[-1,1]){face([P(-1,e,e),P(1,e,e),P(1,e,-e),P(-1,e,-e)],[[-X,Z],[X,Z],[X,-Z],[-X,-Z]],s,k);
        face([P(-1,-e,e),P(1,-e,e),P(1,e,e),P(-1,e,e)],[[-X,-Y],[X,-Y],[X,Y],[-X,Y]],s+.2,k);face([P(e,-1,-e),P(e,1,-e),P(e,1,e),P(e,-1,e)],[[0,-Z],[.05,-Z],[.05,Z],[0,Z]],s+.4,k);}},
    pole(pts,rad,k=0,K=8){const s=R();let len=0,o=d.length/10;pts.forEach((p,i)=>{if(i)len+=V.len(V.sub(p,pts[i-1]));const t=V.norm(V.sub(pts[Math.min(i+1,pts.length-1)],pts[Math.max(i-1,0)])),a=V.norm(V.cross(t,Math.abs(t[0])<.8?[1,0,0]:[0,0,1])),c=V.cross(t,a),r=Array.isArray(rad)?rad[i]:rad;
        for(let j=0;j<=K;j++){const w=j/K*TAU,n=V.add(V.mul(a,Math.cos(w)),V.mul(c,Math.sin(w)));d.push(...V.add(p,V.mul(n,r)),...n,len,j/K*r*TAU,s,k);}});
      for(let i=0;i<pts.length-1;i++)for(let j=0;j<K;j++){const a=o+i*(K+1)+j;ix.push(a,a+1,a+K+1,a+1,a+K+2,a+K+1);}
      const e=d.length/10,p=pts[pts.length-1],t=V.norm(V.sub(p,pts[pts.length-2]));d.push(...p,...t,0,0,s,k);const b=o+(pts.length-1)*(K+1);for(let j=0;j<K;j++)ix.push(e,b+j,b+j+1);},
    mesh:()=>({data:new Float32Array(d),idx:new Uint32Array(ix)})};
  return J;
}
// a jetty that runs L metres along -z from the shore. y = 0 is the water
function jetty(L){
  const J=joiner(5),R=J.R,w=.62,h=.46;
  for(let z=.1;z<L;z+=.235){const s=(R()-.5)*.05;J.board([(R()-.5)*.05,h+R()*.012,-z],[w+R()*.07,0,s],[0,.022,0],[s*.5,0,.104]);}
  for(const x of[-.48,.48]){J.board([x,h-.09,-L/2],[0,0,L/2],[0,.06,0],[.045,0,0]);for(let z=.7;z<L+.1;z+=2.35){const t=h+(R()<.4?.52+R()*.2:.07);J.pole([[x*1.22,-1.7,-z],[x*1.2+(R()-.5)*.05,t*.4,-z],[x*1.2+(R()-.5)*.07,t,-z+(R()-.5)*.05]],[.075,.07,.062]);}}
  for(let z=.7;z<L+.1;z+=2.35)J.board([0,h-.2,-z],[.62,0,0],[0,.05,0],[0,0,.035]);
  return J.mesh();
}
// a clinker-built rowing boat, bow toward -z, 3.5 m long. y = 0 is the water
function rowboat(){
  const J=joiner(8),L=3.5,B=.66,N=16,M=6,q2=x=>x*x,st=i=>{const t=i/N;return{z:L*(.5-t),w:Math.max(.012,B*(t>.38?Math.pow(Math.max(0,1-q2((t-.38)/.62)),.55):1-.36*q2((.38-t)/.38))),s:t>.42?.30+.30*q2((t-.42)/.58):.30+.10*q2((.42-t)/.42),k:-.17+(t>.7?.42*q2((t-.7)/.3):0)+Math.max(0,.15-t)*.4};};
  const skin=(off,kind)=>{const P=(i,j,lap)=>{const q=st(i),a=j/M;return[Math.max(0,q.w*Math.pow(Math.sin(a*Math.PI/2),.72)+lap-off),mix(q.k,q.s,Math.pow(a,1.5))+off*.6,q.z];};
    for(let j=0;j<M;j++)for(let i=0;i<N;i++)for(const e of[-1,1]){const m=p=>[p[0]*e,p[1],p[2]],l=off?0:.014,p=[P(i,j,l),P(i+1,j,l),P(i+1,j+1,0),P(i,j+1,0)].map(m),n=V.norm(V.cross(V.sub(p[1],p[0]),V.sub(p[3],p[0]))),x=i/N*L,y=(i+1)/N*L,o=J.d.length/10;
      p.forEach((v,k)=>J.d.push(...v,...n,k==1||k==2?y:x,(k>1?1:0)*.13,.13*j+.31+(off?.5:0),kind(j)));J.ix.push(o,o+1,o+2,o,o+2,o+3);}};
  skin(0,j=>j==M-1?4:3);skin(.03,()=>1);
  // stem, stern, gunwales, thwarts, floor, oars
  const a=st(0),b=st(N);J.board([0,(b.s+b.k)/2+.03,b.z-.02],[0,(b.s-b.k)/2+.08,-.03],[0,.02,.035],[.022,0,0],1);J.board([0,-.175,.05],[0,0,1.25],[0,.035,0],[.02,0,0],1);
  J.board([0,(a.s+a.k)/2+.05,a.z],[a.w*.90,0,0],[0,(a.s-a.k)/2-.05,0],[0,0,.02],1);
  for(const e of[-1,1])J.pole(Array.from({length:N+1},(_,i)=>{const q=st(i);return[(q.w+.005)*e,q.s+.01,q.z];}),.024,1,6);
  for(const[t,y]of[[.16,.17],[.47,.19],[.76,.23]]){const q=st(t*N);J.board([0,y,q.z],[q.w*.90,0,0],[0,.016,0],[0,0,.12],1);}
  for(let i=-2;i<3;i++)J.board([i*.12,-.07,.15],[0,0,1.15],[0,.01,0],[.052,0,0],1);
  for(const e of[-1,1]){J.pole([[e*.30,.24,1.25],[e*.26,.27,.1],[e*.17,.36,-1.25]],[.018,.018,.022],1,6);J.board([e*.31,.235,1.42],[.01*e,-.01,.22],[0,.006,0],[.062,0,0],1);}
  return J.mesh();
}
// a plank on two ropes. The bough is at y = 0, w: half the distance between the ropes, tilt: how much higher the bough is at one of them
function swing(L,w,tilt){
  const J=joiner(14);for(const e of[-1,1]){const y=e*tilt;J.pole([[e*w,y,0],[e*w*.98,-L*.5,.012*e],[e*w*.92,-L+.05,0],[e*w*.92,-L-.05,0]],.021,2,6);
    J.pole(Array.from({length:11},(_,i)=>{const a=i/10*TAU;return[e*w+(i-5)*.004,y+.12+Math.cos(a)*.14,Math.sin(a)*.14];}),.017,2,6);J.pole([[e*w,y-.02,0],[e*w,y-.14,0]],.030,2,6);J.pole([[e*w*.92,-L-.03,0],[e*w*.92,-L-.10,0]],.030,2,6);}
  J.board([0,-L,0],[w+.10,0,0],[0,.024,0],[0,0,.14],1);return J.mesh();
}
/* what has been built, and where. at(t): a fresh pose for the things that move */
const THINGS=[],JT=[Math.cos(-.25),Math.sin(-.25)],jettyAt=(x,z)=>{const[c,s]=JT,a=x+302.5,b=z-237.3;return[a*c-b*s,a*s+b*c];},onJetty=(x,z)=>{const[u,v]=jettyAt(x,z);return Math.abs(u)<.55&&v<.9&&v>-9.9;};
// whoever walks on the jetty stops at its edge
const holdOn=(x,z)=>{const[c,s]=JT,q=jettyAt(x,z),u=clamp(q[0],-.54,.54),v=Math.max(q[1],-9.86);return[u*c+v*s-302.5,v*c-u*s+237.3];};
function placeThings(){
  const Y=TARN.y,put=(m,x,y,z,yaw,at)=>THINGS.push({m,I:new Float32Array([...pose(x,y,z,ONE,yaw,0,0),0,0,0,0]),at});
  put(jetty(10),-302.5,Y,237.3,-.25);
  put(rowboat(),-302.2,Y,230.1,-.21,t=>pose(-302.2+Math.sin(t*.31)*.05,Y+Math.sin(t*.9)*.018,230.1+Math.sin(t*.23)*.06,ONE,-.21+Math.sin(t*.27)*.035,Math.sin(t*.8+1)*.022,Math.sin(t*1.1)*.012));
  // the swing hangs from the long bough of the oak above the tarn
  const o=TREES.find(q=>q.hang);if(o){const[a,b]=o.hang,m=[0,1,2].map(i=>(a[i]+b[i])/2),w=Math.hypot(b[0]-a[0],b[2]-a[2])/2,yaw=Math.atan2(-(b[2]-a[2]),b[0]-a[0]),L=m[1]-H(m[0],m[2])-.62;
    put(swing(L,w,(b[1]-a[1])/2),...m,yaw,t=>pose(...m,ONE,yaw,0,(.035+.14*state.wind)*Math.sin(t*Math.sqrt(9.8/L))+.05*state.wind*Math.sin(t*.61+1)));}
}
