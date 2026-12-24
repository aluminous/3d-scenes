// Grows plants. Broadleaf trees and old pines grow by space colonisation: shoots creep towards free light inside a crown
// shape, so no two limbs fork alike. Other conifers are built whorl by whorl. Each tree becomes a mesh at three levels of detail.
import * as THREE from 'three';
import {rng,Noise,clamp,lerp,smooth} from './noise.js';
import {LEAF} from './textures.js';
import {TREES,BARK,bk,pk} from './species.js';
const TAU=6.28318,{cos,sin,min,max,pow,sqrt,abs,hypot,PI}=Math,half=THREE.DataUtils.toHalfFloat;
// small vectors as plain arrays
const add=(a,b,k=1)=>[a[0]+b[0]*k,a[1]+b[1]*k,a[2]+b[2]*k],sub=(a,b)=>[a[0]-b[0],a[1]-b[1],a[2]-b[2]],dot=(a,b)=>a[0]*b[0]+a[1]*b[1]+a[2]*b[2];
const cross=(a,b)=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]],unit=a=>{const l=1/(hypot(a[0],a[1],a[2])||1);return[a[0]*l,a[1]*l,a[2]*l]};
const mid=(a,b,t)=>[lerp(a[0],b[0],t),lerp(a[1],b[1],t),lerp(a[2],b[2],t)],d2=(a,b)=>(a[0]-b[0])**2+(a[1]-b[1])**2+(a[2]-b[2])**2,UP=[0,1,0];
const turn=(v,k,a)=>{const c=cos(a),s=sin(a),q=cross(k,v),d=dot(k,v)*(1-c);return[v[0]*c+q[0]*s+k[0]*d,v[1]*c+q[1]*s+k[1]*d,v[2]*c+q[2]*s+k[2]*d]}; // rotate v about axis k

class Mesh{ // aDat: picture and palette (bark is negative), wind weight, phase, then occlusion for leaves or tint blend for bark
  constructor(){this.p=[];this.n=[];this.u=[];this.d=[];this.i=[];this.c=0}
  v(x,y,z,a,b,c,u,v,k,w,f,o){this.p.push(x,y,z);this.n.push(a,b,c);this.u.push(u,v);this.d.push(k,w,f,o);return this.c++}
  tube(P,R,W,T,sides,code,bs,ph,lobe){
    const n=P.length,rep=max(1,Math.round(R[0]*TAU/(bs*1.2)));let len=0,prev=0,t=unit(sub(P[1],P[0])),q=abs(t[2])>.9?[1,0,0]:[0,0,1];
    for(let i=0;i<n;i++){
      t=unit(sub(P[min(i+1,n-1)],P[max(0,i-1)]));const b=unit(cross(t,q)),p=P[i];q=unit(cross(b,t));if(i)len+=sqrt(d2(p,P[i-1]));
      const row=this.c;for(let j=0;j<=sides;j++){const a=j/sides*TAU,c=cos(a),s=sin(a),x=q[0]*c+b[0]*s,y=q[1]*c+b[1]*s,z=q[2]*c+b[2]*s,r=R[i]*(lobe?lobe(x,z,p[1]):1);
        this.v(p[0]+x*r,p[1]+y*r,p[2]+z*r,x,y,z,j/sides*rep,len/(bs*1.2),code,W[i],ph,T[i])}
      if(i)for(let j=0;j<sides;j++){const a=prev+j,c=row+j;this.i.push(a,c,a+1,a+1,c,c+1)}prev=row}
  }
  // A spray of leaves growing from `o` along `u`. Near ones are cupped and droop, so they never read as flat sheets.
  card(o,u,s,w,h,code,wt,ph,ao,nr,seg=1,droop=0){
    let f=unit(cross(s,u));if(dot(f,nr)<0)f=[-f[0],-f[1],-f[2]];const cup=seg>1?(sin(ph*7.3+o[0]*3)*.10+.10)*w:0,cols=seg>1?[-1,0,1]:[-1,1],k=cols.length,b=this.c;
    for(let i=0;i<=seg;i++){const t=i/seg,g=cup*.8*sin(t*3.1);for(const e of cols){const x=e*w*.5,z=g-cup*e*e;
      this.v(o[0]+u[0]*h*t+s[0]*x+f[0]*z,o[1]+u[1]*h*t+s[1]*x+f[1]*z-droop*h*t*t,o[2]+u[2]*h*t+s[2]*x+f[2]*z,nr[0]+s[0]*e*.42+u[0]*(t-.4)*.42,nr[1]+s[1]*e*.42+u[1]*(t-.4)*.42,nr[2]+s[2]*e*.42+u[2]*(t-.4)*.42,e*.5+.5,t,code,wt+.15*t,ph,ao)}}
    for(let i=0;i<seg;i++)for(let j=0;j<k-1;j++){const a=b+i*k+j,c=a+k;this.i.push(a,a+1,c,a+1,c+1,c)}
  }
  done(){const g=new THREE.BufferGeometry(),n=this.c,N=new Int8Array(n*4),U=new Uint16Array(n*2),D=new Uint16Array(n*4);let R=0,H=0;
    for(let i=0;i<n;i++){const a=this.n[i*3],b=this.n[i*3+1],c=this.n[i*3+2],l=127/(hypot(a,b,c)||1);N[i*4]=a*l;N[i*4+1]=b*l;N[i*4+2]=c*l;R=max(R,hypot(this.p[i*3],this.p[i*3+2]));H=max(H,this.p[i*3+1])}
    for(let i=0;i<n*2;i++)U[i]=half(this.u[i]);for(let i=0;i<n*4;i++)D[i]=half(this.d[i]);
    g.setAttribute('position',new THREE.Float32BufferAttribute(this.p,3));g.setAttribute('normal',new THREE.BufferAttribute(N,4,true));g.setAttribute('uv',new THREE.Float16BufferAttribute(U,2));g.setAttribute('aDat',new THREE.Float16BufferAttribute(D,4));g.setIndex(this.i);
    g.userData={R,H,tris:this.i.length/3};return g}
}

// ---------------------------------------------------------------- crowns that grow towards the light
const ENV={ // half-width of the crown from its base (0) to its top (1)
  oval:t=>pow(sin(PI*pow(t,.8)),.75),round:t=>sqrt(max(0,1-(2*t-1)**2)),dome:t=>sqrt(max(0,1-t*t*.98))*(.5+.5*smooth(0,.3,t)),column:t=>pow(max(0,sin(PI*clamp(t*.96+.02))),.35),
  vase:t=>t<.72?.28+.72*pow(t/.72,.85):sqrt(max(0,1-((t-.72)/.28)**2)),flat:t=>t<.6?.25+.75*pow(t/.6,1.3):sqrt(max(0,1-((t-.6)/.4)**2)),crown:t=>(.45+.55*smooth(0,.4,t))*sqrt(max(0,1-pow(t,2.6)))};
