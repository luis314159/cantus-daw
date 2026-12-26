"""shoot(exe, args, theme, out): a real picture of the program in `theme` (see inject.py)."""
import sys,time,shutil,glob,threading; sys.path.insert(0,'.')
from inject import *
E1='C:/Users/luis1/AppData/Local/Temp/claude/s/882051495305/scratchpad/theme/exe/shoot_mixer51.exe'; E2='C:/Users/luis1/AppData/Local/Temp/claude/s/882051495305/scratchpad/theme/exe/shoot_polish.exe'
RVA={E1:0x66c3c58,E2:0x6a05ab8}
def pel(exe):
    """(file offset, size, rva) of each section."""
    d=open(exe,'rb').read(4096); o=struct.unpack('<I',d[60:64])[0]; n=struct.unpack('<H',d[o+6:o+8])[0]; s=o+24+struct.unpack('<H',d[o+20:o+22])[0]
    return [(struct.unpack('<I',d[s+40*i+20:s+40*i+24])[0],struct.unpack('<I',d[s+40*i+16:s+40*i+20])[0],struct.unpack('<I',d[s+40*i+12:s+40*i+16])[0]) for i in range(n)]
_exe={}
def finds(exe,b):
    if exe not in _exe: _exe[exe]=(open(exe,'rb').read(),pel(exe))
    d,secs=_exe[exe]; L=[]; i=d.find(b)
    while i>=0:
        for o,n,r in secs:
            if o<=i<o+n: L.append(r+i-o)
        i=d.find(b,i+1)
    return L
def rgbmap(c,m=1.0): return bytes([int(x*m+.5) for x in premul(c)])
def shoot(exe,args,T,form=None,system=None,patches=(),old=CALM,quiet=False):
    """form: radius, round, depth, density, text_scale. patches: (old bytes, new bytes[, check])"""
    import msvcrt
    pi,base=launch(exe,args,dict(os.environ),os.getcwd())
    for a,b,*mx in patches:
        L=finds(exe,a); assert L,('no',a.hex())
        if mx: L=[r for r in L if r<mx[0]]; assert L
        for r in L: wr(pi.hp,base+r,b)
    k.ResumeThread(pi.ht); addr=base+RVA[exe]-8; want=raw(old); n=len(want); t0=time.time(); d=b''
    while True:
        d=rd(pi.hp,addr,8+n+32)
        if d[8:8+n]==want: break
        c=W.DWORD(); k.GetExitCodeProcess(pi.hp,C.byref(c)); assert c.value==259 and time.time()-t0<60,(c.value,'never saw the tokens')
        time.sleep(.0004)
    t1=time.time(); nt.NtSuspendProcess(W.HANDLE(pi.hp))
    gen=d[:8]; tail=bytearray(d[8+n:8+n+25])
    if form: tail[0:20]=struct.pack('<5f',*form)
    tail[20]=1 if T.get('dark',True) else 0
    if system: tail[21:25]=bytes(system)
    wr(pi.hp,addr,struct.pack('<Q',struct.unpack('<Q',gen)[0]+100)+raw(T)+bytes(tail))
    cnt=0; op,np_=pal(old),pal(T)
    m={}
    for f in PAL:
        m.setdefault(premul(old[f]),premul(T[f]))
    for q in (.35,.5,.6): m.setdefault(rgbmap(old['brand'],q),rgbmap(T['brand'],q))
    m[premul(old['text_select'])]=premul(T['text_select'])
    import numpy as np
    m={k_:v_ for k_,v_ in m.items() if k_.count(0)<2}; ks=np.array([struct.unpack('<I',x)[0] for x in m],np.uint32); mv={struct.unpack('<I',x)[0]:v for x,v in m.items()}
    for a,s in regions(pi.hp):
        if s>200<<20: continue
        b=rd(pi.hp,a,s); i=b.find(op)
        while i>=0:
            wr(pi.hp,a+i,np_); cnt+=1
            e=i+len(op)+4; wr(pi.hp,a+i+len(op),bytes([int(form[0]) if form else b[i+len(op)],tail[20]])); i=b.find(op,i+4)
        if base<=a<base+0x8000000 or not old['ink'][0]<128: continue  # light: tokens and palette only
        v=np.frombuffer(b[:len(b)&~3],np.uint32)
        J=np.nonzero(np.isin(v,ks))[0]
        # egui's visuals only: a place where five of the theme's colours lie together
        J=[j for j in J if len(set(v[max(0,j-90):j+90][np.isin(v[max(0,j-90):j+90],ks)]))>=5]
        for j in J: wr(pi.hp,a+4*int(j),mv[int(v[j])]); cnt+=1
    if not quiet: print(f'injected at {t1-t0:.2f}s in {time.time()-t1:.2f}s, {cnt} places, tail {bytes(tail).hex()}',flush=True)
    nt.NtResumeProcess(W.HANDLE(pi.hp)); k.WaitForSingleObject(pi.hp,180000)
    c=W.DWORD(); k.GetExitCodeProcess(pi.hp,C.byref(c)); assert c.value==0,c.value
