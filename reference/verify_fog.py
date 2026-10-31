import sys,re,struct,zstandard
a=open(sys.argv[1],'rb').read();b=open(sys.argv[2],'rb').read()
dc=zstandard.ZstdDecompressor()
def toc(d):
    t=struct.unpack('<Q',d[9:17])[0]+18
    o=dc.decompressobj();r=o.decompress(d[t:]);assert not o.unused_data
    e=[]
    for m in re.finditer(rb'([\x01-\x7f])\x00\x00\x00([A-Za-z0-9_ .\-]{1,120})\x04\x00\x00\x00(\.[a-z]{3})',r):
        if m.group(1)[0]==len(m.group(2)): e.append((m.group(2),m.group(3))+struct.unpack('<QQQ',r[m.end():m.end()+24]))
    return r,t,e
ra,ta,ea=toc(a);rb_,tb,eb=toc(b)
assert a[:ta]!=b[:tb] and len(ea)==len(eb)==1214 or print('n',len(ea),len(eb))
diff=[]
for x,y in zip(ea,eb):
    pa=x[2]+26;pb=y[2]+26
    assert x[0]==y[0] and x[2]==y[2]
    u=dc.decompressobj().decompress(a[pa:pa+x[3]]);v=dc.decompressobj().decompress(b[pb:pb+y[3]])
    assert len(v)==y[4]
    if u!=v: diff.append((x[0],len(u),len(v),v.hex()))
print('diff subfiles',diff)
print('toc len same',len(ra)==len(rb_),'toc byte diffs',sum(p!=q for p,q in zip(ra,rb_)))