class Bones{constructor(){this.X=[];this.P=[];this.K=[];this.S=[];this.R=[]}get n(){return this.P.length} // place, parent, kind (0 stem, 1 branch, 2 hanging shoot), may it sprout, radius
  add(p,parent,k,s=1){this.X.push(p);this.P.push(parent);this.K.push(k);this.S.push(s);return this.P.length-1}}
function colonise(b,A,{D,reach,trop,r}){
  const n=A.length,near=new Int32Array(n),dist=new Float32Array(n).fill(1e9),kill=(D*1.7)**2,kids=[];let live=n,from=0;
  for(let it=0;it<260&&live>0;it++){
    for(let i=0;i<n;i++){if(dist[i]<0)continue;const a=A[i];for(let j=from;j<b.n;j++){if(!b.S[j])continue;const d=d2(a,b.X[j]);if(d<dist[i]){dist[i]=d;near[i]=j}}if(dist[i]<kill){dist[i]=-1;live--}}
    from=b.n;const pull=new Map();
    for(let i=0;i<n;i++){if(dist[i]<0||dist[i]>reach*reach)continue;const j=near[i],l=1/sqrt(dist[i]),a=A[i],p=b.X[j];let v=pull.get(j);if(!v)pull.set(j,v=[0,0,0,0]);v[0]+=(a[0]-p[0])*l;v[1]+=(a[1]-p[1])*l;v[2]+=(a[2]-p[2])*l}
    if(!pull.size){reach*=1.4;if(reach>80)break;continue}
    for(const[j,v]of pull){const p=b.X[j],o=b.P[j];let d=unit(v);if(o>=0&&b.K[j])d=add(d,sub(p,b.X[o]),.45/D);d[1]+=trop;d=unit([d[0]+(r()-.5)*.3,d[1]+(r()-.5)*.24,d[2]+(r()-.5)*.3]);const q=add(p,d,D),k=kids[j]??=[];
      if(k.some(c=>d2(b.X[c],q)<D*D*.22)){let m=-1,e=1e9;for(let i=0;i<n;i++)if(near[i]===j&&dist[i]>=0&&dist[i]<e){e=dist[i];m=i}if(m>=0){dist[m]=-1;live--}continue} // caught between two pulls: let one go
      k.push(b.add(q,j,1))}
  }
}
function broadleaf(s,r){
  const rs=()=>r()*2-1,h=s.h,b=new Bones(),D=s.D,env=ENV[s.env],y0=s.y0*h,cr=s.cr,off=s.off||0,cx=rs()*off,cz=rs()*off,tubes=[],leaves=[];
  // ---- stems
  const stem=(p,dx,dz,to,parent)=>{let id=parent,last=-9;const f=.3+r()*.5,ph=r()*TAU,gap=(s.lg||.8);
    for(;;){const e=.3+.7*smooth(.2,.6,p[1]/h),sw=s.sweep*e;if(r()<s.kink*D*e){dx+=rs()*.4;dz+=rs()*.4}
      const vx=dx+sw*sin(p[1]*f+ph)*1.6+rs()*.03,vz=dz+sw*cos(p[1]*f*.83+ph*1.7)*1.6+rs()*.03,l=D/hypot(vx,1,vz);dx*=1-.075*D/.36;dz*=1-.075*D/.36;p=[p[0]+vx*l,p[1]+l,p[2]+vz*l];if(p[1]>to)break;
      const lim=p[1]>y0*.86&&p[1]-last>gap*(.6+.8*r());if(lim)last=p[1];id=b.add(p,id,0,lim?1:0)}
    b.S[id]=1;return id};
  const top=y0+(h-y0)*s.lead,ns=s.stems||1;
  for(let k=0;k<ns;k++){const a=k/ns*TAU+rs()*.5,q=ns>1?.16+.05*ns:0,root=b.add([cos(a)*q,-.45,sin(a)*q],-1,0,0),sp=(s.spread||0)*(.6+.8*r());
    const id=stem(b.X[root],cos(a)*sp+rs()*.03,sin(a)*sp+rs()*.03,s.fork?s.fork*h*(.85+.3*r()):top*(ns>1?.82+.2*r():1),root);
    if(s.fork)for(let j=0;j<s.leaders;j++){const e=(j+rs()*.22)/s.leaders*TAU+a,sl=s.split*(.65+.6*r());stem(b.X[id],cos(e)*sl,sin(e)*sl,y0+(h-y0)*(s.lead-.12)*(.8+.35*r()),id)}}
  // ---- free light: clumps of points inside the crown shape
  const pads=[],A=[],H=h-y0;for(let i=0;i<s.pads;i++){let best=null,bd=-1;for(let k=0;k<9;k++){let t;do t=r();while(r()>pow(env(t),1.5));const a=r()*TAU,q=pow(r(),.42)*env(t)*max(.2,cr-s.padR*.55),p=[cx*t+cos(a)*q,y0+t*H,cz*t+sin(a)*q];
      let m=1e9;for(const o of pads)m=min(m,(o[0]-p[0])**2+((o[1]-p[1])*(s.tuft?2:1.25))**2+(o[2]-p[2])**2);if(m>bd){bd=m;best=p}}pads.push(best)}
  for(let i=0,g=0;i<s.pts&&g<s.pts*6;g++){const p=pads[r()*pads.length|0],a=r()*TAU,e=rs(),q=pow(r(),.45)*s.padR,c=sqrt(1-e*e)*q,o=[p[0]+cos(a)*c,p[1]+e*q*s.padF,p[2]+sin(a)*c],t=(o[1]-y0)/H;if(t<-.06||t>1.04||hypot(o[0]-cx*t,o[2]-cz*t)>env(clamp(t,.02,.98))*cr*1.12+.25)continue;A.push(o);i++}
  colonise(b,A,{D,reach:max(2.2,cr*.75),trop:s.trop,r});
  // ---- smooth, sag, hang, thicken
  let n=b.n;const {X,P,K}=b,kid=new Int32Array(n+6000).fill(-1),cnt=new Float32Array(n+6000);for(let i=n-1;i>=0;i--){if(!cnt[i])cnt[i]=1;const p=P[i];if(p>=0){cnt[p]+=cnt[i];if(kid[p]<0||cnt[i]*(K[i]?1:9)>cnt[kid[p]]*(K[kid[p]]?1:9))kid[p]=i}}
  for(let q=0;q<2;q++)for(let i=0;i<n;i++)if(K[i]&&kid[i]>=0)X[i]=add(add([0,0,0],X[i],.5),add(X[P[i]],X[kid[i]]),.25);
  const run=new Float32Array(n+6000);for(let i=0;i<n;i++)if(K[i]){run[i]=run[P[i]]+D;X[i]=add(X[i],UP,-s.sag*run[i]*run[i]*.5)}
  if(s.hang){const[N,len]=s.hang,q=[];for(let i=0;i<n;i++)if(K[i]&&cnt[i]<14&&X[i][1]>1.4)q.push(i);for(let k=0;k<N&&q.length;k++){let i=q[r()*q.length|0],p=X[i],o=P[i],d=unit(add(sub(p,X[o]),[rs()*.3,0,rs()*.3],D)),L=min(len*(.4+.8*r()),p[1]-.35-r()*r()*2.6),id=i,g=max(.22,len*.11);const lm=run[i];
      for(let l=0;l<L;l+=g){d=unit(add(d,[rs()*.05,-1,rs()*.05],.42));p=add(p,d,g);id=b.add(p,id,2);run[id]=lm+l;cnt[id]=0}}}
  n=b.n;cnt.fill(0,0,n);for(let i=n-1;i>=0;i--){if(!cnt[i])cnt[i]=K[i]===2?.12:1;if(P[i]>=0)cnt[P[i]]+=cnt[i]}
  let most=0;for(let i=0;i<n;i++)if(P[i]<0)most=max(most,cnt[i]);const kx=Math.log(s.r/s.tip)/Math.log(most),R=b.R=new Float32Array(n);
  for(let i=0;i<n;i++)R[i]=s.tip*pow(max(cnt[i],.12),kx)*(K[i]?1:1.12-.42*clamp(X[i][1]/h));
  // ---- wood: the thickest child carries each branch on
  kid.fill(-1,0,n);const limb=new Int32Array(n),far=new Uint16Array(n);for(let i=n-1;i>=0;i--){const p=P[i];if(p>=0){if(kid[p]<0||R[i]*(K[i]?1:9)>R[kid[p]]*(K[kid[p]]?1:9))kid[p]=i;far[p]=max(far[p],far[i]+1)}}
  for(let i=0;i<n;i++)limb[i]=K[i]?K[P[i]]?limb[P[i]]:i:0;
  const wind=i=>{const y=clamp(X[i][1]/h);return lerp(y*.45,.42+.36*y,smooth(.07,.008,R[i]))+(K[i]===2?.18*smooth(0,2,run[i]-run[limb[i]]):0)},hue=i=>s.tone?smooth(s.tone[0],s.tone[1],X[i][1]/h+rs()*.02):X[i][1]/h,ph=i=>limb[i]*2.399%TAU;
  const wood=bk(s.bark,s.tint),thin=s.twig?bk(...s.twig):wood,code=i=>R[i]<.024&&K[i]?thin:wood;
  for(let i=0;i<n;i++){const p=P[i];if(p>=0&&kid[p]===i)continue;let ids=p>=0?[p,i]:[i],rr=p>=0?[R[i]*1.12,R[i]]:[R[i]],j=kid[i];const end=()=>{if(ids.length>1)tubes.push({P:ids.map(k=>X[k]),R:rr,W:ids.map(wind),T:ids.map(hue),ph:ph(ids[1]),code:code(ids[1]),bs:s.bs,stem:!K[ids[1]]&&P[ids[0]]<0})};
    while(j>=0){const l=ids[ids.length-1];ids.push(j);rr.push(R[j]);if(kid[j]>=0&&((R[j]<rr[0]*.42&&R[j]>.02)||code(kid[j])!==code(ids[1]))){end();ids=[j];rr=[R[j]]}j=kid[j]}end()}
  // ---- foliage at the outer twigs, lit as if each clump were a soft mound
  const cand=[],more=[];for(let i=0;i<n;i++)if(K[i]===1&&far[i]<=3)(far[i]?more:cand).push(i);const pt=s.n*.55/max(1,cand.length),pm=s.n*.45/max(1,more.length),mid0=y0+H*.42;
  const put=(i,u,sd,w,hh,l,droop,p=X[i])=>{const t=clamp((p[1]-y0)/H,.02,.98),rx=p[0]-cx*t,rz=p[2]-cz*t;let m=1e9,pd=pads[0];for(const o of pads){const q=d2(o,p);if(q<m){m=q;pd=o}}
    const c=unit([rx/cr,(p[1]-mid0)/(H*.55),rz/cr]),e=clamp(max(hypot(rx,rz)/(env(t)*cr+.2),(p[1]-mid0)/(H*.55))),f=unit(sub(p,pd)),nr=unit([c[0]*.6+f[0]*.65+rs()*.22,c[1]*.45+f[1]*.65+.3+rs()*.2,c[2]*.6+f[2]*.65+rs()*.22]);
    leaves.push({o:p,u,s:sd,w,h:hh,l,wt:wind(i),ph:ph(i)+rs()*.3,ao:(.5+.5*smooth(.2,1,e))*(.75+.25*clamp(f[1]*.8+.65)),n:nr,droop})};
  for(const[list,pr]of[[cand,pt],[more,pm]])for(const i of list)for(let q=pr;q>0;q--){if(r()>q)continue;const d=unit(sub(X[i],X[P[i]])),j=s.card*.42,p=q===pr?X[i]:add(X[i],[rs()*j,rs()*j,rs()*j]),o=unit([p[0]-cx,.25,p[2]-cz]),wild=!s.tuft&&r()<.38,u=s.tuft?unit([d[0]*.5+o[0]*.5+rs()*.6,.35+rs()*.45,d[2]*.5+o[2]*.5+rs()*.6]):wild?unit([o[0]*.3+rs(),rs()*.75-.18,o[2]*.3+rs()]):unit([d[0]+o[0]*.35+rs()*.6,d[1]+rs()*.55-.08,d[2]+o[2]*.35+rs()*.6]),f=wild?unit([o[0]*.8+rs(),rs()*.7,o[2]*.8+rs()]):unit([o[0]*.5+rs()*.9,.75+rs()*.5,o[2]*.5+rs()*.9]),sd=unit(cross(u,f)),z=s.card*(.72+.55*r());put(i,u,sd,z,z,s.leafCode,.12,p)}
  if(s.hang){const l=pk(s.hangLeaf??s.leaf,s.pal);for(let i=0;i<n;i++)if(K[i]===2&&r()<.62){const a=r()*TAU,z=s.hangLeaf===undefined?s.card*.8:s.card*1.25,d=unit(sub(X[i],X[P[i]]));put(i,unit(add(d,[rs()*.25,0,rs()*.25])),unit(cross(d,[cos(a),.1,sin(a)])),z*.8,z*(.9+.5*r()),l,0)}}
  if(s.moss){const q=[];for(let i=0;i<n;i++)if(K[i]&&R[i]>.014)q.push(i);for(let k=0;k<s.moss&&q.length;k++){const i=q[r()*q.length|0],a=r()*TAU,z=.7+r()*1.3;leaves.push({o:add(X[i],[0,-z*1.5,0]),u:[0,1,0],s:[cos(a),0,sin(a)],w:z*.6,h:z*1.5,l:pk(LEAF.MOSS,'moss'),wt:wind(i)+.1,ph:ph(i),ao:.85,n:unit([rs(),.4,rs()]),droop:0,hang:1})}}
  // dead stubs under the crown
  const st=[];for(let i=0;i<n;i++)if(!K[i]&&X[i][1]>1.2&&X[i][1]<y0*1.05)st.push(i);for(let k=0;k<s.dead&&st.length;k++)stub(tubes,X[st[r()*st.length|0]],s.r*.4,r,h,s);
  return{tubes,leaves,h};
}
function stub(tubes,o,r0,r,h,s,long=1){const a=r()*TAU,L=(.25+r()*r()*1.5)*long,rs=()=>r()*2-1,P=[o];let d=unit([cos(a),rs()*.35-.05,sin(a)]),p=add(o,d,r0);P.push(p);for(let i=0;i<3;i++){d=unit(add(d,[rs()*.35,rs()*.3-.05,rs()*.35]));p=add(p,d,L/3);P.push(p)}
  const q=.012+L*.012,y=clamp(o[1]/h),t=s.tint==='burnt'?bk(BARK.WOOD,'burnt'):bk(BARK.WOOD,'grey');tubes.push({P,R:[q*1.5,q*1.2,q,q*.8,q*.4],W:P.map((_,i)=>y*.45+i*.05),T:P.map(()=>1),ph:a,code:t,bs:.5,small:1})}

