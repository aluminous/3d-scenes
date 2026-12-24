/* ───────────────────────── maths ───────────────────────── */
const TAU=Math.PI*2,clamp=(x,a,b)=>x<a?a:x>b?b:x,mix=(a,b,t)=>a+(b-a)*t,sstep=(a,b,x)=>{x=clamp((x-a)/(b-a),0,1);return x*x*(3-2*x);};
const V={add:(a,b)=>[a[0]+b[0],a[1]+b[1],a[2]+b[2]],sub:(a,b)=>[a[0]-b[0],a[1]-b[1],a[2]-b[2]],mul:(a,s)=>[a[0]*s,a[1]*s,a[2]*s],
  dot:(a,b)=>a[0]*b[0]+a[1]*b[1]+a[2]*b[2],cross:(a,b)=>[a[1]*b[2]-a[2]*b[1],a[2]*b[0]-a[0]*b[2],a[0]*b[1]-a[1]*b[0]],
  len:a=>Math.hypot(a[0],a[1],a[2]),norm:a=>{const l=Math.hypot(a[0],a[1],a[2])||1;return[a[0]/l,a[1]/l,a[2]/l];}};
function mul4(a,b){const o=new Float32Array(16);for(let c=0;c<4;c++)for(let r=0;r<4;r++){let s=0;for(let k=0;k<4;k++)s+=a[k*4+r]*b[c*4+k];o[c*4+r]=s;}return o;}
function persp(f,a,n,r){const t=1/Math.tan(f/2),o=new Float32Array(16);o[0]=t/a;o[5]=t;o[10]=(r+n)/(n-r);o[11]=-1;o[14]=2*r*n/(n-r);return o;}
function viewM(p,r,u,f){return new Float32Array([r[0],u[0],-f[0],0,r[1],u[1],-f[1],0,r[2],u[2],-f[2],0,-V.dot(r,p),-V.dot(u,p),V.dot(f,p),1]);}
function orthoM(s,n,f){const o=new Float32Array(16);o[0]=1/s;o[5]=1/s;o[10]=-2/(f-n);o[14]=-(f+n)/(f-n);o[15]=1;return o;}
function inv4(m){const o=new Float64Array(16),a=Array.from(m);
  const b00=a[0]*a[5]-a[1]*a[4],b01=a[0]*a[6]-a[2]*a[4],b02=a[0]*a[7]-a[3]*a[4],b03=a[1]*a[6]-a[2]*a[5],b04=a[1]*a[7]-a[3]*a[5],b05=a[2]*a[7]-a[3]*a[6],
  b06=a[8]*a[13]-a[9]*a[12],b07=a[8]*a[14]-a[10]*a[12],b08=a[8]*a[15]-a[11]*a[12],b09=a[9]*a[14]-a[10]*a[13],b10=a[9]*a[15]-a[11]*a[13],b11=a[10]*a[15]-a[11]*a[14];
  const d=1/(b00*b11-b01*b10+b02*b09+b03*b08-b04*b07+b05*b06);
  o[0]=(a[5]*b11-a[6]*b10+a[7]*b09)*d;o[1]=(a[2]*b10-a[1]*b11-a[3]*b09)*d;o[2]=(a[13]*b05-a[14]*b04+a[15]*b03)*d;o[3]=(a[10]*b04-a[9]*b05-a[11]*b03)*d;
  o[4]=(a[6]*b08-a[4]*b11-a[7]*b07)*d;o[5]=(a[0]*b11-a[2]*b08+a[3]*b07)*d;o[6]=(a[14]*b02-a[12]*b05-a[15]*b01)*d;o[7]=(a[8]*b05-a[10]*b02+a[11]*b01)*d;
  o[8]=(a[4]*b10-a[5]*b08+a[7]*b06)*d;o[9]=(a[1]*b08-a[0]*b10-a[3]*b06)*d;o[10]=(a[12]*b04-a[13]*b02+a[15]*b00)*d;o[11]=(a[9]*b02-a[8]*b04-a[11]*b00)*d;
  o[12]=(a[5]*b07-a[4]*b09-a[6]*b06)*d;o[13]=(a[0]*b09-a[1]*b07+a[2]*b06)*d;o[14]=(a[13]*b01-a[12]*b03-a[14]*b00)*d;o[15]=(a[8]*b03-a[9]*b01+a[10]*b00)*d;
  return new Float32Array(o);}
