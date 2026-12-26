"""Test pictures, marched ray by ray on the processor. Needs star.npy, wandering.npy, ripples.npy and dust2.npz."""
import sys,time; from sky import *; from dunes import avalanche,envelope; from scipy.ndimage import zoom,gaussian_filter
from PIL import Image; import os
def land():
    if os.path.exists('land.npy'): return np.load('land.npy')
    st=np.load('star.npy').astype('f8'); w=np.load('wandering.npy').astype('f8')
    up=lambda a,k:zoom(np.pad(a,8,mode='wrap'),k,order=3)[8*k:-8*k,8*k:-8*k]
    big=2.4*up(st,4); gx,gy=np.gradient(big); sl=np.hypot(gx,gy); m=gaussian_filter(np.clip(1-sl/.38,0,1),6,mode='wrap')
    h=big+np.tile(up(w,2),(2,2))*m*.75; h=avalanche(h,1.0,160); h=gaussian_filter(h,.7,mode='wrap'); np.save('land.npy',h); return h
@njit(fastmath=True)
def bs(a,x,y):      # quadratic B-spline: smooth slopes
    n,m=a.shape; i=int(np.floor(x+.5)); j=int(np.floor(y+.5)); u=x-i; v=y-j; r=0.0
    wx=(.5*(.5-u)**2,.75-u*u,.5*(.5+u)**2); wy=(.5*(.5-v)**2,.75-v*v,.5*(.5+v)**2)
    for p in range(3):
        for q in range(3): r+=wx[p]*wy[q]*a[(i+p-1)%n,(j+q-1)%m]
    return r
@njit
def hs(i,j,k):
    n=(i*374761393+j*668265263+k*2147483647)&0xffffffff; n=((n^(n>>13))*1274126177)&0xffffffff; return ((n^(n>>16))&0xffff)/65535.
@njit
def noise(x,y,k):
    i=int(np.floor(x));j=int(np.floor(y));u=x-i;v=y-j;u=u*u*(3-2*u);v=v*v*(3-2*v)
    return (hs(i,j,k)*(1-u)+hs(i+1,j,k)*u)*(1-v)+(hs(i,j+1,k)*(1-u)+hs(i+1,j+1,k)*u)*v
RC=.0107   # m per ripple cell -> 11.7 cm wavelength
@njit(fastmath=True)
def rip(R,x,y,fp):
    a=min(1,max(0,1.4-fp/.035))
    if a<=0: return 0.0
    wx=x+.05*noise(x*2,y*2,5)+.5*noise(x*.13,y*.13,6)+.12*y; wy=y+.3*noise(x*.4,y*.4,7)
    return a*.0047*(.55+.75*noise(x*.7,y*.7,9))*bs(R,wx/RC,wy/RC)
@njit(fastmath=True)
def H(h,R,x,y,fp): return bs(h,x,y)+(rip(R,x,y,fp) if fp<.05 else 0.0)
@njit(fastmath=True)
def grains(x,y,d):  # height and kind of the topmost grain, d = grain size
    best=-1.;kind=0.;cx=0.;cy=0.;i0=int(np.floor(x/d));j0=int(np.floor(y/d))
    for layer in range(2):
        for i in range(i0-1,i0+2):
            for j in range(j0-1,j0+2):
                px=(i+.5+.8*(hs(i,j,11+layer)-.5))*d;py=(j+.5+.8*(hs(i,j,21+layer)-.5))*d;r=d*(.5+.28*hs(i,j,31+layer))
                q=((x-px)**2+(y-py)**2)/r**2
                if q<1:
                    z=(np.sqrt(1-q)*r)+d*.55*(hs(i,j,41+layer)-layer*.4)
                    if z>best: best=z;kind=hs(i,j,51+layer);cx=px;cy=py
    return best,kind,cx,cy
