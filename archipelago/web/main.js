// The page around the engine: which one to open, how much detail the device can take, and starting again when the browser takes the graphics device away.
// The scene itself is in ../core, and web/src/lib.rs is what is called here. What hands do and how the controls work is the same in every scene: ../../controls.
import load, {Engine} from './web.js';
import {hands} from './hands.js';
import {panel} from './panel.js';

const $=id=>document.getElementById(id), msg=$('msg'), stage=$('stage');
const say=text=>{ msg.textContent=text; msg.style.opacity=1; };
const clamp=(v,least,most)=>Math.min(most,Math.max(least,v));
const calm=matchMedia('(prefers-reduced-motion: reduce)').matches, touchy=matchMedia('(pointer: coarse)').matches;
const HOURS={dawn:6.5,morning:8.5,noon:12,afternoon:15.8,sunset:17.5,dusk:18.4,night:23}, hash=()=>location.hash.slice(1);
const AUTO=touchy?1:2; // detail to begin with, 0 low to 3 ultra
const SEEDS=[7,21,42,77]; // the islands to choose from, as in wallpaper-app/scenes/archipelago/src/lib.rs

// All that a new engine needs to go on where the last one was. view: see Engine.state. qual: the detail that was chosen, 4 for what the device can take.
const S={view:[HOURS[hash()]??15.8,.5,0,0,-.62,5.1,40,0,0,0,1],seed:SEEDS[0],still:calm,qual:4};
let cv=$('c'), engine=null, controls, busy=true, level=AUTO, began=0;

/* ---------- the engine ---------- */
// WebGL first: on the phones tried so far it is faster than WebGPU. #webgpu in the address turns that round, to compare.
// One whose device was lost right away is not tried again.
const poor=new Set(); let kind;
const kinds=()=>{ const all=navigator.gpu?[false,true]:[false]; return (hash()==='webgpu'?all.reverse():all).filter(k=>!poor.has(k)); };

function size(){
  if(busy) return;
  const z=engine.resize(innerWidth,innerHeight,devicePixelRatio||1); cv.width=z>>>16; cv.height=z&65535; engine.configure();
}
// Opens the first engine that works. Each try gets a canvas of its own, because a canvas stays with the kind it was first used for.
async function start(){
  busy=true; await load(); const why=[];
  for(const webgpu of kinds()){
    const fresh=cv.cloneNode(); cv.replaceWith(fresh); cv=fresh;
    cv.addEventListener('webglcontextlost',e=>{ e.preventDefault(); if(fresh===cv) again(); });
    try{
      engine=await Engine.create(cv,webgpu,level,1+Math.random()*2e9|0,S.seed,S.view);
      engine.set_control('still',+S.still); engine.calm(calm); kind=webgpu; began=performance.now(); busy=false; size(); hand.size(); controls?.restore(KNOWN); return;
    }catch(e){ why.push(e?.message||e); }
  }
  console.error(why.join('; ')); throw Error('This scene needs WebGL 2 with float render targets, or WebGPU, which this browser or device does not offer.');
}
// The browser may take the graphics device away, for instance from a page in the background. Then all is built again where it was.
async function again(){
  if(busy) return; busy=true;
  if(performance.now()-began<1e4) poor.add(kind);
  if(!kinds().length){ say('The graphics driver keeps resetting. Reload the page to continue.'); return; }
  say('Raising islands…'); try{ save(); engine.free(); }catch{} engine=null;
  try{ await start(); msg.style.opacity=0; }catch(e){ say(e.message); }
}
const save=()=>{ if(engine){ S.view=[...engine.state()]; S.still=!!engine.control('still'); } return S; };
async function raise(seed){
  if(busy) return; busy=true; S.seed=seed; controls?.say('Raising islands…',1e6);
  await new Promise(r=>setTimeout(r,60)); // lets the words show
  try{ await engine.raise(S.seed); busy=false; controls?.quiet(); }catch(e){ console.error(e); busy=false; again(); }
}