function rng(s){return()=>{s|=0;s=s+0x6D2B79F5|0;let t=Math.imul(s^s>>>15,1|s);t=t+Math.imul(t^t>>>7,61|t)^t;return((t^t>>>14)>>>0)/4294967296;};}
const hsh=(x,y,s=0)=>{let h=Math.imul(x|0,374761393)+Math.imul(y|0,668265263)+Math.imul(s,1274126177)|0;h=Math.imul(h^h>>>13,1274126177);return((h^h>>>16)>>>0)/4294967296;};
function vn(x,y,s=0,per=0){const i=Math.floor(x),j=Math.floor(y),f=x-i,g=y-j,u=f*f*f*(f*(f*6-15)+10),v=g*g*g*(g*(g*6-15)+10),w=per?k=>((k%per)+per)%per:k=>k;
  return mix(mix(hsh(w(i),w(j),s),hsh(w(i+1),w(j),s),u),mix(hsh(w(i),w(j+1),s),hsh(w(i+1),w(j+1),s),u),v);}
function fbm(x,y,o,s=0){let a=.5,r=0,n=0;for(let i=0;i<o;i++){r+=a*vn(x,y,s+i);n+=a;a*=.5;x=x*2.03+17.1;y=y*2.03+9.7;}return r/n;}

/* ───────────────────────── the land ───────────────────────── */
const HALF=400,HN=512,SEA=-40;
const bump=(x,z,cx,cz,s,h,e=1)=>h*Math.exp(-.5*((x-cx)**2+((z-cz)*e)**2)/(s*s));
const SHAPE=[[-154,-51,18,2.8],[-119,-49,18,-2.4],[-165,-77,31,-2.3],[-145,-82,31,3.5],[-125,-81,31,1],[-90,-62,31,-4.4],[-150,-128,53,4.1],[-116,-127,53,1.7],[-84,-116,53,-3.8],[-57,-96,53,-9.8],
  [-168,60,18,-2.3],[-157,57,18,3],[-145,56,18,8.3],[-134,59,18,-4.4],[-124,66,18,-5.6],[-162,29,31,-2.8],[-123,34,31,1.3],[-106,45,31,-.9],[-202,-6,53,-4.9],[-103,-9,53,-4.8],[-75,9,53,-4.2]];
