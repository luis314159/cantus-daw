"""Token names, keys and shipped values, read from the Rust sources."""
import re
R='C:/projects/daw-r51/window/crates/cantus-ui/src/'
src=open(R+'kit/tokens.rs',encoding='utf8').read()
a=src.index('kit_tokens! {\n    Surfaces'); blk=src[a:src.index('impl Tok {',a)]
TOK=[(m[1],m[2]) for m in re.finditer(r'^\s+[A-Z]\w+ (\w+) "([\w.]+)",',blk,re.M)]
FIELDS=[f for f,_ in TOK]; KEY=dict(TOK)
def _h(v,a=255): return ((v>>16)&255,(v>>8)&255,v&255,a)
def parse(fn,name):
    s=open(R+fn,encoding='utf8').read()
    b=s[s.index('fn '+name+'('):]; b=b[:b.index('\n}\n')]
    C={m[1]:_h(int(m[2],16)) for m in re.finditer(r'const (\w+): Color32 = hex\(0x(\w+)\)',s)}
    A={m[1]:int(m[2]) for m in re.finditer(r'const (\w+): u8 = (\d+)',s)}; A['NIGHT_VEIL']=32
    o={}
    for m in re.finditer(r'^\s+(\w+): (.+?),(?:\s*//.*)?$',b,re.M):
        k,v=m[1],m[2]
        if k not in KEY: continue
        if x:=re.match(r'hex\(0x(\w+)\)',v): o[k]=_h(int(x[1],16))
        elif x:=re.match(r'alpha\(0x(\w+), (\w+)\)',v): o[k]=_h(int(x[1],16),A.get(x[2]) if not x[2].isdigit() else int(x[2]))
        elif x:=re.match(r'Color32::from_rgba_unmultiplied_const\((.+)\)',v): o[k]=tuple(int(y.strip(),0) for y in x[1].split(','))
        elif 'TRANSPARENT' in v: o[k]=(0,0,0,0)
        elif v in C: o[k]=C[v]
        else: print('??',name,k,v)
    return o
SLATE_N=parse('theme_slate.rs','slate_night_tokens'); SLATE_P=parse('theme_slate.rs','slate_paper_tokens')
NIGHT={**SLATE_N,**parse('theme_slate_lapis.rs','slate_lapis_night_tokens')}
CALM={**NIGHT,**parse('theme_slate_lapis_calm.rs','slate_lapis_calm_tokens')}
PAPER={**SLATE_P,**parse('theme_slate_lapis.rs','slate_lapis_paper_tokens')}
def premul(c):
    r,g,b,a=c
    return bytes([int(x*a/255+.5) for x in (r,g,b)]+[a]) if a<255 else bytes(c)
if __name__=='__main__':
    print(len(TOK),len(set(FIELDS)-set(CALM)),set(FIELDS)-set(CALM),set(FIELDS)-set(PAPER))
    for exe,off in (('C:/Users/luis1/AppData/Local/Temp/claude/s/882051495305/scratchpad/theme/exe/shoot_mixer51.exe',{'calm':0x4bc0220,'paper':0x4766ea0}),('C:/Users/luis1/AppData/Local/Temp/claude/s/882051495305/scratchpad/theme/exe/shoot_polish.exe',{'calm':0x5153c10,'paper':0x5171600})):
        d=open(exe,'rb').read()
        for n,T in (('calm',CALM),('paper',PAPER)):
            o=off[n]; bad=[]
            for i,f in enumerate(FIELDS):
                if d[o+4*i:o+4*i+4]!=premul(T[f]): bad.append((f,d[o+4*i:o+4*i+4].hex(),premul(T[f]).hex()))
            e=o+4*len(FIELDS)
            import struct
            print(n,len(bad),bad[:12]); print('pre',d[o-16:o].hex(),'post',d[e:e+48].hex(),struct.unpack('<5f',d[e:e+20]))
