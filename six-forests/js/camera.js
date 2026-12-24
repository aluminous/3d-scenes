// A director that composes and cuts shots, plus walking and flying by hand.
import * as THREE from 'three';
import {clamp,lerp,smooth,rng} from './noise.js';
import {BIOMES,HALF} from './world.js';
import {TREES,NT,T} from './species.js';
const V=(x=0,y=0,z=0)=>new THREE.Vector3(x,y,z);
const TR=TREES.map(t=>t.r*(t.stems?1.9:1.15)+.03);

export class Rig{
  constructor(el){
    this.pos=V(0,20,0);this.yaw=0;this.pitch=0;this.roll=0;this.focal=28;this.f=4;this.focus=12;this.black=1;this.mode='tour';this.vel=V();this.keys={};this.stick=[0,0];
    this.lens={focal:28,f:4};this.shot=null;this.tour={b:0,k:0};this.r=rng(5);this.caption='';this.bob=0;this.lookV=[0,0];this.manualFocus=0;
    let id=null,x=0,y=0,mv=0,t0=0;
    el.addEventListener('pointerdown',e=>{if(id!==null)return;id=e.pointerId;x=e.clientX;y=e.clientY;mv=0;t0=performance.now();el.setPointerCapture(id)});
    el.addEventListener('pointermove',e=>{if(e.pointerId!==id)return;const dx=e.clientX-x,dy=e.clientY-y;x=e.clientX;y=e.clientY;mv+=Math.abs(dx)+Math.abs(dy);if(mv<5)return;
      if(this.mode==='tour')this.take('walk');const k=.0042*Math.min(1.4,28/this.focal);this.lookV[0]+=dx*k;this.lookV[1]+=dy*k});
    const up=e=>{if(e.pointerId!==id)return;id=null;if(e.type==='pointerup'&&mv<5&&performance.now()-t0<400){const r=el.getBoundingClientRect();this.onTap?.((e.clientX-r.left)/r.width*2-1,1-(e.clientY-r.top)/r.height*2)}};
    el.addEventListener('pointerup',up);el.addEventListener('pointercancel',up);
    el.addEventListener('wheel',e=>{e.preventDefault();if(this.mode==='tour')this.take('walk');this.lens.focal=clamp(this.lens.focal*Math.exp(-e.deltaY*.001),14,135);this.onLens?.()},{passive:false});
    const K={KeyW:'f',ArrowUp:'f',KeyS:'b',ArrowDown:'b',KeyA:'l',ArrowLeft:'l',KeyD:'r',ArrowRight:'r',KeyE:'u',Space:'u',KeyQ:'d',ShiftLeft:'s',ShiftRight:'s'};
    addEventListener('keydown',e=>{if(e.target.closest?.('input,button,select')&&e.code!=='KeyW'&&!e.code.startsWith('Key'))return;if(e.metaKey||e.ctrlKey||e.altKey||e.target.type==='text')return;const k=K[e.code];if(!k)return;e.preventDefault();this.keys[k]=1;if(this.mode==='tour'&&k!=='s')this.take(k==='u'||k==='d'?'fly':'walk')});
    addEventListener('keyup',e=>{const k=K[e.code];if(k)this.keys[k]=0});addEventListener('blur',()=>this.keys={});
  }
  setWorld(w){this.w=w;this.shot=null}
  take(m){const was=this.mode;this.mode=m;this.black=1;this.roll=0;this.vel.set(0,0,0);if(was==='tour'){this.lens.focal=clamp(this.focal,20,50);this.manualFocus=0;
      if(m==='walk'){const g=this.w.ground(this.pos.x,this.pos.z);if(this.pos.y-g>6||g<-.3){const p=this.w.trail[this.w.trailNear(this.pos.x,this.pos.z)];this.pos.set(p.x,p.y+1.7,p.z)}}}
    this.caption=m==='tour'?'':this.caption;if(m==='tour')this.shot=null;this.onMode?.(m)}
  dir(){const c=Math.cos(this.pitch);return V(Math.sin(this.yaw)*c,Math.sin(this.pitch),Math.cos(this.yaw)*c)}
  aim(p,k=1){const d=p.clone().sub(this.pos),y=Math.atan2(d.x,d.z),q=Math.atan2(d.y,Math.hypot(d.x,d.z));this.yaw=y;this.pitch=q}
  goto(b,L){this.tour.b=b;this.tour.k=0;if(this.mode==='tour'){this.shot=null;return}
    const s=this.w.sites[b],i=this.w.trailNear(s.x,s.z),p=this.w.trail[i];this.pos.set(p.x,p.y+(this.mode==='fly'?6:1.7),p.z);this.yaw=this.along(p,L)[1];this.pitch=.05;this.vel.set(0,0,0)}
  along(p,L){const a=p.a,t=Math.atan2(L.x,L.z),fwd=Math.cos(a-t)>=0;return[fwd?1:-1,fwd?a:a+Math.PI]} // walk toward the light
  trailAt(s){const T=this.w.trail,n=T.length;s=((s%n)+n)%n;const i=s|0,f=s-i,a=T[i],b=T[(i+1)%n];return V(lerp(a.x,b.x,f),lerp(a.y,b.y,f),lerp(a.z,b.z,f))}
  smoothTrail(s){const o=V();for(let k=-4;k<=4;k++)o.add(this.trailAt(s+k*1.2));return o.multiplyScalar(1/9)}
  pick(L,n=0){
    const w=this.w,t=this.tour,r=this.r,b=t.b,S=w.sites[b],T=w.trail,base=w.trailNear(S.x,S.z),s0=base+(r()-.5)*90,p0=T[((Math.round(s0)%T.length)+T.length)%T.length],[dr,yaw]=this.along(p0,L);
    const list=['dolly',['up','long','creep','glade','glade'][(r()*5)|0],r()<(this.dusk?.4:.25)&&w.shores[b].q>2?'shore':r()<(this.dusk?.95:.45)&&b!==0?'lake':'aerial'];if(b===4)list[1]=r()<.5?'creep':'long';const kind=t.force||list[t.k];t.force=null;
    const name=BIOMES[b].name;let sh;
    if(kind==='dolly')sh={d:13,t:'Trail dolly',focal:24,f:4,go:(u,sec)=>{const s=s0+dr*sec*1.15,p=this.smoothTrail(s),q=this.smoothTrail(s+dr*13);p.y+=1.75;q.y+=b===0?4.2:2.6;return[p,q,16]}};
    else if(kind==='creep')sh={d:11,t:'Low creep',focal:32,f:1.8,go:(u,sec)=>{const s=s0+dr*sec*.42,p=this.smoothTrail(s),q=this.smoothTrail(s+dr*7);const sd=V(Math.cos(yaw),0,-Math.sin(yaw));p.addScaledVector(sd,1.1);p.y=Math.max(w.ground(p.x,p.z),0)+.42;q.y+=.95;return[p,q,lerp(2.6,6,u)]}};
    else if(kind==='up')sh={d:11,t:'Canopy, looking up',focal:16,f:11,go:(u,sec)=>{const p=this.smoothTrail(s0);p.y+=1.5;const a=yaw+u*.7-.35,e=lerp(.62,1.12,smooth(0,1,u));return[p,p.clone().add(V(Math.sin(a)*Math.cos(e),Math.sin(e),Math.cos(a)*Math.cos(e)).multiplyScalar(20)),18]}};
    else if(kind==='long')sh={d:10,t:'Long lens',focal:72,f:2,go:(u,sec)=>{const p=this.smoothTrail(s0+dr*u*.8),q=this.smoothTrail(s0+dr*24);p.y+=1.6;q.y+=2.4;q.x+=lerp(-1.6,1.6,u);return[p,q,lerp(9,25,smooth(.25,.75,u))]}};
    else if(kind==='glade'){ // stand at the shaded edge of a clearing and look into the light
      const a=Math.atan2(L.x,L.z),e=clamp(Math.asin(clamp(L.y,0,1))*.62,.07,.40),at=(g,k,u)=>{const x=g.x-Math.sin(a+k)*g.r*.74+Math.cos(a)*(u-.5)*1.5,z=g.z-Math.cos(a+k)*g.r*.74-Math.sin(a)*(u-.5)*1.5;return V(x,Math.max(w.ground(x,z),0)+1.2,z)};
      const D=V(Math.sin(a),.02,Math.cos(a));let best=-1,g0,k0=0;for(const g of w.glades.slice(b*4,b*4+4))for(const k of[0,.5,-.5]){const p=at(g,k,.5);if(w.heightAt(p.x,p.z)<.4)continue;const q=Math.min(this.ray(p,D),50)*.5+Math.min(...[0,.5,1].map(u=>this.open(at(g,k,u),a)))*6+r()*12;if(q>best){best=q;g0=g;k0=k}}
      if(g0)sh={d:12,t:'Into the glade',focal:24,f:11,go:(u,sec)=>{const p=at(g0,k0,u);return[p,V(p.x+Math.sin(a)*20,p.y+Math.tan(e)*20,p.z+Math.cos(a)*20),8]}};
      else{t.force='up';return this.pick(L)}}
    else if(kind==='shore'){ // knee-deep among the boulders, looking along the bank to where the sky is brightest
      const o=w.shores[b],G=this.glow||L,out=V(Math.cos(o.a),0,Math.sin(o.a)),tries=[1,-1].flatMap(k=>{const D=V(-out.z*k,0,out.x*k).addScaledVector(out,.22).normalize();return[1.8,3.2,5,7.5].flatMap(q=>[15,10,5,0,-5,-10,-15].map(e=>{const p=V(o.x-out.x*q-D.x*e,0,o.z-out.z*q-D.z*e),y=w.heightAt(p.x,p.z),a=Math.atan2(D.x,D.z);p.y=Math.max(y,0)+1;let wet=0;for(const e of[-.5,-.25,0,.25,.5])for(const r of[4,8,14,24])wet+=w.heightAt(p.x+Math.sin(a+e)*r,p.z+Math.cos(a+e)*r)<-.05;return{D,p,wet,s:D.dot(G)*.8-Math.abs(wet-10)*.17-(wet<5?5:0)-Math.abs(e)*.03-q*.09-Math.max(y,0)+(o=>o<2?-9:Math.min(o,6)*.2)(Math.min(this.open(p,a,14),this.open(p.clone().addScaledVector(D,1.6),a,14)))}}))}).sort((p,q)=>q.s-p.s),{D,p:p0}=tries[n];
      sh={d:13,t:'Along the shore',focal:22,f:8,go:(u,sec)=>{const p=p0.clone().addScaledVector(D,u*1.6);p.y=Math.max(w.heightAt(p.x,p.z),0)+.95+u*.25;return[p,p.clone().add(V(D.x*20,3.4,D.z*20)),9]}}}
    else if(kind==='lake'){const a0=S.a+Math.PI+(r()-.5)*.7;sh={d:13,t:'Across the lake',focal:28,f:9,go:(u,sec)=>{const a=a0+u*.16,p=V(Math.cos(a)*38,1.05+u*.9,Math.sin(a)*38);return[p,V(S.x*.62,15+BIOMES[b].base*.3,S.z*.62),70]}}}
    else{const a0=r()*6.28,h=b===0?74:b===3?44:34,R=b===0?120:92;sh={d:14,t:'Aerial',focal:26,f:8,go:(u,sec)=>{const a=a0+u*.42,p=V(S.x+Math.cos(a)*R,0,S.z+Math.sin(a)*R);let g=0;for(let k=0;k<8;k++)g+=Math.max(0,w.heightAt(S.x+Math.cos(a0+k*.06)*R,S.z+Math.sin(a0+k*.06)*R))/8;p.y=g+h+u*7;return[p,V(S.x-Math.cos(a)*45,w.heightAt(S.x,S.z)+5,S.z-Math.sin(a)*45),90]}}}
    // a trunk or boulder in the lens: look for a better spot
    if(kind!=='aerial'&&n<6){let m=9;for(const u of[0,.25,.5,.75,1]){const[p,q]=sh.go(u,u*sh.d);m=Math.min(m,this.open(p,Math.atan2(q.x-p.x,q.z-p.z),6))}if(m<1.5){t.force=kind==='shore'&&n>1||n>3?'dolly':kind;return this.pick(L,n+1)}}
    sh.name=name;t.k++;if(t.k>=3){t.k=0;t.b=[1,4,3,0,5,2][b]} // next one round the lake
    sh.age=0;this.focal=sh.focal;this.f=sh.f;this.caption=name+', '+sh.t.toLowerCase();this.cut=true;return sh;
  }
  near(x,z,R,f){const c=this.w.cells,a=Math.max(0,(x-R+HALF)/c.size|0),b=Math.min(c.n-1,(x+R+HALF)/c.size|0),d=Math.max(0,(z-R+HALF)/c.size|0),e=Math.min(c.n-1,(z+R+HALF)/c.size|0);
    for(let j=d;j<=e;j++)for(let i=a;i<=b;i++){const q=j*c.n+i;for(let k=c.start[q];k<c.start[q+1];k++)f(c.data,k*8)}}
  // how far the view is clear of banks, boulders, trunks and low branches from p towards heading a, up to R metres
  open(p,a,R=10){let m=R;for(const e of[-.62,-.3,0,.3,.62])for(const d of[1.2,2.5,4,6,9])if(d<m&&this.w.heightAt(p.x+Math.sin(a+e)*d,p.z+Math.cos(a+e)*d)>p.y+.3+d*.45)m=d*.6; // a steep bank
    this.near(p.x,p.z,R+4,(D,k)=>{const ty=D[k+7];if(ty>=NT){const soft=ty===T.REED||ty===T.SHRUB||ty===T.SHRUB2;if(ty!==T.BOULDER&&!soft&&!(ty>=T.ROCK&&ty<=T.ROCK3))return;const r=D[k+3]*(soft?.7:1.25),x=D[k]-p.x,z=D[k+2]-p.z,d=Math.hypot(x,z),low=D[k+1]+D[k+3]*(soft?1.4:1)<p.y-.2;if(d<(low?r*.8:r+1.2))m=0;else if(!low){let q=Math.abs(Math.atan2(x,z)-a)%6.2832;if(q>Math.PI)q=6.2832-q;if(q<.6+Math.atan2(r,d))m=Math.min(m,d-r)}return}
    const t=TREES[ty],s=D[k+3],h=p.y-D[k+1]+.5,l=Math.floor(D[k+6])*.01*h,x=D[k]+Math.cos(D[k+4])*l-p.x,z=D[k+2]-Math.sin(D[k+4])*l-p.z,d=Math.hypot(x,z);if(d<1.1+TR[ty]*s){m=0;return}const low=(t.k==='b'?(t.y0||0):t.start)*t.h*s<h+1.5,w=low?t.cr*s*.8:TR[ty]*s*1.3;
    let q=Math.abs(Math.atan2(x,z)-a)%6.2832;if(q>Math.PI)q=6.2832-q;if(q<.72+Math.atan2(w,d))m=Math.min(m,Math.max(0,d-w))});return m}
  ray(o,d){let hit=220;for(let t=.6;t<220;t+=Math.max(.3,t*.035)){const x=o.x+d.x*t,y=o.y+d.y*t,z=o.z+d.z*t;if(y<Math.max(0,this.w.heightAt(x,z))){hit=t;break}}
    const h=Math.hypot(d.x,d.z);if(h>.05)this.near(o.x+d.x*25,o.z+d.z*25,45,(D,k)=>{const ty=D[k+7];if(ty>=NT)return;const r=TR[ty]*D[k+3],x=D[k]-o.x,z=D[k+2]-o.z,b=(x*d.x+z*d.z)/(h*h);if(b<0||b>hit)return;const e=(x-d.x*b)**2+(z-d.z*b)**2;if(e<r*r*1.6){const y=o.y+d.y*b-D[k+1];if(y<D[k+3]*TREES[ty].h*.6)hit=b-r}});
    return Math.max(.4,hit)}
  update(dt,sun,still){
    const w=this.w;if(!w)return;this.cut=false;
    if(this.mode==='tour'){
      if(!this.shot||this.shot.age>this.shot.d)this.shot=this.pick(sun);const s=this.shot;const u=clamp(s.age/s.d);const[p,q,fo]=s.go(u,s.age);this.pos.copy(p);this.aim(q);
      const h=s.age;this.yaw+=Math.sin(h*.61)*.0035;this.pitch+=Math.sin(h*.83+1)*.0028;this.roll=Math.sin(h*.47)*.0025;this.focus=fo;this.black=still?1:smooth(0,.7,s.age)*smooth(0,.6,s.d-s.age);if(!still)s.age+=dt;return}
    this.yaw-=this.lookV[0]*Math.min(1,dt*14);this.pitch=clamp(this.pitch+this.lookV[1]*Math.min(1,dt*14),-1.5,1.5);const k0=Math.max(0,1-dt*14);this.lookV[0]*=k0;this.lookV[1]*=k0;
    const K=this.keys,fwd=(K.f?1:0)-(K.b?1:0)-this.stick[1],rt=(K.r?1:0)-(K.l?1:0)+this.stick[0],fly=this.mode==='fly',sp=(fly?16:2.6)*(K.s?3.2:1);
    const d=this.dir();if(!fly){d.y=0;d.normalize()}const side=V(-Math.cos(this.yaw),0,Math.sin(this.yaw)),want=d.multiplyScalar(fwd).addScaledVector(side,rt);if(fly)want.y+=(K.u?1:0)-(K.d?1:0);
    if(want.length()>1)want.normalize();want.multiplyScalar(sp);this.vel.lerp(want,1-Math.exp(-dt*(fly?2.2:7)));this.pos.addScaledVector(this.vel,dt);
    const R=Math.hypot(this.pos.x,this.pos.z);if(R>640){this.pos.x*=640/R;this.pos.z*=640/R}
    const v=Math.hypot(this.vel.x,this.vel.z);
    if(!fly){this.near(this.pos.x,this.pos.z,3,(D,q)=>{const ty=D[q+7];const r=(ty<NT?TR[ty]:ty>=T.ROCK&&ty<=T.ROCK3||ty===T.BOULDER?.85:0)*D[q+3];if(!r)return;const m=r+.35,x=this.pos.x-D[q],z=this.pos.z-D[q+2],l=Math.hypot(x,z);if(l<m&&l>1e-4){this.pos.x=D[q]+x/l*m;this.pos.z=D[q+2]+z/l*m}});
      this.bob+=v*dt*2.1;const g=Math.max(w.ground(this.pos.x,this.pos.z),-1);const ty=g+1.7+Math.sin(this.bob*2)*.022*Math.min(1,v/2);this.pos.y+=(ty-this.pos.y)*(1-Math.exp(-dt*9));this.roll=Math.sin(this.bob)*.0022*Math.min(1,v/2)}
    else{this.pos.y=clamp(this.pos.y,Math.max(w.heightAt(this.pos.x,this.pos.z),0)+.6,330);this.roll=lerp(this.roll,-rt*.05,1-Math.exp(-dt*2))}
    this.focal=lerp(this.focal,this.lens.focal,1-Math.exp(-dt*8));this.f=this.lens.f;
    const fo=this.manualFocus||this.ray(this.pos,this.dir());this.focus=Math.exp(lerp(Math.log(this.focus),Math.log(fo),1-Math.exp(-dt*4)));
  }
}