function landRaw(x,z){
  const r=Math.hypot(x,z);
  let h=84*Math.exp(-.5*((x/150)**2+(z/205)**2));
  h+=bump(x,z,-86,-52,45,7)+bump(x,z,-40,-190,60,16)+bump(x,z,92,-150,55,11)-bump(x,z,-175,-120,60,8)+bump(x,z,250,-60,70,10)+bump(x,z,345,-262,88,31)+bump(x,z,470,-430,120,24);
  const near=sstep(700,250,r);
  h+=(fbm(x/62,z/62,3,3)-.5)*9*near+(fbm(x/15,z/15,2,8)-.5)*1.5*near;
  // shoulders and hollows fitted so that the skylines of the first and third views follow the drawings
  if(x>-420&&x<170&&z>-330&&z<200)for(const b of SHAPE){const q=((x-b[0])**2+(z-b[1])**2)/(b[2]*b[2]);if(q<18)h+=b[3]*Math.exp(-.5*q);}
  // the country beyond rolls away in long folds that lie across the view, steeper and higher to the west
  h+=(fbm(x/900,z/900,4,21)-.5)*mix(10,40,sstep(300,2500,r));
  const east=sstep(-1100,250,x),shore=coastAt(x,z,east);
  if(r>395){
    const w=vn(x/640,z/640,51)-.5,X=x+w*230,Z=z+w*150,cr=(a,b,c,d,s)=>1-Math.abs(2*vn(X/a+c,Z/b+d,s)-1),a=cr(1150,430,5.2,1.7,71),b=cr(560,210,2.1,7.3,73),c=cr(3100,1150,.4,3.3,75);
    h+=(a*a*24*sstep(440,900,r)+b*b*8*sstep(420,600,r)+c*c*26*sstep(1200,3000,r))*mix(1,.28,east*sstep(-1500,-500,shore));
    const e=sstep(395,470,r),v=riverAt(x,z);h+=foldAt(x,z)*e;h-=(h+7)*Math.exp(-v*v/9000)*.8*e;}                                    // the river has levelled its valley floor
  if(r>3500)h+=sstep(3500,11000,r)*Math.max(0,fbm(x/3800,z/3800,4,33)-.42)*620*mix(.4,1,sstep(1000,-6000,x));
  if(r>4200){const R1=1-Math.abs(2*vn(x/4300+3.1,z/2300+8.7,75)-1),R2=1-Math.abs(2*vn(x/2700+7.4,z/1500+2.2,76)-1);      // blue hills along the horizon
    h+=(R1*R1*150*sstep(6500,12500,r)+R2*R2*70*sstep(4200,7500,r))*mix(.10,1,sstep(1200,-2600,x))+bump(x,z,-9200,-9800,1500,250,1.6)+bump(x,z,-3600,-13800,2100,190,1.7);}
  h-=26*east*sstep(-1050,-120,shore);          // where the coast is near, the land leans down to it
  h=mix(h,Math.min(h,SEA-6),sstep(mix(-700,-240,east),mix(500,130,east),shore)*(1-sstep(8600,10200,r)*sstep(1500,-900,x)));   // and there is land again across the bay
  // the turf rises to the edge of the cliff on the east side, and breaks off
  const D=pastCliff(x,z);
  if(D>-130){h+=8*Math.exp(-((Math.min(D,0)/46)**2))*sstep(-250,-120,z)*sstep(330,230,z);const q=D+4.4*(vn(x/6.7,z/6.7,91)-.5)+1.6*(vn(x/2.6,z/2.6,92)-.5);h=mix(h,Math.min(h,SEA-4-Math.min(20,Math.max(0,D)*.09)),sstep(-1.2,8,q));}
  if(z<-1700&&x>200)h=Math.max(h,SEA-6+bump(x,z,1020,-2050,170,52,1.9)+bump(x,z,1330,-2120,150,44,1.8)+bump(x,z,640,-2500,120,38,2));   // skerries off the headland
  // a shelf on the south-west shoulder holds the tarn
  const T=tarnAt(x,z);if(T<74){const s=TARN.y,g=T<0?s-.12-Math.min(2.4,-T*.24):s+.10+T*.028+(vn(x/9,z/9,93)-.4)*.9*sstep(0,14,T);h=mix(h,g,sstep(74,20,T));}
  return h;
}
// the east coast: z, and how far east the edge of the cliff lies there
const COAST=[[-9000,2400],[-3000,1250],[-1500,770],[-900,640],[-600,562],[-430,522],[-330,497],[-262,456],[-200,392],[-140,338],[-92,312],[-40,299],[10,295],[52,303],[86,325],[112,345],[140,350],[170,338],[215,329],[270,345],[330,385],[400,450],[520,560],[800,830],[1500,1500],[6000,6000],[60000,60000]];
function cliffEdge(z){let i=1;while(i<COAST.length-3&&z>COAST[i+1][0])i++;const a=COAST[i-1],b=COAST[i],c=COAST[i+1],d=COAST[i+2],w=c[0]-b[0],t=clamp((z-b[0])/w,0,1),m=(c[1]-a[1])/(c[0]-a[0])*w,n=(d[1]-b[1])/(d[0]-b[0])*w,u=t*t,v=u*t;
  return(2*v-3*u+1)*b[1]+(v-2*u+t)*m+(3*u-2*v)*c[1]+(v-u)*n+6.5*Math.sin(z/19+1)+3.2*Math.sin(z/7.7)+(sstep(230,420,z)+sstep(-480,-640,z))*(38*Math.sin(z/118+1)+17*Math.sin(z/47));}
