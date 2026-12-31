"""Reference of theme-build.md section 2: the quiet light placed from its shipped assets for any lanes' size.
place(name,wv,hv,e,s) -> the lanes' ground with the light, at s pixels per point; the empty ground starts at x=e pt. python quiet.py"""
import numpy as np, math, os, functools
from PIL import Image
import edge
from col import hx
A='light/'
K=dict(vitral=.434,obsidiana=.456,talavera=1.,aurora=.612,neon=.627)      # strength over the lanes
smooth=lambda a,b,x:(lambda t:t*t*(3-2*t))(np.clip((x-a)/(b-a),0,1))
clamp=lambda x,a,b:max(a,min(b,x))
def presence(we,he): return float(smooth(160,360,we)*smooth(120,220,he))
@functools.lru_cache(None)
def tex(n,w,h): return np.asarray(Image.open(A+n+'.png').convert('RGB').resize((w,h),Image.LANCZOS),float)/255
@functools.lru_cache(None)
def svg(n,w,h): a=edge.render(A+n+'.svg',w,h).astype(float)/255; return a
def stamp(o,t,x,y):       # adds t with its top left at pixel x,y
    x,y=int(round(x)),int(round(y)); H,W=o.shape[:2]; h,w=t.shape[:2]; x0,y0,x1,y1=max(x,0),max(y,0),min(x+w,W),min(y+h,H)
    if x1>x0 and y1>y0: o[y0:y1,x0:x1]+=t[y0-y:y1-y,x0-x:x1-x]
def place(n,wv,hv,e,s,ground,presence_=None):
    w,h=int(wv*s),int(hv*s); X=(np.arange(w)+.5)/s; Y=((np.arange(h)+.5)/s)[:,None]; we=wv-e; o=np.zeros((h,w,3))
    p=presence(we,hv) if presence_ is None else presence_; x=X-e; G=np.zeros((h,w,3))+np.array(ground)
    if n=='vitral':
        u=min(hv,.75*wv); pw,ph=2.60*u,1.36*u; stamp(o,tex(n,round(pw*s),round(ph*s)),(wv-.805*u-pw/2)*s,(.5*hv-ph/2)*s); f=np.clip(x/70,0,1)**1.4
    if n=='aurora':
        pw=3.017*hv; stamp(o,tex(n,round(pw*s),h),(wv-pw)*s,0); f=np.clip(x/120,0,1)**1.3
    if n=='neon':
        k=clamp(min(hv/349,wv/560),.7,2); stamp(o,tex(n,round(702*k*s),round(448*k*s)),(wv-702*k)*s,(.485*hv-217.3*k)*s); f=np.clip(x/90,0,1)**2
    if n=='obsidiana':
        k=clamp(hv/349,.8,1.6); t=svg(n,round(678*k*s),round(170*k*s)); t=t[...,:3]*t[...,3:]; W_=678*k; x0=wv-W_
        while x0>-W_: stamp(o,t,x0*s,0); x0-=W_
        g=clamp(wv,400,2*hv); glow=smooth(0,160,x)*np.exp(-1.3*(((X-(wv-.45*g))/(.62*g))**2+((Y-1.12*hv)/(.62*hv))**2))
        o=o*K[n]+glow[...,None]*np.array(hx('#ff8a14')[:3])/255*.30; o/=K[n]; f=np.clip(x/60,0,1)
    if n=='talavera':
        k=clamp(hv/349,1,1.5); T=round(96*k*s); t=svg(n,T,T); L=min(we,936); f=np.clip((x/L-.10)/.75,0,1)**1.2
        ny,nx=h//T+2,w//T+2; b=np.tile(t,(ny,nx,1))[:h,-w:] ; a=b[...,3]*f*(.55+.45*Y/hv)*p; a=a[...,None]*(x>0)[:,None]
        return G*(1-a)+b[...,:3]*a
    return np.clip(G+o*(f*(x>0))[:,None]*K[n]*p,0,1)