@njit(parallel=True,fastmath=True)
def draw(W,Hh,cam,fw,rt,upv,tf,h,R,env,sun,sunc,skyc,alb,plume,far,mode):
    out=np.zeros((Hh,W,3));D=np.full((Hh,W),-1.);P=np.zeros((Hh,W)); hm=h.max()
    for py in prange(Hh):
        for px in range(W):
            a=(2*(px+.5)/W-1)*tf;b=(1-2*(py+.5)/Hh)*tf*Hh/W
            d=fw+rt*a+upv*b;d=d/np.sqrt((d**2).sum()); pix=2*tf/W
            t=.02 if mode else .3;hit=False;pd=0.0;tl=t
            for s in range(700):
                x=cam[0]+d[0]*t;y=cam[1]+d[1]*t;z=cam[2]+d[2]*t
                if z>hm+8 and d[2]>0 or t>far: break
                g=z-H(h,R,x,y,pix*t)
                if g<.0004*t: hit=True;break
                st=max(g*.42,.0006*t)
                if plume>0:
                    st=min(st,2.+t*.01); e=bs(env,x,y);le=e-(z-g) # height of the air pocket in the lee here
                    if g<9:
                        str_=noise(x*.16,y*.9,3)*noise(x*.05,y*.3,4)*2.4
                        dn=.9*np.exp(-g/.10)*str_*.6 if le<.3 else 0.0
                        if le>.02: dn+=np.exp(-((z-e-.3)/(.35+.22*le))**2)*np.exp(-le/2.2)*(.3+1.5*str_)
                        pd+=dn*st*(1-pd*.0)
                tl=t;t+=st
            if not hit: P[py,px]=pd; continue
            for k in range(8):
                tm=(tl+t)/2
                if cam[2]+d[2]*tm-H(h,R,cam[0]+d[0]*tm,cam[1]+d[1]*tm,pix*tm)<0: t=tm
                else: tl=tm
            D[py,px]=t;P[py,px]=pd;x=cam[0]+d[0]*t;y=cam[1]+d[1]*t;fp=pix*t;z=H(h,R,x,y,fp)
            e=max(fp*.7,.0015 if fp<.02 else .3); 
            nx=-(H(h,R,x+e,y,fp)-H(h,R,x-e,y,fp))/(2*e);ny=-(H(h,R,x,y+e,fp)-H(h,R,x,y-e,fp))/(2*e);nl=1/np.sqrt(nx*nx+ny*ny+1);nx*=nl;ny*=nl;nz=nl
            # shade: march to the sun, twice softened
            sh=1.0;s=max(e*2,.004)
            while s<260:
                q=z+sun[2]*s-H(h,R,x+sun[0]*s,y+sun[1]*s,max(fp,s*.02))
                sh=min(sh,.5+q/(s*.018));
                if sh<=0: sh=0.;break
                if z+sun[2]*s>hm: break
                s+=max(abs(q)*.5,s*.07)
            sh=max(0.,sh);sh=sh*sh*(3-2*sh)
            occ=0.0
            for k in range(6):
                ca=np.cos(k*1.0472+.3);sa=np.sin(k*1.0472+.3);m=0.0
                for dd in (3.,9.,27.,70.): m=max(m,(bs(h,x+ca*dd,y+sa*dd)-z)/dd)
                occ+=m*m/(1+m*m)
            occ=occ/6
            c=alb.copy(); gl=np.zeros(3); G=.00028
            if fp<G*3:   # single grains
                w=min(1,max(0,1.5-fp/(G*2)));g0,kd,cx,cy=grains(x,y,G);ee=G*.12
                if g0>-1:
                    r1=(x-cx)/(G*.62);r2=(y-cy)/(G*.62);rr=min(.9,r1*r1+r2*r2)
                    nx+=w*r1*.6;ny+=w*r2*.6;l=1/np.sqrt(nx*nx+ny*ny+nz*nz);nx*=l;ny*=l;nz*=l;c2=alb.copy()
                    if kd<.30: c2=np.array([.56,.38,.21])
                    elif kd<.38: c2=np.array([.66,.52,.36])
                    elif kd>.95: c2=np.array([.12,.07,.045])
                    elif kd>.70: c2=np.array([.42,.21,.09])
                    c=c*(1-w)+c2*w; c*=1-w*.3*rr
                    hx=sun[0]-d[0];hy=sun[1]-d[1];hz=sun[2]-d[2];hl=np.sqrt(hx*hx+hy*hy+hz*hz)
                    fx=hs(int(cx/G*7),int(cy/G*7),61)-.5;fy=hs(int(cx/G*7),int(cy/G*7),62)-.5
                    q=((nx+fx)*hx+(ny+fy)*hy+nz*hz)/hl/np.sqrt((nx+fx)**2+(ny+fy)**2+nz*nz)
                    if kd<.38: gl+=sunc*sh*w*.5*max(0.,q)**90
            else:        # what the grains do to a pixel when they are smaller than it
                v=min(1.,G*2.5/fp);c=c*(1+v*.9*(hs(int(np.floor(x/fp)),int(np.floor(y/fp)),71)-.5))
                n=(fp/G)**2; pr=n*2e-5
                if hs(int(np.floor(x/fp)),int(np.floor(y/fp)),72)<min(pr,.004): gl+=sunc*sh*.35/max(1.,n**.5*.12)
            c=c*(.93+.14*noise(x*.05,y*.05,12))
            mu=nx*sun[0]+ny*sun[1]+nz*sun[2];mv=-(nx*d[0]+ny*d[1]+nz*d[2]);mv=max(mv,.02);cl=max(0.,mu);co=-(d[0]*sun[0]+d[1]*sun[1]+d[2]*sun[2])
            sg=co-mu*mv;on=.74+.38*cl*0+.30*sg/(max(mu,mv) if sg>0 else 1.)     # rough diffuse (Oren-Nayar)
            fwd=.35*max(0.,-co)**6*(1-mv)**3                                       # grains let light through at grazing angles
            vis=(1-occ)*(.5+.5*nz)
            out[py,px]=c*(sunc*sh*(cl*on+fwd*min(1.,cl*6))+skyc*vis+(sunc*sun[2]*.45+skyc*.4)*c*occ*1.6)+gl
    return out,D,P
