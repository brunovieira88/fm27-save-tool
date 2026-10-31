import sys,re,struct,bisect,pickle
d=open(sys.argv[1],'rb').read()
# person: u32 first,0,u32 last,0,u32 common,0,u32 len,utf8 name,u16 day,u16 year
pat=re.compile(rb'(....)\x00(....)\x00(....)\x00([\x03-\x50])\x00\x00\x00',re.S)
P=[]
for m in pat.finditer(d):
    n=m.group(4)[0]; s=m.end(); e=s+n
    b=d[s:e]
    if not b[:1].isalpha() and b[0]<0xc3: continue
    try: t=b.decode()
    except: continue
    if not all(c.isalpha() or c in " '-." for c in t): continue
    day,yr=struct.unpack('<HH',d[e:e+4])
    if not(1<=day<=366 and 1900<=yr<=2030): continue
    P.append((m.start(),e+4,t,day,yr,struct.unpack('<I',m.group(1))[0],struct.unpack('<I',m.group(2))[0]))
print('persons',len(P)); print(P[:3]); 
pickle.dump(P,open(sys.argv[2],'wb'))
starts=[p[0] for p in P]
# attribute blocks: 15 position bytes (1..20) then >=40 multiples of 5
blocks=[];i=0
arr=d
L=len(d)
import itertools
i=0
while i<L-60:
    v=d[i]
    if v and v%5==0 and v<=100:
        j=i
        while j<L and d[j] and d[j]%5==0 and d[j]<=100: j+=1
        if j-i>=30: blocks.append((i,j-i))
        i=j
    else: i+=1
print('blocks',len(blocks)); pickle.dump(blocks,open(sys.argv[2]+'.b','wb'))
from collections import Counter
print(Counter(b[1] for b in blocks).most_common(10))
dist=Counter()
for b in blocks[:100000]:
    k=bisect.bisect_right(starts,b[0])-1
    if k>=0: dist[(b[0]-P[k][1])//50*50]+=1
print(dist.most_common(12))
