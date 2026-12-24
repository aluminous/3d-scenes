import * as THREE from 'three';
import {generate,BIOMES,HALF,N,BN} from './world.js';
import {TREES,NT,T} from './species.js';
import {loadAtlas,volumeNoise} from './textures.js';
import {growTree,growProps,farBoulder,bladeGeometry,sheetGeometry,debrisGeometry} from './trees.js';
import {floraMaterial,impostorMaterial,terrainMaterial,grassMaterial,litterMaterial,debrisMaterial,palette} from './materials.js';
import {lighting,LUT_F,CLOUD_F,SKY_F,SUN_E,MOON_E,transmittance} from './sky.js';
import * as P from './post.js';
import {COMMON} from './glsl.js';
import {makeEffects,makeBirds} from './effects.js';
import {Rig} from './camera.js';
import {Sound} from './audio.js';
import {rng,clamp,lerp,smooth,Noise} from './noise.js';
import {buildUI} from './ui.js';

const V3=(...a)=>new THREE.Vector3(...a),val=v=>({value:v});
const canvas=document.getElementById('view');
const calm=matchMedia('(prefers-reduced-motion: reduce)').matches;
export const TIERS={
  low:{scale:.7,dpr:1,grass:.3,d0:24,d1:66,far:8,vol:12,dof:0,ao:0,sh:.5,cloud:4},
  medium:{scale:.85,dpr:1.25,grass:.6,d0:30,d1:92,far:6,vol:18,dof:1,ao:1,sh:1,cloud:4},
  high:{scale:1,dpr:1.5,grass:1,d0:38,d1:120,far:4,vol:28,dof:1,ao:1,sh:1,cloud:3},
};
// cover, fog density, fog height, mist, haze, rain, snow, wind
export const WEATHER={
  clear:{name:'Clear',v:[.33,.00045,80,.0016,.0022,0,0,.3]},
  broken:{name:'Cloudy',v:[.56,.0006,80,.0018,.0022,0,0,.5]},
  windy:{name:'Windy',v:[.5,.0005,80,.001,.0018,0,0,1.15]},
  mist:{name:'Mist',v:[.42,.0024,42,.0065,.005,0,0,.12]},
  shower:{name:'Shower',v:[.5,.0011,80,.003,.002,.5,0,.4]},
  rain:{name:'Rain',v:[.88,.0012,70,.0026,.002,.78,0,.5]},
  storm:{name:'Storm',v:[.98,.0013,80,.0022,.002,1,0,1.2]},
  snow:{name:'Snow',v:[.84,.0034,70,.003,.002,0,.85,.25]},
  blizzard:{name:'Blizzard',v:[.97,.0165,70,.004,.002,0,1,1.5]},
};
// how fast each of those follows the chosen weather: clouds gather before the rain, wind arrives first
const EASE=[.3,.42,.42,.42,.42,.4,.35,.55],NEXT={clear:['broken','mist','windy'],broken:['shower','rain','clear','windy'],windy:['broken','storm','clear'],mist:['clear','broken'],shower:['clear','rain'],rain:['storm','shower','mist'],storm:['shower','rain'],snow:['blizzard','broken','clear'],blizzard:['snow']};
export const S={hour:6.9,play:!calm,rate:2,weather:'clear',auto:false,w:[...WEATHER.clear.v],wet:.1,pool:0,snow:0,flash:0,ev:0,tier:'high',autoTier:true,seed:42,sound:false,fps:0};

const say=(t,p)=>{document.getElementById('stage').textContent=t;document.getElementById('bar').style.width=(p*100|0)+'%';return new Promise(r=>setTimeout(r,0))};
const fail=m=>{document.getElementById('stage').textContent=m;document.getElementById('load').classList.add('bad')};

let gl;try{gl=new THREE.WebGLRenderer({canvas,antialias:false,alpha:false,powerPreference:'high-performance',depth:false,stencil:false})}catch(e){fail('This forest needs WebGL 2, which this browser or device has turned off.');throw e}
gl.outputColorSpace=THREE.LinearSRGBColorSpace;gl.toneMapping=THREE.NoToneMapping;gl.autoClear=false;gl.info.autoReset=false;
gl.debug.onShaderError=(g,p,v,f)=>{const l=(g.getShaderInfoLog(v)||'')+(g.getShaderInfoLog(f)||'')+(g.getProgramInfoLog(p)||'');(window.__err??=[]).push(l);console.error(l)};
const ctx=gl.getContext(),dbg=ctx.getExtension('WEBGL_debug_renderer_info'),gpu=dbg?ctx.getParameter(dbg.UNMASKED_RENDERER_WEBGL):'';
if(/swiftshader|llvmpipe|software/i.test(gpu)||/Mobi|Android|iPhone|iPad/i.test(navigator.userAgent)||(navigator.maxTouchPoints>1&&/Mac/.test(navigator.platform)))S.tier='low';

// ------------------------------------------------------------ shared uniforms
const dataTex=(d,n,f,t,fil,mip)=>{const x=new THREE.DataTexture(d,n,n,f,t);x.magFilter=fil;x.minFilter=mip?THREE.LinearMipmapLinearFilter:fil;x.generateMipmaps=!!mip;x.anisotropy=mip?4:1;x.needsUpdate=true;return x};
const RT=(w,h,o={})=>new THREE.WebGLRenderTarget(w,h,{type:THREE.HalfFloatType,format:THREE.RGBAFormat,depthBuffer:false,minFilter:THREE.LinearFilter,magFilter:THREE.LinearFilter,generateMipmaps:false,...o});
const shadowRT=n=>{const d=new THREE.DepthTexture(n,n,THREE.UnsignedIntType);d.compareFunction=THREE.LessEqualCompare;d.magFilter=d.minFilter=THREE.LinearFilter;return new THREE.WebGLRenderTarget(n,n,{depthTexture:d,depthBuffer:true,minFilter:THREE.NearestFilter,magFilter:THREE.NearestFilter})};
const sh=[shadowRT(S.tier==='low'?1024:2048),shadowRT(S.tier==='low'?1024:2048)];
const lut=RT(256,128,{wrapS:THREE.RepeatWrapping}),cloudN=S.tier==='low'?384:960,cloud=RT(cloudN,cloudN),cloudB=RT(cloudN,cloudN),tsh=RT(256,256);
const U={uPix:val(.001),uJit:val(0),uTime:val(0),uWet:val(0),uPool:val(0),uSnow:val(0),uRain:val(0),uFlash:val(0),uLampOn:val(0),uCover:val(.3),uHaze:val(0),uCold:val(0),uCam:val(V3()),uL:val(V3(0,1,0)),uFlD:val(V3(0,1,0)),uSun:val(V3()),uAmb:val(Array.from({length:6},()=>V3())),
  uWind:val(V3(.8,.6,.3)),uGust:val(V3()),uH:val(null),uNr:val(null),uBA:val(null),uBB:val(null),uTS:val(tsh.texture),uSkyL:val(lut.texture),uCloudM:val(cloud.texture),uNoise:val(null),uS0:val(sh[0].depthTexture),uS1:val(sh[1].depthTexture),
  uM0:val(new THREE.Matrix4()),uM1:val(new THREE.Matrix4()),uLamp:val(Array.from({length:4},()=>new THREE.Vector4(0,-999,0,0))),uShadowOn:val(1),uLeaf:val(null),uLeafN:val(null),uBark:val(null),uBarkN:val(null),uGr:val(null),uGrN:val(null),uParallax:val(1)};