def shot(name,el,saz,aod,wbT,cam,az,pitch,fov,W=560,plume=0.,ev=1.,dustf='dust2.npz',mode=0):
    t0=time.time();h=land();R=np.load('ripples.npy').astype('f8');R/=np.percentile(R,97); D=np.load(dustf);ex,om,ph=D['ex'],D['om'],D['ph'];dH=2200.
    env=envelope(h,1.0,0.,np.tan(np.radians(13))); r=np.radians
    gb=bs(h,cam[0],cam[1]); cam=np.array([cam[0],cam[1],gb+cam[2]])
    fw=np.array([np.cos(r(pitch))*np.cos(r(az)),np.cos(r(pitch))*np.sin(r(az)),np.sin(r(pitch))]);rt=np.array([np.sin(r(az)),-np.cos(r(az)),0.]);up=np.cross(rt,fw)
    e,a=r(el),r(saz);sun=np.array([np.cos(e)*np.cos(a),np.cos(e)*np.sin(a),np.sin(e)]); T=ms_table(ex,om,aod,dH,ALB,12,18)
    b0=(XYZ2RGB@(cie(WL)*planck(WL))).sum(1);b1=(XYZ2RGB@(cie(WL)*planck(WL,wbT))).sum(1);wb=(b0/b0[1])/(b1/b1[1])
    sunc=(trans(RE+30.,sun[2],ex,aod,dH)@M.T)/np.pi
    A,E=np.meshgrid(np.arange(12)*np.pi/6,np.arcsin((np.arange(6)+.5)/6)); q=np.stack([np.cos(E)*np.cos(A),np.cos(E)*np.sin(A),np.sin(E)],-1).reshape(-1,3)
    sk=sky(q,sun,ex,om,ph,TH,aod,dH,T,ALB,np.zeros(len(q)))@M.T; skyc=2*(sk*q[:,2:]).mean(0); alb=ALB@M.T
    im,Dp,P=draw(W,W,cam,fw,rt,up,np.tan(r(fov/2)),h,R,env,sun,np.maximum(sunc,0),skyc,alb,plume,9000.,mode)
    n=70;yy,xx=np.mgrid[0:n,0:n];aa=(2*xx/(n-1)-1)*np.tan(r(fov/2));bb=(1-2*yy/(n-1))*np.tan(r(fov/2));v=fw+rt*aa[...,None]+up*bb[...,None];v/=np.linalg.norm(v,axis=-1,keepdims=True);v=v.reshape(-1,3)
    S=(sky(np.stack([v[:,0],v[:,1],np.maximum(v[:,2],.002)],-1),sun,ex,om,ph,TH,aod,dH,T,ALB,np.zeros(len(v)))@M.T).reshape(n,n,3)
    S=np.stack([zoom(S[...,c],W/n,order=1) for c in range(3)],-1)
    ext=(ex*aod/dH).mean()*1.0; dd=np.where(Dp>0,Dp,0)[...,None]; tr=np.exp(-dd*(ex@np.abs(M.T)/np.abs(M.T).sum(0))*aod/dH)
    hz=S; im=np.where(Dp[...,None]>0,im*tr+hz*(1-tr),S)
    # sand in the air: same light as the dust, strongly forward
    py,px=np.mgrid[0:W,0:W]; a2=(2*(px+.5)/W-1)*np.tan(r(fov/2));b2=(1-2*(py+.5)/W)*np.tan(r(fov/2));vv=fw+rt*a2[...,None]+up*b2[...,None];vv/=np.linalg.norm(vv,axis=-1,keepdims=True);co=vv@sun
    if plume>0:
        k=1-np.exp(-P*plume)[...,None]; ph1=.35+1.6*np.clip(co,0,1)[...,None]**5; im=im*(1-k)+k*(alb*1.7)*(sunc*3.14*.42*ph1+skyc)
    disc=np.clip((co-np.cos(r(.30)))/(np.cos(r(.24))-np.cos(r(.30))),0,1)[...,None]*(Dp[...,None]<0); im=im+disc*sunc*3000
    im*=wb*np.array([1.03,.955,1.05]); im=im*.8+.2*(im@[.2126,.7152,.0722])[...,None]; Y=im@[.2126,.7152,.0722];key=np.exp(np.log(np.maximum(Y,1e-9)).mean()); o=film(im*ev*.30/key)
    Image.fromarray((o*255).astype('u1')).save(name+'.png'); print(name,'%.0fs'%(time.time()-t0),'grains/pixel at centre',round(float((Dp[W//2,W//2]*2*np.tan(r(fov/2))/W/.00028)**2),1)); return o
if __name__=='__main__':
    shot('wide',9,260,.18,8000,(642,821,4.),200,-6,44,W=760,ev=.8)
    shot('blown',8,176,.22,8000,(642,821,4.),200,-6,44,W=760,ev=.75,plume=.10)
    shot('ripples',9,232,.15,8000,(638,815,.7),200,-22,50,W=760,ev=.75,mode=1)
    shot('grains',14,232,.15,7500,(638,815,.045),200,-24,34,W=760,ev=.75,mode=1)