// ---------------------------------------------------------------- conifers, whorl by whorl
const PROF={cone:u=>pow(1-u,.85)*(.75+.25*smooth(0,.15,u))+.03,spire:u=>pow(1-u,.7)*(.8+.2*smooth(0,.1,u))+.03,tall:u=>pow(1-u,.5)*(.55+.45*min(1,u*4)),old:u=>pow(1-u,.35)*(.45+.55*min(1,u*3)),crown:u=>pow(sin(PI*(.12+.86*u)),.7),flame:u=>pow(sin(PI*(.16+.8*u)),.8)};
function conifer(s,r){
  const rs=()=>r()*2-1,h=s.h,tubes=[],leaves=[],cards=[],N=16,cut=s.top==='broken'?.9:s.top==='snapped'?.82:1,tr=[],tR=[],y1=h*cut,wood=bk(s.bark,s.tint),lw=s.limbBark?bk(...s.limbBark):wood;
  {let x=0,z=0,dx=rs()*s.sweep,dz=rs()*s.sweep;for(let i=0;i<=N;i++){const t=i/N;tr.push([x,-.45+t*(y1+.45),z]);tR.push((s.r-.012)*pow(1-t*cut,.82)+.012);dx+=rs()*s.sweep*.7;dz+=rs()*s.sweep*.7;dx*=.9;dz*=.9;x+=dx*h/N;z+=dz*h/N}
    if(s.top==='nod'){const a=r()*TAU;for(let k=0;k<4;k++){const p=tr[N];tr.push([p[0]+cos(a)*.22*(k+1),p[1]+.34-.2*k,p[2]+sin(a)*.22*(k+1)]);tR.push(.016-.003*k);if(k<3)tr[N]=p}}}
  const at=y=>{const f=clamp((y+.45)/(y1+.45))*N,i=min(N-1,f|0);return{p:mid(tr[i],tr[i+1],f-i),r:lerp(tR[i],tR[i+1],f-i)}},hue=y=>s.tone?smooth(s.tone[0],s.tone[1],y/h):clamp(y/h);
  if(s.top==='snapped'){const p=tr[N],q=tR[N];tr.push(add(p,[rs()*q,q*1.1,rs()*q]),add(p,[rs()*q*1.4,q*2.6,rs()*q*1.4]));tR.push(q*.55,.01)}
  tubes.push({P:tr,R:tR,W:tr.map(p=>clamp(p[1]/h)*.5),T:tr.map(p=>hue(p[1])),ph:0,code:wood,bs:s.bs,stem:1});
  const leafy=!s.snag,wt=(y,f)=>lerp(.08+y/h*.42,.34+y/h*.5,f),spray=(o,u,sd,w,hh,ao,y,f,ph,rad,droop,m)=>{const n=cross(sd,u);const k=n[1]<0?-1:1;leaves.push({o,u,s:sd,w,h:hh,l:s.leafCode,wt:wt(y,f),ph,ao,n:unit([n[0]*k*.8+rad[0]*.5,n[1]*k*.8+.18,n[2]*k*.8+rad[2]*.5]),droop,m})};
  const limb=(y,a,L,u)=>{ // a limb, its side shoots and its needles
    const t=at(y),e=lerp(s.ang0,s.ang1,u)+rs()*.12,tn=Math.tan(clamp(e,-1.2,1.35)),ca=cos(a),sa=sin(a),run=L*cos(e),bend=rs()*.14,ph=(a*3+y*1.7)%TAU,n=L>1.2?6:4,P=[],rad=[ca,0,sa],sg=s.sag*(1-u*.75),pos=f=>[t.p[0]+ca*run*f-sa*bend*L*f*f,t.p[1]+(y-t.p[1])+run*min(tn,4)*f-sg*L*f*f+s.up*L*f*f*f,t.p[2]+sa*run*f+ca*bend*L*f*f],dir=f=>unit(sub(pos(f+.04),pos(f-.04)));
    for(let i=0;i<=n;i++)P.push(pos(i/n));const r0=min(t.r*.5,.010+L*s.lr);tubes.push({P,R:P.map((_,i)=>lerp(r0,.006,pow(i/n,.8))),W:P.map((_,i)=>wt(y,i/n)),T:P.map(()=>hue(y)),ph,code:lw,bs:s.bs*.5});
    if(!leafy){if(r()<.5)for(let k=0;k<2;k++){const f=.35+r()*.5,d=unit(add(dir(f),[rs(),rs()*.5,rs()],.8)),l=L*.35*r()+.15;tubes.push({P:[pos(f),add(pos(f),d,l*.5),add(pos(f),add(d,[rs()*.3,-.1,rs()*.3]),l)],R:[.012,.009,.004],W:[0,1,2].map(q=>wt(y,f+q*.1)),T:[1,1,1],ph,code:lw,bs:.4,small:1})}return}
    const sh=(.76+.24*u),C=s.card,thin=s.thin||1;
    // near: a tip and pairs of side shoots; far: the whole limb as one or two sprays
    {const d=dir(.5),sd=unit(cross(d,UP)),o=pos(.06),w=min(L*.78,2.6);
      if(L>.8){const z=L*.68,e=dir(.8);spray(pos(.43),e,turn(unit(cross(e,UP)),e,rs()*.5),z*.86,z,sh,y,.85,ph,rad,.07,2); // middle distance: the tip, and a shoot to either side, drooping
        for(const q of[1,-1]){const f=.10+r()*.16,v=unit(add(turn(dir(f),UP,q*(.62+r()*.25)),UP,-.16-.12*r())),k=L*(.60+.18*r());spray(pos(f),v,turn(unit(cross(v,UP)),v,q*(.2+r()*.35)),k*.84,k,sh*.72,y,.5,ph+q,rad,.10,2)}}
      else spray(o,d,turn(sd,d,rs()*.45),w,L*1.02,sh*.85,y,.5,ph,rad,.05,2);if(s.hangs)spray(add(pos(.12),UP,.06),unit([d[0]*.25,-1,d[2]*.25]),unit(add(d,[0,-d[1],0])),L*.86,L*.30+.35,sh*.6,y,.5,ph+2,rad,0,2);spray(o,d,sd,w*1.1,L*1.1,sh*.8,y,.5,ph,rad,0,4)}
    if(s.mode==='tuft'){const m=2+(L*2.2|0);for(let k=0;k<m;k++){const f=m>1?lerp(.38,.97,k/(m-1)):1,q=k&1?1:-1,d=dir(min(f,.95));let v=f>.93?d:unit(add(turn(d,UP,q*(.6+r()*.3)),UP,.3+r()*.3));const z=C*(.75+.4*r())*(f>.93?1.1:.9),sd=unit(cross(v,UP));for(const roll of[rs()*.3,1.45+rs()*.3])spray(add(pos(f),v,-z*.22),v,turn(sd,v,roll),z*.86,z,sh*(.5+.5*f),y,f,ph+k,rad,-.04,1)}return}
    if(s.mode==='plate'){const m=3+(L*2.3|0);for(let k=0;k<m;k++){const f=lerp(.3,.98,k/(m-1)),q=k&1?1:-1,d=dir(min(f,.95)),v=f>.95?d:unit(add(turn(d,UP,q*(.7+r()*.35)),UP,.05+r()*.2)),z=C*(.7+.5*r()),sd=unit(cross(v,UP));spray(add(pos(f),v,-z*.15),v,turn(sd,v,rs()*.35),z*.95,z,sh*(.45+.55*f),y,f,ph+k,rad,.05,1);if(k%3===0)spray(add(pos(f),v,-z*.1),unit(add(v,UP,.7)),turn(sd,v,rs()*.4),z*.7,z*.7,sh*(.5+.5*f),y,f,ph+k,rad,0,1)}return}
    const z0=min(C*1.12,max(.35,L*.55)),f0=max(.15,1-z0*.9/L);{const d=dir(min(.9,f0+.2));spray(pos(f0),d,turn(unit(cross(d,UP)),d,rs()*.25),z0*.84,z0,sh,y,.9,ph,rad,.10,1)}
    const step=C*.40/L;let k=0;for(let f=.13+r()*.08;f<.9;f+=step*(.8+.4*r()),k++){if(r()>thin)continue;const q=k&1?1:-1,d=dir(f),z=clamp((1-f)*L*.62+.28,.3,C)*(.8+.4*r()),v=unit(add(turn(d,UP,q*(1.02-.35*f+rs()*.14)),UP,-.16-.1*r()+u*.2)),sd=unit(cross(v,UP));spray(pos(f),v,turn(sd,v,q*(.22+rs()*.3)),z*.84,z,sh*(.34+.66*pow(f,.8)),y,f,ph+k,rad,.14,1)}
    for(let k=0;k<(s.hangs||0)&&L>.9;k++){const f=lerp(.28,.85,(k+r())/s.hangs),d=dir(f),z=(.35+.3*r())*min(1.2,L*.45)+.12;spray(add(pos(f),UP,.04),unit([d[0]*.35,-1,d[2]*.35]),unit(add(d,[0,-d[1],0])),z*.9,z*1.25,sh*(.4+.4*f),y,f,ph+k,rad,0,1)}
  };
  const pr=PROF[s.prof];let y=s.start*h,k=0;while(y<y1*.985){const u=(y/h-s.start)/(1-s.start),n=max(2,Math.round(s.per+rs()*.9)),b=k*2.4+r();for(let i=0;i<n;i++){if(r()<s.gap)continue;const L=s.len*pr(clamp(u))*(.72+.5*r());if(L>.1)limb(y+rs()*.3*s.step,b+i/n*TAU+rs()*.35,L,u)}y+=s.step*(1.15-.55*u)*(.8+.4*r());k++}
  if(leafy){const n=s.top==='broken'?3:1;for(let j=0;j<n;j++){const p=n>1?add(tr[N],[rs()*.8,-.3-rs(),rs()*.8]):tr[tr.length-1],z=n>1?2.6+r()*2.4:min(1.15,h*.06+.2);for(let k=0;k<3;k++){const a=k*1.05+j;leaves.push({o:add(p,UP,-z*.62),u:unit([rs()*.08,1,rs()*.08]),s:[cos(a),0,sin(a)],n:unit([-sin(a),.6,cos(a)]),w:z*.42,h:z,ao:1,wt:.86,ph:0,droop:0,l:s.leafCode,m:7})}if(n>1)tubes.push({P:[add(p,UP,-z),add(p,UP,z*.2)],R:[.12,.02],W:[.5,.5],T:[1,1],ph:0,code:lw,bs:.6})}}
  for(let k=0;k<s.dead;k++)stub(tubes,at(lerp(s.h>30?6:1.3,max(1.6,s.start*h),r())).p,at(2).r*.6,r,h,s,s.h>30?1.9:1);
  if(s.moss)for(let k=0;k<s.moss;k++){const l=tubes[1+(r()*(tubes.length-1-s.dead)|0)],i=1+(r()*(l.P.length-1)|0),a=r()*TAU,z=.6+r()*1.1;if(l.stem)continue;leaves.push({o:add(l.P[i],[0,-z*1.5,0]),u:[0,1,0],s:[cos(a),0,sin(a)],w:z*.6,h:z*1.5,l:pk(LEAF.MOSS,'moss'),wt:.5,ph:l.ph,ao:.85,n:unit([rs(),.4,rs()]),droop:0,hang:1})}
  return{tubes,leaves,h};
}
// How much open sky each spray sees past its neighbours. This is what gives a crown its dark hollows and bright shoulders,
// the same at any distance.
function hollows(L){
  const G=new Map(),key=(x,y,z)=>(x+99)*40000+(y+9)*200+z+99,occ=L.filter(c=>!c.hang&&(!c.m||c.m&1)),st=max(1,Math.round(occ.length/1100)),f=v=>Math.floor(v/1.7);
  for(let i=0;i<occ.length;i+=st){const c=occ[i],p=add(c.o,c.u,c.h*.5),k=key(f(p[0]),f(p[1]),f(p[2]));let a=G.get(k);if(!a)G.set(k,a=[]);a.push(p[0],p[1],p[2],c.w*c.h*.42*st)}
  for(const c of L){const p=add(c.o,c.u,c.h*.5),n=c.n,x=f(p[0]),y=f(p[1]),z=f(p[2]);let s=0;
    for(let i=-1;i<2;i++)for(let j=-1;j<2;j++)for(let k=-1;k<2;k++){const a=G.get(key(x+i,y+j,z+k));if(a)for(let q=0;q<a.length;q+=4){const dx=a[q]-p[0],dy=a[q+1]-p[1],dz=a[q+2]-p[2],e=dx*n[0]+dy*n[1]+dz*n[2];if(e<=0)continue;const r=dx*dx+dy*dy+dz*dz;if(r<5.8)s+=a[q+3]*e/((r+.25)*sqrt(r+.01))}}
    c.ao*=lerp(.2,1,Math.exp(-s*.42))}
}
// ---------------------------------------------------------------- meshes
const CUT=[.0062,.026,.065],GAP=[1.3,2.6,4.2],ANG=[.2,.42,.6];
export function growTree(i,seed=0){
  const s=TREES[i],t=(s.k==='b'?broadleaf:conifer)(s,rng(1000+i*97+seed)),shaded=hollows(t.leaves),ra=rng(i*31+7),nr=s.roots??(s.k==='c'&&s.h>6?6:0),ax=Array.from({length:nr},(_,k)=>(k+(ra()-.5)*.6)/nr*TAU),fy=s.flareY||s.r*1.5+.18;
  const lobe=(x,z,y)=>{const a=Math.atan2(z,x),f=s.flare*Math.exp(-max(0,y)/fy);let q=0;for(const e of ax)q+=pow(max(0,cos(a-e)),10);return 1+f*(.3+.75*q)+(s.flute||0)*max(0,1-y/(s.h*.16))*(sin(a*5+1)*.15+sin(a*3+4)*.12)};
  return[0,1,2].map(lod=>{const m=new Mesh(),r=rng(3+i);
    for(const c of t.tubes){const r0=c.R[c.stem?0:min(1,c.R.length-1)];if(!c.stem&&(r0<CUT[lod]||(c.small&&lod)))continue;let{P,R,W,T}=c;
      if(c.stem){ // more rings where the trunk spreads into its roots
        const e=lod?[0,.5,1.4]:[-.2,0,.1,.22,.38,.6,.9,1.3,1.9,2.8];const Q={P:[P[0]],R:[R[0]],W:[W[0]],T:[T[0]]};let k=0;for(let j=1;j<P.length;j++){while(k<e.length&&e[k]*fy*1.6<P[j][1]){const y=e[k]*fy*1.6,f=(y-P[j-1][1])/(P[j][1]-P[j-1][1]);if(f>.03&&f<.97){Q.P.push(mid(P[j-1],P[j],f));Q.R.push(lerp(R[j-1],R[j],f));Q.W.push(lerp(W[j-1],W[j],f));Q.T.push(s.tone?smooth(s.tone[0],s.tone[1],y/s.h):lerp(T[j-1],T[j],f))}k++}Q.P.push(P[j]);Q.R.push(R[j]);Q.W.push(W[j]);Q.T.push(T[j])}({P,R,W,T}=Q)}
      const keep=[0],low=c.stem?fy*4.5:-9;for(let j=1;j<P.length-1;j++){const l=P[keep[keep.length-1]],g=sqrt(d2(P[j],l)),a=unit(sub(P[j],l)),b=unit(sub(P[j+1],P[j]));if(P[j][1]<low||g>GAP[lod]*(R[j]<.03?.7:1)||Math.acos(clamp(dot(a,b),-1,1))>ANG[lod]*(R[j]<.02?1.5:1))keep.push(j)}keep.push(P.length-1);
      const k=a=>keep.map(j=>a[j]),q=R[0],sd=c.stem?[q>.5?26:q>.12?18:10,q>.5?12:8,q>.3?6:4][lod]:lod===0?(q>.25?12:q>.12?9:q>.05?7:q>.02?5:3):lod===1?(q>.12?6:q>.05?4:3):3;
      m.tube(k(P),k(R),k(W),k(T),sd,c.code,c.bs,c.ph,c.stem?lobe:null)}
    if(lod===0&&s.k==='b'&&nr||lod===0&&s.h>30)for(const e of ax){ // roots: they leave the trunk high, meet the ground, wander along it half buried, and dive. A negative wind weight tells the shader to lay them on the slope
      const q=s.r*(.55+.3*ra()),L=s.r*(s.h>30?1.7+1.3*ra():3.2+2.6*ra())+.5,w=(ra()-.5)*.6,o=ra()*TAU,F=[0,.1,.2,.32,.45,.6,.8,1],R=f=>q*(1-f*.82)*.62,
        p=f=>{const a=e+w*f*f+.16*f*sin(f*8+o),l=s.r*.55+L*f;return[cos(a)*l,(s.r*1.1+.05)*Math.exp(-f*8)+R(f)*(.35-1.75*f*f+.25*sin(f*11+o)*f)-.10*f,sin(a)*l]};
      m.tube(F.map(p),F.map(R),F.map(f=>-smooth(.02,.34,f)),F.map(()=>0),7,bk(s.bark,s.tint),s.bs*.6,0)}
    const g=[1,1.34,2.7][lod],kp=[1,.50,.10][lod]; // the last one only ever casts far shadows
    for(const c of t.leaves){let z=1;if(c.m){if(!(c.m&(1<<lod)))continue}else{if(r()>kp)continue;z=c.hang?1:g}m.card(z>1?add(c.o,c.u,-(z-1)*c.h*.4):c.o,c.u,c.s,c.w*z,c.h*z,c.l,c.wt,c.ph,c.ao,c.n,lod===0?2:1,c.droop)}
    return m.done()});
}

