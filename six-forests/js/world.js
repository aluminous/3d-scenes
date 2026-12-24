// The land: heightfield, droplet erosion, biomes, lake, river, trail, and where every plant stands.
import {rng,Noise,clamp,lerp,smooth} from './noise.js';
import {TREES,NT,T} from './species.js';

export const N=1024,CELL=1.5,HALF=768,BN=512,BCELL=3;
export const BIOMES=[
  {id:'redwood',name:'Redwood',base:24,amp:20,color:'#5a6b3c'},
  {id:'maple',name:'Autumn maple',base:18,amp:17,color:'#c8642a'},
  {id:'birch',name:'Pine and birch',base:13,amp:10,color:'#b9b04a'},
  {id:'boreal',name:'Snowy spruce',base:46,amp:34,color:'#dfe6ea'},
  {id:'wetland',name:'Cypress swamp',base:1,amp:3,color:'#4f6a52'},
  {id:'blossom',name:'Cherry blossom',base:9,amp:10,color:'#e6a3b8'},
];
const RING=[3,0,1,4,5,2]; // order of the biomes around the lake

export async function generate(seed,step){
  const rand=rng(seed),nz=new Noise(seed),nb=new Noise(seed^0x5bd1e995);
  const turn=rand()*6.283;
  const sites=[];
  RING.forEach((b,k)=>{const a=turn+k*Math.PI/3+(rand()-.5)*.25,r=325+(rand()-.5)*50;sites[b]={x:Math.cos(a)*r,z:Math.sin(a)*r,a}});

  // ---- biome weights
  const bio=new Float32Array(BN*BN*6),w=new Float32Array(6);
  const biomeAt=(x,z,out)=>{
    const wx=x+nb.fbm(x*.006,z*.006,4)*95,wz=z+nb.fbm(x*.006+40,z*.006+9,4)*95;
    let s=0;for(let i=0;i<6;i++){const d=Math.hypot(wx-sites[i].x,wz-sites[i].z);out[i]=Math.exp(-d/17);s+=out[i]}
    if(s<1e-30){out.fill(0);let m=1e9,k=0;for(let i=0;i<6;i++){const d=Math.hypot(wx-sites[i].x,wz-sites[i].z);if(d<m){m=d;k=i}}out[k]=1;return}
    for(let i=0;i<6;i++)out[i]/=s;
  };
  for(let j=0;j<BN;j++)for(let i=0;i<BN;i++){biomeAt(i*BCELL-HALF,j*BCELL-HALF,w);bio.set(w,(j*BN+i)*6)}
  await step('Raising the hills');

  // ---- base height at half resolution
  let H=new Float32Array(BN*BN);
  for(let j=0;j<BN;j++)for(let i=0;i<BN;i++){
    const x=i*BCELL-HALF,z=j*BCELL-HALF,k=(j*BN+i)*6;let base=0,amp=0;
    for(let b=0;b<6;b++){base+=bio[k+b]*BIOMES[b].base;amp+=bio[k+b]*BIOMES[b].amp}
    const r=Math.hypot(x,z)+nz.fbm(x*.004,z*.004,3)*90;
    const rim=smooth(500,760,r);
    H[j*BN+i]=base+amp*(nz.fbm(x*.0065,z*.0065,5)*1.5+(nz.ridge(x*.005,z*.005,4)-.45)*.9)
      +rim*(38+Math.pow(nz.ridge(x*.0031+5,z*.0031,5),1.5)*185);
  }
  await step('Eroding valleys');
  await erode(H,rand,70000,step);

  // ---- river and trail as polylines
  const wet=sites[4],lakeR=88;
  const river=curve([{x:0,z:0},{x:Math.cos(wet.a+.35)*120,z:Math.sin(wet.a+.35)*120},{x:Math.cos(wet.a+.1)*215,z:Math.sin(wet.a+.1)*215},
    {x:wet.x+Math.cos(wet.a+1.57)*34,z:wet.z+Math.sin(wet.a+1.57)*34},{x:Math.cos(wet.a-.06)*450,z:Math.sin(wet.a-.06)*450},{x:Math.cos(wet.a+.05)*560,z:Math.sin(wet.a+.05)*560}],false,2);
  const ctl=[];
  RING.forEach((b,k)=>{ctl.push(sites[b]);
    const a0=sites[b].a;let a1=sites[RING[(k+1)%6]].a;if(a1<a0)a1+=Math.PI*2;
    for(const t of[.33,.67]){const a=lerp(a0,a1,t),r=305+(rand()-.5)*95;ctl.push({x:Math.cos(a)*r,z:Math.sin(a)*r})}});
  const trail=curve(ctl,true,1);
  const rd=field(river,75),td=field(trail,14);

  // ---- full-resolution height
  const h=new Float32Array(N*N);
  const bilin=(A,x,z)=>{const gx=clamp((x+HALF)/BCELL,0,BN-1.001),gz=clamp((z+HALF)/BCELL,0,BN-1.001),i=gx|0,j=gz|0,fx=gx-i,fz=gz-j,k=j*BN+i;
    return lerp(lerp(A[k],A[k+1],fx),lerp(A[k+BN],A[k+BN+1],fx),fz)};
  const bioAt=(x,z,b)=>{const i=clamp(Math.round((x+HALF)/BCELL),0,BN-1),j=clamp(Math.round((z+HALF)/BCELL),0,BN-1);return bio[(j*BN+i)*6+b]};
  const biomeAtCell=(x,z)=>{let m=0,k=0;for(let i=0;i<6;i++){const v=bioAt(x,z,i);if(v>m){m=v;k=i}}return k};
  const cub=(A,x,z)=>{ // Catmull-Rom, so the erosion grid never shows
    const gx=clamp((x+HALF)/BCELL,1,BN-3),gz=clamp((z+HALF)/BCELL,1,BN-3),i=gx|0,j=gz|0,fx=gx-i,fz=gz-j;
    const c=(a,b,c,d,t)=>b+.5*t*(c-a+t*(2*a-5*b+4*c-d+t*(3*(b-c)+d-a)));
    const q=o=>{const k=(j+o)*BN+i;return c(A[k-1],A[k],A[k+1],A[k+2],fx)};
    return c(q(-1),q(0),q(1),q(2),fz)};
  const wetness=new Float32Array(BN*BN);for(let i=0;i<BN*BN;i++)wetness[i]=bio[i*6+4];
  for(let j=0;j<N;j++)for(let i=0;i<N;i++){
    const x=i*CELL-HALF,z=j*CELL-HALF,r=Math.hypot(x,z);
    let y=cub(H,x,z)+nz.fbm(x*.07,z*.07,3)*.9;
    const ww=smooth(.35,.95,bilin(wetness,x,z))*(1-smooth(470,560,r));
    const bog=.35+nz.fbm(x*.045+7,z*.045,4)*2.3;
    y=lerp(y,bog,ww);
    const d=bilin(rd,x,z)+nz.fbm(x*.03,z*.03,2)*9;
    y=lerp(-2.6+smooth(3,14,d)*3.2,y,smooth(9,68,d));
    const lr=r+nz.fbm(x*.012+3,z*.012,4)*62;
    const shore=lerp(-8,.9,smooth(lakeR*.35,lakeR,lr));
    y=lerp(shore,y,smooth(lakeR*.9,lakeR+95,lr));
    h[j*N+i]=y;
  }
  const heightAt=(x,z)=>{const gx=clamp((x+HALF)/CELL,0,N-1.001),gz=clamp((z+HALF)/CELL,0,N-1.001),i=gx|0,j=gz|0,fx=gx-i,fz=gz-j,k=j*N+i;
    return lerp(lerp(h[k],h[k+1],fx),lerp(h[k+N],h[k+N+1],fx),fz)};
  // even out the footpath
  const M=trail.length,raw=trail.map(p=>heightAt(p.x,p.z));
  trail.forEach((p,i)=>{let s=0;for(let k=-14;k<=14;k++)s+=raw[(i+k+M)%M];p.y=s/29});
  for(let i=0;i<M;i++){const p=trail[i];p.wet=raw[i]<.85}
  const near=nearest(trail,14);
  for(let j=0;j<N;j++)for(let i=0;i<N;i++){
    const x=i*CELL-HALF,z=j*CELL-HALF,d=bilin(td,x,z);if(d>9)continue;
    const p=near(x,z);if(!p||p.y<1)continue;
    h[j*N+i]=lerp(h[j*N+i],p.y,smooth(8,2.2,d)*smooth(.9,1.6,p.y));
  }
  for(const p of trail)p.g=heightAt(p.x,p.z);
  // boardwalk where the path would be under water
  for(let i=0;i<M;i++){let m=false;for(let k=-3;k<=3;k++)if(trail[(i+k+M)%M].g<.62)m=true;trail[i].deck=m;trail[i].y=m?Math.max(1.05,trail[i].g+.1):trail[i].g}
  for(let q=0;q<3;q++){const ys=trail.map(p=>p.y);for(let i=0;i<M;i++)if(trail[i].deck){let s=0;for(let k=-4;k<=4;k++)s+=ys[(i+k+M)%M];trail[i].y=Math.max(s/9,trail[i].g+.06)}}
  await step('Sorting biomes');

  // ---- normals
  const nrm=new Uint8Array(N*N*4),hTex=new Float32Array(N*N);hTex.set(h);
  for(let j=0;j<N;j++)for(let i=0;i<N;i++){
    const l=h[j*N+Math.max(0,i-1)],r=h[j*N+Math.min(N-1,i+1)],u=h[Math.max(0,j-1)*N+i],d=h[Math.min(N-1,j+1)*N+i];
    const nx=(l-r)/(2*CELL),nzv=(u-d)/(2*CELL),q=1/Math.hypot(nx,1,nzv),k=(j*N+i)*4;
    nrm[k]=(nx*q*.5+.5)*255;nrm[k+1]=(nzv*q*.5+.5)*255;nrm[k+2]=clamp(1-bilin(td,i*CELL-HALF,j*CELL-HALF)/8)*255;nrm[k+3]=255;
  }
  const slopeAt=(x,z)=>{const e=1.5;return Math.hypot(heightAt(x+e,z)-heightAt(x-e,z),heightAt(x,z+e)-heightAt(x,z-e))/(2*e)};

  // ---- planting. Nothing is placed by hand: every tree, stone and fern below comes from the seed and the lie of the land
  const inst=[],occ=new Map(),canopy=new Float32Array(BN*BN),turnTo=(dx,dz)=>Math.atan2(-dz,dx);
  const okey=(x,z)=>((x+HALF)/8|0)*4096+((z+HALF)/8|0);
  const free=(x,z,r,k=1)=>{const cx=(x+HALF)/8|0,cz=(z+HALF)/8|0;
    for(let a=-1;a<=1;a++)for(let b=-1;b<=1;b++){const L=occ.get((cx+a)*4096+cz+b);if(L)for(const o of L){const q=o.r*k+r;if((o.x-x)**2+(o.z-z)**2<q*q)return false}}return true};
  const claim=(x,z,r)=>{const k=okey(x,z);let L=occ.get(k);if(!L)occ.set(k,L=[]);L.push({x,z,r})};
  const add=(t,x,y,z,s,rot,sn,lean=0)=>inst.push(x,y,z,s,rot,rand(),Math.min(.99,sn)+Math.round(lean*100),t); // snow and lean share a number
  const snowAt=(x,z,y)=>clamp(smooth(.3,.75,bioAt(x,z,3))+smooth(70,110,y)),cell=(x,z)=>clamp(Math.round((z+HALF)/BCELL),0,BN-1)*BN+clamp(Math.round((x+HALF)/BCELL),0,BN-1);
  const tree=(t,x,y,z,s,sl,rot,lean)=>{claim(x,z,t.sp*s);add(t.i,x,y-.10-sl*Math.min(1,t.r*1.6),z,s,rot,snowAt(x,z,y),lean);
    const cr=t.cr*s,c0=Math.ceil(cr/BCELL),ci=Math.round((x+HALF)/BCELL),cj=Math.round((z+HALF)/BCELL),w=t.tier===0?.75:t.tier===1?.45:.2;
    for(let a=-c0;a<=c0;a++)for(let e=-c0;e<=c0;e++){const ii=ci+a,jj=cj+e;if(ii<0||jj<0||ii>=BN||jj>=BN)continue;const f=1-Math.hypot(a,e)*BCELL/(cr+1.5);if(f>0)canopy[jj*BN+ii]+=f*w}};
  // clearings beside the trail, where sun reaches the ground
  const glades=[];sites.forEach((s,b)=>{let k=0,m=1e9;trail.forEach((p,i)=>{const d=(p.x-s.x)**2+(p.z-s.z)**2;if(d<m){m=d;k=i}});
    for(const o of[-84,-40,26,72]){const p=trail[(k+o+(rand()*16|0)+M)%M],q=trail[(k+o+20+M)%M],l=Math.hypot(q.x-p.x,q.z-p.z)||1,e=rand()<.5?-1:1,r=[10,13,16,10,12,11][b]+rand()*8;glades.push({x:p.x-(q.z-p.z)/l*e*r*.55,z:p.z+(q.x-p.x)/l*e*r*.55,r})}});
  const open=(x,z)=>{let g=0;for(const q of glades){const d=Math.hypot(x-q.x,z-q.z)/q.r;if(d<1.6)g=Math.max(g,smooth(1.12,.72,d+nb.fbm(x*.09,z*.09,2)*.55))}return g};
  const damp=(x,z,y)=>clamp(.12+.88*smooth(9,.7,y)+((heightAt(x+11,z)+heightAt(x-11,z)+heightAt(x,z+11)+heightAt(x,z-11))/4-y)*.12);
  // the lakeshore: boulders in clusters, half of them in the water, and trees leaning out over it
  const by=Object.fromEntries(TREES.map(t=>[t.id,t])),SHORE=[['young redwood','bigleaf maple','slender redwood'],['red maple','silver birch','white pine'],['leaning Scots pine','leaning Scots pine','Scots pine','silver birch'],['leaning Scots pine','ragged spruce','half-grown spruce'],['willow','young cypress','cypress'],['willow','weeping cherry','spreading cherry']];
  const bank=a=>{for(let r=34;r<260;r+=1)if(heightAt(Math.cos(a)*r,Math.sin(a)*r)>.12)return r;return 0};
  const stones=[],boulder=(x,z,s,sn)=>{const y=heightAt(x,z);if(y<-2.2||y>6||bilin(td,x,z)<1.6+s||!free(x,z,s*.62))return;claim(x,z,s*.75);stones.push([x,z,s]);const q=rand();add(q<.62||s>1.5?T.BOULDER:T.ROCK+(rand()*3|0),x,y-s*(.10+.16*rand()),z,s*(q<.62||s>1.5?1:.9),rand()*6.283,sn*snowAt(x,z,y))};
  for(let a=0;a<6.283;a+=.012){const r=bank(a);if(!r)continue;const c=Math.cos(a),q=Math.sin(a),rocky=smooth(-.12,.28,nb.fbm(c*3.3+7,q*3.3+2,3));
    for(let k=rocky*2.4+rand()*.7;k>=1;k--){const e=r+(rand()+rand()-1.15)*5.5;boulder(c*e,q*e,.32+Math.pow(rand(),2.6)*1.5*(.35+rocky),.8)}
    if(rand()<.055+.05*rocky){const e=r+1.2+rand()*6,x=c*e,z=q*e,y=heightAt(x,z),w=biomeAtCell(x,z),L=SHORE[w],t=by[L[rand()*L.length|0]],s=.7+rand()*.5;if(y>.2&&y<7&&free(x,z,t.sp*s*.7))tree(t,x,y,z,s,slopeAt(x,z),turnTo(-c,-q)+(rand()-.5)*.8,.05+rand()*rand()*.32)}}
  // the rockiest stretch of bank in each country, for the camera
  const shores=sites.map(()=>({q:-1}));for(let a=0;a<6.283;a+=.02){const r=bank(a);if(!r)continue;const x=Math.cos(a)*r,z=Math.sin(a)*r,b=biomeAtCell(x,z);let q=0;for(const o of stones)if((o[0]-x)**2+(o[1]-z)**2<110)q+=Math.min(o[2],1.2);if(q>shores[b].q)shores[b]={q,x,z,a}}
  for(let i=0;i<river.length;i+=2){const p=river[i],n=river[Math.min(river.length-1,i+1)];if(Math.hypot(p.x,p.z)<110||rand()<.45)continue;const a=Math.atan2(n.z-p.z,n.x-p.x)+(rand()<.5?1.57:-1.57);for(let e=2;e<34;e+=1){const x=p.x+Math.cos(a)*e,z=p.z+Math.sin(a)*e;if(heightAt(x,z)>.1){for(let k=0;k<3;k++)boulder(x+(rand()-.5)*5,z+(rand()-.5)*5,.22+Math.pow(rand(),2.4)*1.1,.8);break}}}
  // trees, largest first. Each kind has its own groves, and its own liking for damp ground, height and shade
  const grove=TREES.map(()=>[rand()*900,rand()*900]),W=new Float32Array(6);
  const plant=(tier,S,dens)=>{const list=TREES.filter(t=>t.tier===tier),pr=new Float32Array(list.length),G=Math.floor(HALF*2/S);
    for(let j=1;j<G-1;j++)for(let i=1;i<G-1;i++){
      const x=(i+rand())*S-HALF,z=(j+rand())*S-HALF,y=heightAt(x,z),u=rand(),v=rand(),q=rand();if(y<-1.1||y>128||(tier&&x*x+z*z>690*690))continue;
      const k=cell(x,z);for(let c=0;c<6;c++)W[c]=bio[k*6+c];if(y>58+q*26){W.fill(0);W[3]=1}
      const path=bilin(td,x,z);if(path<1.9)continue;const lit=1-clamp(canopy[k]),op=open(x,z);let d=0;for(let c=0;c<6;c++)d+=W[c]*dens[c];
      d*=smooth(-.30,.10,nb.fbm(x*.018+50,z*.018,3)+(W[5]>.5?-.02:.12))*(1-smooth(95,150,y)*.8);
      if(tier===0)d*=1-.97*op;else if(tier===1)d*=(.35+.65*lit)*(1-.8*op);else d*=(.15+.85*lit)*(.25+1.5*smooth(-.05,.3,nb.fbm(x*.05+20,z*.05,2)))*(1-.45*op);
      if(v>d)continue;const sl=slopeAt(x,z);
      const wet=damp(x,z,y);let sum=0;for(let n=0;n<list.length;n++){const t=list[n];let a=0;for(let c=0;c<6;c++)a+=W[c]*t.where[c];
        if(a>.006){const g=grove[t.i];a*=Math.exp(nb.fbm(x*.013+g[0],z*.013+g[1],2)*(W[5]>.5?2.6:4.2)+(t.wet||0)*(wet-.45)*3);if(tier)a*=lerp(lit,1,t.shade||.12);if(y<.7&&!(t.wet>.7))a=0}else a=0;pr[n]=a;sum+=a}
      if(sum<.01||sl>(W[3]>.5?1.2:.95))continue;let e=u*sum,n=0;for(;n<list.length-1;n++){e-=pr[n];if(e<0)break}
      const t=list[n];let s=tier===0?.80+rand()*.38:tier===1?.68+rand()*.6:.5+rand()*.8;if(path<1.5+t.r*2+(tier===2?.5:Math.max(t.sp*.42,(t.k==='b'?(t.y0||0)<.4:t.start<.15)?t.cr*(t.k==='b'?.52:.62):0)))continue; // low crowns keep back from the path
      if(!free(x,z,t.sp*s,tier?.5:1))continue;tree(t,x,y,z,s,sl,rand()*6.283,rand()*rand()*(tier===0&&t.h>30?.03:.10))}};
  plant(0,4.7,[.72,.80,.76,.92,.60,.60]);await step('Planting saplings');
  plant(1,4.6,[.27,.34,.30,.42,.40,.38]);plant(2,3.4,[.10,.20,.30,.34,.20,.05]);
  const trees=inst.reduce((n,v,i)=>n+(i%8===7&&v<NT?1:0),0);
  await step('Planting '+trees.toLocaleString('en')+' trees');
  // understory
  const S2=2.5,G2=Math.floor(1240/S2),level=(x,z,a,l)=>{const y=heightAt(x,z);return Math.abs(heightAt(x+Math.cos(a)*l,z-Math.sin(a)*l)-y)+Math.abs(heightAt(x-Math.cos(a)*l,z+Math.sin(a)*l)-y)};
  for(let j=0;j<G2;j++)for(let i=0;i<G2;i++){
    const x=(i+rand())*S2-620,z=(j+rand())*S2-620,y=heightAt(x,z),u=rand(),v=rand(),rot=rand()*6.283,q=rand();
    if(Math.hypot(x,z)>620)continue;
    const sn=snowAt(x,z,y),W4=bioAt(x,z,4),pine=bioAt(x,z,2),clump=smooth(-.15,.35,nb.fbm(x*.06,z*.06+30,2));
    if(y<.55){
      if(y>-.75&&v<.5*clump+W4*.12&&y<.4)add(T.REED,x,Math.max(y,-.6),z,.75+rand()*.6,rot,sn);
      else if(y<-.5&&y>-2.4&&u<W4*.34*clump+.02*clump)add(T.LILY,x,.025,z,.7+rand()*.8,rot,0);
      if(y>-.8&&q<W4*.16*clump&&bilin(td,x,z)>1.9&&free(x,z,.6)){add(T.KNEES,x,y,z,.7+rand()*.7,rot,0);claim(x,z,.8)}
      continue}
    const d=bilin(td,x,z);if(d<1.8)continue;const can=clamp(canopy[cell(x,z)]);
    const fern=bioAt(x,z,0)*.75+W4*.3+pine*.10+bioAt(x,z,1)*.14;
    const shrub=bioAt(x,z,1)*.12+pine*.06+bioAt(x,z,5)*.05+bioAt(x,z,0)*.05;
    const heath=(pine*.95+bioAt(x,z,3)*.18*(1-sn))*smooth(-.12,.22,nb.fbm(x*.045+80,z*.045,3)+.05);
    const rock=.012+smooth(.3,.9,slopeAt(x,z))*.09+smooth(12,2,Math.abs(y-1.5)*6)*.03+(pine+bioAt(x,z,3))*.012;
    if(u<fern*clump){if(free(x,z,.5))add(T.FERN+(q<.5?0:1),x,y-.03,z,.6+rand()*.75,rot,sn)}
    else if(u<fern*clump+shrub){if(free(x,z,.8))add(T.SHRUB+(q<.5?0:1),x,y-.05,z,.6+rand()*.7,rot,sn)}
    else if(v<rock){const s=.25+rand()**3*1.7;if(free(x,z,s)&&d>1.5+s)add(q<.35?T.BOULDER:T.ROCK+(rand()*3|0),x,y-s*.18,z,s*(q<.35?.8:1),rot,sn),claim(x,z,s)}
    else if(v>.9945&&sn<.8&&d>5&&free(x,z,2)){ // a trunk comes to rest along the slope, not across it
      const s=.7+rand()*.6;let a=rot,g=9;for(let k=0;k<12;k++){const e=rot+k*.2618,m=level(x,z,e,3*s);if(m<g){g=m;a=e}}
      if(g<.6){let m=y;for(const l of[-3,-1.5,1.5,3])m=Math.min(m,heightAt(x+Math.cos(a)*l*s,z-Math.sin(a)*l*s));add(T.LOG,x,m+.07,z,s,a,sn);claim(x,z,1.6)}}
    else if(v>.9885&&sn<.8&&d>3&&y>1&&free(x,z,1.1)&&slopeAt(x,z)<.5){add(T.STUMP,x,y-.16,z,.7+rand()*.7,rot,sn);claim(x,z,.9)}
    else if(v>.980&&d>5&&bioAt(x,z,5)<.4&&W4<.4&&level(x,z,rot,3.6)<.28&&free(x,z,1.1)){add(T.POLE,x,y-.05,z,.7+rand()*.5,rot,sn);claim(x,z,.8)}
    else if(v>.965-.05*can&&bioAt(x,z,5)<.6){if(level(x,z,rot,1)<.22&&free(x,z,.35))add(T.BRANCH+(q<.55?0:1),x,y+.01,z,.7+rand()*.7,rot,sn)}
    else if(u>1-heath){if(free(x,z,.3))add(T.HEATH,x,y,z,.85+rand()*.75,rot,sn)}
  }
  // boardwalk planks, posts, and lamps along the trail
  const lamps=[];let next=8;
  for(let i=0;i<M;i++){const p=trail[i],n=trail[(i+1)%M],a=Math.atan2(n.x-p.x,n.z-p.z);p.a=a;
    if(p.deck){for(const o of[0,.34,.67]){const y=lerp(p.y,n.deck?n.y:p.y,o);add(T.PLANK,lerp(p.x,n.x,o),y,lerp(p.z,n.z,o),1,a+(rand()-.5)*.05,0)}
      if(i%3===0)for(const s of[-1,1])add(T.POST,p.x+Math.cos(a)*s*1.05,p.y-.05,p.z-Math.sin(a)*s*1.05,1,a,0)}
    if(i>=next&&i<M-15){next=i+(p.deck?17:38);const s=(i&1)?1:-1,o=p.deck?1.15:1.9,x=p.x+Math.cos(a)*s*o,z=p.z-Math.sin(a)*s*o;
      const y=p.deck?p.y:heightAt(x,z);add(T.LAMP,x,y,z,1,a+(s>0?Math.PI:0),0);lamps.push({x,y:y+1.42,z})}
  }
  // ---- bucket instances into cells
  const C=24,cells=Math.ceil(HALF*2/C),cnt=inst.length/8,start=new Uint32Array(cells*cells+1),cellOf=new Uint32Array(cnt);
  for(let i=0;i<cnt;i++){const c=clamp((inst[i*8+2]+HALF)/C|0,0,cells-1)*cells+clamp((inst[i*8]+HALF)/C|0,0,cells-1);cellOf[i]=c;start[c+1]++}
  for(let i=0;i<cells*cells;i++)start[i+1]+=start[i];
  const at=start.slice(),data=new Float32Array(cnt*8);
  for(let i=0;i<cnt;i++){const o=at[cellOf[i]]++;for(let k=0;k<8;k++)data[o*8+k]=inst[i*8+k]}
  // ---- packed biome textures
  const bA=new Uint8Array(BN*BN*4),bB=new Uint8Array(BN*BN*4);
  for(let k=0;k<BN*BN;k++){for(let c=0;c<4;c++)bA[k*4+c]=bio[k*6+c]*255;
    bB[k*4]=bio[k*6+4]*255;bB[k*4+1]=bio[k*6+5]*255;bB[k*4+2]=clamp(canopy[k])*255;bB[k*4+3]=clamp(1-rd[k]/40)*255}

  const deckAt=(x,z)=>{const p=near(x,z);return p&&p.deck&&(p.x-x)**2+(p.z-z)**2<1.7?p.y:-99};
  return{seed,h:hTex,nrm,bA,bB,bioAt,heightAt,sites,trail,river,lamps,trees,count:cnt,cells:{size:C,n:cells,start,data},
    ground:(x,z)=>Math.max(heightAt(x,z),deckAt(x,z)),
    biomeOf:biomeAtCell,glades,shores,
    trailNear:(x,z)=>{let m=1e9,k=0;for(let i=0;i<M;i+=2){const d=(trail[i].x-x)**2+(trail[i].z-z)**2;if(d<m){m=d;k=i}}return k}};
}