const Q={uInv:val(new THREE.Matrix4()),uVP:val(new THREE.Matrix4()),uS:val(V3()),uM:val(V3()),uSE:val(V3(...SUN_E)),uME:val(V3(...MOON_E)),uSD:val(V3()),uCL:val(V3()),uCS:val(V3()),uCI:val(V3()),uStar:val(new THREE.Matrix3()),uNight:val(0),uDark:val(0),uAur:val(0),
  uFog:val(new THREE.Vector4(.0005,80,.002,0)),uFogA:val(V3()),uMax:val(190),uBlow:val(0),uRes:val(new THREE.Vector2()),uDist:val(null)};

const cam=new THREE.PerspectiveCamera(45,1,.12,9000),scene=new THREE.Scene(),shScene=[new THREE.Scene(),new THREE.Scene()];
for(const s of[scene,...shScene])s.matrixWorldAutoUpdate=false;

// ------------------------------------------------------------ full-screen passes
const fsG=new THREE.BufferGeometry();fsG.setAttribute('position',new THREE.Float32BufferAttribute([-1,-1,0,3,-1,0,-1,3,0],3));
const fsCam=new THREE.Camera(),fsS=new THREE.Scene(),fsM=new THREE.Mesh(fsG);fsM.frustumCulled=false;fsS.add(fsM);
const mk=(f,u,d)=>new THREE.ShaderMaterial({uniforms:u,defines:d||{},vertexShader:'varying vec2 vUv;void main(){vUv=position.xy*.5+.5;gl_Position=vec4(position.xy,1.,1.);}',fragmentShader:f,depthTest:false,depthWrite:false,blending:THREE.NoBlending});
const draw=(m,t)=>{fsM.material=m;gl.setRenderTarget(t);gl.render(fsS,fsCam)};
const px=()=>val(new THREE.Vector2()),tx=()=>val(null);
const M={
  lut:mk(LUT_F,{...U,...Q}),cloud:mk(CLOUD_F,{...U,...Q}),
  tsh:mk(COMMON+`varying vec2 vUv;void main(){vec2 p=vUv*HALF*2.-HALF;float t=max(uL.y,.02)/max(length(uL.xz),.02);vec2 d=normalize(uL.xz+1e-5);float m=-50.,s=6.;for(int i=0;i<44;i++){vec2 q=p+d*s;if(max(abs(q.x),abs(q.y))>HALF)break;m=max(m,hAt(q)-s*t);s+=4.+s*.055;}gl_FragColor=vec4(m,0.,0.,1.);}`,{...U}),
  ao:mk(P.AO_F,{...Q,tD:tx(),uPx:px(),uP:val(1),uFw:val(V3())}),aob:mk(P.AOB_F,{tA:tx(),uPx:px()}),
  water:mk(P.WATER_F,{...U,...Q,tD:tx(),tS:tx(),tA:tx(),uPx:px(),uAOk:val(1)}),
  vol:mk(P.VOL_F,{...U,...Q,tC:tx(),tD:tx(),uPx:px()},{STEPS:TIERS[S.tier].vol}),
  fog:mk(P.FOG_F,{...U,...Q,tC:tx(),tV:tx(),tD:tx(),uPx:px(),uHp:px(),uBow:val(0),uFoc:val(10),uAp:val(0)}),
  dof:mk(P.DOF_F,{tC:tx(),uPx:px(),uMaxC:val(0)}),down:mk(P.DOWN_F,{tC:tx(),uPx:px(),uKn:val(0)}),up:mk(P.UP_F,{tC:tx(),tB:tx(),uPx:px(),uK:val(.85)}),
  taa:mk(P.TAA_F,{uAge:val(0),uInv:Q.uInv,tC:tx(),tP:tx(),tZ:tx(),uCur:val(new THREE.Matrix4()),uPrev:val(new THREE.Matrix4()),uMove:val(V3()),uPx:px(),uReset:val(1),uTone:val(1)}),copy:mk(P.COPY_F,{tC:tx()}),blend:mk(P.COPY_F,{tC:tx()}),
  meter:mk(P.METER_F,{tC:tx(),tP:tx(),uK:val(.05),uHint:val(.1)}),
  final:mk(P.FINAL_F,{tC:tx(),tB:tx(),tE:tx(),uT:val(0),uNight:val(0),uKey:val(.18),uEV:val(0),uDrops:val(0),uAsp:val(1),uBlack:val(1),uGrain:val(.035),uPx:px(),uSunK:val(V3()),uSunPx:val(V3()),uSunC:val(V3()),uSunD:val(V3())}),
};
M.final.vertexShader=P.FINAL_V;
Object.assign(M.blend,{blending:THREE.CustomBlending,transparent:true,blendSrc:THREE.ConstantAlphaFactor,blendDst:THREE.OneMinusConstantAlphaFactor,blendSrcAlpha:THREE.ConstantAlphaFactor,blendDstAlpha:THREE.OneMinusConstantAlphaFactor,blendAlpha:.1});
const met=[0,1].map(()=>RT(1,1,{minFilter:THREE.NearestFilter,magFilter:THREE.NearestFilter,type:THREE.FloatType}));let metI=0,snap=1;
let fresh=1,hi=0;const lastPos=V3(),vel=V3();let R=null,W=0,H=0,scale=1;
function size(force){
  const t=TIERS[S.tier],w0=canvas.clientWidth||innerWidth,h0=canvas.clientHeight||innerHeight,k=Math.min(devicePixelRatio||1,t.dpr)*t.scale*scale;
  const w=Math.max(16,Math.round(w0*k)),h=Math.max(16,Math.round(h0*k));if(!force&&w===W&&h===H)return;W=w;H=h;
  if(R)for(const x of[R.s,R.c,R.f,R.d,R.ao,R.ao2,R.v,...R.h,...R.b,...R.u]){x.depthTexture?.dispose();x.dispose()}
  gl.setPixelRatio(1);gl.setSize(W,H,false);const a=[W,H],q=[W>>1,H>>1];
  const dt=new THREE.DepthTexture(W,H,THREE.FloatType);dt.minFilter=dt.magFilter=THREE.NearestFilter;
  R={s:RT(...a,{depthBuffer:true,depthTexture:dt,samples:4}),c:RT(...a,{minFilter:THREE.NearestFilter,magFilter:THREE.NearestFilter}),f:RT(...a),d:RT(...a),h:[RT(...a),RT(...a)],ao:RT(...q,{minFilter:THREE.NearestFilter,magFilter:THREE.NearestFilter}),ao2:RT(...q),v:RT(...q,{minFilter:THREE.NearestFilter,magFilter:THREE.NearestFilter}),b:[],u:[]};
  let[x,y]=q;for(let i=0;i<6;i++){R.b.push(RT(x,y));if(i<5)R.u.push(RT(x,y));x=Math.max(2,x>>1);y=Math.max(2,y>>1)}
  Q.uDist.value=R.c.texture;Q.uRes.value.set(W,H);cam.aspect=w0/h0;fresh=1;
}