// metres past that edge, less than zero on land
function pastCliff(x,z){if(x<190)return-1e3;const e=cliffEdge(z),k=(cliffEdge(z+4)-cliffEdge(z-4))/8;return(x-e)/Math.sqrt(1+k*k);}
// the tarn: where it lies, its level, and metres from the water's edge, less than zero in it
const TARN={x:-296,z:216,y:7.6,a:.42};
const lobes=a=>20.5+3.2*Math.sin(a*2+.6)+2.1*Math.sin(a*3+2.)+1.1*Math.sin(a*5+.4)+.5*Math.sin(a*9+1.);
function shoreAt(a,T){const r=T/1.12+lobes(a),c=Math.cos(TARN.a),s=Math.sin(TARN.a),u=r*Math.cos(a)*1.42,v=r*Math.sin(a);return[TARN.x+u*c-v*s,TARN.z+u*s+v*c];}
function tarnAt(x,z){const dx=x-TARN.x,dz=z-TARN.z;if(dx*dx+dz*dz>15000)return 99;const c=Math.cos(TARN.a),s=Math.sin(TARN.a),u=(dx*c+dz*s)/1.42,v=(dz*c-dx*s),r=Math.hypot(u,v);return(r-lobes(Math.atan2(v,u)))*1.12;}
// a few folds are placed by hand, so that the first and third views step back the way the drawings do: two ends with their heights, and the width
const FOLDS=[[-262,-405,27,-640,-262,5,58],[-120,-810,25,-880,-600,15,92],[-60,-1290,24,-1250,-1120,21,135],[-420,-1900,21,-1900,-1700,27,190],[-440,120,13,-640,330,20,75],[-160,520,18,260,640,24,85],[-900,300,30,-1050,760,38,130],[-300,950,34,500,1100,28,140]];
function foldAt(x,z){let h=0;for(const f of FOLDS){const dx=f[3]-f[0],dz=f[4]-f[1],t=clamp(((x-f[0])*dx+(z-f[1])*dz)/(dx*dx+dz*dz),0,1),D=Math.hypot(x-f[0]-dx*t,z-f[1]-dz*t)/f[6];if(D<3)h+=mix(f[2],f[5],t)*(Math.exp(-.5*D*D)*.7+Math.max(0,1-D*.62)*.3);}return h;}
// distance to the middle of the river that winds round the west of the hill to the sea; S.plain has the same
function riverAt(x,z){const s=Math.sin,c=Math.cos,X=-690+150*s(z/390+.6)+62*s(z/143+2.1)+22*s(z/61),k=.385*c(z/390+.6)+.434*c(z/143+2.1)+.36*c(z/61);return Math.abs(x-X)/Math.sqrt(1+k*k);}
// metres past the tide line. The coast swings in close on the Sea slope side and stays far out to the west
function coastAt(x,z,east){return-z-mix(5200,1450,east)-(fbm(x/mix(2600,900,east),3.3,3,41)-.5)*mix(4200,1300,east)-Math.max(0,-x-2500)*.9;}
const landH=(x,z)=>Math.max(landRaw(x,z),SEA);
const heights=new Float32Array((HN+1)**2);
function bakeHeights(){for(let j=0;j<=HN;j++)for(let i=0;i<=HN;i++)heights[j*(HN+1)+i]=landRaw(i/HN*2*HALF-HALF,j/HN*2*HALF-HALF);}
function H(x,z){
  if(Math.abs(x)>=HALF||Math.abs(z)>=HALF)return landH(x,z);
  const gx=(x+HALF)/(2*HALF)*HN,gz=(z+HALF)/(2*HALF)*HN,i=gx|0,j=gz|0,f=gx-i,g=gz-j,k=j*(HN+1)+i;
  return Math.max(SEA,mix(mix(heights[k],heights[k+1],f),mix(heights[k+HN+1],heights[k+HN+2],f),g));
}
const slopeN=(x,z)=>V.norm([(H(x-1,z)-H(x+1,z))/2,1,(H(x,z-1)-H(x,z+1))/2]);

