"""The focus colour on pixels: the ring around the picker's chosen card (2 px, the same opaque colour as `focus`) and
that pixel against the grounds a ring can lie on, read from the rendered main window."""
import sys,numpy as np
from PIL import Image
import themes
from col import cr,th
G=dict(topbar=(1690,40),toolrow=(1200,82),panel=(1700,1072),lane=(1100,400) ,strip=(618,920),chosen_strip=(700,1040),inspector=(1645,1065))
print(f"{'':12}",*[f'{k:>12}' for k in ('focus','ring/out','ring/in',*G)])
for n in themes.ALL:
    a=Image.open(f'shots/{n}-picker.png').convert('RGB'); m=Image.open(f'shots/{n}-main.png').convert('RGB')
    r=a.getpixel((498,780)); f=themes.ALL[n]()['focus'][:3]; assert max(abs(x-y) for x,y in zip(r,f))<=1,(n,r,f)
    v=[cr(r,a.getpixel((494,780))),cr(r,a.getpixel((501,780)))]+[cr(r,m.getpixel(p)) for p in G.values()]
    print(f'{n:12}',f'{th(r+(255,)):>12}',*[f"{x:11.2f}{' ' if x>=3 else '*'}" for x in v])
