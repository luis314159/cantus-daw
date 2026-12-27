"""Selected note against unselected notes of every slot at velocity 0, .5 and 1 (piano_roll_paint.rs NoteInk, ported), the ring, the meters."""
import json,colorsys
from col import cr,hx,lum
D='C:/projects/daw-r51/theme/docs/round51/theme/files/'
rgb=lambda h:hx(h)[:3]; mix=lambda a,b,t:tuple(round(x+(y-x)*t) for x,y in zip(a,b)); K=(0,0,0);W=(255,255,255)
def ensure(fg,bg,need):
    if cr(fg,bg)>=need: return fg
    h,l,s=colorsys.rgb_to_hls(*[v/255 for v in fg]); up=lum(fg)>=lum(bg); best=(cr(fg,bg),fg)
    for u in (up,not up):
        q=l
        for _ in range(101):
            q=min(1,max(0,q+(.01 if u else -.01))); c=tuple(round(v*255) for v in colorsys.hls_to_rgb(h,q,s)); w=cr(c,bg)
            if w>=need: return c
            best=max(best,(w,c))
            if q in(0,1): break
    return best[1]
def fills(c,dark,base,gutter):
    if not dark:
        hue=mix(c,K,.38); a=ensure(mix(base,hue,.58),W,6.0); b=ensure(mix(base,hue,.88),W,7.5); return [mix(a,b,v) for v in (0,.5,1)]
    out=[]; label=mix(gutter,K,.35)
    for v in (0,.5,1):
        f=mix(base,c,.50+.22*v); nm=ensure(label,f,4.8); out.append(f if lum(nm)>=lum(f) else ensure(f,W,5.0))
    return out
SEL=dict(vitral='#ffd79a',obsidiana='#ffcc4d',talavera='#ffd333',aurora='#7dffc4',neon='#e4ff5e')
PAL='#e08e3a #4fa3c7 #b36bd6 #5cb86e #d95d5d #d8c04a #4a8fd8 #c96f9e'.split()
if __name__=='__main__':
    for n,v in SEL.items():
        j=json.load(open(D+n+'.json')); k=j['kit']; base=rgb(j['panel']); gut=rgb(j['ink']); s=rgb(v)
        for nm,P in (('theme',j['tracks']),('PALETTE',PAL)):
            r=[min(cr(s,f) for f in fills(rgb(c),j['dark'],base,gut)) for c in P]; print(n,nm,[round(x,2) for x in r],'min %.2f'%min(r))
        for nm,rg in (('text',rgb(j['text'])),('selection',rgb(k['accent.selection']))):
            print('   ring',nm,'on rows %.2f %.2f'%(cr(rg,rgb(j['row_white'])),cr(rg,rgb(j['row_black']))),'on selected fill %.2f'%cr(rg,s),'against unselected min %.2f'%min(cr(rg,f) for c in j['tracks'] for f in fills(rgb(c),j['dark'],base,gut)))
    j=json.load(open(D+'talavera.json')); k=j['kit']; strips=[rgb(k['mixer.strip']) if 'mixer.strip' in k else rgb('#eef1f8'),rgb('#fbe7a6')]
    lo,mi,hi,cl=[rgb(k['meters.'+x]) for x in ('low','mid','high','clip')]
    for w in ('#14307f','#1b3fa8','#2a4fae','#4a68b8','#5f7fc8','#7f97cf','#a9b8dc','#c9d5ee','#dfe7f6'):
        x=rgb(w); print('well',w,'low %.2f mid %.2f high %.2f clip %.2f'%tuple(cr(x,c) for c in (lo,mi,hi,cl)),'on strip %.2f'%cr(x,strips[0]))