/* the path loops the hill and passes all three viewpoints. Third number: 0 beaten earth, .5 shale, 1 paved */
const PATH=[[-150,190,0],[-142,150,0],[-146,118,0],[-149.5,97,0],[-151,84,0],[-156,72,0],[-161,58,.1],[-157,40,.6],[-147,22,1],[-139,4,1],[-137,-14,1],[-136,-26,1],[-131,-38,1],[-122,-52,1],[-108,-68,.9],[-86,-84,.7],
  [-50,-104,.5],[-8,-116,.3],[40,-108,.3],[84,-82,.4],[116,-50,.5],[136,-22,.5],[150,-2,.5],[157,16,.5],[155,30,.5],[151,42,.5],[150,58,.5],[144,90,.5],[120,130,.3],[70,165,.2]];
// and tracks run off it: up to the stones, out to the cliff, down to the tarn
const TRACKS=[[[96,150,.2],[78,128,.1],[70,98,0],[63,66,0],[55,38,0],[48,20,0],[45,10,0]],[[146,80,.4],[172,92,.2],[208,96,.1],[250,99,0],[288,107,0],[318,117,0],[333,122,0]],[[-150,186,0],[-170,203,0],[-202,211,0],[-230,226,0],[-256,243,0],[-280,246,0],[-300,240,0],[-305,238.5,0]]];
const pathPts=[];let loopN=0;   // loopN: how many points belong to the loop itself
for(const P of[PATH,...TRACKS]){if(P!==PATH&&!loopN)loopN=pathPts.length;for(let i=0;i<P.length-1;i++){const a=P[Math.max(0,i-1)],b=P[i],c=P[i+1],d=P[Math.min(P.length-1,i+2)],n=Math.ceil(Math.hypot(c[0]-b[0],c[1]-b[1])/.5);
  for(let k=0;k<n;k++){const t=k/n,f=j=>.5*(2*b[j]+(c[j]-a[j])*t+(2*a[j]-5*b[j]+4*c[j]-d[j])*t*t+(3*b[j]-a[j]-3*c[j]+d[j])*t*t*t);pathPts.push([f(0),f(1),mix(b[2],c[2],t)]);}}}

/* viewpoints: yaw 0 looks north, positive turns right */
const VIEWS=[
  {name:'Stone path',x:-138,z:-14,yaw:.05,pitch:.105,eye:2.1},
  {name:'Sea slope',x:150.5,z:46,yaw:.10,pitch:.10,eye:2.6},
  {name:'Old oak',x:-150,z:96,yaw:-.02,pitch:.10,eye:2.5},
  {name:'Gull cliff',x:344,z:112,yaw:.03,pitch:-.17,eye:3.1},
  {name:'Poppies',x:190,z:168,yaw:1.75,pitch:.17,eye:.42,focus:.72,tod:.03},
  {name:'The swing',x:-146,z:210,yaw:-1.38,pitch:.04,eye:1.8,tod:.06},
  {name:'With the gulls',x:372,z:150,yaw:0,pitch:-.13,eye:44,fly:1,tod:.12},
  {name:'Standing stones',x:47,z:23.6,yaw:-.12,pitch:.15,eye:1.5,tod:.56},
  {name:'Mirror tarn',x:-306,z:238.4,yaw:.06,pitch:-.035,eye:1.6,tod:.70}];
