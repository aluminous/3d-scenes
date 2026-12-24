// Seeded random numbers and gradient noise.
export function rng(seed){let a=seed>>>0;return()=>{a=(a+0x6D2B79F5)|0;let t=Math.imul(a^(a>>>15),1|a);t=(t+Math.imul(t^(t>>>7),61|t))^t;return((t^(t>>>14))>>>0)/4294967296}}
export const clamp=(x,a=0,b=1)=>x<a?a:x>b?b:x;
export const lerp=(a,b,t)=>a+(b-a)*t;
export const smooth=(a,b,x)=>{const t=clamp((x-a)/(b-a));return t*t*(3-2*t)};

export class Noise{
  constructor(seed){
    const r=rng(seed),p=new Uint8Array(256);
    for(let i=0;i<256;i++)p[i]=i;
    for(let i=255;i>0;i--){const j=(r()*(i+1))|0,t=p[i];p[i]=p[j];p[j]=t}
    this.p=new Uint8Array(512);for(let i=0;i<512;i++)this.p[i]=p[i&255];
    this.gx=new Float32Array(256);this.gy=new Float32Array(256);
    for(let i=0;i<256;i++){const a=i/256*Math.PI*2;this.gx[i]=Math.cos(a);this.gy[i]=Math.sin(a)}
  }
  // 2D gradient noise in about [-1,1]; per>0 makes it tile every `per` lattice cells
  n2(x,y,per=0,pery=per){
    const X=Math.floor(x),Y=Math.floor(y),fx=x-X,fy=y-Y,p=this.p;
    let x0=X,x1=X+1,y0=Y,y1=Y+1;
    if(per){x0=((x0%per)+per)%per;x1=((x1%per)+per)%per}
    if(pery){y0=((y0%pery)+pery)%pery;y1=((y1%pery)+pery)%pery}
    x0&=255;x1&=255;y0&=255;y1&=255;
    const u=fx*fx*fx*(fx*(fx*6-15)+10),v=fy*fy*fy*(fy*(fy*6-15)+10);
    const a=p[p[x0]+y0],b=p[p[x1]+y0],c=p[p[x0]+y1],d=p[p[x1]+y1],gx=this.gx,gy=this.gy;
    const n00=gx[a]*fx+gy[a]*fy,n10=gx[b]*(fx-1)+gy[b]*fy,n01=gx[c]*fx+gy[c]*(fy-1),n11=gx[d]*(fx-1)+gy[d]*(fy-1);
    return 1.5*(n00+u*(n10-n00)+v*(n01+u*(n11-n01)-n00-u*(n10-n00)));
  }
  fbm(x,y,o=5,per=0,pery=per){let s=0,a=.5,f=1;for(let i=0;i<o;i++){s+=a*this.n2(x*f+i*17.3*(per?0:1),y*f,per*f,pery*f);a*=.5;f*=2}return s}
  ridge(x,y,o=5){let s=0,a=.5,f=1,w=1;for(let i=0;i<o;i++){let n=1-Math.abs(this.n2(x*f+i*31.7,y*f+i*11.1));n*=n;s+=a*n*w;w=clamp(n*1.6);a*=.5;f*=2.03}return s}
}
