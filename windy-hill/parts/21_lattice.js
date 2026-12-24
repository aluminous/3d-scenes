/* ───────────────────────── lattices: the CPU twins of h3(), fieldWarp() and woodAt() ───────────────────────── */
let q0=0,q1=0,q2=0;
function h3(x,y,z,s){
  x=(Math.imul(x+8192+s*17,1664525)+1013904223)|0;y=(Math.imul(y+8192+s*59,1664525)+1013904223)|0;z=(Math.imul(z+8192+s*83,1664525)+1013904223)|0;
  x=(x+Math.imul(y,z))|0;y=(y+Math.imul(z,x))|0;z=(z+Math.imul(x,y))|0;x^=x>>>16;y^=y>>>16;z^=z>>>16;
  x=(x+Math.imul(y,z))|0;y=(y+Math.imul(z,x))|0;z=(z+Math.imul(x,y))|0;
  q0=(x>>>8)/16777216;q1=(y>>>8)/16777216;q2=(z>>>8)/16777216;
}
const PL={x:0,z:0,nx:0,nz:0,e:0};
const SF=[205,118],FW=[0,0];
function fieldWarp(x,z){let a=.9362*x+.3514*z,b=-.3514*x+.9362*z;a+=46*Math.sin(b/210+1.3)+22*Math.sin(b/83+a/170);b+=34*Math.sin(a/260+.4)+15*Math.sin(a/97+2.1);a+=8*Math.sin(b/21+a/47);b+=6*Math.sin(a/23+1.7);FW[0]=a;FW[1]=b;}
function fieldAt(x,z){ // nearest field and the distance to its hedge
  fieldWarp(x,z);const ux=FW[0]/SF[0],uz=FW[1]/SF[1],bx=Math.floor(ux),bz=Math.floor(uz),fx=ux-bx,fz=uz-bz;let m=1e9,ox=0,oz=0,rx=0,rz=0;
  for(let j=-1;j<2;j++)for(let i=-1;i<2;i++){h3(bx+i,bz+j,0,5);const X=i+.5+(q0-.5)*.85-fx,Z=j+.5+(q1-.5)*.85-fz,d=X*X+Z*Z;if(d<m){m=d;rx=X;rz=Z;ox=i;oz=j;}}
  let e=1e9,nx=0,nz=0;for(let j=-1;j<2;j++)for(let i=-1;i<2;i++){if(!i&&!j)continue;const a=ox+i,c=oz+j;h3(bx+a,bz+c,0,5);const X=a+.5+(q0-.5)*.85-fx,Z=c+.5+(q1-.5)*.85-fz,wx=X-rx,wz=Z-rz,D=.5*((X+rx)*wx+(Z+rz)*wz)/Math.hypot(wx/SF[0],wz/SF[1]);if(D<e){e=D;nx=a;nz=c;}}
  PL.x=bx+ox;PL.z=bz+oz;PL.nx=bx+nx;PL.nz=bz+nz;PL.e=e;
}
function woodAt(x,z){ // call after fieldAt
  const a=x/1500,b=z/1500;let n=vn(a,b,61)*.5333+vn(a*2.03+17.1,b*2.03+9.7,62)*.2667+vn((a*2.03+17.1)*2.03+17.1,(b*2.03+9.7)*2.03+9.7,63)*.2;
  const r=Math.sqrt(Math.hypot(x*x,z*z));n+=.05*sstep(-400,900,x);h3(PL.x,PL.z,1,9);
  return Math.max(sstep(.600,.615,n),(q0<=.15?1:0)*sstep(3,8,PL.e))*sstep(500,560,r+(n-.5)*300);
}
