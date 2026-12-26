"""How much of the light comes straight from the sun, by dust and height of the sun."""
from sky import *
D=np.load('dust1.npz');ex,om,ph=D['ex'],D['om'],D['ph']
A,E=np.meshgrid(np.arange(16)*np.pi/8,np.arcsin((np.arange(8)+.5)/8)); q=np.stack([np.cos(E)*np.cos(A),np.cos(E)*np.sin(A),np.sin(E)],-1).reshape(-1,3)
print('light on a slope facing the sun: direct sun / whole sky (shadows look crisp above ~2, gone below ~0.5)'); els=(3,5,8,12,20,40); print('aod  ',*['%5d°'%e for e in els])
for aod in (.05,.1,.2,.3,.5,.8,1.5):
    T=ms_table(ex,om,aod,2200.,ALB,10,16); o=[]
    for el in els:
        s=suns(el); L=sky(q,s,ex,om,ph,TH,aod,2200.,T,ALB,np.zeros(len(q)))@M.T; E_=2*np.pi*(L*q[:,2:]).mean(0)[1]; d=(trans(RE+30.,s[2],ex,aod,2200.)@M.T)[1]; o.append(d/E_)
    print('%.2f '%aod,*['%6.2f'%x for x in o])
