import sys,pickle,bisect,struct
d=open(sys.argv[1],'rb').read(); B=sorted(pickle.load(open(sys.argv[2],'rb'))); P=pickle.load(open(sys.argv[3],'rb')); P.sort()
def show(b):
    ca,pa=struct.unpack('<HH',d[b-24:b-20]); return (ca,pa,list(d[b:b+15]))
for key,yr in [('Otamendi',1988),('Trubin',2001),('Ronaldo dos Santos',1985),('Haaland',2000),('Mbapp',1998),('Pavlidis',1998)]:
    p=[x for x in P if key in x[2] and x[4]==yr][0]
    k=bisect.bisect_left(B,p[0])
    print(p[2],hex(p[0]))
    for b in B[k-3:k+2]: print('  ',b-p[0],show(b))
# top CA overall
top=sorted(B,key=lambda b:-(struct.unpack('<H',d[b-24:b-22])[0] if struct.unpack('<H',d[b-24:b-22])[0]<=200 else 0))[:12]
for b in top: print(hex(b),show(b))
import collections
c=collections.Counter(min(struct.unpack('<H',d[b-24:b-22])[0],999)//20*20 for b in B); print(sorted(c.items()))
