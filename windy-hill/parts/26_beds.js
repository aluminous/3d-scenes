/* ───────────────────────── flowers, chosen on the page ───────────────────────── */
let NOISE_=null,MASK_=null;const DRIFT=[194.5,168.8,9.5];      // the bytes of two textures, kept for looking things up; and the poppy field
const look=(D,N,x,y,c)=>{x=x*N-.5;y=y*N-.5;const i=Math.floor(x),j=Math.floor(y),f=x-i,g=y-j,w=D===MASK_?k=>clamp(k,0,N-1):k=>((k%N)+N)%N,a=(p,q)=>D[(w(q)*N+w(p))*4+c]/255;return mix(mix(a(i,j),a(i+1,j),f),mix(a(i,j+1),a(i+1,j+1),f),g);};
const noiseAt=(x,y,c)=>look(NOISE_,256,x,y,c),maskOf=(x,z,c)=>look(MASK_,1024,(x+HALF)/(2*HALF),(z+HALF)/(2*HALF),c)*(c?4:8);
const dice=[0,0,0];function rnd3(x,y,z){ // twin of rnd3() in the shaders
  x=(Math.imul(x,1664525)+1013904223)|0;y=(Math.imul(y,1664525)+1013904223)|0;z=(Math.imul(z,1664525)+1013904223)|0;x=(x+Math.imul(y,z))|0;y=(y+Math.imul(z,x))|0;z=(z+Math.imul(x,y))|0;x^=x>>>16;y^=y>>>16;z^=z>>>16;
  x=(x+Math.imul(y,z))|0;y=(y+Math.imul(z,x))|0;z=(z+Math.imul(x,y))|0;dice[0]=(x>>>0)/4294967295;dice[1]=(y>>>0)/4294967295;dice[2]=(z>>>0)/4294967295;}
const drift=(x,z)=>sstep(DRIFT[2],DRIFT[2]*.45,Math.hypot(x-DRIFT[0],z-DRIFT[1])),SOWN=220,THICK=2000;
const sowing=(i,j)=>Math.hypot(Math.max(i*8-DRIFT[0],0,DRIFT[0]-i*8-8),Math.max(j*8-DRIFT[1],0,DRIFT[1]-j*8-8))<DRIFT[2]?THICK:SOWN;
const beds=new Map();
function bare(x,z){ // twin of bare(): sand, cliff faces and the tarn's rim grow nothing
  const gx=(x+HALF)/(2*HALF)*HN,gz=(z+HALF)/(2*HALF)*HN,i=gx|0,j=gz|0,f=gx-i,g=gz-j,k=j*(HN+1)+i,a=heights[k],b=heights[k+1],c=heights[k+HN+1],d=heights[k+HN+2],h=mix(mix(a,b,f),mix(c,d,f),g),s=HN/(2*HALF),u=mix(b-a,d-c,g)*s,v=mix(c-a,d-b,f)*s;
  return x>250&&(h<-34||u*u+v*v>1.1)||h<7.66&&(x+296)**2+(z-216)**2<2600;}