// ------------------------------------------------------------ instanced plants
class Batch{constructor(geo,mat,cap,target){const g=new THREE.InstancedBufferGeometry();for(const k in geo.attributes)g.setAttribute(k,geo.attributes[k]);g.setIndex(geo.index);this.cap=cap;this.a=new Float32Array(cap*8);this.b=new THREE.InstancedInterleavedBuffer(this.a,8);this.b.setUsage(THREE.DynamicDrawUsage);
    g.setAttribute('iA',new THREE.InterleavedBufferAttribute(this.b,4,0));g.setAttribute('iB',new THREE.InterleavedBufferAttribute(this.b,4,4));this.n=0;this.m=new THREE.Mesh(g,mat);this.m.frustumCulled=false;this.g=g;target.add(this.m)}
  add(D,k){if(this.n>=this.cap)return;const a=this.a,o=this.n++*8;for(let i=0;i<8;i++)a[o+i]=D[k+i]}
  flush(){this.g.instanceCount=this.n;this.m.visible=this.n>0;if(this.n){this.b.clearUpdateRanges();this.b.addUpdateRange(0,this.n*8);this.b.needsUpdate=true}this.n=0}}
let trees=[],props=[],mats={},L0=[],L1=[],PR=[],SA=[],SB=[],SP0=[],imp=null,grass=[],terr=[],rockG=null,rocks=null,world=null,rig=null,fx=null,birds=null,sound=new Sound(),ui=null;

// props that fade out early; the rest stay visible to 130 m
const NEAR=new Set([T.FERN,T.FERN2,T.SHRUB,T.SHRUB2,T.REED,T.LILY,T.BRANCH,T.BRANCH2,T.HEATH].map(i=>i-NT));
async function build(){
  for(const t of sh){gl.setRenderTarget(t);gl.clear()} // shadow maps must exist even if the first frame has no sun
  await say('Weaving noise',.22);U.uNoise.value=volumeNoise();
  await say('Fetching leaves, bark and soil',.26);
  const px=S.tier==='high'?1024:512,scans=fetch('assets/models.json').then(r=>r.json()),mats3=[loadAtlas('leaf',4,24,px,8,true),loadAtlas('bark',4,16,px,8),loadAtlas('ground',3,6,px,8)];
  [U.uLeaf.value,U.uLeafN.value]=await mats3[0];await say('Fetching bark',.36);
  [U.uBark.value,U.uBarkN.value]=await mats3[1];await say('Laying the forest floor',.42);
  [U.uGr.value,U.uGrN.value]=await mats3[2];
  for(const t of TREES){if(t.i%4===0)await say('Growing '+t.id,.5+t.i/NT*.28);trees.push(growTree(t.i))}
  await say('Growing ferns and stones',.8);{const s=await scans;props=growProps(s);rockG=farBoulder(s)}
  mats={rk:floraMaterial(U),l0:floraMaterial(U),l1:floraMaterial(U),pn:floraMaterial(U),pf:floraMaterial(U),d:floraMaterial(U,{depth:1})};
  mats.d.polygonOffset=true;mats.d.polygonOffsetFactor=1.5;mats.d.polygonOffsetUnits=3;mats.d.colorWrite=false;mats.d.blending=THREE.NormalBlending;
  trees.forEach(t=>{L0.push(new Batch(t[0],mats.l0,160,scene));L1.push(new Batch(t[1],mats.l1,700,scene));SA.push(new Batch(t[1],mats.d,300,shScene[0]));SB.push(new Batch(t[2],mats.d,1400,shScene[1]))});
  props.forEach((g,i)=>{PR.push(new Batch(g,NEAR.has(i)?mats.pn:mats.pf,i===T.HEATH-NT?3000:1800,scene));SP0.push(new Batch(g,mats.d,900,shScene[0]))});
  await say('Photographing distant trees',.84);bakeImpostors();
  // ground: chunks at four levels of detail
  for(let l=0;l<4;l++){const n=64>>l,p=[],ix=[];const id=(i,j)=>j*(n+3)+i;for(let j=-1;j<=n+1;j++)for(let i=-1;i<=n+1;i++)p.push(clamp(i/n),i<0||j<0||i>n||j>n?1:0,clamp(j/n));
    for(let j=0;j<n+2;j++)for(let i=0;i<n+2;i++){const a=id(i,j),b=a+1,c=id(i,j+1),d=c+1;ix.push(a,c,b,b,c,d)}
    const g=new THREE.InstancedBufferGeometry();g.setAttribute('position',new THREE.Float32BufferAttribute(p,3));g.setIndex(ix);const a=new THREE.InstancedBufferAttribute(new Float32Array(256*3),3);a.setUsage(THREE.DynamicDrawUsage);g.setAttribute('iO',a);
    const m=new THREE.Mesh(g,terr[0]?.mat||terrainMaterial(U));m.frustumCulled=false;m.renderOrder=2;scene.add(m);terr.push({m,g,a,n:0,mat:m.material})}
  const seeds=n=>{const r=rng(11),a=new Float32Array(n*4);for(let i=0;i<a.length;i++)a[i]=r();return new THREE.InstancedBufferAttribute(a,4)};
  const G=(seg,n,o,geo,mat)=>{const g=geo||bladeGeometry(seg);g.setAttribute('iS',seeds(n));const m=new THREE.Mesh(g,mat||grassMaterial(U,o));m.frustumCulled=false;m.renderOrder=1;scene.add(m);grass.push({g,n})};
  G(4,105000,{radius:12,width:.0052});G(3,95000,{radius:42,inner:12,width:.0125});G(1,60000,{radius:115,inner:42,width:.05});
  G(0,46000,0,sheetGeometry(2,2),litterMaterial(U,{radius:12}));G(0,42000,0,sheetGeometry(1,1),litterMaterial(U,{radius:34,inner:12}));
  [['twig',2000,13],['stone',2600,14],['mushroom',1500,15],['cone',800,13],['clover',20000,14]].forEach(([k,n,radius],i)=>G(0,n,0,debrisGeometry(k),debrisMaterial(U,{radius,k:i})));
  {const g=new THREE.InstancedBufferGeometry(),p=[-.28,0,0,.28,0,0,-.2,1,0,.2,1,0],ix=[0,1,2,1,3,2];for(let k=0;k<5;k++){const a=k*1.2566,b=p.length/3;for(const[r,o]of[[.05,0],[.75,-.42],[1,0],[.75,.42]])p.push(Math.cos(a+o)*r,Math.sin(a+o)*r,2);ix.push(b,b+1,b+2,b,b+2,b+3)}
    const b=p.length/3;for(let k=0;k<6;k++)p.push(Math.cos(k*1.047)*.09,Math.sin(k*1.047)*.09,2);ix.push(b,b+1,b+2,b,b+2,b+3,b,b+3,b+4,b,b+4,b+5);g.setAttribute('position',new THREE.Float32BufferAttribute(p,3));g.setIndex(ix);G(0,9000,{radius:26,width:.006,flower:1},g)}
  const sky=new THREE.Mesh(fsG,new THREE.ShaderMaterial({uniforms:{...U,...Q},vertexShader:'varying vec2 vUv;void main(){vUv=position.xy*.5+.5;gl_Position=vec4(position.xy,1.,1.);}',fragmentShader:SKY_F,depthWrite:false,depthFunc:THREE.LessEqualDepth,blending:THREE.NoBlending}));sky.frustumCulled=false;sky.renderOrder=9;scene.add(sky);
  scene.add(farRing());birds=makeBirds(U);birds.renderOrder=3;scene.add(birds);
  fx=makeEffects(U,{uDist:Q.uDist,uRes:Q.uRes,uInv:Q.uInv},S.tier==='low'?.5:1);
}
function farRing(){ // mountains past the edge of the detailed map
  const nz=new Noise(5),p=[],ix=[],A=160,B=22;for(let j=0;j<=B;j++)for(let i=0;i<=A;i++){const a=i/A*6.28318,t=j/B,r=745+Math.pow(t,1.6)*5200,x=Math.cos(a)*r,z=Math.sin(a)*r;p.push(x,j===0?-20:(35+nz.ridge(x*.0011+3,z*.0011,5)*(230+t*420)-60)*smooth(-.05,.2,t),z)}
  for(let j=0;j<B;j++)for(let i=0;i<A;i++){const a=j*(A+1)+i;ix.push(a,a+1,a+A+1,a+1,a+A+2,a+A+1)}
  const g=new THREE.BufferGeometry();g.setAttribute('position',new THREE.Float32BufferAttribute(p,3));g.setIndex(ix);g.computeVertexNormals();const n=g.attributes.normal;for(let i=0;i<n.count;i++)if(n.getY(i)<0)n.setXYZ(i,-n.getX(i),-n.getY(i),-n.getZ(i));
  const m=new THREE.Mesh(g,terrainMaterial(U,true));m.frustumCulled=false;m.renderOrder=4;return m}
