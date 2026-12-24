// Loads the photo-scanned material atlases (see assets/CREDITS.txt) and makes the 3D noise used for clouds and variation.
import * as THREE from 'three';
import {rng,clamp} from './noise.js';

export const LEAF={REDWOOD:0,SPRUCE:1,MAPLE:2,BIRCH:3,CYPRESS:4,BLOSSOM:5,FERN:6,SHRUB:7,MOSS:8,REED:9,FLOWER:10,LILY:11,PINE:16,OAK:17,BEECH:18,WILLOW:19,ROUND:20,SPRIG:21,BARE:22}; // 12 to 15 and 23 are fallen leaves

function arrayTex(data,s,layers,aniso){
  const t=new THREE.DataArrayTexture(data,s,s,layers);
  t.format=THREE.RGBAFormat;t.wrapS=t.wrapT=THREE.RepeatWrapping;t.magFilter=THREE.LinearFilter;t.minFilter=THREE.LinearMipmapLinearFilter;
  t.generateMipmaps=true;t.anisotropy=aniso;t.needsUpdate=true;return t;
}

// Each atlas is three pictures of the same grid: _c colour, _n normal x, normal y, roughness, _m height (or cut-out), occlusion (or twig).
// They become two array textures: colour + height, and normal x, normal y, roughness, occlusion.
export async function loadAtlas(name,cols,layers,size,aniso,clampEdge){
  const pics=await Promise.all(['c','n','m'].map(async k=>{const r=await fetch(`assets/${name}_${k}.jpg`);if(!r.ok)throw new Error(`${name}_${k}.jpg: ${r.status}`);
    return createImageBitmap(await r.blob(),{colorSpaceConversion:'none',premultiplyAlpha:'none'})}));
  const A=new Uint8Array(size*size*4*layers),B=new Uint8Array(size*size*4*layers),row=size*4;
  const cv=document.createElement('canvas');cv.width=cv.height=size;const g=cv.getContext('2d',{willReadFrequently:true});g.imageSmoothingQuality='high';
  for(let l=0;l<layers;l++){
    const[c,n,m]=pics.map(p=>{const cell=p.width/cols;g.drawImage(p,l%cols*cell,(l/cols|0)*cell,cell,cell,0,0,size,size);return g.getImageData(0,0,size,size).data});
    for(let y=0;y<size;y++){const o=(l*size+size-1-y)*row,i=y*row;for(let x=0;x<row;x+=4){const p=i+x,q=o+x;
      A[q]=c[p];A[q+1]=c[p+1];A[q+2]=c[p+2];A[q+3]=m[p];B[q]=n[p];B[q+1]=n[p+1];B[q+2]=n[p+2];B[q+3]=m[p+1]}}
    await new Promise(r=>setTimeout(r));
  }
  pics.forEach(p=>p.close());
  return[A,B].map(d=>{const t=arrayTex(d,size,layers,aniso);if(clampEdge)t.wrapS=t.wrapT=THREE.ClampToEdgeWrapping;return t});
}

export function volumeNoise(){
  const S=64,d=new Uint8Array(S*S*S*2),r=rng(77);
  const worley=n=>{const p=new Float32Array(n*n*n*3);for(let i=0;i<p.length;i++)p[i]=r();
    return(x,y,z)=>{x*=n;y*=n;z*=n;const X=x|0,Y=y|0,Z=z|0;let m=9;for(let c=-1;c<=1;c++)for(let b=-1;b<=1;b++)for(let a=-1;a<=1;a++){const k=(((Z+c+n)%n*n+(Y+b+n)%n)*n+(X+a+n)%n)*3,dx=X+a+p[k]-x,dy=Y+b+p[k+1]-y,dz=Z+c+p[k+2]-z,q=dx*dx+dy*dy+dz*dz;if(q<m)m=q}return 1-Math.min(1,Math.sqrt(m))}};
  const perlin=n=>{const g=new Float32Array(n*n*n);for(let i=0;i<g.length;i++)g[i]=r();const f=t=>t*t*(3-2*t);
    return(x,y,z)=>{x*=n;y*=n;z*=n;const X=x|0,Y=y|0,Z=z|0,u=f(x-X),v=f(y-Y),w=f(z-Z),q=(a,b,c)=>g[((Z+c)%n*n+(Y+b)%n)*n+(X+a)%n],l=(a,b,t)=>a+(b-a)*t;
      return l(l(l(q(0,0,0),q(1,0,0),u),l(q(0,1,0),q(1,1,0),u),v),l(l(q(0,0,1),q(1,0,1),u),l(q(0,1,1),q(1,1,1),u),v),w)}};
  const w4=worley(4),w8=worley(8),w14=worley(14),p4=perlin(4),p8=perlin(8),p16=perlin(16);
  for(let z=0,k=0;z<S;z++)for(let y=0;y<S;y++)for(let x=0;x<S;x++,k+=2){const a=x/S,b=y/S,c=z/S,w=w4(a,b,c)*.6+w8(a,b,c)*.4,p=p4(a,b,c)*.55+p8(a,b,c)*.3+p16(a,b,c)*.15;
    d[k]=clamp(p*.62+w*.5-.02)*255;d[k+1]=clamp(w8(a,b,c)*.55+w14(a,b,c)*.45)*255}
  const t=new THREE.Data3DTexture(d,S,S,S);t.format=THREE.RGFormat;t.wrapS=t.wrapT=t.wrapR=THREE.RepeatWrapping;t.minFilter=t.magFilter=THREE.LinearFilter;t.unpackAlignment=1;t.needsUpdate=true;return t;
}
