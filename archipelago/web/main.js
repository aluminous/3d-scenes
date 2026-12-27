// The page around the engine: controls, pointer and keys, how much detail the device can take, and starting again when the browser takes the
// graphics device away. The scene itself is in ../core, and web/src/lib.rs is what is called here.
import load, {Engine} from './web.js';

const $=id=>document.getElementById(id), ui=$('ui'), msg=$('msg');
const say=text=>{ msg.textContent=text; msg.style.opacity=1; };
const clamp=(v,least,most)=>Math.min(most,Math.max(least,v));
const calm=matchMedia('(prefers-reduced-motion: reduce)').matches;
const HOURS={dawn:6.5,morning:8.5,noon:12,afternoon:15.8,sunset:17.5,dusk:18.4,night:23}, hash=()=>location.hash.slice(1);
const AUTO=matchMedia('(pointer: coarse)').matches?1:2; // detail to begin with, 0 low to 3 ultra

// What the viewer chose, and where the camera is. day: seconds a day takes, 0 holds the sun. t, cx, cz: time and place, which the engine moves on.
// course, pace: how far the flight is turned by hand, and how fast it goes, 1 as by itself.
const S={hour:HOURS[hash()]??15.8,cover:.5,sq:0,day:240,qual:'auto',seed:7,play:!calm,yaw:0,pitch:-.62,alt:5.1,t:40,cx:0,cz:0,course:0,pace:1};
let cv=$('c'), engine=null, busy=true, level=AUTO, began=0;

/* ---------- the engine ---------- */
const view=()=>[S.hour,S.cover,S.sq,S.yaw,S.pitch,S.alt];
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
    const fresh=cv.cloneNode(); cv.replaceWith(fresh); cv=fresh; listen();
    try{
      engine=await Engine.create(cv,webgpu,level,1+Math.random()*2e9|0,S.seed,[...view(),S.t,S.cx,S.cz]);
      engine.head(S.course,S.pace); engine.pause(!S.play); engine.calm(calm); kind=webgpu; began=performance.now(); busy=false; size(); return;
    }catch(e){ why.push(e?.message||e); }
  }
  console.error(why.join('; ')); throw Error('This scene needs WebGL 2 with float render targets, or WebGPU, which this browser or device does not offer.');
}
// The browser may take the graphics device away, for instance from a page in the background. Then all is built again where it was.
async function again(){
  if(busy) return; busy=true;
  if(performance.now()-began<1e4) poor.add(kind);
  if(!kinds().length){ say('The graphics driver keeps resetting. Reload the page to continue.'); return; }
  say('Raising islands…'); try{ engine.free(); }catch{} engine=null;
  try{ await start(); msg.style.opacity=0; }catch(e){ say(e.message); }
}
async function raise(){
  if(busy) return; busy=true; S.seed=1+Math.random()*1e6|0; say('Raising islands…');
  await new Promise(r=>setTimeout(r,60)); // lets the words show
  try{ await engine.raise(S.seed); busy=false; msg.style.opacity=0; }catch(e){ console.error(e); busy=false; again(); }
}
function draw(dt){
  engine.pause(!S.play); engine.set(...view()); S.alt=engine.steer(...keys(dt),dt); engine.render(dt); [S.t,S.cx,S.cz,S.course,S.pace]=engine.place();
}

/* ---------- controls ---------- */
let idle=0, last=0, slow=0, seen=0;
const wake=()=>{ ui.classList.remove('idle'); clearTimeout(idle); idle=setTimeout(()=>ui.matches(':hover')||ui.classList.add('idle'),4500); };
const text=(id,t)=>{ if($(id).textContent!==t) $(id).textContent=t; };
const clock=()=>{ const m=Math.round(S.hour*60)%1440; text('clock',String(m/60|0).padStart(2,'0')+':'+String(m%60).padStart(2,'0')); };
const look=()=>text('look',S.pitch>-.1?'Look down':'Look up');
const sync=()=>{ for(const [id,k] of [['hour','hour'],['cover','cover'],['sq','sq'],['speed','day'],['qual','qual']]) $(id).value=S[k]; text('play',S.play?'Pause':'Play'); look(); clock(); };
const detail=()=>{ slow=seen=0; if(busy) return; engine.level(level); size(); };
const toggle=()=>{ S.play=!S.play; sync(); };
const turn=(yaw,pitch)=>{ S.yaw+=yaw; S.pitch=clamp(S.pitch+pitch,-1.45,1.25); look(); };
const rise=by=>{ S.alt=clamp(S.alt*by,1.9,9); };
$('hour').oninput=e=>{ S.hour=+e.target.value%24; clock(); };
$('cover').oninput=e=>{ S.cover=+e.target.value; };
$('sq').onchange=e=>{ S.sq=+e.target.value; };
$('speed').onchange=e=>{ S.day=+e.target.value; };
$('qual').onchange=e=>{ S.qual=e.target.value; level=S.qual==='auto'?AUTO:+S.qual; detail(); };
$('play').onclick=toggle;
$('look').onclick=()=>{ S.pitch=S.pitch>-.1?-.62:.40; look(); };
$('seed').onclick=raise;
const full=$('full').onclick=()=>{ (document.fullscreenElement?document.exitFullscreen():document.documentElement.requestFullscreen?.())?.catch(()=>{}); };

