import sys,re,struct,hashlib,zstandard
src,dst=sys.argv[1],sys.argv[2]
d=bytearray(open(src,'rb').read())
assert d[:6]==b'\x02\x01fmf.'
tail=struct.unpack('<Q',d[9:17])[0]+9
assert d[tail:tail+6]==b'\x02\x01fmf.'
tocpos=tail+9
assert d[tocpos:tocpos+4]==b'\x28\xb5\x2f\xfd'
dc=zstandard.ZstdDecompressor()
o=dc.decompressobj(); toc=bytearray(o.decompress(bytes(d[tocpos:]))); assert not o.unused_data
ents=[]
for m in re.finditer(rb'([\x01-\x7f])\x00\x00\x00([A-Za-z0-9_ .\-]{1,120})\x04\x00\x00\x00(\.[a-z]{3})',bytes(toc)):
    if m.group(1)[0]!=len(m.group(2)): continue
    e=m.end(); off,cs,us=struct.unpack('<QQQ',toc[e:e+24]); ents.append((m.group(2).decode(),m.group(3).decode(),e,off,cs,us))
print('entries',len(ents))
bad=0
for n,x,e,off,cs,us in ents:
    p=off+26
    if bytes(d[p:p+4])!=b'\x28\xb5\x2f\xfd': bad+=1; continue
    o=dc.decompressobj(); r=o.decompress(bytes(d[p:p+cs]))
    if len(r)!=us or o.unused_data: bad+=1
print('bad',bad); assert bad==0
f=[x for x in ents if x[0]=='fog_of_war' and x[1]=='.dat']; assert len(f)==1
n,x,e,off,cs,us=f[0]; p=off+26
raw=dc.decompressobj().decompress(bytes(d[p:p+cs]))
assert raw[:6]==b'\x03\x01tad.'
print('fog head',raw[:16].hex(),'flag',raw[8],'count',struct.unpack('<I',raw[9:13])[0],'len',len(raw))
assert raw[8]==1 and struct.unpack('<I',raw[9:13])[0]==1
new=raw[:8]+b'\x00'+b'\x00\x00\x00\x00'
fh=d[p+4]; tfh=d[tocpos+4]; print('frame desc',hex(fh),hex(tfh))
c=zstandard.ZstdCompressor(level=3,write_checksum=bool(fh&4),write_content_size=bool(fh&0xc0) or bool(fh&0x20))
nc=c.compress(new)
assert len(nc)<=cs
d[p:p+cs]=nc+b'\0'*(cs-len(nc))
struct.pack_into('<QQ',toc,e+8,len(nc),len(new))
c2=zstandard.ZstdCompressor(level=3,write_checksum=bool(tfh&4),write_content_size=bool(tfh&0xc0) or bool(tfh&0x20))
nt=c2.compress(bytes(toc))
out=bytes(d[:tocpos])+nt
open(dst,'wb').write(out)
print('written',len(out),hashlib.sha256(out).hexdigest())
