"""Throwaway: what colour is a dusty sky? Mie over the size distribution measured at Solar Village (Dubovik 2002, table 1)."""
import numpy as np
from numba import njit, prange
WL=np.array([.42,.45,.48,.51,.54,.57,.60,.63,.66,.69])
def cie(w):
    w=w*1000; g=lambda x,m,a,b:np.exp(-0.5*((x-m)/np.where(x<m,a,b))**2)
    return np.stack([1.056*g(w,599.8,37.9,31.0)+.362*g(w,442.0,16.0,26.7)-.065*g(w,501.1,20.4,26.2),
      .821*g(w,568.8,46.9,40.5)+.286*g(w,530.9,16.3,31.1),1.217*g(w,437.0,11.8,36.0)+.681*g(w,459.0,26.0,13.8)])
XYZ2RGB=np.array([[3.2406,-1.5372,-.4986],[-.9689,1.8758,.0415],[.0557,-.2040,1.0570]])
planck=lambda w,T=5778:1/(w**5*(np.exp(14388/(w*T))-1))
M=XYZ2RGB@(cie(WL)*planck(WL)); M/= M.sum(1,keepdims=True)   # sunlight above the air = white
@njit
def mie(x,m,mu):
    nm=int(x+4*x**(1/3)+2); nmx=int(max(nm,abs(m*x))+16); y=m*x
    D=np.zeros(nmx+1,np.complex128)
    for n in range(nmx-1,0,-1): D[n]=(n+1)/y-1/(D[n+1]+(n+1)/y)
    p0,p1=np.cos(x),np.sin(x); c0,c1=-np.sin(x),np.cos(x); qs=qe=0.0
    S1=np.zeros(len(mu),np.complex128);S2=S1.copy();pi0=np.zeros(len(mu));pi1=np.ones(len(mu))
    for n in range(1,nm+1):
        p=(2*n-1)*p1/x-p0; c=(2*n-1)*c1/x-c0; xi=complex(p,-c); xi1=complex(p1,-c1)
        a=((D[n]/m+n/x)*p-p1)/((D[n]/m+n/x)*xi-xi1); b=((D[n]*m+n/x)*p-p1)/((D[n]*m+n/x)*xi-xi1)
        qs+=(2*n+1)*(abs(a)**2+abs(b)**2); qe+=(2*n+1)*(a+b).real; f=(2*n+1)/(n*(n+1))
        ta=n*mu*pi1-(n+1)*pi0; S1+=f*(a*pi1+b*ta); S2+=f*(a*ta+b*pi1)
        pi2=((2*n+1)*mu*pi1-(n+1)*pi0)/n; pi0=pi1; pi1=pi2; p0,p1,c0,c1=p1,p,c1,c
    return 2/x**2*qs,2/x**2*qe,0.5*(np.abs(S1)**2+np.abs(S2)**2)
TH=np.radians(np.concatenate([np.linspace(0,10,101),np.linspace(10.5,180,340)])); MU=np.cos(TH)
def dust(iron=2,n=1.56,cf=.034,cc=.67,rc=2.32):
    # iron oxide takes green as well as blue; iron=1 is close to what was measured
    r=np.exp(np.linspace(np.log(.05),np.log(15),160)); dl=np.log(r[1]/r[0])
    v=cf/.40*np.exp(-np.log(r/.12)**2/(2*.40**2))+cc/.60*np.exp(-np.log(r/rc)**2/(2*.60**2))
    N=v/r**3*dl; kk=.0012+iron*.0018/(1+np.exp((WL-.568)/.016)); ext=[];sca=[];ph=[]
    for w,k in zip(WL,kk):
        e=s=0;P=np.zeros(len(MU))
        for ri,ni in zip(r,N):
            x=2*np.pi*ri/w; qs,qe,p=mie(x,complex(n,k),MU); e+=ni*ri**2*qe; s+=ni*ri**2*qs; P+=ni*p*w**2
        ext.append(e);sca.append(s); P/=-2*np.pi*np.trapezoid(P,MU); ph.append(P)
    ext,sca,ph=map(np.array,(ext,sca,ph)); g=-2*np.pi*np.trapezoid(ph*MU,MU,axis=1)
    e55=np.interp(.55,WL,ext); return ext/e55,sca/ext,ph,g
RE=6360e3;TOP=RE+80e3
RAY=1.24062e-6*WL**-4.0
OZ=2.0e-6*np.exp(-0.5*((WL-.60)/.05)**2)
@njit
def coef(z,dH):
    return np.exp(-z/8000),np.exp(-z/dH)/dH,max(0.0,1-abs(z-25000)/15000)
@njit
def trans(r,mu,ex,aod,dH,n=40):
    d=r*r*(mu*mu-1)
    if mu<0 and d+RE*RE>0: return np.zeros(len(ex))
    L=-r*mu+np.sqrt(d+TOP*TOP); t=np.zeros(len(ex))
    for i in range(n):
        a=(i/n)**2*L;b=((i+1)/n)**2*L;s=(a+b)/2; z=np.sqrt(r*r+s*s+2*r*s*mu)-RE
        R,Du,O=coef(z,dH); t+=(RAY*R+ex*aod*Du+OZ*O)*(b-a)
    return np.exp(-t)
