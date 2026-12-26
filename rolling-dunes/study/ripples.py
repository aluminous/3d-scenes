"""Throwaway: ripples from hopping and creep (Nishimori & Ouchi 1993). 1 cell = 6 mm after scaling to a 12 cm wavelength."""
import os; os.environ['NUMBA_NUM_THREADS']='1'
import numpy as np,time; from numba import njit; from PIL import Image
@njit(fastmath=True)
def go(h,steps,q,L0,b,D):
    n,m=h.shape
    for t in range(steps):
        a=np.empty_like(h)
        for i in range(n):
            u=h[i-1];d=h[(i+1)%n]
            for j in range(m):
                k=j-1;l=(j+1)%m
                a[i,j]=h[i,j]+D*((u[j]+d[j]+h[i,k]+h[i,l])/6+(u[k]+u[l]+d[k]+d[l])/12-h[i,j])
        g=a.copy()
        for i in range(n):
            for j in range(m):
                L=min(max(L0+b*a[i,j],1.),40.); y=(i+L)%n; r=int(y); w=y-r
                g[i,j]-=q; g[r,j]+=q*(1-w); g[(r+1)%n,j]+=q*w
        h=g-g.mean()
    return h
t=time.time(); r=np.random.default_rng(2); h=go(r.random((512,512))*.1,2500,.1,7.3,2.0,.4)
f=np.abs(np.fft.rfft(h,axis=0)).mean(1); print('ripples %.0fs, wavelength %.1f cells, height/wavelength %.3f'%(time.time()-t,512/(1+f[1:].argmax()),(np.percentile(h,97)-np.percentile(h,3))/(512/(1+f[1:].argmax()))))
np.save('ripples.npy',h.astype('f4')); g=np.gradient(h,axis=0); Image.fromarray((np.clip(.5+g*.6,0,1)*255).astype('u1')).save('ripples.png')
