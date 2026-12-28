"""Bakes the quiet light's assets: three PNGs (soft light, drawn here by formula) and two SVGs. python bake.py [names]"""
import numpy as np, math, sys, os, re, time
from PIL import Image
import light as L
from light import c,blur,noise,grid,broad_field
from PIL import ImageDraw
from col import hx
OUT='light/'
def save(a,name,peak,bits=7):
    a=np.clip(a/peak,0,1)*255; q=1<<(8-bits); a=np.clip(np.round(a/q)*q,0,255).astype(np.uint8)
    im=Image.fromarray(a); p=f'{OUT}{name}.png'; im.save(p,optimize=True); print(name,im.size,os.path.getsize(p),'peak',round(peak,4)); return im
def vitral(px=440):                      # unit: the lanes' height; the picture is 2.60 x 1.36 of it, centred on the rose
    from scipy.ndimage import map_coordinates
    s=px/349; w,h=int(2.60*px),int(1.36*px); S=1400; src=(np.asarray(L.rose(S),float)/255)**1.6
    X,Y=np.meshgrid((np.arange(w)+.5)/s-1.30*349,(np.arange(h)+.5)/s-.68*349); k=1+.00042*X
    u=(X-.42*Y)/(349*.92*k); v=(Y+.10*X)/(349*.60*k); ok_=(k>.2)
    a=np.stack([map_coordinates(src[...,i],[(v*.5+.5)*S,(u*.5+.5)*S],order=1,cval=0) for i in range(3)],-1)
    a=.62*blur(a,2.1*s)+.42*blur(a,8*s)+.60*blur(a,42*s)
    r=np.maximum(abs(X)/(1.30*349),abs(Y)/(.68*349)); a*=np.clip((1-r)/.10,0,1)[...,None]          # nothing at the picture's own edge
    return save(a,'vitral',float(a.max()))
def _aurora(w,h,s,ext):
    from scipy.ndimage import gaussian_filter
    X,Y=grid(w,h,s); X=X-ext; W,H=702.,h/s; out=np.zeros((h,w,3)); u=X[0]/W; join=np.clip((X[0]+30)/60,0,1)
    def fine(seed,k,p): g=np.linspace(0,1,4096); return join*np.interp(u,g,noise(4096,seed,k,p))+(1-join)*np.interp(u+1,g,noise(4096,seed+500,k,p))
    def ripple(seed):       # fine even rays, about one every 7 px
        r=np.random.default_rng(seed); k=int(W/7); z=r.random(k); z2=r.random(k); return join*np.interp(u*(k-1),np.arange(k),z)+(1-join)*np.interp((u+1)*(k-1),np.arange(k),z2)
    def sheet(seed,y0,height,g,top,lo=.25):
        """One fold of the curtain: a sharp hem, rays that rise and go out."""
        nonlocal out
        ray=lo*.55+(1-lo*.55)*np.clip(2.5*(.5*fine(seed,5,.6)+.5*ripple(seed+40)-.30),0,1.7)**1.5; big=np.clip(1.5*fine(seed+7,3,.6)-.15,0,1.2)
        hh=height*(.55+.9*fine(seed+3,6,.7)); up=(y0[None,:]-Y)/hh[None,:]
        hem=1/(1+np.exp(-up*hh[None,:]/2.2)); I=hem*np.exp(-np.clip(up,0,9)*1.65)*(ray*big)[None,:]
        I+=.42*hem*np.exp(-np.clip(up,0,9)*11)*(big*(.35+.65*ray))[None,:]           # the bright hem
        f=np.clip(up,0,1.5)[...,None]; A,B,C_,D=c('#7dffb0'),c('#19e88a'),c('#1f9fc0'),c(top)
        col=np.where(f<.10,A+(B-A)*f/.10,np.where(f<.42,B+(C_-B)*(f-.10)/.32,C_+(D*1.5-C_)*np.clip((f-.42)/.40,0,1)))
        out+=I[...,None]*col*g
    sw=lambda b,a1,k1,p1,a2,k2,p2:H*(b+a1*np.sin(6.28*k1*u+p1)+a2*np.sin(6.28*k2*u+p2))
    sheet(21,sw(.50,.055,.8,2.2,.018,2.6,.4),190,.42,'#8a4bff')
    y=sw(.80,.115,.85,3.9,.030,2.3,1.1); sheet(3,y,330,1.05,'#b03cff'); sheet(9,y-H*.055+H*.045*np.sin(6.28*1.9*u+.5),260,.62,'#b84bff')
    sheet(15,sw(.93,.05,.7,.6,.022,3.1,2.0),130,.22,'#5a55ff')
    out=gaussian_filter(out,(1.3*s,.7*s,0)); out=out+.40*blur(out,14*s)+.45*blur(out,50*s)
    r=np.random.default_rng(4); st=np.zeros((h,w))
    for _ in range(230):
        i,j=int(r.random()*(w-4))+2,int(r.random()**1.3*(h-4))+2; st[j,i]=.2+.8*r.random()**3
    for _ in range(24):
        i,j=int(r.random()*(w-8))+4,int(r.random()*.8*(h-8))+4; st[j,i]=3.4
    out+=(blur(st,.42*s)*1.6*s*s)[...,None]*c('#dbe9ff')*.62*np.clip(1-2.2*out.max(2),0,1)[...,None]
    fade=np.clip((X+ext)/150,0,1)**1.3
    return np.clip(1-np.exp(-1.25*out),0,.85)*fade[...,None]