@njit(parallel=True)
def ms_table(ex,om,aod,dH,alb,nz=24,nm=24):
    T=np.zeros((nz,nm,len(ex)))
    for iz in prange(nz):
        for im in range(nm):
            z=60000*(iz/(nz-1))**2+5; mu=-0.3+1.3*im/(nm-1); L2=np.zeros(len(ex));F=np.zeros(len(ex)); cnt=0
            for a in range(6):
                for e in range(8):
                    cz=-1+(e+.5)/4; sz=np.sqrt(1-cz*cz); ph=2*np.pi*(a+.5)/6; r=RE+z
                    d=r*r*(cz*cz-1); hit=cz<0 and d+RE*RE>0
                    L=(-r*cz-np.sqrt(d+RE*RE)) if hit else (-r*cz+np.sqrt(d+TOP*TOP)); tr=np.ones(len(ex))
                    for i in range(20):
                        s0=(i/20)**2*L;s1=((i+1)/20)**2*L;s=(s0+s1)/2;ds=s1-s0
                        rr=np.sqrt(r*r+s*s+2*r*s*cz); R,Du,O=coef(rr-RE,dH); sc=RAY*R+ex*om*aod*Du; et=RAY*R+ex*aod*Du+OZ*O
                        mus=(r*mu+s*(cz*mu+sz*np.cos(ph)*np.sqrt(max(0,1-mu*mu))))/rr
                        st=np.exp(-et*ds); w=tr*(1-st)/et; F+=w*sc; L2+=w*sc*trans(rr,mus,ex,aod,dH,16)/(4*np.pi); tr=tr*st
                    if hit:
                        mus=(r*mu+L*(cz*mu+sz*np.cos(ph)*np.sqrt(max(0,1-mu*mu))))/RE
                        if mus>0: L2+=tr*alb*mus/np.pi*trans(RE+1,mus,ex,aod,dH,16)
                    cnt+=1
            T[iz,im]=L2/cnt/(1-F/cnt)
    return T
@njit(parallel=True)
def sky(dirs,sun,ex,om,ph,TH,aod,dH,T,alb,dist):
    N=len(dirs);out=np.zeros((N,len(ex))); nz,nm=T.shape[:2]
    for k in prange(N):
        v=dirs[k]; r=RE+30.0; cz=v[2]; d=r*r*(cz*cz-1); hit=cz<0 and d+RE*RE>0
        L=(-r*cz-np.sqrt(d+RE*RE)) if hit else (-r*cz+np.sqrt(d+TOP*TOP))
        if dist[k]>0: L=dist[k]; hit=False
        c=min(1,max(-1,v[0]*sun[0]+v[1]*sun[1]+v[2]*sun[2])); th=np.arccos(c)
        pd=np.array([np.interp(th,TH,ph[w]) for w in range(len(ex))]); pr=3/(16*np.pi)*(1+c*c); tr=np.ones(len(ex))
        for i in range(48):
            s0=(i/48)**2*L;s1=((i+1)/48)**2*L;s=(s0+s1)/2;ds=s1-s0
            px,py,pz=v[0]*s,v[1]*s,r+v[2]*s; rr=np.sqrt(px*px+py*py+pz*pz); z=max(0.0,rr-RE); R,Du,O=coef(z,dH)
            sr=RAY*R; sd=ex*om*aod*Du; et=RAY*R+ex*aod*Du+OZ*O; mu=(px*sun[0]+py*sun[1]+pz*sun[2])/rr
            fz=min(nz-1.001,(z/60000)**.5*(nz-1)); fm=min(nm-1.001,max(0.0,(mu+.3)/1.3*(nm-1))); a=int(fz);b=int(fm);fz-=a;fm-=b
            m=(T[a,b]*(1-fm)+T[a,b+1]*fm)*(1-fz)+(T[a+1,b]*(1-fm)+T[a+1,b+1]*fm)*fz
            S=(sr*pr+sd*pd)*trans(rr,mu,ex,aod,dH,20)+(sr+sd)*m
            st=np.exp(-et*ds); out[k]+=tr*S*(1-st)/et; tr=tr*st
        if hit:
            mu=sun[2]; out[k]+=tr*alb*(max(mu,0)/np.pi*trans(RE+1,mu,ex,aod,dH,20)+T[0,min(nm-1,int(max(0.0,(mu+.3)/1.3*(nm-1))))])
    return out
ALB=np.interp(WL,[.42,.48,.53,.57,.62,.69],[.10,.14,.19,.29,.38,.44])
def film(x):
    x=np.maximum(x,0); y=x*(2.51*x+.03)/(x*(2.43*x+.59)+.14); y=np.clip(y,0,1); return np.where(y<.0031308,12.92*y,1.055*y**(1/2.4)-.055)
def suns(el): e=np.radians(el); return np.array([np.cos(e),0,np.sin(e)])
if __name__=='__main__':
    for iron in (1,2):
        ex,om,ph,g=dust(iron); np.savez(f'dust{iron}.npz',ex=ex,om=om,ph=ph,g=g); print('iron',iron,'albedo',om.round(3),'g',g.round(2))
