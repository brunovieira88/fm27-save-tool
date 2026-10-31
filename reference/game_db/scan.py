import sys,struct,pickle
import numpy as np
from collections import Counter
d=np.frombuffer(open(sys.argv[1],'rb').read(),dtype=np.uint8)
a=((d>=1)&(d<=20)).astype(np.int32); b=((d>=1)&(d<=100)).astype(np.int32)
ca=np.concatenate(([0],np.cumsum(a))); cb=np.concatenate(([0],np.cumsum(b)))
n=len(d)-90
p15=ca[15:n+15]-ca[:n]
a54=cb[15+54:n+69]-cb[15:n+15]
c=np.nonzero((p15==15)&(a54==54))[0]
print('cand',len(c))
# keep with a position rating of 20 and attributes not all small; dedupe
good=[]
raw=d
for i in c:
    pos=raw[i:i+15]
    if pos.max()<15: continue
    at=raw[i+15:i+69]
    if (at>20).sum()<30: continue
    good.append(int(i))
print('good',len(good))
ded=[];last=-999
for g in good:
    if g-last>=69: ded.append(g);last=g
print('dedup',len(ded))
res=[]
for i in ded:
    cur,pot=struct.unpack('<HH',raw[i-27:i-23].tobytes()) if False else (0,0)
    res.append(i)
pickle.dump(res,open(sys.argv[2],'wb'))
h=Counter(i//(8<<20)*8 for i in ded);print(sorted(h.items()))
# CA/PA relative position: ctx bytes -34..0; use the pattern seen: u16 ca at -21
ca_vals=[struct.unpack('<H',raw[i-21:i-19].tobytes())[0] for i in ded]
pa_vals=[struct.unpack('<H',raw[i-19:i-17].tobytes())[0] for i in ded]
print('ca max',sorted(ca_vals)[-10:],'pa max',sorted(pa_vals)[-10:])
print(Counter(min(x//20*20,240) for x in ca_vals))
