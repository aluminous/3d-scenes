// Every tree in the forest: how it is built, what it wears, and where it likes to stand.
import {LEAF as L} from './textures.js';
export const BARK={REDWOOD:0,SPRUCE:1,BIRCH:2,CHERRY:3,ROCK:4,WOOD:5,CYPRESS:6,GLOW:7,MAPLE:8,ROCKS:9,STUMP:10,LOG:11,ROCK2:12,PINE:13,OAK:14,BEECH:15,BOULDER:16};
const B=BARK;

// Leaf colours. Three per palette; each plant blends two neighbours, picked by its own random number.
const pal={
  redwood:['#3f5a2c','#52682f','#33502f'],spruce:['#2b4a30','#3a5a38','#2d4d42'],fir:['#2f5146','#3f6350','#33553f'],hemlock:['#3c5c2c','#4c6b34','#33522c'],
  scots:['#46643a','#587344','#3d5f45'],whitepine:['#4d6e48','#5f7d52','#446650'],blackpine:['#2f4f2c','#3d5f30','#2a4732'],juniper:['#4f6a55','#5d7758','#48604c'],
  sugar:['#c4602a','#d18a2e','#b8431f'],round:['#b5381f','#cf6f24','#d99b35'],scarlet:['#8c2a20','#a83e22','#7b2a29'],oak:['#8d4a24','#a8652c','#77602c'],beech:['#b5752f','#c79a3c','#9a8a35'],
  gold:['#d1a531','#dcbb45','#b9a336'],birch:['#a9b03a','#d3b63a','#7f9a35'],birchgreen:['#7d9838','#97a73d','#b5b040'],rowan:['#b8452a','#c9702f','#a08a38'],larch:['#c79a35','#d3ad4a','#b58a35'],
  lime:['#93a139','#b2aa3b','#7a9238'],cypress:['#5f7a3c','#7c8538','#9a6a33'],tupelo:['#6d7f34','#94652f','#5c7636'],willow:['#7f9442','#93a24b','#71893f'],
  sakura:['#f3bccd','#f8d9e2','#e695b1'],pale:['#fae6ea','#f8dbe3','#f5c9d6'],kanzan:['#da7f9f','#e49ab4','#cd6b8f'],momiji:['#742320','#8f3322','#662227'],fresh:['#6f963a','#83a644','#608a38'],
  fern:['#42652a','#4f7330','#5d732c'],shrub:['#42562a','#5b5e2a','#3b4f2b'],alder:['#4d5a2b','#646634','#41542f'],moss:['#8d9c80','#9aa688','#7d8c74'],reed:['#68763a','#8f8450','#566c34'],flower:['#f2f0e4','#e8c33a','#c98be0'],lily:['#3f7a3a','#55883c','#6d8038'],
  heath:['#4a6b2c','#5d7a31','#75452f'],bare:['#5a4636','#6a5442','#4d3c30']};
export const PALETTE=Object.values(pal);
const P={};Object.keys(pal).forEach((k,i)=>P[k]=i);
export const pk=(layer,name)=>layer+32*P[name]; // how a leaf card names its picture and its colours

// Bark tints, low on the trunk and high up; multiplied into the scan
const tint={none:[[1,1,1],[1,1,1]],scots:[[1.22,1.14,1.08],[2.05,1.02,.50]],black:[[.42,.42,.47],[.52,.47,.46]],birch:[[.26,.25,.25],[1.12,1.10,1.06]],aspen:[[.50,.52,.42],[1.0,1.06,.80]],
  silver:[[1.15,1.2,1.3],[1.9,1.95,2.05]],larch:[[1.15,.92,.82],[1.25,1.0,.85]],douglas:[[.95,.82,.72],[1.0,.9,.8]],burnt:[[.16,.15,.15],[.9,.8,.74]],twig:[[.62,.52,.48],[.62,.52,.48]],redtwig:[[.85,.5,.42],[.85,.5,.42]],
  grey:[[.75,.78,.78],[.95,.98,.98]],keyaki:[[1.05,.98,.92],[1.1,1.0,.92]],momiji:[[.75,.82,.72],[.8,.85,.7]],pale:[[1.25,1.22,1.18],[1.35,1.3,1.22]]};
export const TINTS=Object.values(tint);
const N={};Object.keys(tint).forEach((k,i)=>N[k]=i);
export const bk=(code,name='none')=>-(code+1+32*N[name]);

