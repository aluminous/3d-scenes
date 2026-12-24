/* ───────────────────────── in the air ───────────────────────── */
// a closed way round: along the cliff, inside the stacks, over its edge and the hill, low across the tarn, down the river and home over the fields. x, height, z
const ROUTE=[[394,8,158],[368,-5,62],[354,-9,-26],[366,1,-92],[356,28,-150],[312,54,-196],[244,74,-214],[156,88,-176],[70,100,-90],[18,99,2],[-52,82,66],[-125,62,118],[-200,34,180],[-258,14,214],[-300,10.6,223],[-360,15,228],[-450,24,250],[-560,30,305],[-622,27,380],[-590,26,480],[-490,38,560],[-350,50,598],[-190,58,560],[-40,56,495],[110,50,440],[250,42,375],[345,30,302],[392,18,232]];
const air={n:0,p:null},PACE=15;          // points 2 m apart, metres a second
const wrap=(i,n)=>((i%n)+n)%n,turn=(a,ref)=>ref+Math.atan2(Math.sin(a-ref),Math.cos(a-ref));   // the same bearing, on the turn nearest to ref
const spline=(a,b,c,d,t)=>[0,1,2].map(j=>.5*(2*b[j]+(c[j]-a[j])*t+(2*a[j]-5*b[j]+4*c[j]-d[j])*t*t+(3*b[j]-a[j]-3*c[j]+d[j])*t*t*t));
function layRoute(){
  const N=ROUTE.length,D=[];for(let i=0;i<N;i++)for(let k=0;k<60;k++)D.push(spline(ROUTE[wrap(i-1,N)],ROUTE[i],ROUTE[(i+1)%N],ROUTE[(i+2)%N],k/60));
  let P=[D[0]],left=2;for(let i=0;i<D.length;i++){let a=D[i];const b=D[(i+1)%D.length];let l=V.len(V.sub(b,a));while(l>=left){a=V.add(a,V.mul(V.sub(b,a),left/l));P.push(a);l-=left;left=2;}left-=l;}
  if(V.len(V.sub(P[P.length-1],P[0]))<1)P.pop();
  // rounded off, so that the bank of the turns grows and fades
  for(let q=0;q<3;q++){const n=P.length;P=P.map((_,i)=>{const s=[0,0,0];for(let k=-9;k<=9;k++){const o=P[wrap(i+k,n)];s[0]+=o[0];s[1]+=o[1];s[2]+=o[2];}return s.map(v=>v/19);});}
  air.n=P.length;air.p=P;
}
function airAt(s){const n=air.n,x=wrap(s/2,n),i=Math.floor(x),P=air.p;return spline(P[wrap(i-1,n)],P[i%n],P[(i+1)%n],P[(i+2)%n],x-i);}
const airYaw=s=>{const a=airAt(s-6),b=airAt(s+6);return Math.atan2(b[0]-a[0],a[2]-b[2]);};
function airPose(s,side=0){ // where the camera is, s metres along
  const p=airAt(s),a=airAt(s-5),b=airAt(s+20),w=Math.hypot(b[0]-a[0],b[2]-a[2]),yaw=Math.atan2(b[0]-a[0],a[2]-b[2]),k=(turn(airYaw(s+18),yaw)-turn(airYaw(s-18),yaw))/36;
  return{x:p[0]+Math.cos(yaw)*side,y:p[1],z:p[2]+Math.sin(yaw)*side,yaw,pitch:Math.atan2(b[1]-a[1],w)*.6-.13,roll:clamp(Math.atan(PACE*PACE*k/9.8)*.85,-.42,.42)};
}
const airNear=(x,z)=>{let m=1e9,o=0;air.p.forEach((p,i)=>{const d=(p[0]-x)**2+(p[2]-z)**2;if(d<m){m=d;o=i;}});return o*2;};