function bakeImpostors(){ // each kind of tree photographed from eight sides, packed on shelves in one atlas
  const AW=4096,AH=2048;let ppm=11.6,cells;const box=trees.map((t,i)=>{const{R,H}=t[0].userData;return{i,r:R*1.05,h:H*1.01+.4}});
  for(;;ppm*=.96){let x=0,y=0,row=0;cells=[];for(const b of [...box].sort((a,b)=>b.h-a.h)){const k=ppm*Math.max(1,Math.min(2.2,9/b.h)),w=Math.ceil(b.r*2*k),h=Math.ceil(b.h*k);if(x+w*8>AW){x=0;y+=row+2;row=0}cells[b.i]=[x,y,w,h];x+=w*8+2;row=Math.max(row,h)}if(y+row<=AH)break}
  const rt=[0,1].map(()=>new THREE.WebGLRenderTarget(AW,AH,{generateMipmaps:true,minFilter:THREE.LinearMipmapLinearFilter,magFilter:THREE.LinearFilter,anisotropy:4}));
  const bs=new THREE.Scene(),mt=[floraMaterial(U,{bake:1}),floraMaterial(U,{bake:2})],c=new THREE.OrthographicCamera(-1,1,1,-1,1,400),save=U.uCam.value.clone();
  gl.setClearColor(0,0);for(const t of rt){t.scissorTest=false;gl.setRenderTarget(t);gl.clear()}
  trees.forEach((t,i)=>{const b=new Batch(t[0],mt[0],1,bs),{r,h}=box[i],[x,y,w,hh]=cells[i];b.a.set([0,0,0,1,0,.45,0,i]);b.n=1;b.flush();
    c.left=-r;c.right=r;c.bottom=-.4;c.top=h-.4;c.updateProjectionMatrix();
    for(let k=0;k<8;k++){const a=k*Math.PI/4;c.position.set(Math.cos(a)*150,0,Math.sin(a)*150);c.lookAt(0,0,0);c.updateMatrixWorld();U.uCam.value.copy(c.position);
      for(let q=0;q<2;q++){b.m.material=mt[q];rt[q].viewport.set(x+k*w,y,w,hh);rt[q].scissor.set(x+k*w,y,w,hh);rt[q].scissorTest=true;gl.setRenderTarget(rt[q]);gl.render(bs,c)}}
    bs.remove(b.m)});
  U.uCam.value.copy(save);gl.setRenderTarget(null);gl.setClearColor(0,0);
  const g=new THREE.InstancedBufferGeometry();g.setAttribute('position',new THREE.Float32BufferAttribute([-1,0,0,1,0,0,1,1,0,-1,1,0],3));g.setIndex([0,1,2,0,2,3]);
  imp=new THREE.Mesh(g,impostorMaterial(U,rt.map(t=>t.texture),cells.map(([x,y,w,h])=>new THREE.Vector4(x/AW,y/AH,w/AW,h/AH)),box.map((b,i)=>new THREE.Vector4(b.r,b.h,TREES[i].palI,TREES[i].far))));imp.frustumCulled=false;imp.renderOrder=1;scene.add(imp);
}
function setWorld(w){
  for(const k of['uH','uNr','uBA','uBB'])U[k].value?.dispose();
  U.uH.value=dataTex(w.h,N,THREE.RedFormat,THREE.FloatType,THREE.NearestFilter);U.uNr.value=dataTex(w.nrm,N,THREE.RGBAFormat,THREE.UnsignedByteType,THREE.LinearFilter,1);
  U.uBA.value=dataTex(w.bA,BN,THREE.RGBAFormat,THREE.UnsignedByteType,THREE.LinearFilter);U.uBB.value=dataTex(w.bB,BN,THREE.RGBAFormat,THREE.UnsignedByteType,THREE.LinearFilter);
  const D=w.cells.data,far=new Float32Array(w.trees*8);let n=0;for(let i=0;i<w.count;i++)if(D[i*8+7]<NT)far.set(D.subarray(i*8,i*8+8),n++*8);
  imp.geometry.dispose(); // three.js remembers the first world's tree count; a larger forest would be cut short
  const b=new THREE.InstancedInterleavedBuffer(far,8);imp.geometry.setAttribute('iA',new THREE.InterleavedBufferAttribute(b,4,0));imp.geometry.setAttribute('iB',new THREE.InterleavedBufferAttribute(b,4,4));imp.geometry.instanceCount=n;
  if(rocks){scene.remove(rocks.m);rocks.g.dispose()}{let m=0;for(let i=0;i<w.count;i++)if(D[i*8+7]===T.BOULDER)m++;rocks=new Batch(rockG,mats.rk,m+1,scene);for(let i=0;i<w.count;i++)if(D[i*8+7]===T.BOULDER&&D[i*8+3]>.55)rocks.add(D,i*8);rocks.flush()} // boulders across the lake, in very few triangles
  // height bounds per ground chunk
  w.cb=[];for(let j=0;j<16;j++)for(let i=0;i<16;i++){let a=1e9,c=-1e9;for(let y=j*64;y<=Math.min(N-1,j*64+64);y+=4)for(let x=i*64;x<=Math.min(N-1,i*64+64);x+=4){const h=w.h[y*N+x];if(h<a)a=h;if(h>c)c=h}w.cb.push(new THREE.Box3(V3(i*96-HALF,a-4,j*96-HALF),V3(i*96+96-HALF,c+4,j*96+96-HALF)))}
  world=w;rig.setWorld(w);farFrame=0;snap=1;ui?.world(w);
}
export function applyTier(){const t=TIERS[S.tier];
  mats.l0.uniforms.uFade.value.set(0,0,t.d0-4,t.d0);mats.l1.uniforms.uFade.value.set(t.d0-4,t.d0,t.d1-10,t.d1);imp.material.uniforms.uFade.value.set(t.d1-10,t.d1);
  mats.pn.uniforms.uFade.value.set(0,0,t.d1*.42,t.d1*.52);mats.pf.uniforms.uFade.value.set(0,0,110,130);mats.rk.uniforms.uFade.value.set(108,128,0,0);
  for(const g of grass)g.g.instanceCount=g.n*t.grass|0;U.uParallax.value=t.ao;M.vol.defines.STEPS=t.vol;M.vol.needsUpdate=true;scale=1;size(true)}

