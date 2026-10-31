import sys,pickle,struct
import numpy as np
d=open(sys.argv[1],'rb').read(); B=sorted(pickle.load(open(sys.argv[2],'rb'))); P=pickle.load(open(sys.argv[3],'rb')); P.sort()
rows=[]
for b in B:
    ca=struct.unpack('<H',d[b-24:b-22])[0]
    if not 100<=ca<=200: continue
    rows.append((ca,list(d[b:b+15]),list(d[b+15:b+69])))
A=np.array([r[2] for r in rows],float)/5; Pos=np.array([r[1] for r in rows])
print(len(rows))
g={'GK':Pos[:,0]>=15,'DC':Pos[:,3]>=15,'DM':Pos[:,5]>=15,'AMC':Pos[:,10]>=15,'W':(Pos[:,9]>=15)|(Pos[:,11]>=15),'ST':Pos[:,12]>=15}
print('idx  '+' '.join(f'{k:>5}' for k in g)+'   Mbap Haal Trub Otam Rona Pavl')
stars=[0x8004277,None]
def blk(key,yr):
    import bisect
    PP=pickle.load(open(sys.argv[4],'rb'))
    p=[x for x in PP if key in x[2] and x[4]==yr][0]
    k=bisect.bisect_left(B,p[0])-1
    return [v/5 for v in d[B[k]+15:B[k]+69]]
S=[blk(*x) for x in [('Mbapp',1998),('Haaland',2000),('Trubin',2001),('Otamendi',1988),('Ronaldo dos Santos',1985),('Pavlidis',1998)]]
for i in range(54):
    print(f'{i:3d}  '+' '.join(f'{A[m,i].mean():5.1f}' for m in g.values())+'   '+' '.join(f'{s[i]:4.0f}' for s in S))
