"""What is drawn over the quiet light keeps its contrast: worst case over the approved area, at full strength."""
import numpy as np,themes,quiet
from col import th,hx,cr
for n in themes.ALL:
    t=themes.ALL[n](); g=np.array(hx(th(t['row_white']))[:3])/255; a=quiet.place(n,702,349,0,1,g); L=lambda v:np.where(v<=.04045,v/12.92,((v+.055)/1.055)**2.4)@np.array([.2126,.7152,.0722]); y=L(a)
    pl=L(np.array(hx(th(t['playhead']))[:3])/255); f=(y+.05)/(pl+.05); f=np.maximum(f,1/f); g0=L(g)
    print(n,'playhead over light: min %.2f'%f.min(),' text over light min %.2f'%(lambda q:np.maximum(q,1/q).min())((y+.05)/(L(np.array(hx(th(t['text']))[:3])/255)+.05)),' brightest light / ground %.2f'%((lambda q:np.maximum(q,1/q).max())((y+.05)/(g0+.05))),'median %.2f'%np.median((lambda q:np.maximum(q,1/q))((y+.05)/(g0+.05))))