// ---------------------------------------------------------------- understory and props, in the order of T in species.js
// a scanned mesh, already simplified: x,y,z in mm, normal, uv
const scanned=(q,code,sway)=>{const m=new Mesh(),d=q.v;for(let i=0;i<d.length;i+=8){const x=d[i]/1000,y=d[i+1]/1000,z=d[i+2]/1000;m.v(x,y,z,d[i+3],d[i+4],d[i+5],d[i+6]/4096,d[i+7]/4096,code,sway*max(0,y),Math.atan2(z,x)*2,sway?clamp(.45+hypot(x,z)):1)}m.i=q.i;return m.done()};
const pipe=(m,P,R,sides,code,bs,w=[0,0],ph=0)=>m.tube(P,R,P.map((_,i)=>lerp(w[0],w[1],i/(P.length-1))),P.map(()=>1),sides,code,bs,ph);
export const farBoulder=scan=>scanned(scan.boulderlo,bk(BARK.BOULDER),0);
export function growProps(scan){
  const out=[];out.push(scanned(scan.fern0,pk(LEAF.FERN,'fern'),.9),scanned(scan.fern1,pk(LEAF.FERN,'fern'),.9));
  const shrub=seed=>{const r=rng(seed),m=new Mesh();for(let i=0;i<9;i++){const a=r()*TAU,e=.5+r()*.8,d=[cos(a)*cos(e),sin(e),sin(a)*cos(e)];pipe(m,[[0,-.05,0],add([0,0,0],d,.5),add([0,.1,0],d)],[.022,.014,.006],4,bk(BARK.SPRUCE,'twig'),.3,[.1,.5],i);
      for(let k=0;k<6;k++){const u=unit([r()-.5,r()*.7+.1,r()-.5]),p=add([(r()-.5)*.4,0,(r()-.5)*.4],d,.45+r()*.6),s=unit(cross(u,[r()-.5,r()-.5,r()-.5]));m.card(p,u,s,.5,.5,seed===5?pk(LEAF.SHRUB,'shrub'):pk(LEAF.SPRIG,'shrub'),.5,i,.35+.65*clamp(hypot(...p)),unit(add(unit(p),UP,.5)),2,.1)}}return m.done()};
  out.push(shrub(5),shrub(9));
  ['rock0','rock1','rock2'].forEach((k,i)=>out.push(scanned(scan[k],bk([BARK.ROCK,BARK.ROCKS,BARK.ROCK2][i]),0)));
  out.push(scanned(scan.log,bk(BARK.LOG),0));
  {const m=new Mesh(),r=rng(8);for(let i=0;i<9;i++){const e=i*2.4,q=.16+.30*Math.sqrt(i)*(.7+.6*r()),a=r()*TAU,l=.05+.13*r(),z=(1.85-.9*q)*(.72+.42*r());m.card([cos(e)*q,-.12,sin(e)*q],unit([cos(e)*l+(r()-.5)*.1,1,sin(e)*l+(r()-.5)*.1]),[cos(a),0,sin(a)],z*(.52+.26*r()),z,pk(LEAF.REED,'reed'),.55,i,.9,unit([-sin(a)*.5,.8,cos(a)*.5]),3,.10+.10*r())}out.push(m.done())}
  {const m=new Mesh(),r=rng(12);for(let i=0;i<6;i++){const a=r()*TAU,d=i?.35+r()*.7:0,z=.34+r()*.4,t=r()*TAU;m.card([cos(a)*d-cos(t)*z/2,.004*i,sin(a)*d-sin(t)*z/2],[cos(t),0,sin(t)],[-sin(t),0,cos(t)],z,z,pk(LEAF.LILY,'lily'),0,0,1,UP)}
    for(let k=0;k<2;k++)m.card([.12,0,.05],unit([k?.4:-.4,.9,.1]),unit([.1,0,1]),.2,.2,pk(LEAF.FLOWER,'flower'),0,0,1,UP);out.push(m.done())}
  const box=(m,c,s,code)=>{const F=[[1,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]];for(const n of F){const a=[n[1]||n[2]?1:0,0,n[0]?1:0],b=cross(n,a),q=[],lg=s[1]>s[0]&&s[1]>s[2];for(const[i,j]of[[-1,-1],[1,-1],[1,1],[-1,1]]){const p=[0,1,2].map(k=>c[k]+(n[k]+a[k]*i+b[k]*j)*s[k]/2);q.push(m.v(...p,...n,(lg?p[0]+p[2]:p[2]+p[1])*1.1,(lg?p[1]:p[0])*.55+.3,code,0,0,1))}m.i.push(q[0],q[1],q[2],q[0],q[2],q[3])}},W=bk(BARK.WOOD);
  {const m=new Mesh();box(m,[0,-.03,0],[2.05,.06,.3],W);out.push(m.done())}
  {const m=new Mesh();pipe(m,[[0,-2.2,0],[0,.12,0]],[.08,.075],8,W,.4);out.push(m.done())}
  {const m=new Mesh();box(m,[0,.72,0],[.09,1.5,.09],W);box(m,[.13,1.42,0],[.36,.05,.06],W);box(m,[.27,1.31,0],[.13,.2,.13],bk(BARK.GLOW));box(m,[.27,1.43,0],[.2,.035,.2],W);out.push(m.done())}
  out.push(scanned(scan.stump,bk(BARK.STUMP),0),scanned(scan.boulder,bk(BARK.BOULDER),0));
  // fallen branches, a thin fallen trunk, cypress knees, bilberry
  const fallen=(seed,L,r0,code,twigs)=>{const r=rng(seed),rs=()=>r()*2-1,m=new Mesh(),P=[];let d=unit([1,.02,rs()*.2]),p=[-L/2,r0*.6,0];for(let i=0;i<9;i++){P.push(p);d=unit(add(d,[0,rs()*.10-p[1]*.35,rs()*.22]));p=add(p,d,L/8)}pipe(m,P,P.map((_,i)=>lerp(r0,r0*.16,i/8)),7,code,.5);
    for(let k=0;k<twigs;k++){const f=.18+.8*(k+r()*.6)/twigs,i=min(7,f*8|0),o=mid(P[i],P[i+1],f*8-i),q=k&1?1:-1,l=L*(.12+.2*r())*(1.15-f*.6);let e=unit([.75,.18+.35*r(),q*(.5+r()*.6)]),a=o;const Q=[o];for(let j=0;j<4;j++){a=add(a,e,l/4);a[1]=max(a[1],.012);Q.push(a);e=unit(add(e,[rs()*.25,-.18,rs()*.35]))}const t=r0*.42*(1.1-f*.6);pipe(m,Q,[t,t*.8,t*.6,t*.4,t*.2],4,code,.4);
      if(l>.3)for(let j=1;j<4;j++){const z=unit([.6+r()*.4,.2*rs(),(j&1?1:-1)*(.4+r()*.5)]),y=add(Q[j],z,l*.3);y[1]=max(y[1],.01);pipe(m,[Q[j],y],[t*.4,t*.12],3,code,.4)}}return m.done()};
  out.push(fallen(21,2.7,.045,bk(BARK.SPRUCE,'twig'),9),fallen(34,1.9,.030,bk(BARK.OAK),7),fallen(47,8.5,.115,bk(BARK.PINE,'silver'),12));
  {const m=new Mesh(),r=rng(6);for(let i=0;i<8;i++){const a=r()*TAU,d=.2+r()*1.3,h=.18+r()*r()*.75,x=cos(a)*d,z=sin(a)*d,w=.07+h*.12;pipe(m,[[x,-.3,z],[x,0,z],[x+.02,h*.45,z],[x+.04*r(),h*.85,z],[x+.04,h,z]],[w*1.7,w*1.3,w*.85,w*.55,w*.12],7,bk(BARK.CYPRESS),.5)}out.push(m.done())}
  {const m=new Mesh(),r=rng(19);for(let i=0;i<15;i++){const a=r()*TAU,d=sqrt(r())*.5,u=unit([(r()-.5)*1.1,1,(r()-.5)*1.1]),z=.24+r()*.2,t=r()*TAU,p=[cos(a)*d,-.03,sin(a)*d];m.card(p,u,unit(cross(u,[cos(t),0,sin(t)])),z*1.1,z,pk(LEAF.SPRIG,'heath'),.4,i,.75,unit([p[0]*.7,1,p[2]*.7]),1,0)}out.push(m.done())}
  return out;
}