const at=(v,ang,d)=>{const a=VIEWS[v].yaw+ang*Math.PI/180;return[VIEWS[v].x+Math.sin(a)*d,VIEWS[v].z-Math.cos(a)*d];};

/* ───────────────────────── clouds: lobes per tower ───────────────────────── */
const CLOUDS=[];
function makeClouds(){
  const R=rng(2024);
  // az in degrees from north, distance, width, height, base; skew says which side the tower stands on
  const mk=(az,dist,w,h,base,skew,sd)=>{
    w*=dist<11000?.84:1;h*=dist<11000?.90:1;const a=az*Math.PI/180,f=[Math.sin(a),0,-Math.cos(a)],r=[Math.cos(a),0,Math.sin(a)],L=[];
    const put=(u,y,d,rad)=>{const p=V.add(V.add(V.mul(f,dist+d),V.mul(r,u)),[0,base+y,0]);L.push([...p,rad]);};
    const Q=rng(sd*31+7),n=()=>Q()-.5;
    const tx=skew*w*.24;
    if(w<1200){for(let i=0;i<9;i++){const u=Q()*2-1;put(u*w*.46,h*(.25+.55*Q()*(1-u*u)),n()*w*.2,w*(.09+.13*Q()*(1-Math.abs(u)*.7)));}}
    else{
    for(let i=0;i<5;i++){const u=(i/4-.5)*w*.86;put(u,h*.10+n()*h*.04,n()*w*.14,w*(.135+.05*Q()));}          // skirts
    put(tx,h*.30,0,w*.225);put(tx+n()*w*.10,h*.50,n()*w*.08,w*.200);put(tx+w*.07*skew+n()*w*.10,h*.68,n()*w*.06,w*.20);  // tower
    put(tx-w*(.07+.06*Q()),h*.80,n()*w*.05,w*.155);put(tx+w*(.08+.07*Q()),h*.84,0,w*.165);
    for(let i=0;i<4;i++){const t=(i+1)/4.4;put(tx-skew*w*(.12+.52*t)+n()*w*.05,h*mix(.52,.12,t)+n()*h*.05,n()*w*.12,w*(.16-.06*t));}    // steps down the other side
    put(tx+skew*w*.2,h*.40,n()*w*.1,w*.125);
    }
    const c=V.add(V.mul(f,dist),[0,base+h*.45,0]);let rad=0;for(const l of L)rad=Math.max(rad,Math.hypot(l[0]-c[0],l[1]-c[1],l[2]-c[2])+l[3]);
    CLOUDS.push({b:[...c,rad*1.12],i:[base,Math.max(w,h)*.92,sd*.137%1,0],L,d:dist});
  };
  mk(17,8200,4700,4300,820,-.6,1);mk(-33,8000,5000,4500,800,-1,2);mk(-9,12500,4300,2700,900,-.7,3);mk(43,9600,4600,3500,820,.8,4);
  mk(-70,9000,5200,4100,800,.7,5);mk(78,8600,5000,4300,800,-.8,6);mk(112,10500,5200,3600,850,.6,7);mk(150,8800,5000,4200,800,-.5,8);mk(-160,9800,5200,3900,820,.9,9);mk(-112,8600,4800,4000,800,-.9,10);
  mk(2,17500,4600,2500,950,.5,11);mk(-21,18500,5600,2900,950,.8,12);mk(30,16500,5200,2800,950,-.7,13);mk(-48,17000,5400,2700,950,-.6,14);mk(60,16000,5600,3000,950,.6,15);
  mk(95,17500,5400,2800,950,.7,16);mk(130,17000,5600,2900,950,-.6,17);mk(172,18000,5600,2700,950,.6,18);mk(-135,16500,5600,3000,950,.7,19);mk(-90,17500,5400,2700,950,-.7,20);
  mk(9,26000,6200,2200,1150,-.4,21);mk(-14,27000,6400,2100,1150,.5,22);mk(-38,26000,6400,2300,1150,.6,23);mk(38,27000,6400,2200,1150,-.6,24);mk(70,26000,6400,2200,1150,.5,25);mk(-62,27000,6400,2200,1150,-.5,26);
  // a few loose puffs higher up
  mk(-4,7600,1000,560,3000,.4,31);mk(-17,8800,820,420,4700,-.4,32);mk(31,8000,900,480,4500,.4,33);mk(57,8200,1100,560,3300,-.4,34);mk(-52,9000,1000,480,4800,.4,35);mk(100,8000,1100,560,3800,.4,36);mk(-88,8200,1000,520,4200,-.4,37);mk(180,8200,1100,560,3900,.4,38);
  CLOUDS.sort((a,b)=>a.d-b.d);
}

