"""Contrasts read from the rendered pixels (not from the tokens). python measure.py [names]"""
import sys,numpy as np,json
from PIL import Image
import themes
from col import cr,oklab,hx
from collections import Counter
def px(a,box):
    x0,y0,x1,y1=box; return Counter(map(tuple,a[y0:y1,x0:x1].reshape(-1,3).tolist()))
def pair(a,box,least=1,bg=None):
    """the commonest pixel against the one that stands out most and covers `least` pixels"""
    c=px(a,box); b=bg or c.most_common(1)[0][0]
    f=max((k for k,v in c.items() if v>=least),key=lambda k:cr(k,b)); return cr(f,b)
def play(a):
    """the playhead against the lanes and the clips it crosses (between their notes), the worst one"""
    return min(cr(tuple(a[y,527].tolist()),tuple(a[y,528].tolist())) for y in (180,220,262,308,400,440))
def line(a,x,ys,off=5):
    """a vertical line against what is beside it, worst row"""
    w=9
    for y in ys:
        l=tuple(a[y,x].tolist())
        for dx in (-off,off): w=min(w if w!=9 else 99,cr(l,tuple(a[y,x+dx].tolist())))
    return w
TEXT=dict(track_name=(24,331,64,345),unit_name=(24,346,58,359),clip_name=(643,456+0,0,0),band=(668,546,706,558),insert=(725,594,770,606),insp_label=(1650,131,1688,143),insp_value=(1756,131,1798,143),
  ruler=(709,125,720,137),section=(644,104,686,116),lufs=(86,767,112,781),send=(717,756,735,769),route=(727,972,765,985),strip_db=(662,972,696,985),tempo=(624,14,652,30),menu=(46,8,82,21),quiet=(1660,819,1700,829),scale=(11,909,32,921))
def go(n,M,R):
    a=np.array(Image.open(M).convert('RGB')); r=np.array(Image.open(R).convert('RGB')); o={}
    t={k:pair(a,b) for k,b in TEXT.items() if b[2]}
    for i,(nm,x,y) in enumerate((('Bombo',196,148),('Bajo',345,280),('Acordes',641,324),('Lead',641,368),('Pad',196,412),('Voz',345,456))): t['clip '+nm]=pair(a,(x,y,x+22,y+12),1)
    t['mute clip']=pair(a,(197,368,218,380))
    o['TEXT worst']=min(t.items(),key=lambda x:x[1]); o['text']=t
    q={}
    for nm,b in dict(drums=(640,163,925,187),snare=(640,207,925,231),hat=(200,251,925,274),bass=(640,295,925,318),chords=(640,339,925,361),lead=(640,383,925,406),pad=(340,427,925,450),audio=(345,470,815,492)).items(): q['content '+nm]=pair(a,b,20)
    q['playhead']=play(a)
    q['selected clip edge']=pair(a,(634,340,640,346),4,tuple(a[343,641].tolist()))
    q['selected strip edge']=cr(tuple(a[900,654].tolist()),tuple(a[900,650].tolist()))
    well=tuple(a[720,695].tolist()); q['meter fill/well']=cr(tuple(a[900,693].tolist()),well); q['meter loud/well']=cr(tuple(a[780,63].tolist()),tuple(a[720,63].tolist()))
    q['fader line/cap']=pair(a,(541,739,563,751),8); q['cap/strip']=cr(tuple(a[727,190].tolist()),tuple(a[748-6,190].tolist())) if 0 else pair(a,(536,730,568,760),12)
    q['pan pointer/knob']=pair(a,(550,604,570,628),2)
    q['tool on']=pair(a,(58,74,76,92),4); q['key lit (snap)']=pair(a,(902,14,919,31),4)
    q['bar line/lane']=pair(a,(1078,200,1084,300),20) if 0 else line(a,1006,(400,),3) if cr(tuple(a[400,1006].tolist()),tuple(a[400,1009].tolist()))>1.02 else max(cr(tuple(a[400,x].tolist()),tuple(a[400,1012].tolist())) for x in range(1002,1010))
    ro=cr(tuple(r[762,110].tolist()),tuple(r[748,110].tolist())); q['note/row white']=cr(tuple(r[726,150].tolist()),tuple(r[717,150].tolist())) if 0 else ro
    q['note/row dark']=min(cr(tuple(r[762,110].tolist()),tuple(r[y,110].tolist())) for y in range(740,756))
    q['note name']=pair(r,(630,734,646,743)); q['roll playhead']=max(cr(tuple(r[900,x].tolist()),tuple(r[900,1222].tolist())) for x in range(1227,1234))
    q['key black/white']=cr(tuple(r[606,20].tolist()),tuple(r[612,60].tolist())); q['key lit/key']=cr(tuple(r[789,69].tolist()),tuple(r[800,60].tolist()))
    o['q']=q; return o
F=lambda n:(f'shots/{n}-main.png',f'shots/{n}-roll.png')
N={'calm (today)':('base/mezclador-auto-9-calm.png','shots/calm-roll.png')}
N.update({k:F(k) for k in themes.ALL})
if __name__=='__main__':
    res={n:go(n,*v) for n,v in N.items()}
    for sec in ('text','q'):
        ks=list(res['vitral'][sec]); print(f'\n{sec:22}',*[f'{n[:9]:>10}' for n in res])
        for k in ks: 
            fl=4.5 if sec=='text' or k=='note name' else 3
            print(f'{k:22}',*[f"{res[n][sec][k]:9.2f}{' ' if res[n][sec][k]>=fl else '*'}" for n in res])
    from itertools import combinations
    print('\ntrack colours: closest pair (OKLab distance x100)')
    for n,f in themes.ALL.items():
        T=f()['tracks']; L={k:np.array(oklab(hx(v))) for k,v in T.items()}
        d=sorted((100*float(np.linalg.norm(L[a]-L[b])),a,b) for a,b in combinations(L,2)); print(f'{n:10}',[f'{x:.1f} {a}/{b}' for x,a,b in d[:3]])