// ------------------------------------------------------------ per-frame work
const fr=new THREE.Frustum(),pm=new THREE.Matrix4(),sp=new THREE.Sphere(),shCam=[0,1].map(()=>new THREE.OrthographicCamera(-1,1,1,-1,1,900)),bias=new THREE.Matrix4().set(.5,0,0,.5,0,.5,0,.5,0,0,.5,.5,0,0,0,1);
let farFrame=0,frame=0,cloudStrip=0;const seen=[];
// does a tree cast into this shadow map? tested in the map's own square, which reaches a long way towards a low sun
const casts=(e,h,x,y,z,r,q)=>Math.abs(e[0]*x+e[4]*y+e[8]*z+e[12])<h+r+q*Math.abs(e[4])&&Math.abs(e[1]*x+e[5]*y+e[9]*z+e[13])<h+r+q*Math.abs(e[5]);
function gather(doFar,on){
  const e0=shCam[0].matrixWorldInverse.elements,e1=shCam[1].matrixWorldInverse.elements;
  let sn=0;const see=(l,k,b)=>{const o=seen[sn++]??={l:0,k:0,b:null};o.l=l;o.k=k;o.b=b};
  const t=TIERS[S.tier],c=world.cells,D=c.data,cx=cam.position.x,cz=cam.position.z,cy=cam.position.y,RR=Math.max(t.d1,130),far=doFar?175:0,rad=Math.max(RR,far);
  const a=Math.max(0,(cx-rad+HALF)/c.size|0),b=Math.min(c.n-1,(cx+rad+HALF)/c.size|0),d=Math.max(0,(cz-rad+HALF)/c.size|0),e=Math.min(c.n-1,(cz+rad+HALF)/c.size|0);
  for(let j=d;j<=e;j++)for(let i=a;i<=b;i++){const q=j*c.n+i;for(let k=c.start[q]*8,z=c.start[q+1]*8;k<z;k+=8){
    const x=D[k]-cx,y=D[k+1]-cy,w=D[k+2]-cz,h2=x*x+w*w,ty=D[k+7],s=D[k+3],l=Math.sqrt(h2+y*y);
    if(ty<NT){const u=trees[ty][0].userData;if(on){const q=u.H*s*.5,X=D[k],Y=D[k+1]+q,Z=D[k+2],r=u.R*s;if(doFar&&h2<far*far&&casts(e1,165,X,Y,Z,r,q))SB[ty].add(D,k);if(casts(e0,30,X,Y,Z,r,q))SA[ty].add(D,k)}if(l>t.d1)continue;
      sp.center.set(D[k],D[k+1]+u.H*s*.5,D[k+2]);sp.radius=Math.max(u.H*.55,u.R)*s+1;if(!fr.intersectsSphere(sp))continue;if(l<t.d0)see(l,k,L0[ty]);if(l>t.d0-6)see(l,k,L1[ty])}
    else{const p=ty-NT,m=NEAR.has(p)?t.d1*.52:130;if(l>m)continue;if(h2<34*34&&ty!==T.LILY&&ty!==T.HEATH)SP0[p].add(D,k);sp.center.set(D[k],D[k+1]+.5,D[k+2]);sp.radius=props[p].userData.R*s+1;if(fr.intersectsSphere(sp))PR[p].add(D,k)}}}
  // nearest first, so that what they hide is never shaded
  for(let i=sn;i<seen.length;i++)seen[i].l=1e9;seen.sort((a,b)=>a.l-b.l);for(let i=0;i<sn;i++){const o=seen[i];if(!o.b.n)o.b.m.renderOrder=o.l*.001;o.b.add(D,o.k)}
  for(const L of[L0,L1,PR,SA,SP0])for(const b of L)b.flush();if(doFar)for(const b of SB)b.flush();
  for(const x of terr)x.n=0;world.cb.forEach((bx,i)=>{if(!fr.intersectsBox(bx))return;const dd=bx.distanceToPoint(cam.position),l=dd<70?0:dd<190?1:dd<380?2:3,x=terr[l];x.a.array.set([bx.min.x,bx.min.z,1+l*2],x.n++*3)});
  for(const x of terr){x.g.instanceCount=x.n;x.m.visible=x.n>0;x.a.needsUpdate=true}
}
function shadowCam(i,L){const e=i?165:30,c=shCam[i],n=sh[i].width;c.left=c.bottom=-e;c.right=c.top=e;c.near=1;c.far=900;
  const f=rig.dir();f.y=0;if(f.lengthSq()>.001)f.normalize();const t=cam.position.clone().addScaledVector(f,e*.62);const g=world.heightAt(t.x,t.z);t.y=i?g+8:Math.min(cam.position.y,g+14);
  c.position.copy(t).addScaledVector(L,450);c.up.set(0,0,1);c.lookAt(t);c.updateMatrixWorld();
  // snap to texels relative to an anchor near the viewer, so edges hold still while the sun turns
  const an=V3(Math.round(cam.position.x/24)*24,0,Math.round(cam.position.z/24)*24);an.y=Math.round(world.heightAt(an.x,an.z));
  const o=V3().setFromMatrixPosition(c.matrixWorld).sub(an).applyMatrix4(pm.copy(c.matrixWorld).setPosition(0,0,0).invert()),tx=2*e/n,rx=Math.round(o.x/tx)*tx-o.x,ry=Math.round(o.y/tx)*tx-o.y;
  c.translateX(rx);c.translateY(ry);c.updateMatrixWorld();c.updateProjectionMatrix();U[i?'uM1':'uM0'].value.multiplyMatrices(bias,pm.multiplyMatrices(c.projectionMatrix,c.matrixWorldInverse.copy(c.matrixWorld).invert()))}
