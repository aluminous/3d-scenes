"""python3 dune_types.py star 2000: grows one kind of dune, writes star.npy and star.png."""
import os,sys; os.environ['NUMBA_NUM_THREADS']='1'
from dunes import *; from PIL import Image
C={'transverse':(12,lambda i:(0,1.25)),'barchan':(1.3,lambda i:(0,1.25)),
 'two_winds':(9,lambda i:((-55,1.25) if (i//120)%2 else (55,1.25))),
 'star':(9,lambda i:([0,120,240][(i//120)%3],1.25)),
 'wandering':(10,lambda i:(30*np.sin(i/170)+14*np.sin(i/61),1.25))}
k=sys.argv[1]; steps=int(sys.argv[2]); N,dx=256,2.0; m,w=C[k]; t=time.time()
h,Q,tau,s=run(N,dx,m,w,steps,seed=3,dt=1.6); gx,gy=np.gradient(h,dx); sl=np.degrees(np.arctan(np.hypot(gx,gy)))
np.save(k+'.npy',h.astype('f4')); print(k,f'{time.time()-t:.0f}s, max {h.max():.1f} m, mean {h.mean():.2f} (start {m}), slope p50 {np.median(sl):.1f} p99 {np.percentile(sl,99):.1f}, bare {np.mean(h<.05):.2f}')
Image.fromarray((shade(h,dx,az=250)*255).astype('u1')).resize((512,512)).save(k+'.png')