// ---- small things scattered on the ground around the camera (placed on the GPU)
const inst=(p,n,ix,c)=>{const g=new THREE.InstancedBufferGeometry();g.setAttribute('position',new THREE.Float32BufferAttribute(p,3));if(n)g.setAttribute('normal',new THREE.Float32BufferAttribute(n,3));if(c)g.setAttribute('aC',new THREE.Float32BufferAttribute(c,1));g.setIndex(ix);return g};
export function bladeGeometry(seg){
  const p=[],i=[];for(let k=0;k<=seg;k++){const t=k/seg;p.push(-1,t,0,1,t,0)}
  for(let k=0;k<seg;k++){const a=k*2;i.push(a,a+1,a+2,a+1,a+3,a+2)}return inst(p,null,i);
}
export function sheetGeometry(nx,ny){const p=[],ix=[];for(let j=0;j<=ny;j++)for(let i=0;i<=nx;i++)p.push(i/nx*2-1,0,j/ny*2-1);for(let j=0;j<ny;j++)for(let i=0;i<nx;i++){const a=j*(nx+1)+i;ix.push(a,a+nx+1,a+1,a+1,a+nx+1,a+nx+2)}return inst(p,null,ix)}
const lathe=(prof,sides,c)=>{const p=[],n=[],ix=[],cc=[];prof.forEach(([r,y,k],i)=>{const a=prof[Math.max(0,i-1)],b=prof[Math.min(prof.length-1,i+1)],dx=b[0]-a[0],dy=b[1]-a[1],l=Math.hypot(dx,dy)||1;for(let j=0;j<=sides;j++){const t=j/sides*6.28318;p.push(Math.cos(t)*r,y,Math.sin(t)*r);n.push(Math.cos(t)*dy/l,-dx/l,Math.sin(t)*dy/l);cc.push(k)}});
  for(let i=0;i<prof.length-1;i++)for(let j=0;j<sides;j++){const a=i*(sides+1)+j;ix.push(a,a+sides+1,a+1,a+1,a+sides+1,a+sides+2)}return[p,n,ix,cc]};
