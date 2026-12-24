# diff.py a b [out]: how far apart two pictures are, in steps of 255
import sys; from PIL import Image; import numpy as np
a,b=[np.asarray(Image.open(f).convert('RGB')).astype(int) for f in sys.argv[1:3]]
if a.shape!=b.shape: sys.exit(f'sizes differ {a.shape} {b.shape}')
d=np.abs(a-b); m=d.max(2); print(f'{sys.argv[1].split("/")[-1]:>22} mean {d.mean():.3f}  same {100*(m==0).mean():.1f}%  >2 {100*(m>2).mean():.2f}%  >8 {100*(m>8).mean():.2f}%  >32 {100*(m>32).mean():.2f}%  max {m.max()}  shift {(b-a).mean((0,1)).round(2)}')
if len(sys.argv)>3: Image.fromarray(np.hstack([a,b,np.minimum(255,d*8)]).astype('uint8')).save(sys.argv[3])