/* ───────────────────────── palettes by hour ───────────────────────── */
const hx=s=>[1,3,5].map(i=>parseInt(s.slice(i,i+2),16)/255);
const PAL=[
 {t:0,  sun:[1.06,1.04,.95],shade:[.37,.50,.60],fog:'#79b7d8',top:'#0a4585',mid:'#1f74b9',hor:'#90cde6',c:['#fffdf0','#dcebf3','#a6cae4','#719fca','#4f86b8'],air:'#2876a9',ink:'#10243c',dir:[.60,.66,.30],disc:1,night:0},
 {t:.32,sun:[1.10,1.0,.80],shade:[.37,.46,.56],fog:'#a3c3cf',top:'#164f8d',mid:'#3f86ba',hor:'#d9dcc4',c:['#fff8dc','#f2e3cc','#b9c7d2','#7f9dbf','#5a80ac'],air:'#4a8aa6',ink:'#1a2740',dir:[-.12,.60,-.52],disc:1,night:0},
 {t:.56,sun:[1.22,.88,.55],shade:[.40,.37,.50],fog:'#eab08c',top:'#2f5c9a',mid:'#c38d8b',hor:'#ffd392',c:['#fff1c6','#ffca8e','#ec9a80','#a87492','#6d6394'],air:'#b3747c',ink:'#2a2140',dir:[-.05,.205,-.97],disc:1,night:0},
 {t:.76,sun:[.74,.54,.62],shade:[.27,.26,.44],fog:'#9c6688',top:'#17275a',mid:'#66478a',hor:'#f58d68',c:['#ffb892','#d37d8d','#885a8e','#54407a','#373063'],air:'#573d78',ink:'#171433',dir:[-.06,.17,-.985],disc:.35,night:.22},
 {t:1,  sun:[.42,.56,.80],shade:[.115,.175,.32],fog:'#234269',top:'#050c24',mid:'#0d214a',hor:'#2f5585',c:['#a4bddb','#6683ae','#3d5988','#28406f','#1a2d55'],air:'#132c55',ink:'#050a1c',dir:[.52,.62,-.42],disc:0,night:1}];
function palette(t){let i=0;while(i<PAL.length-2&&t>PAL[i+1].t)i++;const a=PAL[i],b=PAL[i+1],k=sstep(0,1,(t-a.t)/(b.t-a.t)),m=(x,y)=>x.map((q,j)=>mix(q,y[j],k)),h=(x,y)=>m(hx(x),hx(y));
  return{sun:m(a.sun,b.sun),shade:m(a.shade,b.shade),fog:h(a.fog,b.fog),top:h(a.top,b.top),mid:h(a.mid,b.mid),hor:h(a.hor,b.hor),c:a.c.map((q,j)=>h(q,b.c[j])),ink:h(a.ink,b.ink),air:h(a.air,b.air),dir:V.norm(m(a.dir,b.dir)),disc:mix(a.disc,b.disc,k),night:mix(a.night,b.night,k)};}