def _neon(w,h,s,H,top=0):
    """Three signs over a wet street: sharp tubes above the kerb, their broken reflections below it."""
    from scipy.ndimage import gaussian_filter,map_coordinates
    W=w/s; q=2; k=s*q; X,Y=grid(w,h,s); yh=H*.485+top; T=int(top*s); H=H+top; pad=lambda z: np.pad(z,((T,0),(0,0)),mode='edge')
    AC,PK,CY='#e2ff3a','#ff2f8a','#1fdcff'
    def layer(col,fn):
        """white-hot core, coloured tube"""
        o=np.zeros((h,w,3))
        for wd,co,g in ((1.0,c(col),1.0),(.42,c(col)*.35+.65,.75)):
            im=Image.new('L',(int(w*q),int(h*q)),0); fn(ImageDraw.Draw(im),wd); a=np.asarray(im.resize((w,h),Image.LANCZOS),float)/255
            o=np.maximum(o,a[...,None]*co*(1 if wd==1 else 1))
        return o
    def tube(d,pts,wd):
        P=[(x*k,y*k) for x,y in pts]; r=wd*k/2; d.line(P,fill=255,width=max(1,int(round(2*r))),joint='curve')
        for x,y in (P[0],P[-1]): d.ellipse((x-r,y-r,x+r,y+r),fill=255)
    cx,cy=W*.53,yh-84
    def mark(d,f):       # the Cantus C: fat at the back, thin at its two tips
        O=[];I=[]
        for i in range(81):
            t=math.radians(42+276*i/80); u=1-abs(i-40)/40; R=62; r_=62-6-19*math.sin(u*math.pi/2)
            O.append((cx+R*math.cos(t),cy-R*math.sin(t))); I.append((cx+r_*math.cos(t),cy-r_*math.sin(t)))
        tube(d,O+I[::-1]+O[:1],3.4*f)
    def wave(d,f):       # and the sound inside it
        for x,l in ((-14,9),(-5,19),(4,26),(13,15),(22,7)): tube(d,[(cx+x,cy-l),(cx+x,cy+l)],3.0*f)
    def left(d,f):       # two notes on one beam
        x,y=W*.19,yh-134; e=lambda ex,ey:[(ex+11*math.cos(t)*.94+6.5*math.sin(t)*.34,ey-11*math.cos(t)*.34+6.5*math.sin(t)*.94) for t in np.linspace(0,2*math.pi,33)]
        tube(d,[(x+22,y+98),(x+22,y+12),(x+70,y),(x+70,y+86)],3.2*f); tube(d,[(x+22,y+30),(x+70,y+18)],3.2*f); tube(d,e(x+11.5,y+101),3.2*f); tube(d,e(x+59.5,y+89),3.2*f)
    def right(d,f):
        x=W*.86
        for i,(a,l) in enumerate(((20,96),(0,128),(34,70))): tube(d,[(x+i*13,yh-140+a),(x+i*13,yh-140+a+l)],3.2*f)
    S=np.maximum.reduce([layer(AC,mark),layer(PK,wave),layer(CY,left),layer(PK,right)])
    up=(Y<yh)
    glow=.16*blur(S,3.2*s)*4+.62*blur(S,11*s)*2.1+.5*blur(S,34*s)*2.2
    wall=S*2.6+glow*.62
    # the street: a mirror about the kerb, drawn out toward the viewer and broken by slow ripples
    dep=np.clip((Y-yh)/(H-yh),0,1); st=1.24
    broad=gaussian_filter(np.random.default_rng(5).standard_normal((h-T,w)),(9*s,46*s)); broad=pad(broad/broad.std())
    ph=2*np.pi*(8.5*(dep+.01)**.62)+broad*.8; amp=(.8+4.6*dep)*s
    dx=amp*(np.sin(ph)+.25*np.sin(.47*ph+1.1+broad)); jj,ii=np.meshgrid(np.arange(h),np.arange(w),indexing='ij')
    src=(yh-(Y-yh)/st)*s-.5
    def mir(z): return np.stack([map_coordinates(z[...,i],[src,ii+dx],order=1,mode='constant') for i in range(3)],-1)
    soft=gaussian_filter(S,(7*s,1.1*s,0)); face=(.5+.5*np.cos(ph+.6))**1.5*.9+.16     # a ripple's face catches the sign, its back loses it
    pool=np.clip(.72+.42*pad(broad_field(w,h-T,s,8)),.25,1)
    core=(mir(gaussian_filter(S,(1.2*s,0,0)))*1.0+mir(soft)*1.3)*face[...,None]
    tail=gaussian_filter(core,(20*s,3.5*s,0))*.62+gaussian_filter(core,(36*s,16*s,0))*.95
    fall=(1-.45*dep)[...,None]
    street=(core*pool[...,None]+tail)*fall+mir(glow)*.22
    kerb=np.exp(-((Y-yh)/1.0)**2)[...,None]*(.11*c('#a9dcff')+blur(S,30*s)*2.2)
    ink=np.clip((Y-yh)*s,0,1)[...,None]
    out=wall*(1-ink)+street*ink; dark=np.exp(-np.clip(Y-yh,0,None)/5)[...,None]*ink; out=out*(1-.55*dark)+kerb
    fade=(np.clip((X-6)/60,0,1)*np.clip((h/s-Y)/45,0,1)*(np.clip(Y/40,0,1) if top else 1))[...,None]
    return np.clip(1-np.exp(-1.25*out),0,.95)*fade
def aurora(px=480):                      # 3.017 x 1 of the lanes' height; the right 702/349 is the picture the owner approved
    s=px/349; a=_aurora(int(1053*s),px,s,351); return save(a,'aurora',float(a.max()))
def neon(px=2.5):                        # 702 x 448 pt at scale 1, the kerb at 217.3
    a=_neon(int(702*px),int(448*px),px,349,48); return save(a,'neon',float(a.max()))
if __name__=='__main__':
    for n in sys.argv[1:] or ['vitral']: t=time.time(); globals()[n](); print(round(time.time()-t,1),'s')