let strikeAt=6,bolts=[],autoT=40,sheet=false,flashK=1; // flashK: the eye is wide open at night, so lightning needs far less light to dazzle
function weather(dt){
  const W=WEATHER[S.weather].v,w=S.w,ready=smooth(W[0]*.6,W[0]*.85,w[0]);
  for(let i=0;i<8;i++){const fall=i===5||i===6;w[i]=lerp(w[i],fall?W[i]*ready:W[i],1-Math.exp(-dt*(fall&&W[i]<w[i]?.6:EASE[i])))}
  if(S.auto&&(autoT-=dt)<0){autoT=45+Math.random()*30;const o=NEXT[S.weather];S.weather=o[Math.random()*o.length|0];ui?.sync()}
  S.wet=clamp(S.wet+dt*(w[5]*.075-(w[5]<.1?.013*(1+Math.max(0,1-w[0])):0)));S.pool=clamp(S.pool+dt*(w[5]>.05?.022*w[5]:-.007*(1+Math.max(0,1-w[0]))));
  if(S.snow>.02&&w[6]<.1)S.wet=clamp(S.wet+dt*.03);S.snow=clamp(S.snow+dt*(w[6]>.3?.05*w[6]:-.045*(1+w[5]*2)));
  S.flash*=Math.exp(-dt*(S.flash>.4?9:5));
  if(S.weather==='storm'&&w[0]>.85&&(strikeAt-=dt)<0){strikeAt=5+Math.random()*9;bolts=[0,.11+Math.random()*.08,.3+Math.random()*.15];const f=Math.random()<.7?rig.yaw+(Math.random()-.5)*1.1:Math.random()*6.28,d=380+Math.random()*900,x=cam.position.x+Math.sin(f)*d,z=cam.position.z+Math.cos(f)*d;
    U.uFlD.value.set(x-cam.position.x,320,z-cam.position.z).normalize();sheet=Math.random()<.35;if(!sheet)fx.strike(cam.position,x,z,world.heightAt(clamp(x,-760,760),clamp(z,-760,760)));S.near=1-d/1400;sound.thunder(d/343,S.near*(sheet?.5:1))}
  for(let i=bolts.length-1;i>=0;i--){bolts[i]-=dt;if(bolts[i]<=0){bolts.splice(i,1);S.flash=Math.max(S.flash,(calm?.12:.55)*(.6+S.near*.8)*(.6+Math.random()*.4))}}
  flashK=LT?clamp(LT.meter*30,.05,1):1;fx.bolt.material.uniforms.uBolt.value=S.flash*flashK;fx.bolt.visible=S.flash>.03&&!sheet;
}
let sunKey='',LT=null;const gusty=()=>{const t=U.uTime.value;return .5+.5*Math.sin(t*.37+1.7*Math.sin(t*.16))}; // the squall everyone shares: fog, and the howl you hear
function light(){
  const w=S.w,k=S.hour.toFixed(6)+w[0].toFixed(4);if(k!==sunKey||!LT){sunKey=k;LT=lighting(S.hour,w[0]);
    U.uL.value.copy(LT.L);U.uSun.value.set(...LT.key);LT.amb.forEach((a,i)=>U.uAmb.value[i].set(...a));Q.uS.value.copy(LT.sun);Q.uM.value.copy(LT.moon);Q.uSD.value.set(...transmittance(.05,LT.sun.y));Q.uCL.value.copy(LT.cloudL);Q.uCS.value.set(...LT.cloudSun);Q.uCI.value.set(...LT.cirrus);M.final.uniforms.uNight.value=LT.dark;M.final.uniforms.uKey.value=LT.key18;
    const ax=V3(0,Math.sin(.76),-Math.cos(.76)),m=new THREE.Matrix4().makeRotationAxis(ax,LT.H);Q.uStar.value.setFromMatrix4(m);Q.uNight.value=1-LT.day;Q.uDark.value=LT.stars}
  if(rig){rig.dusk=LT.sun.y<.1;rig.glow=LT.sun.y>-.22?LT.sun.clone().setY(0).normalize():V3(-.96,0,-.05)}
  if(birds)birds.visible=LT.day>.12&&w[5]+w[6]<.7;
  const a=U.uAmb.value,m=V3();for(const i of[0,1,2,4,5])m.add(a[i]);Q.uFogA.value.copy(m.multiplyScalar(.115));
  const morn=smooth(4.5,6,S.hour)*smooth(9.5,7.2,S.hour);const wall=smooth(.75,1.4,w[7])*w[6],gu=gusty();Q.uFog.value.set(w[1]*(1+wall*(1.7*gu*gu-.5)),w[2],w[3]+morn*.003,0); // in a blizzard each gust closes the view and lets it open again
  U.uHaze.value=w[4]+morn*.0012;
  U.uCover.value=w[0];U.uCold.value=world&&rig?clamp((world.bioAt(cam.position.x,cam.position.z,3)+smooth(55,75,cam.position.y)-.35)*4):0;U.uRain.value=w[5];U.uWet.value=S.wet;U.uPool.value=S.pool;U.uSnow.value=S.snow;Q.uBlow.value=smooth(.75,1.4,w[7]);U.uFlash.value=S.flash*flashK;U.uLampOn.value=Math.max(smooth(.07,-.06,LT.sun.y),smooth(.9,1,w[0])*.5)*2.4;
  const b=rig&&world?world.biomeOf(cam.position.x,cam.position.z):0;S.b=b;{const h=S.hour,a=(b===3?1:0)*(1-w[0]*.6)*(h>12?smooth(21.2,23.2,h):smooth(4.2,2.6,h));Q.uAur.value=snap?a:lerp(Q.uAur.value,a,.05)}
}
function lamps(){const L=world.lamps,p=cam.position,a=L.map(l=>[(l.x-p.x)**2+(l.y-p.y)**2+(l.z-p.z)**2,l]).sort((x,y)=>x[0]-y[0]);for(let i=0;i<4;i++){const l=a[i];U.uLamp.value[i].set(l[1].x,l[1].y-.1,l[1].z,smooth(70*70,40*40,l[0]))}}