const fingers=new Map(); let pinch=0;
function listen(){
  const own=cv;
  cv.onpointerdown=e=>{ own.setPointerCapture(e.pointerId); fingers.set(e.pointerId,[e.clientX,e.clientY]); pinch=0; };
  cv.onpointermove=e=>{
    const was=fingers.get(e.pointerId), now=[e.clientX,e.clientY]; if(!was) return; fingers.set(e.pointerId,now);
    if(fingers.size>1){ const [a,b]=[...fingers.values()], apart=Math.hypot(a[0]-b[0],a[1]-b[1]); if(pinch&&apart) rise(pinch/apart); pinch=apart; }
    else turn((was[0]-now[0])*.0024,(now[1]-was[1])*.0024);
  };
  cv.onpointerup=cv.onpointercancel=e=>{ fingers.delete(e.pointerId); pinch=0; };
  cv.addEventListener('wheel',e=>{ e.preventDefault(); rise(Math.exp(e.deltaY*.0006)); },{passive:false});
  cv.addEventListener('webglcontextlost',e=>{ e.preventDefault(); if(own===cv) again(); });
}
// The keys mean the same in every scene, see controls/src/hands.rs. By their place, so that they lie together on every keyboard.
const HOLD=/^(Key[WASDEQ]|Arrow\w+|Shift\w+|Page\w+)$/, held=new Set(), spin=[0,0];
const DOES={Space:toggle,KeyF:full,KeyH:()=>{ ui.hidden=!ui.hidden; }};
// Turns the view by the keys that are down, setting out and stopping softly. Returns what they say about the flight: turn, faster, higher, hurry.
function keys(dt){
  const on=(...k)=>k.some(c=>held.has(c))?1:0, soft=1-Math.exp(-dt*12);
  [on('ArrowRight')-on('ArrowLeft'),(on('PageUp')-on('PageDown'))*.7].forEach((to,i)=>{ spin[i]+=(to-spin[i])*soft; if(Math.abs(spin[i])<1e-3) spin[i]=0; });
  if(spin[0]||spin[1]){ const k=1.3*Math.min(.9,.0024*Math.min(innerHeight,innerWidth*1.2))*dt; turn(spin[0]*k,spin[1]*k); }
  return [on('KeyD')-on('KeyA'),on('KeyW','ArrowUp')-on('KeyS','ArrowDown'),on('KeyE')-on('KeyQ'),!!on('ShiftLeft','ShiftRight')];
}
addEventListener('keydown',e=>{
  wake(); if(e.ctrlKey||e.metaKey||e.altKey) return;
  // lists and sliders need the arrows for themselves, and buttons the space bar
  if(e.target.matches?.('select')||e.target.matches?.('input')&&/^(Arrow|Page)/.test(e.code)||e.target.matches?.('button')&&e.code==='Space') return;
  if(HOLD.test(e.code)) held.add(e.code); else if(DOES[e.code]){ if(!e.repeat) DOES[e.code](); } else return;
  e.preventDefault();
});
addEventListener('keyup',e=>held.delete(e.code));
addEventListener('blur',()=>held.clear());
for(const x of ['pointermove','pointerdown']) addEventListener(x,wake);
addEventListener('resize',size);
addEventListener('hashchange',()=>{ const h=HOURS[hash()]; if(h!==undefined){ S.hour=h; sync(); } });

/* ---------- frame by frame ---------- */
function tick(now){
  requestAnimationFrame(tick);
  const raw=(now-last)/1000, dt=clamp(raw||0,0,.1); last=now; if(busy) return;
  if(engine.lost()){ again(); return; }
  if(S.play&&S.day){ // night passes a little faster than day
    S.hour=(S.hour+dt*24/S.day*(S.hour>19.6||S.hour<4.8?1.9:.8))%24; if(!$('hour').matches(':active')) $('hour').value=S.hour; clock(); }
  try{ draw(dt); }catch(e){ console.error(e); busy=true; say('The drawing stopped. Reload the page to continue.'); return; }
  // Auto detail: a step down when frames stay slow
  if(S.qual==='auto'&&raw<.5&&++seen>20){ slow=slow*.95+raw*.05; if(seen>70&&slow>.027&&level>0){ level--; detail(); } }
}
async function boot(kept){
  for(const k in S) if(typeof kept?.S?.[k]===typeof S[k]) S[k]=kept.S[k];
  level=S.qual==='auto'?AUTO:+S.qual; sync();
  try{ await start(); }catch(e){ say(e.message); return; }
  wake(); msg.style.opacity=0;
  if(hash()==='still'){ window.scene={S,draw,size,get engine(){ return engine; },set level(v){ level=v; detail(); },again,raise}; return; } // for tests: they draw frame by frame
  requestAnimationFrame(now=>{ last=now; tick(now); });
}
const hot=window.claude?.hot; hot?.snapshot?.(()=>({S})); hot?.ready?hot.ready(boot):boot(hot?.data);