export function debrisGeometry(kind){
  const r=rng(40+kind.length);
  if(kind==='twig'){const m=new Mesh(),a=[[-.5,.02,0],[-.2,.035,.035],[.12,.03,-.02],[.5,.045,.05]];pipe(m,a,[.016,.014,.011,.004],5,0,.1);pipe(m,[a[1],[-.02,.07,.14],[.1,.08,.24]],[.009,.007,.003],4,0,.1);return inst(m.p,m.n,m.i,m.p.filter((_,i)=>i%3===0).map(()=>0))}
  if(kind==='stone'){const g=new THREE.IcosahedronGeometry(1,1),q=g.attributes.position,nz=new Noise(9),p=[],n=[],ix=[];for(let i=0;i<q.count;i++){const v={x:q.getX(i),y:q.getY(i),z:q.getZ(i)};const s=1+nz.fbm(v.x*1.2+3,v.y*1.2+v.z,3)*.45;n.push(v.x,v.y*1.5,v.z);p.push(v.x*s,v.y*s*.62,v.z*s*.8);ix.push(i)}return inst(p,n,ix,p.filter((_,i)=>i%3===0).map(()=>0))}
  if(kind==='mushroom')return inst(...lathe([[.13,0,0],[.1,.25,0],[.09,.62,0],[.1,.66,.4],[.42,.60,.45],[.5,.64,1],[.46,.8,1],[.32,.94,1],[.14,1.02,1],[0,1.04,1]],7));
  if(kind==='cone'){const prof=[];for(let i=0;i<=11;i++){const t=i/11,w=Math.sin(Math.pow(t,.8)*3.05+.05)*.36;prof.push([Math.max(.01,w*(i%2?1.12:.8)),t,i%2?1:0])}return inst(...lathe(prof,7))}
  // clover / wood sorrel: three folded hearts on a stem
  const p=[],n=[],ix=[],c=[];const v=(x,y,z,nx,ny,nz,k)=>{p.push(x,y,z);n.push(nx,ny,nz);c.push(k);return p.length/3-1};
  const a=v(-.02,0,0,0,.3,1,0),b=v(.02,0,0,0,.3,1,0),d=v(-.015,1,0,0,.3,1,.3),e=v(.015,1,0,0,.3,1,.3);ix.push(a,b,d,b,e,d);
  for(let k=0;k<3;k++){const t=k*2.0944+.3,X=[Math.cos(t),Math.sin(t)],Y=[-X[1],X[0]],P=(u,w,h,nw,q)=>v(X[0]*u+Y[0]*w,1+h,X[1]*u+Y[1]*w,Y[0]*nw,1,Y[1]*nw,q);const o=P(.02,0,0,0,.35),m=P(.4,0,-.05,0,.55),l1=P(.32,.27,.07,-.5,1),l2=P(.52,.2,.03,-.4,1),r1=P(.32,-.27,.07,.5,1),r2=P(.52,-.2,.03,.4,1);ix.push(o,m,l1,l1,m,l2,o,r1,m,r1,r2,m)}
  return inst(p,n,ix,c);
}