// where: weight in each biome [redwood, maple, birch, boreal, swamp, blossom]. sp: elbow room in metres. cr: crown radius. tier: 0 canopy, 1 middle, 2 saplings
// shade: how well it does under others. wet: 1 likes wet feet, -1 likes dry ground
const conifer=o=>({k:'c',per:6,step:.52,ang0:-.1,ang1:.7,sag:.18,up:.12,gap:.05,lr:.011,prof:'cone',mode:'spray',bs:.75,flare:.35,sweep:.012,dead:0,leaf:L.SPRUCE,card:1.3,...o});
const broad=o=>({k:'b',env:'oval',pads:48,padR:1.5,padF:.7,pts:1700,n:3000,D:.36,lead:.8,sweep:.05,kink:.1,trop:.12,sag:.02,tip:.006,bs:.8,flare:.45,roots:5,dead:2,card:.9,...o});
export const TREES=[
  // ---- redwood grove
  conifer({id:'redwood veteran',where:[.95],tier:0,sp:4.6,cr:6,h:60,r:1.95,start:.40,len:7.4,step:1.0,per:5,gap:.18,prof:'old',ang0:-.18,ang1:.5,sag:.3,up:.2,lr:.02,leaf:L.REDWOOD,pal:'redwood',card:2.3,bark:B.REDWOOD,bs:1.9,flare:.95,flute:1,top:'broken',limbBark:[B.SPRUCE,'none'],sweep:.004}),
  conifer({id:'redwood',where:[1.7],tier:0,sp:3.4,cr:5,h:47,r:1.2,start:.33,len:5.8,step:.78,per:5,gap:.14,prof:'tall',ang0:-.12,ang1:.6,sag:.3,up:.15,lr:.015,leaf:L.REDWOOD,pal:'redwood',card:2.1,bark:B.REDWOOD,bs:1.7,flare:.8,flute:.9,limbBark:[B.SPRUCE,'none'],sweep:.004}),
  conifer({id:'slender redwood',where:[1.3],tier:0,sp:2.7,cr:4.3,h:38,r:.82,start:.20,len:5,step:.68,per:5,gap:.12,prof:'tall',ang0:-.15,ang1:.6,sag:.26,up:.12,lr:.013,leaf:L.REDWOOD,pal:'redwood',card:1.9,bark:B.REDWOOD,bs:1.5,flare:.7,flute:.8,dead:8,limbBark:[B.SPRUCE,'none'],sweep:.005}),
  conifer({id:'young redwood',where:[.55],tier:1,sp:1.9,cr:2.6,shade:.8,h:15,r:.22,start:.05,len:3,step:.5,per:5,sag:.22,leaf:L.REDWOOD,pal:'redwood',card:1.3,bark:B.REDWOOD,bs:.9,limbBark:[B.SPRUCE,'none']}),
  conifer({id:'Douglas fir',where:[.7,0,0,.1],tier:0,sp:2.8,cr:4.6,h:43,r:.68,start:.42,len:5.3,step:.7,per:5,gap:.2,prof:'crown',ang0:-.2,ang1:.7,sag:.2,up:.22,lr:.014,pal:'fir',card:1.7,bark:B.MAPLE,tint:'douglas',bs:1.3,flare:.5,dead:16,sweep:.006}),
  conifer({id:'hemlock',where:[.9,.35],tier:1,sp:2.2,cr:3.2,shade:.9,h:20,r:.24,start:.08,len:3.7,step:.42,per:6,gap:.08,ang0:-.12,ang1:.5,sag:.34,up:.08,pal:'hemlock',card:1.25,bark:B.SPRUCE,top:'nod',dead:5}),
  broad({id:'bigleaf maple',where:[.65],tier:1,sp:2.6,cr:5.2,shade:.7,wet:.4,h:13.5,r:.24,stems:3,spread:.42,env:'round',y0:.34,pads:40,padR:1.6,n:2600,leaf:L.MAPLE,pal:'lime',card:.95,bark:B.MAPLE,moss:18,sag:.03,kink:.2,pts:1300}),
  conifer({id:'burnt snag',where:[.16],tier:0,sp:3.2,cr:1.5,h:16,r:.95,snag:1,start:.5,len:1.6,step:1.6,per:2,bark:B.REDWOOD,tint:'burnt',bs:1.6,flare:.8,flute:1,dead:4,top:'snapped',sweep:.02,lr:.03}),
  // ---- autumn hardwoods
  broad({id:'sugar maple',where:[0,1.5],tier:0,sp:2.9,cr:5.2,h:18,r:.34,fork:.38,leaders:3,split:.34,env:'oval',y0:.33,pads:58,padR:1.55,n:3700,leaf:L.MAPLE,pal:'sugar',card:.86,bark:B.MAPLE,pts:2200}),
  broad({id:'round maple',where:[0,1.2],tier:0,sp:2.8,cr:5,h:13.5,r:.27,fork:.25,leaders:3,split:.5,env:'round',y0:.29,pads:50,padR:1.5,n:3300,leaf:L.MAPLE,pal:'round',card:.82,bark:B.MAPLE,pts:2000}),
  broad({id:'red maple',where:[0,1.1,.05,0,.35],tier:1,sp:2.1,cr:3.6,wet:.5,h:12.5,r:.16,stems:2,spread:.2,env:'oval',y0:.32,pads:30,padR:1.25,n:2000,leaf:L.MAPLE,pal:'scarlet',card:.72,bark:B.BEECH,tint:'grey',kink:.15,pts:1100}),
  broad({id:'red oak',where:[0,.8],tier:0,sp:3.4,cr:7,wet:-.3,h:16.5,r:.46,fork:.29,leaders:3,split:.62,env:'dome',y0:.27,pads:60,padR:1.7,n:4400,D:.4,leaf:L.OAK,pal:'oak',card:.9,bark:B.OAK,bs:1,kink:.35,sweep:.08,dead:5,roots:7,flare:.6,pts:2400}),
  broad({id:'beech',where:[.03,.75],tier:0,sp:2.8,cr:5,shade:.7,h:17,r:.34,env:'oval',y0:.24,lead:.88,pads:64,padR:1.35,padF:.45,n:4400,leaf:L.BEECH,pal:'beech',card:.74,bark:B.BEECH,bs:1,trop:.02,roots:7,flare:.75,dead:1,pts:2400}),
  conifer({id:'white pine',where:[0,.4,.12],tier:0,sp:2.8,cr:4.2,h:25,r:.36,start:.30,len:4.4,step:.95,per:6,gap:.12,prof:'crown',mode:'plate',ang0:.0,ang1:.75,sag:.0,up:.22,leaf:L.PINE,pal:'whitepine',card:1.0,bark:B.PINE,tint:'grey',bs:.9,dead:10}),
  broad({id:'young maple',where:[.06,1.2],tier:2,sp:1.1,cr:1.5,shade:.8,h:5.6,r:.04,env:'oval',y0:.18,lead:.92,pads:20,padR:.75,pts:330,n:620,D:.26,leaf:L.MAPLE,pal:'gold',card:.55,bark:B.BEECH,tint:'twig',bs:.35,flare:.15,roots:0,dead:0}),
  // ---- pine and birch
  broad({id:'Scots pine',where:[0,0,1.5,.22],tier:0,sp:2.3,cr:3.7,wet:-.5,h:23,r:.2,env:'crown',y0:.60,lead:.93,pads:16,padR:1.35,padF:.25,pts:1150,n:1800,tuft:1,sweep:.03,kink:.14,trop:.1,leaf:L.PINE,pal:'scots',card:.70,bark:B.PINE,tint:'scots',tone:[.30,.50],bs:1,dead:12,flare:.3,roots:5}),
  broad({id:'leaning Scots pine',where:[0,0,1.1,.12],tier:0,sp:2.3,cr:4.2,wet:-.5,h:19.5,r:.19,env:'flat',y0:.52,lead:.9,pads:14,padR:1.5,padF:.23,pts:1100,n:1700,tuft:1,sweep:.06,kink:.25,trop:.08,leaf:L.PINE,pal:'scots',card:.70,bark:B.PINE,tint:'scots',tone:[.25,.45],bs:1,dead:9,flare:.3,off:1.4}),
  broad({id:'old Scots pine',where:[0,0,.45,.05],tier:0,sp:3.1,cr:5.4,wet:-.4,h:15,r:.31,fork:.36,leaders:2,split:.6,env:'flat',y0:.36,pads:19,padR:1.6,padF:.25,pts:1450,n:2350,tuft:1,sweep:.08,kink:.45,trop:.06,leaf:L.PINE,pal:'scots',card:.74,bark:B.PINE,tint:'scots',tone:[.28,.55],bs:1.1,dead:8,flare:.45,roots:6}),
  conifer({id:'pole pine',where:[0,0,.7,.1],tier:1,sp:1.6,cr:1.9,wet:-.4,h:11.5,r:.11,start:.42,len:1.9,step:.5,per:5,gap:.1,prof:'crown',mode:'tuft',ang0:.15,ang1:.95,sag:-.05,up:.2,leaf:L.PINE,pal:'scots',card:.72,bark:B.PINE,tint:'scots',tone:[.38,.72],bs:.6,dead:9,sweep:.03}),
  conifer({id:'young pine',where:[0,0,1.1,.1],tier:2,sp:1.1,cr:1.1,wet:-.4,h:4.6,r:.055,start:.05,len:1.25,step:.42,per:5,mode:'tuft',ang0:.35,ang1:1.1,sag:-.12,up:.25,leaf:L.PINE,pal:'scots',card:.6,bark:B.PINE,tint:'twig',bs:.4,flare:.1}),
  broad({id:'silver birch',where:[.03,.45,1.25,.05],tier:0,sp:1.9,cr:2.7,h:17,r:.13,env:'oval',y0:.26,lead:.95,pads:46,padR:1.0,pts:1500,n:2500,sweep:.05,kink:.12,trop:.2,leaf:L.BIRCH,pal:'birch',card:.66,bark:B.BIRCH,tint:'birch',tone:[.02,.10],twig:[B.CHERRY,'twig'],hang:[90,1.3],bs:.8,flare:.35,roots:3}),
  broad({id:'birch clump',where:[0,.2,.8,.04,.1],tier:0,sp:2.3,cr:3.2,h:13,r:.095,stems:4,spread:.2,env:'round',y0:.24,lead:.92,pads:48,padR:1.05,pts:1600,n:2700,sweep:.06,trop:.16,leaf:L.BIRCH,pal:'birchgreen',card:.64,bark:B.BIRCH,tint:'birch',tone:[.03,.12],twig:[B.CHERRY,'twig'],hang:[80,1.2],bs:.6,flare:.3,roots:2}),
  broad({id:'young birch',where:[0,.25,1.0,.12],tier:2,sp:1,cr:1,h:5.4,r:.03,env:'oval',y0:.16,lead:.95,pads:18,padR:.6,pts:300,n:560,D:.25,trop:.3,leaf:L.BIRCH,pal:'birch',card:.48,bark:B.CHERRY,tint:'twig',bs:.35,flare:.1,roots:0,dead:0}),
  broad({id:'aspen',where:[0,.15,.75,.12],tier:0,sp:1.7,cr:2.3,wet:.2,h:16,r:.13,env:'column',y0:.44,lead:.94,pads:34,padR:1.0,pts:1200,n:2200,trop:.14,leaf:L.ROUND,pal:'gold',card:.62,bark:B.BIRCH,tint:'aspen',tone:[.05,.4],twig:[B.BEECH,'twig'],bs:.8,flare:.3,dead:7}),
  broad({id:'rowan',where:[.04,.1,.45,.05],tier:1,sp:1.4,cr:2,shade:.4,h:6.2,r:.055,stems:3,spread:.26,env:'vase',y0:.24,pads:25,padR:.8,pts:520,n:1100,D:.28,leaf:L.SPRIG,pal:'rowan',card:.6,bark:B.CHERRY,tint:'twig',bs:.45,flare:.1,roots:0,dead:0}),
  conifer({id:'juniper',where:[0,0,.5,.12],tier:2,sp:1,cr:.8,wet:-.5,h:2.7,r:.05,start:.03,len:.95,step:.17,per:5,prof:'flame',ang0:.7,ang1:1.25,sag:0,up:.2,pal:'juniper',card:.55,bark:B.SPRUCE,bs:.3,flare:.1}),
  // ---- boreal
  conifer({id:'Norway spruce',where:[0,0,.18,1.5],tier:0,sp:2.1,cr:2.9,h:25,r:.28,start:.05,len:3.5,step:.47,per:6,gap:.08,ang0:-.32,ang1:.62,sag:.12,up:.34,hangs:3,pal:'spruce',card:1.35,bark:B.SPRUCE}),
  conifer({id:'ragged spruce',where:[0,0,.06,1.2],tier:0,sp:1.8,cr:2,h:19,r:.22,start:.07,len:2.5,step:.42,per:5,gap:.24,prof:'spire',ang0:-.45,ang1:.4,sag:.12,up:.32,hangs:2,pal:'spruce',card:1.1,bark:B.SPRUCE,dead:10}),
  conifer({id:'half-grown spruce',where:[0,.03,.2,1.2],tier:1,sp:1.6,cr:1.9,shade:.8,h:11,r:.12,start:.03,len:2.35,step:.36,per:6,gap:.05,ang0:-.22,ang1:.7,sag:.1,up:.26,hangs:1,pal:'spruce',card:1.0,bark:B.SPRUCE,bs:.6}),
  conifer({id:'young spruce',where:[0,.03,.25,1.4],tier:2,sp:1,cr:1,shade:.8,h:3.6,r:.04,start:.02,len:1.25,step:.26,per:5,ang0:-.05,ang1:.8,sag:.05,up:.16,pal:'spruce',card:.62,bark:B.SPRUCE,bs:.35,flare:.1}),
  conifer({id:'spire fir',where:[0,0,0,1.1],tier:0,sp:1.5,cr:1.4,h:16,r:.16,start:.04,len:1.75,step:.31,per:6,gap:.05,prof:'spire',ang0:-.5,ang1:.35,sag:.05,up:.2,pal:'fir',card:.85,bark:B.BEECH,tint:'grey',bs:.8}),
  conifer({id:'larch',where:[0,0,.1,.55],tier:0,sp:2,cr:2.4,h:18.5,r:.2,start:.12,len:3,step:.5,per:5,gap:.14,ang0:-.1,ang1:.5,sag:.16,up:.3,pal:'larch',card:1.0,thin:.62,bark:B.SPRUCE,tint:'larch'}),
  conifer({id:'silver snag',where:[0,0,.1,.22],tier:1,sp:1.5,cr:.8,h:12.5,r:.17,snag:1,start:.25,len:1.5,step:.55,per:3,gap:.3,ang0:-.3,ang1:.3,sag:.1,up:.1,bark:B.WOOD,tint:'silver',bs:.9,top:'snapped',dead:6,lr:.022}),
  // ---- cypress swamp
  broad({id:'old cypress',where:[0,0,0,0,1.1],tier:0,sp:2.9,cr:5,wet:1,h:21,r:.42,env:'flat',y0:.58,lead:.9,pads:38,padR:1.4,padF:.5,pts:1500,n:2400,trop:.0,leaf:L.CYPRESS,pal:'cypress',card:1.05,bark:B.CYPRESS,bs:1.1,flare:2.3,flareY:1.5,roots:8,moss:46,dead:8,kink:.2}),
  conifer({id:'cypress',where:[0,0,0,0,1.4],tier:0,sp:2.2,cr:2.9,wet:1,h:18,r:.30,start:.34,len:3.3,step:.36,per:6,gap:.12,prof:'crown',ang0:-.05,ang1:.6,sag:.16,up:.16,leaf:L.CYPRESS,pal:'cypress',card:1.5,bark:B.CYPRESS,bs:1,flare:1.9,flareY:1.2,flute:1.1,moss:22,dead:8}),
  conifer({id:'young cypress',where:[0,0,0,0,1.0],tier:1,sp:1.3,cr:1.5,wet:1,h:8,r:.1,start:.12,len:1.9,step:.3,per:5,gap:.1,ang0:.05,ang1:.7,sag:.14,up:.1,leaf:L.CYPRESS,pal:'cypress',card:1.05,bark:B.CYPRESS,bs:.6,flare:.9,flareY:.7}),
  broad({id:'water tupelo',where:[0,0,0,0,.8],tier:0,sp:2.1,cr:3,wet:1,h:15.5,r:.25,env:'oval',y0:.52,lead:.9,pads:36,padR:1.2,pts:1300,n:2200,leaf:L.BEECH,pal:'tupelo',card:.74,bark:B.OAK,tint:'grey',flare:2.0,flareY:1.1,roots:4,moss:12,dead:5}),
  broad({id:'willow',where:[0,.05,.08,0,.5,.12],tier:1,sp:2.7,cr:4.2,wet:.9,h:9,r:.33,fork:.22,leaders:4,split:.7,env:'dome',y0:.36,pads:32,padR:1.3,pts:800,n:900,trop:.1,leaf:L.BEECH,pal:'willow',card:.6,bark:B.OAK,hang:[620,3.1],hangLeaf:L.WILLOW,kink:.4,flare:.6}),
  broad({id:'swamp alder',where:[0,.06,.1,0,.9],tier:2,sp:1.3,cr:1.8,wet:.8,shade:.5,h:4.6,r:.04,stems:5,spread:.42,env:'vase',y0:.18,pads:22,padR:.75,pts:420,n:900,D:.28,leaf:L.ROUND,pal:'alder',card:.52,bark:B.CHERRY,tint:'twig',bs:.4,flare:.1,roots:0,dead:0}),
  // ---- blossom orchard
  broad({id:'spreading cherry',where:[0,0,0,0,0,1.2],tier:0,sp:3.3,cr:5,h:8,r:.25,fork:.20,leaders:4,split:1.0,env:'dome',y0:.26,pads:50,padR:1.25,padF:.6,pts:2100,n:3800,D:.32,trop:.06,leaf:L.BLOSSOM,pal:'sakura',card:.70,bark:B.CHERRY,kink:.5,sweep:.09,roots:6}),
  broad({id:'cherry',where:[0,.02,0,0,0,1.3],tier:0,sp:2.6,cr:3.6,h:6.6,r:.17,fork:.24,leaders:3,split:.62,env:'vase',y0:.24,pads:38,padR:1.05,padF:.7,pts:1500,n:2700,D:.3,trop:.12,leaf:L.BLOSSOM,pal:'pale',card:.64,bark:B.CHERRY,kink:.4,sweep:.07}),
  broad({id:'weeping cherry',where:[0,0,0,0,0,.26],tier:0,sp:3.0,cr:3.7,h:7,r:.22,fork:.34,leaders:4,split:.85,env:'dome',y0:.42,pads:30,padR:1.1,padF:.6,pts:800,n:900,D:.32,leaf:L.BLOSSOM,pal:'sakura',card:.62,bark:B.CHERRY,hang:[620,2.7],hangLeaf:L.BLOSSOM,kink:.4}),
  broad({id:'deep pink cherry',where:[0,0,0,0,0,.65],tier:1,sp:2.3,cr:2.7,h:5.4,r:.13,fork:.26,leaders:4,split:.5,env:'vase',y0:.27,pads:28,padR:.9,padF:.8,pts:1100,n:2000,D:.28,trop:.2,leaf:L.BLOSSOM,pal:'kanzan',card:.6,bark:B.CHERRY,kink:.25}),
  broad({id:'Japanese maple',where:[0,.1,0,0,0,.6],tier:1,sp:2.0,cr:2.6,shade:.5,h:4.5,r:.085,stems:2,spread:.5,env:'dome',y0:.24,pads:24,padR:.85,padF:.38,pts:1100,n:1550,D:.26,trop:.02,leaf:L.MAPLE,pal:'momiji',card:.5,bark:B.BEECH,tint:'momiji',bs:.5,kink:.4,sweep:.12,roots:3,flare:.2}),
  broad({id:'black pine',where:[0,0,0,0,0,.45],tier:0,sp:2.5,cr:3.5,wet:-.2,h:7.4,r:.21,env:'flat',y0:.30,lead:.9,pads:10,padR:1.2,padF:.2,pts:800,n:1500,tuft:1,D:.32,sweep:.24,kink:.9,trop:.02,leaf:L.PINE,pal:'blackpine',card:.58,bark:B.PINE,tint:'black',flare:.35,dead:3,off:1}),
  broad({id:'keyaki',where:[0,.06,0,0,0,.3],tier:0,sp:3.4,cr:5.4,h:14.5,r:.36,fork:.19,leaders:5,split:.42,env:'vase',y0:.24,pads:60,padR:1.35,n:4000,trop:.14,leaf:L.BEECH,pal:'fresh',card:.74,bark:B.BEECH,tint:'keyaki',roots:7,flare:.5,pts:2300}),
];
TREES.forEach((t,i)=>{t.i=i;for(let k=0;k<6;k++)t.where[k]??=0;t.leafCode=t.leaf===undefined?0:pk(t.leaf,t.pal);t.palI=t.pal?P[t.pal]:0;
  t.far={[L.REDWOOD]:.68,[L.SPRUCE]:t.start>.3||t.sag>.3?.66:.80,[L.PINE]:.81,[L.CYPRESS]:.9,[L.BLOSSOM]:1}[t.leaf]??.92}); // how much its boughs shade each other, for the flat stand-in used far away
export const NT=TREES.length;
// Everything that is not a tree, numbered after the trees
export const T={};['FERN','FERN2','SHRUB','SHRUB2','ROCK','ROCK2','ROCK3','LOG','REED','LILY','PLANK','POST','LAMP','STUMP','BOULDER','BRANCH','BRANCH2','POLE','KNEES','HEATH','COUNT'].forEach((k,i)=>T[k]=NT+i);
