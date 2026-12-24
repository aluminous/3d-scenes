/* ───────────────────────── what stands where ───────────────────────── */
// local x runs along the bedding, y is across it: yaw turns it, dip lifts its far end, roll rocks it
function pose(x,y,z,s,yaw,dip,roll){
  const cx=Math.cos(roll),sx=Math.sin(roll),cz=Math.cos(dip),sz=Math.sin(dip),cy=Math.cos(yaw),sy=Math.sin(yaw);
  return[cy*cz*s[0],sz*s[0],-sy*cz*s[0],0,(-cy*cx*sz+sy*sx)*s[1],cx*cz*s[1],(sy*cx*sz+cy*sx)*s[1],0,(cy*sx*sz+sy*cx)*s[2],-sx*cz*s[2],(-sy*sx*sz+cy*cx)*s[2],0,x,y,z,1];
}
const rocks=[],TREES=[],BUSHES=[];let STAT=null;
const VAR=8,ONE=[1,1,1];
// distance from a rock's flat sides, negative inside, and the side it is measured from
function gapTo(r,x,y,z){let m=-1e9,n=null;for(const p of r.o.pl){const D=(x-r.x)*p[0]+(y-r.y)*p[1]+(z-r.z)*p[2]-p[3];if(D>m){m=D;n=p;}}return{d:m,n};}
function placeRocks(){
  let R=rng(11);const PI=Math.PI,HZ=[557,540,540],FL=957.6;
  // Composition is taken from the drawings: things are named by where they stand on the page (x, and y below the horizon,
  // in the 1456-wide pictures) and by their width there, then dropped onto the hill along that line of sight.
  const hit=(v,px,dy)=>{const w=VIEWS[v],X=(px-728)/FL,a=w.yaw+Math.atan(X),q=Math.sqrt(1+X*X),t=-dy/FL/q,ey=H(w.x,w.z)+w.eye;let best=-9,B=null;
    for(let d=3;d<330;d*=1.02){const x=w.x+Math.sin(a)*d,z=w.z-Math.cos(a)*d;if(Math.abs(x)>394||Math.abs(z)>394)break;const s=(H(x,z)-ey)/d;if(s>best){best=s;B={x,z,d};}if(s>=t)break;}
    B.w=p=>p/FL*B.d*q;return B;};
  const add=(c,o)=>{const e=recipe({seed:rocks.length+3,...o}),r={hero:1,x:c[0],y:c[1],z:c[2],o:e,R:e.Rm,h:c[1]+e.Rm-H(c[0],c[2]),pal:o.pal,moss:o.moss,b:o.b||1};rocks.push(r);return r;};
  // a crag is drawn on the page: its outline in picture pixels (convex), the faces it turns to us and the run of its grain.
  // foot: where it meets the grass. f: front faces, right, up and toward us, with their distance in mean radii.
  // g: slope of the grain on the page, how far its broad side leans toward us, and a flake's length, thickness and width in pixels
  const crag=(v,foot,out,{back=0,lift=.30,f,g,edge=[.10,.45],...o})=>{   // lift: our grass stands taller than the drawn one
    const w=VIEWS[v],B=hit(v,foot[0],foot[1]-HZ[v]),D0=B.d+back,ey=H(w.x,w.z)+w.eye,A0=w.yaw+Math.atan((foot[0]-728)/FL),r=[Math.cos(A0),0,Math.sin(A0)],z=[-Math.sin(A0),0,Math.cos(A0)],E=rng(rocks.length*71+3);
    const P=out.map(([x,y])=>{const X=(x-728)/FL,D=w.yaw+Math.atan(X)-A0;return[D0*Math.tan(D),ey-(y-HZ[v])/FL/Math.sqrt(1+X*X)*D0/Math.cos(D)];}),n=P.length;
    let A=0,cx=0,cy=0;P.forEach((p,i)=>{const q=P[(i+1)%n],k=p[0]*q[1]-q[0]*p[1];A+=k;cx+=(p[0]+q[0])*k;cy+=(p[1]+q[1])*k;});cx/=3*A;cy/=3*A;const Rm=Math.sqrt(Math.abs(A)/2/PI),s=Math.sign(A),pl=[];P.forEach(p=>p[1]+=lift*clamp((p[1]-cy)/Rm*2+.4,-1.6,1));   // crowns go up, feet go down
    const W=(a,b,c,h)=>pl.push([r[0]*a+z[0]*c,b,r[2]*a+z[2]*c,h]);
    f.forEach(q=>{const l=Math.hypot(q[0],q[1],q[2]);W(q[0]/l,q[1]/l,q[2]/l,q[3]*Rm);});
    P.forEach((p,i)=>{const q=P[(i+1)%n],dx=q[0]-p[0],dy=q[1]-p[1],l=Math.hypot(dx,dy),a=dy/l*s,b=-dx/l*s,h=(p[0]-cx)*a+(p[1]-cy)*b;if(h<=0&&STAT)STAT.push(['not convex',v,foot,i]);
      const t=edge[0]+(edge[1]-edge[0])*E(),u=.2+E()*.5;W(a*Math.cos(t),b*Math.cos(t),Math.sin(t),h*Math.cos(t));if(pl.length<NP-2)W(a*Math.cos(u),b*Math.cos(u),-Math.sin(u),h*Math.cos(u));});
    W(0,.1,-1,Rm*.95);const an=g[0]*PI/180,k=g[1],c=[B.x-z[0]*back+r[0]*cx,cy,B.z-z[2]*back+r[2]*cx],m=D0/FL*Math.sqrt(1+((foot[0]-728)/FL)**2),V3=(a,b,q)=>[r[0]*a+z[0]*q,b,r[2]*a+z[2]*q];
    if(STAT)STAT.push([v,foot,+D0.toFixed(1),+Rm.toFixed(2),pl.length]);
    return add(c,{pl,l:V3(Math.cos(an),Math.sin(an),g[2]??.1),t:V3(-Math.sin(an),Math.cos(an),k),S:[g[3]*m,g[4]*m,g[5]*m],...o});};
  const small=(v,l,pal,moss,dip)=>{for(const[px,dy,wide]of l){const g=hit(v,px,dy),s=g.w(wide)*.42;
    for(let i=0;i<(wide>44?3:1);i++){const e=i?.35+R()*.3:1,x=g.x+(i?(R()-.5)*s*2.6:0),z=g.z+(i?(R()-.5)*s*2:0);
      rocks.push({x,z,y:H(x,z)+s*e*.14,s:[s*e*(1+R()*.3),s*e*(.7+R()*.5),s*e*(.85+R()*.4)],yaw:(v?0:PI)+(R()-.5)*.6,dip:dip+(R()-.5)*.2,roll:(v?.2:-.2)+(R()-.5)*.2,va:R()*VAR|0,pal:clamp(pal+(R()-.5)*.4,0,1),moss,R:s*e*.95,h:s*e*1.1});}}};
  // stone path: the great overhang at the right, the grey dome behind it, the standing stone on the shoulder
  crag(0,[1240,486],[[1228,318],[1247,300],[1290,287],[1360,292],[1470,335],[1600,430],[1600,580],[1250,560],[1226,470],[1218,372]],{f:[[-.62,-.22,.75,.62],[-.25,-.45,.86,.60],[.25,.05,.95,.72]],g:[-55,.45,.1,66,13,26],pal:.12,moss:.45,step:.20,edge:[.05,.35]});
  crag(0,[1240,486],[[1256,213],[1281,192],[1302,190],[1330,195],[1362,216],[1415,262],[1470,330],[1440,360],[1330,330],[1290,284],[1264,243]],{back:3.2,f:[[-.55,-.35,.75,.62],[.15,.45,.88,.66],[.05,-.2,.97,.70]],g:[-38,.75,.1,74,14,30],pal:.10,moss:.4,step:.20});
  crag(0,[1240,486],[[1339,176],[1350,167],[1386,158],[1404,162],[1460,177],[1560,215],[1600,330],[1500,350],[1390,250],[1344,202]],{back:6.5,f:[[-.6,-.25,.75,.60],[.25,.40,.88,.62]],g:[-36,.8,.1,80,16,34],pal:.08,moss:.3,step:.16});
  crag(0,[1240,486],[[1378,276],[1398,268],[1440,288],[1500,322],[1520,360],[1470,366],[1420,334],[1384,300]],{back:-.4,f:[[.10,.40,.9,.55],[-.5,-.1,.86,.62]],g:[-33,1.1,.1,52,12,26],pal:.12,moss:.5});
  crag(0,[1085,452],[[1016,378],[1027,361],[1062,351],[1086,352],[1133,372],[1172,411],[1168,446],[1085,476],[992,468],[1002,406]],{f:[[-.65,-.05,.75,.55],[.10,.50,.85,.58],[.30,.10,.95,.62]],g:[-32,.7,.1,46,9,20],pal:.22,moss:.62,step:.20});
  crag(0,[1085,452],[[1044,388],[1072,378],[1104,384],[1150,408],[1164,424],[1130,440],[1070,446],[1040,424]],{back:-1.5,f:[[.0,.35,.93,.50],[-.6,-.1,.8,.6]],g:[-26,.8,.1,42,9,18],pal:.22,moss:.75});
  crag(0,[1196,446],[[1178,420],[1194,406],[1222,408],[1240,416],[1238,442],[1190,462],[1160,458],[1164,440]],{f:[[-.3,.3,.9,.55],[.4,.5,.75,.6]],g:[24,.8,.1,34,8,16],pal:.3,moss:.5});
  crag(0,[418,600],[[383,462],[411,465],[436,477],[458,490],[474,506],[498,533],[486,600],[430,622],[372,612],[360,545],[368,498]],{f:[[-.50,.0,.86,.58],[.35,.30,.88,.54],[.1,-.3,.95,.62]],g:[-50,.75,.1,44,10,18],pal:.15,moss:.55,step:.22});
  crag(0,[418,600],[[351,485],[362,458],[372,470],[386,494],[400,560],[392,616],[350,614],[342,598],[344,525]],{back:.5,f:[[-.75,.05,.65,.50],[.1,.3,.95,.50]],g:[-62,.7,.1,42,10,16],pal:.15,moss:.5,step:.2,edge:[.05,.3]});
  small(0,[[228,130,90],[455,90,95],[265,75,40],[80,165,38],[790,-14,85],[1035,-97,75],[1195,-125,80],[885,-75,52],[940,-92,48],[880,-46,32],[715,-22,30],[655,3,28],[540,26,24],[125,175,42],[560,170,30],[1120,-70,34],[690,120,26],[330,175,34]],.2,.28,.32);
  // sea slope
  crag(1,[150,652],[[37,604],[60,580],[86,564],[119,560],[143,574],[170,596],[205,640],[176,672],[80,668],[40,640]],{f:[[-.45,-.08,.88,.56],[-.05,.30,.95,.58],[.45,.10,.88,.62]],g:[-31,.8,.1,38,10,19],pal:.42,moss:.32,step:.20});
  crag(1,[150,652],[[148,584],[206,577],[226,590],[238,601],[264,608],[284,636],[262,664],[190,676],[146,650]],{back:.5,f:[[-.35,-.05,.93,.55],[.35,.40,.85,.55]],g:[-31,.8,.1,40,11,20],pal:.25,moss:.32,step:.18});
  crag(1,[10,606],[[-60,566],[-20,556],[10,559],[31,575],[34,600],[10,624],[-50,620]],{f:[[-.4,.0,.9,.6],[.1,.4,.9,.6]],g:[-28,.8,.1,30,9,17],pal:.45,moss:.4});
  crag(1,[20,520],[[-60,470],[-10,463],[22,470],[45,484],[84,512],[70,528],[-10,526],[-60,510]],{f:[[-.3,.1,.95,.5],[.2,.5,.85,.5]],g:[-30,.8,.1,34,8,17],pal:.35,moss:.4});
  crag(1,[52,358],[[4,334],[22,316],[46,306],[62,311],[82,334],[94,356],[60,366],[8,360]],{f:[[-.5,.0,.86,.6],[.2,.4,.9,.58]],g:[-34,.8,.1,28,8,15],pal:.3,moss:.4,step:.2});
  crag(1,[148,398],[[114,366],[138,356],[160,370],[180,392],[176,404],[136,402],[118,388]],{f:[[-.4,.1,.9,.6],[.3,.4,.86,.58]],g:[-34,.8,.1,24,7,13],pal:.3,moss:.4});
  crag(1,[234,424],[[208,412],[222,404],[240,403],[256,416],[254,428],[216,428]],{f:[[-.3,.2,.9,.6],[.3,.4,.86,.6]],g:[-30,.8,.1,18,6,11],pal:.3,moss:.4});
  small(1,[[325,45,48],[488,68,66],[355,132,62],[600,188,78],[35,220,58],[502,228,30],[15,45,46],[35,-35,86],[105,-128,54],[53,-190,90],[140,-155,78],[230,-122,74],[545,-13,40],[717,35,52],[1012,105,66],[1228,150,66],[370,-80,24],[430,-35,28],[660,140,26],[840,150,40],[960,170,46],[1080,215,60],[1320,60,30],[1290,48,34],[1395,95,40],[760,95,28]],.3,.28,-.24);
  // old oak: the ridge of grey schist under the tree, the slab in the meadow, the boulders at the right
  crag(2,[1130,486],[[1056,474],[1084,440],[1110,419],[1146,403],[1196,401],[1226,420],[1250,470],[1200,510],[1110,520],[1050,508]],{f:[[-.45,-.05,.88,.52],[-.10,.55,.83,.50],[.25,.15,.95,.62]],g:[38,.6,.1,40,9,18],pal:.97,moss:.35,step:.10,tilt:.5,relief:.6});
  crag(2,[1130,486],[[1000,470],[1032,444],[1062,436],[1096,428],[1100,470],[1060,512],[978,516],[976,500]],{back:-.8,f:[[-.10,.45,.88,.52],[-.4,-.15,.9,.58]],g:[36,.5,.1,52,8,19],pal:.86,moss:.45,tilt:.6});
  crag(2,[1130,486],[[1206,408],[1228,392],[1248,376],[1272,368],[1298,372],[1316,392],[1322,450],[1270,480],[1210,470]],{back:2.6,f:[[-.4,-.05,.9,.55],[.2,.35,.92,.55]],g:[30,.8,.1,32,10,18],pal:.86,moss:.5,step:.16});
  crag(2,[1130,486],[[1110,470],[1132,460],[1150,466],[1152,492],[1130,512],[1104,506]],{back:-2.2,f:[[-.3,.1,.95,.55],[.4,.4,.82,.6]],g:[48,.8,.1,22,9,13],pal:.92,moss:.4});
  crag(2,[1384,408],[[1336,398],[1366,391],[1402,401],[1414,410],[1390,420],[1340,420]],{f:[[-.2,.3,.93,.55],[.3,.4,.86,.6]],g:[14,.8,.1,24,6,14],pal:.6,moss:.4});
  crag(2,[790,700],[[664,690],[690,658],[724,630],[770,612],[828,616],[862,632],[880,668],[850,706],[740,722],[670,716]],{f:[[-.35,-.05,.93,.50],[.10,.55,.83,.50],[.35,.05,.93,.6]],g:[27,.42,.12,96,9,30],pal:.90,moss:.38,step:.12,tilt:.6,relief:.7});
  crag(2,[900,690],[[848,642],[880,622],[922,622],[949,634],[940,660],[900,690],[850,686]],{f:[[-.15,-.1,.98,.55],[.1,.6,.8,.52]],g:[14,.6,.1,70,11,34],pal:.88,moss:.4,tilt:.55});
  crag(2,[1350,690],[[1198,604],[1214,580],[1242,559],[1274,537],[1340,511],[1386,506],[1404,513],[1432,541],[1446,600],[1400,640],[1300,640],[1206,622]],{f:[[-.16,-.60,.78,.66],[.02,.55,.84,.40],[-.42,.30,.86,.55]],g:[29,.55,.12,112,13,40],pal:.88,moss:.40,step:.12,tilt:.55,relief:.6});
  crag(2,[1350,690],[[1384,596],[1408,566],[1440,539],[1490,526],[1560,532],[1600,600],[1590,700],[1450,720],[1404,672],[1382,632]],{back:-.6,f:[[-.30,-.45,.84,.58],[-.05,.55,.83,.46]],g:[36,.55,.12,104,14,38],pal:.88,moss:.36,step:.12,tilt:.55,relief:.6});
  crag(2,[1350,690],[[1288,596],[1380,590],[1430,610],[1440,680],[1396,690],[1330,676],[1284,640]],{back:.8,f:[[-.2,-.2,.95,.6]],g:[24,.8,.1,44,12,24],pal:.9,moss:.4});
  small(2,[[695,72,48],[745,62,38],[600,92,42],[340,109,34],[570,-18,56],[1250,-63,46],[1285,-98,44],[890,-93,54],[860,-13,32],[700,-18,44],[1070,-128,28],[1180,-83,42],[820,-60,24],[930,-20,30],[1010,60,30],[540,150,26],[230,140,24]],.75,.28,.28);
  // what is left to chance keeps out of the pictures: not between a viewpoint and what it looks at
  const V3=VIEWS.slice(0,3),framed=(x,z,D)=>V3.some(v=>{const dx=x-v.x,dz=z-v.z,d=Math.hypot(dx,dz);return d<D&&Math.abs(((Math.atan2(dx,-dz)-v.yaw+3*PI)%TAU)-PI)<.80;});
  R=rng(23);
  // scatter, in loose families that share one bedding and follow the slope
  for(let k=0;k<78;k++){
    const a=R()*TAU,r=60+Math.sqrt(R())*300,cx=Math.cos(a)*r*.85,cz=Math.sin(a)*r,n=2+(R()*7|0),S=.25+R()*R()*2.2,west=cx<0?0:PI,yaw=(R()-.5)*.8,dip=.12+R()*.36,pal=sstep(-40,90,cz)*.7+R()*.3;
    for(let i=0;i<n;i++){const x=cx+(R()-.5)*S*9,z=cz+(R()-.5)*S*7,s=S*(i?.2+R()*.6:1);if(Math.abs(x)>392||Math.abs(z)>392)continue;
      if(framed(x,z,45)||V3.some(v=>Math.hypot(x-v.x,z-v.z)<8+s*3))continue;let pd=1e9;for(let q=0;q<loopN;q+=4)pd=Math.min(pd,Math.hypot(x-pathPts[q][0],z-pathPts[q][1]));if(pd<1.6+s*1.3)continue;
      rocks.push({x,z,y:H(x,z)+s*.12,s:[s*(1+R()*.45),s*(.75+R()*.6),s*(.9+R()*.4)],yaw:west+yaw+(R()-.5)*.5,dip:dip+(R()-.5)*.2,roll:(R()-.5)*.3,va:R()*VAR|0,pal,moss:.2+R()*.6,R:s*.95,h:s*1.1});}
  }
  // trees and shrubs
  R=rng(37);
  const tr=(px,dy,s,k,yaw,up,o)=>{const g=hit(2,px,dy);TREES.push({x:g.x,z:g.z,s:s*g.d/45,k,yaw,up:up*g.d/45,o});};
  tr(1238,-68,1.02,23,2.5,.35,{lean:-.35});tr(1326,-84,.68,41,2.1,-.5,{fork:1.9,w:3.9,n:22,low:-.65,lean:.2});
  // what has taken root on the ledges: place on the page, foot of the plant, width, share of blossom
  const ledge=(v,foot,back,l)=>{const w=VIEWS[v],B=hit(v,foot[0],foot[1]-HZ[v]),A0=w.yaw+Math.atan((foot[0]-728)/FL);for(const[px,py,wide,fl=0]of l){const X=(px-728)/FL,a=w.yaw+Math.atan(X),D=(B.d+back)/Math.cos(a-A0);
    BUSHES.push({x:w.x+Math.sin(a)*D,z:w.z-Math.cos(a)*D,y:H(w.x,w.z)+w.eye-(py-HZ[v])/FL/Math.sqrt(1+X*X)*D+.18,s:wide/FL*D/2.3,k:R()*3|0,yaw:R()*TAU,fl});}};
  ledge(0,[1240,486],-1.2,[[1424,290,62,.24],[1450,304,40,.12],[1398,284,26],[1432,408,50],[1410,416,30],[1448,446,44,.2],[1300,482,40],[1356,478,30,.2]]);ledge(0,[1240,486],2.4,[[1300,206,22],[1392,232,24]]);
  ledge(0,[1085,452],-1.3,[[1010,456,44],[990,462,34],[1062,434,20],[1118,438,24],[1150,444,18]]);ledge(0,[418,600],-.9,[[394,600,30],[442,604,24,.2],[372,606,22]]);
  ledge(1,[150,652],-.6,[[52,664,60],[230,668,44,.3],[128,672,30]]);ledge(2,[1130,486],-.9,[[1098,480,26],[1176,478,40],[1212,474,30],[1262,472,36],[1066,500,30]]);ledge(2,[1350,690],-1.4,[[1262,676,96],[1220,650,64],[1300,700,50]]);
  const bs=(v,l)=>{for(const[px,dy,wide]of l){const g=hit(v,px,dy),n=wide>70?3:wide>32?2:1;for(let i=0;i<n;i++){const s=g.w(wide)/2.3*(i?.62+R()*.2:n>1?.8:1);BUSHES.push({x:g.x+(i?(i*2-3)*g.w(wide)*.27:0),z:g.z+(R()-.5)*s,s,k:R()*3|0,yaw:R()*TAU});}}};
  bs(0,[[925,-104,66],[1195,-160,56],[985,-104,36],[1060,-100,30],[1428,-60,60],[1130,-140,30]]);
  bs(1,[[195,-140,150],[590,-2,86],[805,56,30],[262,-120,50],[560,2,30],[1165,122,44],[1395,118,66],[1310,52,38],[1362,42,54],[1405,34,32],[1440,66,40],[1275,72,28],[1100,96,30]]);
  bs(2,[[735,-72,104],[640,-30,36],[668,-36,34],[825,-110,32],[878,-128,32],[908,-142,38],[955,-150,40],[480,14,50],[515,4,32],[45,246,96],[1000,135,90],[1240,92,120],[800,-18,28],[860,-30,20],[1300,-75,56],[770,-50,20],[945,-5,18],[1150,40,40],[290,85,24],[240,40,50]]);
  R=rng(41);
  for(let k=0;k<58;k++){const a=R()*TAU,r=110+R()*270,cx=Math.cos(a)*r,cz=Math.sin(a)*r,n=1+(R()*4|0);for(let i=0;i<n;i++){const x=cx+(R()-.5)*16,z=cz+(R()-.5)*16;
    if(framed(x,z,120)||V3.some(v=>Math.hypot(x-v.x,z-v.z)<26))continue;if(pathPts.some((p,q)=>q<loopN&&q%6==0&&Math.hypot(x-p[0],z-p[1])<4))continue;BUSHES.push({x,z,s:.9+R()*2.2,k:R()*3|0,yaw:R()*TAU});}}
  placeMore();
}