// Going from one place to another by day: how much higher than the plain arc we must fly, so as to clear the ground and all that stands on it, without a bump
function planHop(a,b,lift){
  const N=96,e=new Float32Array(N+1),up=q=>Math.min(3,q.y-H(q.x,q.z)),A=up(a),B=up(b),dx=b.x-a.x,dz=b.z-a.z,d2=dx*dx+dz*dz||1,step=Math.sqrt(d2)/N;
  const L=[],crown=r=>{let y=r.y+r.o.Rx;while(y>r.y&&gapTo(r,r.x,y,r.z).d>0)y-=.15;return y+.3;};for(const r of rocks)if(r.h>1&&Math.hypot(r.x-a.x-dx/2,r.z-a.z-dz/2)<step*N/2+12)L.push([r.x,r.z,(r.hero?r.o.Rx*.8:r.R)+1.2+step,r.hero?crown(r):H(r.x,r.z)+r.h]);for(const t of TREES)L.push([t.x,t.z,5.5*t.s+1+step,H(t.x,t.z)+9.5*t.s]);
  const by=L.filter(o=>{const t=clamp(((o[0]-a.x)*dx+(o[1]-a.z)*dz)/d2,0,1);return Math.hypot(a.x+dx*t-o[0],a.z+dz*t-o[1])<o[2];});
  for(let i=0;i<=N;i++){const k=i/N,x=a.x+dx*k,z=a.z+dz*k,s=Math.sin(Math.PI*k);let g=H(x,z)+mix(A,B,k)+Math.min(1,s*4)*Math.min(6,1+step*3);if(k>.02&&k<.98)for(const o of by)if(Math.hypot(x-o[0],z-o[1])<o[2])g=Math.max(g,o[3]+1.3);
    e[i]=Math.max(0,g-mix(a.y,b.y,k)-s*lift);}
  const win=(F,f)=>F.map((_,i)=>{const w=Math.min(8,i,N-i);return f(F.subarray(i-w,i+w+1));}),mean=q=>q.reduce((s,v)=>s+v,0)/q.length;
  return win(win(win(e,q=>Math.max(...q)),mean),mean);
}
// that height, k of the way along (a cubic through the stations, nothing at either end)
function hopAt(E,k){const x=Math.min(95.9999,k*96),i=x|0,f=x-i,g=1-f,e=j=>j<0?-E[1]:j>96?-E[95]:E[j];return(g*g*g*e(i-1)+(3*f*f*f-6*f*f+4)*e(i)+(3*g*g*g-6*g*g+4)*e(i+1)+f*f*f*e(i+2))/6;}
/* the gulls that can be seen close to. Three keep us company in the air, others wheel in the wind that is thrown up by the cliff */
const GULLS=new Float32Array(168),MATES=[[-1.9,-.62,4.4,1.02],[2.7,.45,6.0,.98],[-4.6,1.3,9.0,1.0],[6.0,-1.2,11.5,1.03],[.8,2.0,15,.97]],
  // where each one circles (x, height, z), how wide, how fast, from where; the first two hang in the wind instead, heads into it
  RIDERS=[[350.6,12.3,98.6,1.5,1.1,.31,.4,7],[348.2,17.6,91,2.6,1.6,-.23,2.2,6.5],[351.2,7.2,87.5,7,7.5,.74,5.2,1],[355,12.4,80,11,12,-.56,1.4,1.2],[336,19.5,66,11,13,.47,3.4,1.4],[358,3,62,12,13,.52,.6,1.2],[371,-7,36,14,18,-.44,2.6,1.2],[384,9,12,17,20,.36,4.1,1.4]];
function flyGulls(t,cam,fs){
  let n=0;const put=(f,size,amp,rate,seed,head,wind=0)=>{   // wind: metres a second it has to fly against to stay where it is
    const p=f(0),a=f(-.25),b=f(.25),v=V.add(V.mul(V.sub(b,a),2),[-.86*wind,0,.51*wind]),g=V.mul(V.add(V.add(a,b),V.mul(p,-2)),16),h=Math.hypot(v[0],v[2])||1,side=(-g[0]*v[2]+g[2]*v[0])/h*-1;
    if(Math.hypot(p[0]-cam[0],p[1]-cam[1],p[2]-cam[2])>190||n>13)return;
    GULLS.set([...p,size,Math.atan2(v[0],-v[2]),Math.atan2(v[1],h)*.8+.03,clamp(Math.atan(-side/9.8),-.9,.9),t*rate+seed*7,amp,seed,head,0],n*12);n++;};
  const beat=(k,p,q)=>sstep(q,q+.35,.5+.5*Math.sin(t*k+p));
  if(fs!=null)MATES.forEach((m,i)=>put(q=>{const T=t+q,s=fs+q*PACE*state.fv+m[2]+1.3*Math.sin(T*.23+i*2.1),p=airAt(s),y=airYaw(s),x=m[0]+.75*Math.sin(T*.31+i*1.7)+.3*Math.sin(T*.83+i);return[p[0]+Math.cos(y)*x,p[1]+m[1]+.40*Math.sin(T*.47+i*2.6)+.12*Math.sin(T*1.3+i),p[2]+Math.sin(y)*x];},m[3]*1.06,beat(.37+i*.05,i*2.3,.45)*.85,13.5+i*.7,i,.75*Math.sign(-m[0])*sstep(.80,.95,Math.sin(t*.29+i*2.9))));
  if(Math.hypot(cam[0]-344,cam[2]-30)<260)RIDERS.forEach((r,i)=>{const o=i<2?.35:1;put(q=>{const T=t+q,a=T*r[5]+r[6];return[r[0]+r[3]*Math.cos(a),r[1]+o*(1.6*Math.sin(a*.5+r[6])+.6*Math.sin(T*.6+i)),r[2]+r[4]*Math.sin(a)];},1.12+i*.037%.12,beat(.43+i*.04,i*1.9,i<2?.80:.62)*.8,13+i*.6,i+9,i<2?.7*Math.sin(t*.37+i*2)*sstep(.2,.6,Math.sin(t*.23+i)):0,r[7]);});
  return n;
}