export function render(dt){
  const t=TIERS[S.tier];frame++;size();U.uJit.value=frame%64;U.uTime.value+=dt;U.uWind.value.z=S.w[7];U.uGust.value.x+=dt*U.uWind.value.x*(2+S.w[7]*9);U.uGust.value.z+=dt*U.uWind.value.y*(2+S.w[7]*9);
  rig.update(dt,LT?LT.L:V3(1,0,0),calm);
  cam.position.copy(rig.pos);cam.rotation.order='YXZ';cam.rotation.set(rig.pitch,rig.yaw+Math.PI,rig.roll);cam.fov=2*Math.atan(12/rig.focal)*57.2958*(cam.aspect<1?1.25:1);cam.updateProjectionMatrix();U.uPix.value=2*Math.tan(cam.fov*Math.PI/360)/H;
  const P0=cam.projectionMatrix.clone(),hal=(i,b)=>{let f=1,r=0;while(i>0){f/=b;r+=f*(i%b);i=i/b|0}return r-.5},ji=frame%16+1;cam.projectionMatrix.elements[8]+=2*hal(ji,2)/W;cam.projectionMatrix.elements[9]+=2*hal(ji,3)/H;cam.projectionMatrixInverse.copy(cam.projectionMatrix).invert();cam.updateMatrixWorld();cam.matrixWorldInverse.copy(cam.matrixWorld).invert();
  U.uCam.value.copy(cam.position);weather(dt);light();lamps();
  const rot=cam.matrixWorldInverse.clone().setPosition(0,0,0);Q.uVP.value.multiplyMatrices(cam.projectionMatrix,rot);{const u=M.taa.uniforms;u.uPrev.value.copy(u.uCur.value);u.uCur.value.multiplyMatrices(P0,rot);u.uMove.value.copy(cam.position).sub(lastPos);if(rig.cut||snap||u.uMove.value.length()>4)vel.set(0,0,0);else vel.lerp(u.uMove.value.clone().divideScalar(Math.max(dt,.004)),1-Math.exp(-dt*12)).clampLength(0,12);lastPos.copy(cam.position)}Q.uInv.value.copy(Q.uVP.value).invert();fr.setFromProjectionMatrix(pm.multiplyMatrices(cam.projectionMatrix,cam.matrixWorldInverse));
  if(rig.cut){farFrame=0;snap=1}
  const doFar=farFrame<=0;if(doFar)farFrame=t.far;farFrame--;
  const on=U.uSun.value.x+U.uSun.value.y+U.uSun.value.z>.0005&&S.w[0]<.95;U.uShadowOn.value=on?1:0;
  if(on){shadowCam(0,LT.L);if(doFar)shadowCam(1,LT.L)}gather(doFar,on);
  gl.info.reset();
  // sun shadows
  if(on){for(const i of doFar?[0,1]:[0]){gl.setRenderTarget(sh[i]);gl.clear();gl.render(shScene[i],shCam[i])}}
  if(doFar||snap)draw(M.tsh,tsh);
  if(frame%2===0||snap)draw(M.lut,lut);
  if(snap){cloudB.scissorTest=false;draw(M.cloud,cloudB)}else{const n=t.cloud,h=Math.ceil(cloudN/n);cloudB.scissor.set(0,h*cloudStrip,cloudN,h);cloudB.scissorTest=true;draw(M.cloud,cloudB);cloudStrip=(cloudStrip+1)%n;cloudB.scissorTest=false}
  M.blend.blendAlpha=snap?1:.09;M.blend.uniforms.tC.value=cloudB.texture;draw(M.blend,cloud);
  // the scene itself, then water and air on top
  gl.setRenderTarget(R.s);gl.clear();gl.render(scene,cam);const D=R.s.depthTexture;
  M.ao.uniforms.tD.value=M.water.uniforms.tD.value=M.vol.uniforms.tD.value=M.fog.uniforms.tD.value=D;
  M.water.uniforms.uAOk.value=t.ao;if(t.ao){const u=M.ao.uniforms;u.uPx.value.set(1/W,1/H);u.uP.value=.5/Math.tan(cam.fov*Math.PI/360);u.uFw.value.copy(rig.dir());draw(M.ao,R.ao);M.aob.uniforms.tA.value=R.ao.texture;M.aob.uniforms.uPx.value.set(2/W,2/H);draw(M.aob,R.ao2)}
  M.water.uniforms.tS.value=R.s.texture;M.water.uniforms.tA.value=R.ao2.texture;draw(M.water,R.c);
  M.vol.uniforms.tC.value=R.c.texture;draw(M.vol,R.v);
  let coc=0;{const u=M.fog.uniforms;u.tC.value=R.c.texture;u.tV.value=R.v.texture;u.uHp.value.set(1/(W>>1),1/(H>>1));const f=rig.focal/1000,A=f/rig.f,mm=H/.024;const c=A*f/Math.max(rig.focus-f,.05)*mm*.5;coc=t.dof?c:0;const mx=H*.0125;u.uFoc.value=rig.focus;u.uAp.value=c/mx;M.dof.uniforms.uMaxC.value=mx;
    const bow=clamp(S.w[5]*1.6)*smooth(.8,.55,S.w[0])+smooth(.35,.8,S.wet)*smooth(.6,.45,S.w[0])*.5;u.uBow.value=bow*smooth(.01,.06,LT.sun.y);draw(M.fog,R.f)}
  {const u=M.taa.uniforms;u.tC.value=R.f.texture;u.tP.value=R.h[hi].texture;u.tZ.value=R.c.texture;u.uPx.value.set(1/W,1/H);u.uReset.value=snap||fresh?1:0;u.uAge.value=snap||fresh?0:u.uAge.value+1;u.uTone.value=.25/LT.meter;hi^=1;draw(M.taa,R.h[hi]);fresh=0;M.copy.uniforms.tC.value=R.h[hi].texture;draw(M.copy,R.f)}
  fx.update(dt,{rain:S.w[5],snow:S.w[6],wet:S.wet,wind:S.w[7],night:Q.uNight.value,cover:S.snow,vel,coc,focus:rig.focus,chill:world.bioAt(cam.position.x,cam.position.z,3)+smooth(55,75,cam.position.y)});gl.setRenderTarget(R.f);gl.render(fx.scene,cam);
  let src=R.f;if(t.dof){M.dof.uniforms.tC.value=R.f.texture;M.dof.uniforms.uPx.value.set(1/W,1/H);draw(M.dof,R.d);src=R.d}
  let s=src;R.b.forEach((b,i)=>{const u=M.down.uniforms;u.tC.value=s.texture;u.uPx.value.set(1/s.width,1/s.height);u.uKn.value=i?0:1;draw(M.down,b);s=b});
  s=R.b[5];for(let i=4;i>=0;i--){const u=M.up.uniforms;u.tC.value=s.texture;u.tB.value=R.b[i].texture;u.uPx.value.set(1/s.width,1/s.height);draw(M.up,R.u[i]);s=R.u[i]}
  {const u=M.meter.uniforms;u.tC.value=R.b[5].texture;u.tP.value=met[metI].texture;u.uK.value=snap?1:1-Math.exp(-dt*.9);u.uHint.value=LT.meter;metI^=1;draw(M.meter,met[metI])}
  {const u=M.final.uniforms;u.tC.value=src.texture;u.uPx.value.set(1/W,1/H);u.tB.value=R.u[0].texture;u.tE.value=met[metI].texture;u.uT.value=U.uTime.value;u.uEV.value=S.ev-(smooth(.7,1,S.w[0])*.45+S.w[5]*.25)*LT.day+S.snow*.75*LT.day;u.uAsp.value=W/H;u.uBlack.value=rig.black;u.uDrops.value=calm?0:clamp(S.w[5]*1.3-.35-U.uCold.value*.5)*(rig.mode==='tour'?.45:.8);const k=LT.meter*9;u.uSunK.value.set(k,k,k);
    const v=new THREE.Vector4(LT.sun.x,LT.sun.y,LT.sun.z,0).applyMatrix4(Q.uVP.value),x=v.x/v.w*.5+.5,y=v.y/v.w*.5+.5,on=v.w>0&&LT.sun.y>-.012?smooth(-.02,.03,Math.min(x,1-x,y,1-y))*smooth(4,11,rig.f):0;u.uSunPx.value.set(x,y,on);
    if(on>0){const c=Q.uSD.value,m=Math.max(c.x,c.y,c.z,1e-4);u.uSunD.value.copy(c).multiplyScalar(420);u.uSunC.value.set(c.x/m,c.y/m*.97+.03,c.z/m*.9+.1).multiplyScalar(LT.meter*150)}u.uGrain.value=lerp(.009,.026,Q.uNight.value);draw(M.final,null)}
  snap=0;
}
let last=0,ema=16,cool=0,raises=0;
function loop(now){
  requestAnimationFrame(loop);if(!world||document.hidden){last=now;return}const raw=now-last;last=now;const dt=Math.min(.1,raw/1000);
  if(S.play)S.hour=(S.hour+dt*S.rate/60)%24;
  render(dt);ema=lerp(ema,Math.min(raw,1500),raw>250?.3:.06);S.fps=1000/ema;
  if(S.autoTier&&(cool-=dt)<0&&frame>50){if(ema>25){if(scale>.62)scale*=.86;else if(S.tier!=='low'){S.tier=S.tier==='high'?'medium':'low';applyTier();ui.sync()}cool=2.5}else if(ema<11&&scale<1&&raises<2){raises++;scale=Math.min(1,scale*1.12);cool=8}}
  const cold=U.uCold.value;sound.on&&sound.update({wind:S.w[7],gust:gusty(),rain:S.w[5]*(1-cold),snow:Math.max(S.w[6],S.w[5]*cold),wet:S.wet*(1-cold),day:LT.day,night:Q.uNight.value,morning:S.hour>4.5&&S.hour<9,water:clamp(1-(world.heightAt(cam.position.x,cam.position.z)-.5)/4)});
  if(frame%6===0)ui.tick(rig,S);
}
export async function regrow(seed){S.seed=seed;document.getElementById('load').hidden=false;const w=await generate(seed,t=>say(t,.4));await say('Moving in',.95);setWorld(w);document.getElementById('load').hidden=true}