function curve(c,closed,stepLen){
  const out=[],n=c.length,g=i=>closed?c[(i+n)%n]:c[clamp(i,0,n-1)];let last=null;
  for(let i=0;i<(closed?n:n-1);i++){const a=g(i-1),b=g(i),d=g(i+1),e=g(i+2);
    for(let k=0;k<400;k++){const t=k/400,f=(a,b,c,d)=>b+.5*t*(c-a+t*(2*a-5*b+4*c-d+t*(3*(b-c)+d-a)));
      const p={x:f(a.x,b.x,d.x,e.x),z:f(a.z,b.z,d.z,e.z)};
      if(!last||Math.hypot(p.x-last.x,p.z-last.z)>=stepLen){out.push(p);last=p}}}
  return out;
}
function field(line,max){
  const f=new Float32Array(BN*BN).fill(max),r=Math.ceil(max/BCELL);
  for(const p of line){const ci=Math.round((p.x+HALF)/BCELL),cj=Math.round((p.z+HALF)/BCELL);
    for(let j=Math.max(0,cj-r);j<=Math.min(BN-1,cj+r);j++)for(let i=Math.max(0,ci-r);i<=Math.min(BN-1,ci+r);i++){
      const d=Math.hypot(i*BCELL-HALF-p.x,j*BCELL-HALF-p.z),k=j*BN+i;if(d<f[k])f[k]=d}}
  return f;
}
function nearest(line,max){
  const m=new Map(),C=max;for(const p of line){const k=Math.floor(p.x/C)*9973+Math.floor(p.z/C);let L=m.get(k);if(!L)m.set(k,L=[]);L.push(p)}
  return(x,z)=>{let b=null,d=max*max;const cx=Math.floor(x/C),cz=Math.floor(z/C);
    for(let i=-1;i<=1;i++)for(let j=-1;j<=1;j++){const L=m.get((cx+i)*9973+cz+j);if(L)for(const p of L){const q=(p.x-x)**2+(p.z-z)**2;if(q<d){d=q;b=p}}}return b};
}
// Each droplet runs downhill, picking up soil when fast and dropping it when slow.
async function erode(H,rand,count,step){
  const W=BN,R=3,bi=[],bw=[];let sum=0;
  for(let y=-R;y<=R;y++)for(let x=-R;x<=R;x++){const d=Math.hypot(x,y);if(d<R){bi.push(y*W+x);const v=1-d/R;bw.push(v);sum+=v}}
  for(let i=0;i<bw.length;i++)bw[i]/=sum;
  for(let n=0;n<count;n++){
    if(n%14000===13999)await step('Eroding valleys');
    let px=R+1+rand()*(W-2*R-3),py=R+1+rand()*(W-2*R-3),dx=0,dy=0,sp=1,wa=1,sd=0;
    for(let l=0;l<34;l++){
      const ix=px|0,iy=py|0,k=iy*W+ix,u=px-ix,v=py-iy,a=H[k],b=H[k+1],c=H[k+W],d=H[k+W+1];
      const gx=(b-a)*(1-v)+(d-c)*v,gy=(c-a)*(1-u)+(d-b)*u,h0=a*(1-u)*(1-v)+b*u*(1-v)+c*(1-u)*v+d*u*v;
      dx=dx*.08-gx*.92;dy=dy*.08-gy*.92;const L=Math.hypot(dx,dy);if(L<1e-6)break;dx/=L;dy/=L;px+=dx;py+=dy;
      if(px<=R||px>=W-R-2||py<=R||py>=W-R-2)break;
      const jx=px|0,jy=py|0,q=jy*W+jx,s=px-jx,t=py-jy,h1=H[q]*(1-s)*(1-t)+H[q+1]*s*(1-t)+H[q+W]*(1-s)*t+H[q+W+1]*s*t;
      const dh=h1-h0,cap=Math.max(-dh*sp*wa*3.2,.02);
      if(sd>cap||dh>0){const dep=dh>0?Math.min(dh,sd):(sd-cap)*.3;sd-=dep;H[k]+=dep*(1-u)*(1-v);H[k+1]+=dep*u*(1-v);H[k+W]+=dep*(1-u)*v;H[k+W+1]+=dep*u*v}
      else{const e=Math.min((cap-sd)*.3,-dh);for(let i=0;i<bi.length;i++)H[k+bi[i]]-=e*bw[i];sd+=e}
      sp=Math.sqrt(Math.max(0,sp*sp-dh*4*.25));wa*=.985;
    }
  }
}
