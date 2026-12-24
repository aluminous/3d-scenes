// Controls: time, weather, camera, map, lens.
import {HALF,BN,N} from './world.js';
import {clamp,smooth} from './noise.js';
const $=i=>document.getElementById(i);
const clock=h=>{const m=Math.floor(h*60)%1440;return String(m/60|0).padStart(2,'0')+':'+String(m%60).padStart(2,'0')};

export function buildUI({S,WEATHER,BIOMES,TIERS,rig,sound,applyTier,regrow}){
  const press=(box,k)=>box.querySelectorAll('button').forEach(b=>b.setAttribute('aria-pressed',b.dataset.k===k));
  const row=(id,items,fn)=>{const e=$(id);e.innerHTML=items.map(([k,n])=>`<button id="${id}-${k}" data-k="${k}" aria-pressed="false">${n}</button>`).join('');e.addEventListener('click',v=>{const b=v.target.closest('button');if(b){fn(b.dataset.k);sync()}});return e};
  row('weather',[...Object.entries(WEATHER).map(([k,v])=>[k,v.name]),['auto','Changeable']],k=>{if(k==='auto')S.auto=!S.auto;else{S.auto=false;S.weather=k}});
  row('mode',[['tour','Tour'],['walk','Walk'],['fly','Fly']],k=>rig.take(k));
  row('biomes',BIOMES.map((b,i)=>[i,b.name]),k=>rig.goto(+k,window.__forest?.U.uL.value||{x:1,z:0}));
  row('tier',[['auto','Auto'],...Object.keys(TIERS).map(k=>[k,k[0].toUpperCase()+k.slice(1)])],k=>{S.autoTier=k==='auto';if(k!=='auto'){S.tier=k;applyTier()}});
  const time=$('time');time.addEventListener('input',()=>{S.hour=+time.value;$('clock').textContent=clock(S.hour)});
  $('play').onclick=()=>{S.play=!S.play;sync()};
  $('rate').oninput=e=>{S.rate=2**e.target.value;sync()};
  const fl=$('focal'),fs=$('fstop'),ev=$('ev');
  fl.oninput=()=>{if(rig.mode==='tour')rig.take('walk');rig.lens.focal=14*Math.pow(135/14,fl.value/100);sync()};fs.oninput=()=>{if(rig.mode==='tour')rig.take('walk');rig.lens.f=1.4*Math.pow(16/1.4,fs.value/100);sync()};ev.oninput=()=>{S.ev=+ev.value;sync()};
  $('af').onclick=()=>{rig.manualFocus=0;sync()};
  const tog=(b,p)=>{$(b).onclick=()=>{const h=$(p).hidden;if(innerWidth<900){$('map').hidden=true;$('lens').hidden=true}$(p).hidden=!h;sync()}};tog('bmap','map');tog('blens','lens');$('map').hidden=innerWidth<900;
  addEventListener('resize',()=>{if(innerWidth<900&&!$('map').hidden&&!$('lens').hidden){$('map').hidden=true;sync()}}); // no room for both
  $('bsound').onclick=()=>{try{S.sound=sound.toggle()}catch{}sync()};
  const hide=v=>{document.body.classList.toggle('bare',v);$('show').hidden=!v};$('bhide').onclick=()=>hide(true);$('show').onclick=()=>hide(false);
  addEventListener('keydown',e=>{if(e.target.type==='text'||e.ctrlKey||e.metaKey)return;if(e.code==='KeyH')hide(!document.body.classList.contains('bare'));if(e.code==='KeyC'){rig.take({tour:'walk',walk:'fly',fly:'tour'}[rig.mode]);sync()}if(e.code==='KeyP'){S.play=!S.play;sync()}});
  $('seedf').addEventListener('submit',e=>{e.preventDefault();let s=$('seed').value.trim();s=/^\d{1,9}$/.test(s)?+s:[...s].reduce((a,c)=>(a*31+c.charCodeAt(0))>>>0,7);busy(regrow(s))});
  $('dice').onclick=()=>{const s=Math.random()*99999|0;$('seed').value=s;busy(regrow(s))};const busy=p=>{$('dice').disabled=$('grow').disabled=true;p.finally(()=>{$('dice').disabled=$('grow').disabled=false;sync()})};
  rig.onMode=()=>sync();rig.onLens=()=>sync();
  // thumb stick for touch screens
  const st=$('stick'),nub=st.firstElementChild;let sid=null;const mv=e=>{const r=st.getBoundingClientRect();let x=(e.clientX-r.left)/r.width*2-1,y=(e.clientY-r.top)/r.height*2-1;const l=Math.hypot(x,y);if(l>1){x/=l;y/=l}rig.stick=[x,y];nub.style.transform=`translate(${x*30}px,${y*30}px)`};
  st.onpointerdown=e=>{sid=e.pointerId;st.setPointerCapture(sid);mv(e)};st.onpointermove=e=>{if(e.pointerId===sid)mv(e)};st.onpointerup=st.onpointercancel=()=>{sid=null;rig.stick=[0,0];nub.style.transform=''};
  // map
  let base=null,wd=null;const mc=$('mapc');
  mc.addEventListener('click',e=>{const r=mc.getBoundingClientRect(),x=((e.clientX-r.left)/r.width-.5)*1240,z=((e.clientY-r.top)/r.height-.5)*1240;const p=wd.trail[wd.trailNear(x,z)];if(rig.mode==='tour')rig.take('walk');
    if(rig.mode==='walk')rig.pos.set(p.x,p.y+1.7,p.z);else rig.pos.set(x,Math.max(wd.heightAt(x,z),0)+30,z);rig.vel.set(0,0,0);window.__forest?.snap();$('where').textContent=''});
  function drawMap(w,c){const n=310,g=c.getContext('2d');c.width=c.height=n;const im=g.createImageData(n,n),rgb=BIOMES.map(b=>[1,3,5].map(i=>parseInt(b.color.slice(i,i+2),16)));
    for(let j=0;j<n;j++)for(let i=0;i<n;i++){const x=(i/n-.5)*1240,z=(j/n-.5)*1240,h=w.heightAt(x,z),s=clamp(1+(w.heightAt(x-4,z-4)-w.heightAt(x+4,z+4))*.055,.45,1.45),k=(j*n+i)*4,a=Math.round((x+HALF)/3),b=Math.round((z+HALF)/3),cn=w.bB[(b*BN+a)*4+2]/255;let q=[0,0,0];
      if(h<0){const d=clamp(1+h*.09,.35,1);q=[52*d,104*d,112*d]}else{for(let t=0;t<6;t++){const v=w.bioAt(x,z,t);for(let y=0;y<3;y++)q[y]+=rgb[t][y]*v}const sn=clamp((h-85)/50);q=q.map(v=>(v*(1-.32*cn)*(1-sn)+240*sn)*s)}
      im.data[k]=q[0];im.data[k+1]=q[1];im.data[k+2]=q[2];im.data[k+3]=255}
    g.putImageData(im,0,0);g.strokeStyle='#f6e7b4';g.lineWidth=1.6;g.setLineDash([4,2.5]);g.beginPath();w.trail.forEach((p,i)=>{const x=(p.x/1240+.5)*n,y=(p.z/1240+.5)*n;i?g.lineTo(x,y):g.moveTo(x,y)});g.closePath();g.stroke();g.setLineDash([]);return c}
  function world(w){wd=w;base=drawMap(w,document.createElement('canvas'));mc.width=mc.height=base.width;$('seed').value=S.seed;$('count').textContent=w.trees.toLocaleString('en')+' trees'}
  function sync(){press($('weather'),S.weather);$('weather-auto').setAttribute('aria-pressed',S.auto);press($('mode'),rig.mode);press($('tier'),S.autoTier?'auto':S.tier);$('play').setAttribute('aria-label',S.play?'Pause time':'Run time');$('play').classList.toggle('on',S.play);$('bsound').setAttribute('aria-pressed',!!S.sound);$('bmap').setAttribute('aria-pressed',!$('map').hidden);$('blens').setAttribute('aria-pressed',!$('lens').hidden);
    $('evv').textContent=(S.ev>0?'+':'')+S.ev.toFixed(1)+' EV';$('ratev').textContent=S.rate<1?Math.round(S.rate*60)+' min per min':(+S.rate.toFixed(1))+' h per min';$('stick').hidden=!(rig.mode!=='tour'&&matchMedia('(pointer: coarse)').matches);$('hint').hidden=rig.mode==='tour'||matchMedia('(pointer: coarse)').matches;$('hint').textContent=rig.mode==='fly'?'W A S D to fly, E and Q for height, Shift for speed, drag to look, click to focus':'W A S D to walk, Shift to run, drag to look, scroll to zoom, click to focus'}
  function tick(rig,S){
    if(document.activeElement!==time||S.play)time.value=S.hour;$('clock').textContent=clock(S.hour);
    const cold=wd&&S.w[5]>.12&&wd.bioAt(rig.pos.x,rig.pos.z,3)+smooth(55,75,rig.pos.y)>.5;$('where').textContent=(rig.mode==='tour'?rig.caption:BIOMES[S.b].name)+(cold?'. Cold enough here for the rain to fall as snow':'');$('optics').textContent=`${Math.round(rig.focal)} mm, f/${rig.f.toFixed(1)}, focus ${rig.focus<10?rig.focus.toFixed(1):Math.round(rig.focus)} m`;
    if(!$('lens').hidden){$('focalv').textContent=Math.round(rig.focal)+' mm';$('fstopv').textContent='f/'+rig.f.toFixed(1);$('focusv').textContent=(rig.manualFocus?'Held, ':'Auto, ')+rig.focus.toFixed(rig.focus<10?1:0)+' m';if(document.activeElement!==fl)fl.value=Math.log(rig.focal/14)/Math.log(135/14)*100;if(document.activeElement!==fs)fs.value=Math.log(rig.f/1.4)/Math.log(16/1.4)*100;$('fps').textContent=Math.round(S.fps)+' frames a second, '+(S.tier)+' detail'}
    press($('biomes'),String(S.b));
    if(!$('map').hidden&&base){const g=mc.getContext('2d'),n=base.width;g.drawImage(base,0,0);const x=(rig.pos.x/1240+.5)*n,y=(rig.pos.z/1240+.5)*n,a=rig.yaw,f=Math.atan(18/rig.focal);g.fillStyle='rgba(255,122,26,.42)';g.beginPath();g.moveTo(x,y);for(const s of[-1,1])g.lineTo(x+Math.sin(a+s*f)*46,y+Math.cos(a+s*f)*46);g.fill();g.fillStyle='#ff7a1a';g.strokeStyle='#2c1a10';g.lineWidth=2;g.beginPath();g.arc(x,y,5.5,0,7);g.fill();g.stroke()}}
  let ft;const focus=(x,y,d)=>{const e=$('reticle');e.style.left=(x+1)*50+'%';e.style.top=(1-y)*50+'%';e.hidden=false;clearTimeout(ft);ft=setTimeout(()=>e.hidden=true,900)};
  return{sync,tick,world,drawMap,focus};
}