async function boot(saved){
  if(saved&&saved.S){const k=saved.S;for(const a of['hour','weather','auto','seed','play','rate','ev'])if(k[a]!==undefined)S[a]=k[a];if(!WEATHER[S.weather])S.weather='clear';S.w=[...WEATHER[S.weather].v]}
  rig=new Rig(canvas);rig.onTap=(x,y)=>{const v=V3(x,y,.5).applyMatrix4(Q.uInv.value).normalize(),d=rig.ray(rig.pos,v);if(rig.mode!=='tour'){rig.manualFocus=d;ui.focus(x,y,d)}};
  const w=await generate(S.seed,t=>say(t,.12));
  ui=buildUI({S,WEATHER,BIOMES,TIERS,rig,sound,applyTier,regrow,light:()=>LT});ui.drawMap(w,document.getElementById('lmap'));
  await build();setWorld(w);applyTier();await say('Compiling light',.9);
  LT=lighting(S.hour,S.w[0]);gl.setRenderTarget(R.s);try{await gl.compileAsync(scene,cam)}catch(e){console.warn(e)}
  if(saved?.S?.mode&&saved.S.mode!=='tour'){rig.pos.set(...saved.S.pos);rig.yaw=saved.S.yaw;rig.pitch=saved.S.pitch;rig.take(saved.S.mode)}else rig.tour.b=0;
  window.__forest={S,rig,scene,render,gl,cam,world:()=>world,U,Q,M,R:()=>R,applyTier,fx,TIERS,setWorld,plants:{L0,L1,SA,SB,PR,SP0,trees,props},snap:()=>{snap=1;farFrame=0}};
  await say('Opening the gate',1);if(new URLSearchParams(location.search).has('test')){document.getElementById('load').hidden=true;ui.sync();return}
  render(.016);document.getElementById('load').classList.add('gone');setTimeout(()=>{const l=document.getElementById('load');l.hidden=true;l.classList.remove('gone')},900);ui.sync();requestAnimationFrame(t=>{last=t;loop(t)});
}
addEventListener('resize',()=>world&&size());
canvas.addEventListener('webglcontextlost',e=>{e.preventDefault();fail('The graphics driver reset. Reload the page to grow the forest again.');document.getElementById('load').hidden=false});
const hot=window.claude?.hot;hot?.snapshot?.(()=>rig?{S:{hour:S.hour,weather:S.weather,auto:S.auto,seed:S.seed,play:S.play,rate:S.rate,ev:S.ev,mode:rig.mode,pos:rig.pos.toArray(),yaw:rig.yaw,pitch:rig.pitch}}:{});
const go=d=>boot(d||{}).catch(e=>{console.error(e);fail('The forest failed to start: '+e.message)});
hot?.ready?hot.ready(go):go(hot?.data);