function bed(i,j){ // the flowers of one square of 8 m. Same rules as S.flower
  const key=i*4096+j;let b=beds.get(key);if(b)return b;if(beds.size>90)beds.clear();b=[];
  for(let n=0,N=sowing(i,j);n<N;n++){
    rnd3(n+31337,i+4096,j*8+32768);const x=(i+dice[0])*8,z=(j+dice[1])*8,rz=dice[2];if(Math.abs(x)>HALF-4||Math.abs(z)>HALF-4)continue;
    const D=drift(x,z);let kind=-1;if(n<SOWN){const red=sstep(.50,.64,noiseAt(x/31,z/31,2)*.6+noiseAt(x/12+.21,z/12+.21,0)*.4),wht=sstep(.57,.72,noiseAt(x/31,z/31,0)*.55+noiseAt(x/12+.21,z/12+.21,2)*.45);kind=rz<red*.75?0:rz>1-wht*.45?1:-1;}
    if(kind<0&&D>0&&(rz*7.13)%1<D*.85)kind=(rz*31.7)%1<.66?0:1;if(kind<0||maskOf(x,z,0)<1.5||maskOf(x,z,1)<.4||bare(x,z))continue;
    rnd3(n+555,i+9,j+777);const[a,c,e]=dice,h=(.34+.30*a)*(.7+.6*noiseAt(x/3.3,z/3.3,0))*(1+.35*D),s=.026*(.7+.6*c);
    b.push([kind,x,z,h,e,s*(kind?1.0:1.45),c,.35+.65*a,-1000]);if(!kind&&(e*13.7)%1<.55)b.push([2,x+(e-.5)*.24,z+(a-.5)*.24,h*(.80+.35*c),(e*7.7)%1,.030,(e*3.3)%1,1,-1000]);}
  beds.set(key,b);return b;
}
// some are placed by hand in front of the low viewpoint: kind, degrees right of the view, metres away, height, size, tint, how far open, seed
const POSED=[[0,-17,.56,.60,.060,.30,.86,.10],[0,-29,.95,.90,.056,.90,.66,.40],[0,-7,1.25,.86,.055,.50,.55,.23],[0,20,.72,.735,.058,.20,.72,.70],[0,29,.98,1.02,.056,.95,.92,.83],[0,11,1.30,1.10,.052,.40,.40,.35],[0,36,.70,.52,.057,.60,.95,.52],[0,3,1.75,.74,.055,.10,.90,.61],[0,-38,.75,.55,.055,.30,.80,.93],
  [2,-23,.70,.78,.032,.10,1,.35],[2,15,.86,.90,.030,.20,1,.55],[2,33,.90,.80,.031,.80,1,.15],[2,-2,.95,.66,.031,.75,1,.77],[2,-11,1.5,1.05,.030,.30,1,.47],
  [1,-5,.70,.44,.030,.10,.80,.27],[1,2,.82,.50,.029,.90,1,.77],[1,-25,.62,.40,.029,.20,.90,.61],[1,9,.66,.39,.028,.30,.70,.42],[1,13,.95,.56,.029,.85,1,.93],[1,26,.74,.47,.030,.40,.95,.13],[1,-34,.85,.56,.028,.95,1,.31],[1,-13,.90,.52,.029,.50,.85,.89]];
const LILIES=[];
function gather(cx,cy,cz){ // everything within reach, by kind
  const o=[[],[],[]];if(cy-H(cx,cz)>7.3)return o;const i0=Math.floor((cx-7.3)/8),i1=Math.floor((cx+7.3)/8),j0=Math.floor((cz-7.3)/8),j1=Math.floor((cz+7.3)/8),v=VIEWS.find(v=>v.focus),by=Math.hypot(cx-v.x,cz-v.z)<14;
  const add=f=>o[f[0]].push(f[1],f[2],f[3],f[4],f[5],f[6],f[7],f[8]);
  for(let j=j0;j<=j1;j++)for(let i=i0;i<=i1;i++)for(const f of bed(i,j)){const dx=f[1]-cx,dz=f[2]-cz,D=dx*dx+dz*dz;if(D<53){if(by&&POSED.length){const e=Math.hypot(f[1]-v.x,f[2]-v.z);if(e<.62)continue;}add(f);}}
  if(by)for(const[k,a,D,h,s,t,op,sd]of POSED){const an=v.yaw+a*Math.PI/180;add([k,v.x+Math.sin(an)*D,v.z-Math.cos(an)*D,h,sd,s,t,op,-1000]);}
  return o;
}
function placeLilies(){const R=rng(66);for(let n=0;n<400&&LILIES.length<26*8;n++){const[x,z]=shoreAt(R()*TAU,-2.2-R()*7);if(noiseAt(x/31+.13,z/31+.13,2)+.10*noiseAt(x/6,z/6,0)<.57)continue;LILIES.push(x,z,.015,R(),.115+R()*.05,R(),.7+R()*.3,TARN.y);}}
