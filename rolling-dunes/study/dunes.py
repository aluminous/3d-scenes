"""Throwaway: continuum dune model. h in metres, periodic grid. Wind stress by FFT (Jackson-Hunt), flux with saturation
length, wind shadow behind brinks, avalanches at the angle of repose."""
import numpy as np, sys, time
from numba import njit, prange
A,B=3.6,1.9            # stress response of flow over low hills
TT=0.55                # threshold stress / undisturbed stress
CREEP=0.7              # m, sideways creep per unit of flux
LS=2.0                 # saturation length m
STAT,DYN=np.tan(np.radians(34)),np.tan(np.radians(32))

@njit(parallel=True,fastmath=True)
def envelope(h,dx,sh,drop):          # wind blows along +axis0, sideways shift sh cells per step
    n,m=h.shape; s=h.copy()
    prev=h[n-1].copy()
    for turn in range(2):
        for i in range(n):
            for j in range(m):
                f=j-sh; k=int(np.floor(f)); w=f-k
                u=prev[k%m]*(1-w)+prev[(k+1)%m]*w-drop
                s[i,j]=h[i,j] if h[i,j]>u else u
            prev[:]=s[i]
    return s

@njit(fastmath=True)
def transport(h,qs,ds,sh,dt):
    n,m=h.shape; dh=np.zeros_like(h); q=qs[n-1].copy(); qn=q.copy(); a=ds/LS; Q=np.zeros_like(h)
    for turn in range(2):
        for i in range(n):
            for j in range(m):
                f=j-sh; k=int(np.floor(f)); w=f-k
                up=q[k%m]*(1-w)+q[(k+1)%m]*w
                v=(up+a*qs[i,j])/(1+a)
                most=up+h[i,j]*ds/dt          # no more than there is
                if v>most: v=most
                qn[j]=v
                if turn==1: dh[i,j]=(up-v)*dt/ds; Q[i,j]=v
            q[:]=qn
    return dh,Q

@njit(parallel=True,fastmath=True)
def avalanche(h,dx,its):
    n,m=h.shape
    for it in range(its):
        d=np.zeros_like(h)
        for i in prange(n):
            for j in range(m):
                t=0.0
                for di in (-1,0,1):
                    for dj in (-1,0,1):
                        if di==0 and dj==0: continue
                        L=dx*(1.41421356 if di and dj else 1.0)
                        e=h[(i+di)%n,(j+dj)%m]-h[i,j]
                        lim=DYN*L
                        if e>lim: t+=(e-lim)
                        elif e<-lim: t+=(e+lim)
                d[i,j]=0.07*t
        h=h+d
    return h

def step(h,dx,deg,strength,dt):
    # turn the grid by quarters so the wind runs mostly along +axis0
    k=int(np.round(deg/90))%4; rest=np.radians((deg+45)%90-45)
    g=np.ascontiguousarray(np.rot90(h,k)); sh=np.tan(rest); ds=dx/np.cos(rest)
    s=envelope(g,dx,sh,ds*np.tan(np.radians(14)))
    n,m=g.shape
    kx=2*np.pi*np.fft.fftfreq(n,dx)[:,None]; ky=2*np.pi*np.fft.rfftfreq(m,dx)[None]
    kw=kx*np.cos(rest)+ky*np.sin(rest); kk=np.sqrt(kx**2+ky**2)+1e-9
    f=np.fft.rfft2(s)*(A*np.abs(kw)+1j*B*kw)*np.abs(kw)/kk*np.exp(-(kk*dx*0.8)**2)
    tau=strength*(1+np.fft.irfft2(f,s=g.shape)); tau=np.clip(tau,0,4)
    lee=s-g; tau*=np.clip(1-lee/0.3,0,1)
    qs=np.maximum(tau-TT,0)*np.sqrt(np.maximum(tau,0))
    dh,Q=transport(g,qs,ds,sh,dt)
    # grains also creep sideways down the slope, in step with the flux
    c=dt*CREEP/dx**2; Qc=np.minimum(Q,0.2/c); gy=np.roll(g,-1,1)-g; gx=np.roll(g,-1,0)-g
    fy=c*0.5*(Qc+np.roll(Qc,-1,1))*gy; fx=c*0.3*0.5*(Qc+np.roll(Qc,-1,0))*gx
    dh=dh+fy-np.roll(fy,1,1)+fx-np.roll(fx,1,0)
    g=avalanche(g+dh,dx,8)
    g=np.maximum(g,0)
    return np.ascontiguousarray(np.rot90(g,-k)),np.rot90(Q,-k),np.rot90(tau,-k),np.rot90(s,-k)

def run(n,dx,mean,winds,steps,seed=1,dt=0.35,h=None):
    r=np.random.default_rng(seed)
    if h is None:
        kx=np.fft.fftfreq(n)[:,None]; ky=np.fft.rfftfreq(n)[None]
        f=np.fft.rfft2(r.standard_normal((n,n)))*np.exp(-(kx**2+ky**2)*(12/dx)**2)
        h=np.fft.irfft2(f,s=(n,n)); h=np.maximum(mean+h/h.std()*0.15*mean,0)
    for i in range(steps):
        deg,st=winds(i)
        h,Q,tau,s=step(h,dx,deg,st,dt)
    return h,Q,tau,s

def shade(h,dx,az=300,alt=22):
    gx,gy=np.gradient(h,dx); a,e=np.radians(az),np.radians(alt)
    L=np.array([np.cos(a)*np.cos(e),np.sin(a)*np.cos(e),np.sin(e)]); n=1/np.sqrt(1+gx**2+gy**2)
    return np.clip((-gx*L[0]-gy*L[1]+L[2])*n,0,1)
