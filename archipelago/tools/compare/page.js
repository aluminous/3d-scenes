// page.js index.html w h level hour squalls pitch dice "frames x dt,..." out.png : draws the web page, stepped exactly like native/src/main.rs. Needs playwright.
const {chromium}=require('playwright');(async()=>{const [,,page,w,h,lvl,hr,sq,pitch,dice,plan,o]=process.argv;const b=await chromium.launch({args:['--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader','--ignore-gpu-blocklist']});
const p=await b.newPage({viewport:{width:+w,height:+h}});p.on('pageerror',e=>{console.log('ERR',e.message);process.exit(1)});
await p.addInitScript(d=>{let q=d;window.__dice=()=>{q=d};Math.random=()=>{q=q*16807%2147483647;return q/2147483647}},+dice);
await p.goto('file://'+page+'#still');await p.waitForFunction('window.scene',null,{timeout:55000});
const d=await p.evaluate(([hr,sq,pitch,lvl,plan])=>{const s=scene;__dice();s.S.hour=hr;s.S.day=0;s.S.yaw=0;s.lvl=lvl;s.S.pitch=pitch;return [plan,sq]},[+hr,+sq,+pitch,+lvl,plan]);
const u=await p.evaluate(([plan,sq,pitch])=>{const s=scene;plan.split(',').forEach((r,i)=>{if(i===1)s.S.sq=sq;const [n,dt]=r.split('x').map(Number);for(let k=0;k<n;k++)s.render(dt)});return document.getElementById('c').toDataURL()},[plan,+sq,+pitch]);
require('fs').writeFileSync(o,Buffer.from(u.split(',')[1],'base64'));await b.close()})()
