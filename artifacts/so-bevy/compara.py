import sys,os
from PIL import Image, ImageChops
import numpy as np
from concurrent.futures import ThreadPoolExecutor
a,b=sys.argv[1:3]
def one(f):
    x,y=(np.asarray(Image.open(os.path.join(d,f)).convert("RGB")).astype(int) for d in(a,b))
    if x.shape!=y.shape: return f,None,None,None
    d=abs(x-y); return f,d.mean(),d.max(),(d.max(axis=2)>0).mean()*100
fa,fb=set(os.listdir(a)),set(os.listdir(b))
print("só num lado:",fa^fb or "nenhuma")
with ThreadPoolExecutor(8) as p:
    r=list(p.map(one,sorted(fa&fb)))
for f,m,x,q in r: print(f"{f:42} média {m:.4f} máx {x:3} pixels {q:6.2f}%")
print("iguais:",sum(x==0 for _,_,x,_ in r),"de",len(r))