/* ---------- controls ---------- */
const KNOWN=['hour','islands','gaze','still','quality']; // what a new engine is given by other ways
const keep={
  get(k,other){ try{ return JSON.parse(localStorage.getItem('archipelago.'+k))??other; }catch{ return other; } },
  set(k,v){ try{ localStorage.setItem('archipelago.'+k,JSON.stringify(v)); }catch{} },
};
const pick=q=>{ S.qual=q; level=q===4?AUTO:q; };
let slow=0, seen=0;
const detail=()=>{ slow=seen=0; if(busy) return; engine.level(level); size(); };
// The engine as the controls see it: which islands there are and how much detail is the page's business, as both take a while.
const face={
  control:id=>id==='islands'?SEEDS.indexOf(S.seed):id==='quality'?S.qual:id==='new'?+!busy:engine.control(id),
  set_control(id,v){
    if(id==='islands') raise(SEEDS[v]);
    else if(id==='quality'){ pick(v); detail(); }
    else{ engine.set_control(id,v); if(id==='resolution') size(); }
  },
  act(id,luck){ if(id==='new') raise(1+luck*1e6|0); },
  news:()=>engine.news(),
};
const here=()=>busy?null:face, flip=id=>face.set_control(id,face.control(id)?0:1);
const hand=hands({
  canvas:stage, stick:$('stick'), scene:()=>busy?null:engine,
  used:()=>controls?.quiet(1600), tap:()=>controls?.tapped(), digit:n=>{ if(SEEDS[n-1]) raise(SEEDS[n-1]); },
  keys:{ Space:()=>flip('still'), KeyF:()=>controls?.fill(), KeyH:()=>controls?.toggle() },
});
addEventListener('resize',size);
addEventListener('hashchange',()=>{ const h=HOURS[hash()]; if(h!==undefined&&!busy) engine.set_control('hour',h); });

/* ---------- frame by frame ---------- */
const told={frames:0,time:0};
function tell(now){ // the speed, once a second
  if(!told.time){ told.frames=0; told.time=now; }else told.frames++;
  if(now-told.time<1000) return;
  const rate=1000*told.frames/(now-told.time); told.frames=0; told.time=now;
  controls.info('speed',`${rate.toFixed(rate<10?1:0)} frames a second, ${cv.width}\u00a0×\u00a0${cv.height}\u00a0pixels, ${kind?'WebGPU':'WebGL'}`);
}
document.addEventListener('visibilitychange',()=>{ told.time=0; if(!busy) engine.rest(); });
function tick(now){
  requestAnimationFrame(tick); if(busy) return;
  if(engine.lost()){ again(); return; }
  const ms=engine.due(now); if(ms===undefined) return; // not every picture of the screen gets a frame
  const raw=ms/1000;
  try{ hand.look(); engine.render(clamp(raw,0,.1)); }catch(e){ console.error(e); busy=true; say('The drawing stopped. Reload the page to continue.'); return; }
  controls.look(now); tell(now);
  // Auto detail: a step down when frames stay slow
  const rate=engine.control('rate');
  if(S.qual===4&&raw<.5&&++seen>20){ slow=slow*.95+raw*.05; if(seen>70&&slow>(rate?1.6/rate:.027)&&level>0){ level--; detail(); } }
}
async function boot(kept){
  for(const k in S) if(typeof kept?.S?.[k]===typeof S[k]) S[k]=kept.S[k];
  try{
    const about=await fetch('scene.json').then(r=>r.json()), quality=about.live.find(l=>l.id==='quality'), q=keep.get('quality',S.qual);
    if(!kept?.S&&quality.values.includes(q)) pick(q); else pick(S.qual);
    await start();
    controls=panel({about,scene:here,canvas:stage,keep});
    // a kept picture of the page brings its own weather
    controls.restore(kept?.S?[...KNOWN,'clouds','squalls']:KNOWN);
    hand.lift(controls.up,controls.down);
  }catch(e){ say(e.message); return; }
  msg.style.opacity=0;
  if(hash()==='still'){ window.scene={S,save,size,face,controls,get engine(){ return engine; },set level(v){ level=v; detail(); },again,raise}; return; } // for tests: they draw frame by frame
  controls.say(touchy?'Drag to look around, spread two fingers to go lower. Push in the lower left to turn and set the pace. Tap the picture to see it without the controls.'
    :'Drag to look around, scroll to go higher and lower. W and S set the pace, A and D turn. Click the picture, or press H, to see it without the controls.',14000);
  requestAnimationFrame(tick);
}
const hot=window.claude?.hot; hot?.snapshot?.(()=>({S:save()})); hot?.ready?hot.ready(boot):boot(hot?.data);
