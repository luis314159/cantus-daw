"""The quiet light: one picture per theme for the empty ground right of the song's end.
Each returns (h,w,3) light to add (dark themes) or (h,w,4) paint (the light theme)."""
import numpy as np, math
from PIL import Image, ImageDraw, ImageFilter
from col import hx,ok
def c(h): return np.array(hx(h)[:3],float)/255
def down(im,w,h): return np.asarray(im.resize((w,h),Image.LANCZOS),float)/255
def blur(a,r):
    from scipy.ndimage import gaussian_filter
    return gaussian_filter(a,(r,r,0) if a.ndim==3 else r)
def grid(w,h,s): return np.meshgrid((np.arange(w)+.5)/s,(np.arange(h)+.5)/s)
def noise(n,seed,oct_=5,p=.55):
    r=np.random.default_rng(seed); x=np.linspace(0,1,n); y=np.zeros(n); a=1; t=0
    for o in range(oct_):
        k=4*2**o+1; y+=a*np.interp(x*(k-1),np.arange(k),r.random(k)); t+=a; a*=p
    return y/t
def rose(S):
    """A rose window, straight on: jewel panes parted by black lead."""
    im=Image.new('RGB',(S,S)); d=ImageDraw.Draw(im); m=S/2; R=S*.49
    J=dict(r='#ff2338',b='#2457ff',g='#10c97a',a='#ffae1e',v='#9a4bff',t='#15c5dc',y='#ffe27a',o='#ff7a22')
    P=lambda rr,an:(m+R*rr*math.cos(an),m+R*rr*math.sin(an))
    def pane(pts,col,k=1.0):
        q=[int(255*x*k) for x in c(J[col])]; d.polygon(pts,fill=tuple(q))
    def sector(r0,r1,a0,a1,col,k=1,n=14):
        g=.010/((r0+r1)/2+.05); a0+=g; a1-=g
        o=[P(r1-.006,a0+(a1-a0)*i/n) for i in range(n+1)]; i_=[P(r0+.006,a1-(a1-a0)*i/n) for i in range(n+1)]; pane(o+i_,col,k)
    def disc(rr,an,rad,col,k=1):
        x,y=P(rr,an); q=R*rad; d.ellipse((x-q,y-q,x+q,y+q),fill=tuple(int(255*v*k) for v in c(J[col])))
    N=12; T=2*math.pi/N
    for i in range(N):           # outer ring: roundels on cobalt
        a=i*T
        sector(.80,.985,a-T/2,a+T/2,'b',.85); 
        x,y=P(.893,a); q=R*.088; d.ellipse((x-q,y-q,x+q,y+q),fill=(0,0,0)); disc(.893,a,.076,'ragt'[i%4])
        x,y=P(.893,a); q=R*.03; d.ellipse((x-q*1.25,y-q*1.25,x+q*1.25,y+q*1.25),fill=(0,0,0)); disc(.893,a,.030,'y')
    for i in range(N):           # the petals
        a=i*T+T/2
        def petal(r0,r1,wd,col,k=1):
            L=[]; n=22
            for j in range(n+1):
                f=j/n; rr=r0+(r1-r0)*f; w=wd*math.sin(math.pi*min(1,f*.62+.0))**.9*(1 if f<.8 else math.sqrt(max(0,1-((f-.8)/.2)**2))); L.append((rr,w))
            pane([P(rr,a+w/max(rr,.05)) for rr,w in L]+[P(rr,a-w/max(rr,.05)) for rr,w in reversed(L)],col,k)
        sector(.30,.785,a-T/2,a+T/2,'v' if i%2 else 'b',.62)
        petal(.27,.80,.118,'b'); d.line([P(.27,a),P(.8,a)],fill=0)
        # black outline then the glass
        def shp(r0,r1,wd,fill):
            L=[]; n=24
            for j in range(n+1):
                f=j/n; rr=r0+(r1-r0)*f; w=wd*(math.sin(math.pi*.5*min(1,f/.72)) if f<.72 else math.sqrt(max(0,1-((f-.72)/.28)**2))); L.append((rr,w))
            d.polygon([P(rr,a+w/max(rr,.05)) for rr,w in L]+[P(rr,a-w/max(rr,.05)) for rr,w in reversed(L)],fill=fill)
        shp(.285,.785,.142,(0,0,0)); shp(.30,.77,.126,tuple(int(255*v) for v in c(J['r' if i%2 else 'o'])))
        shp(.33,.66,.082,(0,0,0)); shp(.345,.645,.068,tuple(int(255*v) for v in c(J['a' if i%2 else 'y'])))
    q=R*.275; d.ellipse((m-q,m-q,m+q,m+q),fill=(0,0,0))
    for i in range(8): sector(.13,.26,i*math.pi/4,(i+1)*math.pi/4,'gb'[i%2])
    disc(0,0,.118,'y'); 
    return im
def vitral(w,h,s):
    S=1400; src=np.asarray(rose(S),float)/255; src=src**1.6
    # the wall it falls on: slanted by a low sun, longer away from the window
    X,Y=grid(w,h,s); W,H=w/s,h/s
    cx,cy=W*.60,H*.50; k=1+.00042*(X-cx)
    u=(X-cx-.42*(Y-cy))/(H*.92*k); v=(Y-cy+.10*(X-cx))/(H*.60*k)
    from scipy.ndimage import map_coordinates
    m=[(v*.5+.5)*S,(u*.5+.5)*S]
    a=np.stack([map_coordinates(src[...,i],m,order=1,cval=0) for i in range(3)],-1)
    a=.62*blur(a,2.1*s)+.42*blur(a,8*s)+.60*blur(a,42*s)
    # dust in the beam
    fade=np.clip(X/70,0,1)**1.4
    n=1-.10*noise(w,3,6)[None,:,None]
    return a*fade[...,None]*n*.315
def obsidiana(w,h,s):
    q=2; WW,HH=int(w*q),int(h*q); k=s*q; W,H=w/s,h/s
    im=Image.new('RGBA',(WW,HH),(0,0,0,0)); d=ImageDraw.Draw(im)
    cols=['#ff2f92','#ff9a1f','#1fcdbd','#b05cff','#ffd23f','#ff4f3c']
    fw,gap,x=102,11,24; n=int((W-x)//(fw+gap))+1; string=[]
    per=6*(fw+gap); sag=lambda X:9+13*(1-(2*(((X-x+gap/2)/per)%1)-1)**2)
    for i in range(400):
        X=W*i/399; string.append((X*k,sag(X)*k))
    d.line(string,fill=(255,226,184,215),width=max(1,int(1.1*k)))
    for i in range(n):
        x0=x+i*(fw+gap); ya,yb=sag(x0+3),sag(x0+fw-3); y0=ya-1; fh=132; col=hx(cols[i%6])
        A=Image.new('L',(int(fw*k),int((fh+14)*k)),0); a=ImageDraw.Draw(A); K_=lambda *v:[int(t*k) for t in v]
        a.rectangle(K_(0,0,fw,fh-10),fill=255)
        ns=8
        for j in range(ns): a.ellipse(K_(j*fw/ns,fh-20,(j+1)*fw/ns,fh),fill=255)
        for j in range(ns): r=2.0; X=(j+.5)*fw/ns; a.ellipse(K_(X-r,fh-9-r,X+r,fh-9+r),fill=0)
        # a row of diamonds and bars at the head
        for j in range(9): X=(j+.5)*fw/9; a.polygon([tuple(K_(X,8)),tuple(K_(X+4,12.5)),tuple(K_(X,17)),tuple(K_(X-4,12.5))],fill=0)
        a.rectangle(K_(6,21,fw-6,22.6),fill=0)
        cx,cy=fw/2,64
        if i%2==0:      # the marigold: rings of petals
            for R0,R1,m in ((8,15.5,10),(18,27,16),(29.5,38,22)):
                for j in range(m):
                    t=2*math.pi*j/m+(.5*2*math.pi/m if m==16 else 0); wd=.36*2*math.pi/m
                    P=lambda r,an:tuple(K_(cx+r*math.cos(an),cy+r*math.sin(an)))
                    a.polygon([P(R0,t-wd*.55),P(R1-2,t-wd),P(R1,t),P(R1-2,t+wd),P(R0,t+wd*.55)],fill=0)
            a.ellipse(K_(cx-4,cy-4,cx+4,cy+4),fill=0)
        else:           # the sun and two birds' wings: arcs and leaves
            for j in range(12):
                t=2*math.pi*j/12; P=lambda r,an:tuple(K_(cx+r*math.cos(an),cy+r*math.sin(an)))
                a.polygon([P(15,t-.12),P(27,t),P(15,t+.12)],fill=0)
            a.ellipse(K_(cx-11,cy-11,cx+11,cy+11),fill=0); a.ellipse(K_(cx-6,cy-6,cx+6,cy+6),fill=255)
            for sx in (-1,1):
                for sy in (-1,1):
                    bx,by=cx+sx*36,cy+sy*27
                    a.polygon([tuple(K_(bx-7,by)),tuple(K_(bx,by-6)),tuple(K_(bx+7,by)),tuple(K_(bx,by+6))],fill=0)
                for l in range(3): yy=cy-10+l*10; a.polygon([tuple(K_(cx+sx*31,yy)),tuple(K_(cx+sx*40,yy-3)),tuple(K_(cx+sx*46,yy)),tuple(K_(cx+sx*40,yy+3))],fill=0)
        for sx in (0,1):
            for l in range(5): yy=30+l*16; X=5 if sx==0 else fw-5; a.ellipse(K_(X-1.8,yy-1.8,X+1.8,yy+1.8),fill=0)
        # hung by its two corners: turned about the left one by the string's own slope, a breath of sway
        ang=-math.degrees(math.atan2(yb-ya,fw-6))+(.5,-.4,.3,-.5,.4,-.3)[i%6]; m=int(16*k)
        B=Image.new('L',(A.width+2*m,A.height+2*m),0); B.paste(A,(m,m)); A=B.rotate(ang,Image.BICUBIC,center=(m,m))
        sheet=Image.new('RGBA',A.size,col[:3]+(0,)); sheet.putalpha(A); im.alpha_composite(sheet,(int(x0*k)-m,int(y0*k)-m)) if int(y0*k)>=m else im.alpha_composite(sheet,(int(x0*k)-m,0),(0,m-int(y0*k)))
    p=down(im,w,h); a=p[...,3:]; X,Y=grid(w,h,s)
    lit=.30+.18*np.clip((Y-20)/130,0,1)           # lit from below by the candles
    paper=p[...,:3]*a*lit[...,None]*.95
    glow=np.exp(-(((X-W*.55)/(W*.62))**2+((Y-H*1.12)/(H*.62))**2)*1.3)[...,None]*c('#ff8a14')*.30
    fade=np.clip(X/40,0,1)[...,None]
    return (paper+glow)*fade
def talavera(w,h,s):
    q=2; T=96; k=s*q; n=int(T*k); K_=lambda *v:[t*k for t in v]
    im=Image.new('RGBA',(n,n),(0,0,0,0)); d=ImageDraw.Draw(im); B=(27,63,168); Y_=(255,196,0); G=(24,120,70)
    def pet(cx,cy,ang,r0,r1,wd,fill):
        P=[]; N=26
        for sg in (1,-1):
            for j in (range(N+1) if sg==1 else range(N,-1,-1)):
                f=j/N; r=r0+(r1-r0)*f; o=sg*wd*math.sin(math.pi*f**.8)
                P.append(((cx+r*math.cos(ang)-o*math.sin(ang))*k,(cy+r*math.sin(ang)+o*math.cos(ang))*k))
        d.polygon(P,fill=fill)
    C=T/2
    for j in range(8): pet(C,C,j*math.pi/4,9,(33 if j%2==0 else 26),(6.5 if j%2==0 else 5),B+(255,))
    for j in range(8): pet(C,C,j*math.pi/4,13,(27 if j%2==0 else 21),(2.6 if j%2==0 else 2),(255,253,247,255))
    d.ellipse(K_(C-7,C-7,C+7,C+7),fill=Y_+(255,)); d.ellipse(K_(C-7,C-7,C+7,C+7),outline=B+(255,),width=int(1.6*k)); d.ellipse(K_(C-2,C-2,C+2,C+2),fill=B+(255,))
    for x,y in ((0,0),(T,0),(0,T),(T,T)):
        d.ellipse(K_(x-25,y-25,x+25,y+25),outline=B+(255,),width=int(3.2*k)); d.ellipse(K_(x-19.5,y-19.5,x+19.5,y+19.5),outline=B+(255,),width=int(1.0*k))
        for j in range(8): pet(x,y,j*math.pi/4+math.pi/8,5,17,3.0,B+(255,))
        d.ellipse(K_(x-4.5,y-4.5,x+4.5,y+4.5),fill=Y_+(255,))
    for x,y,an in ((C,0,math.pi/2),(C,T,-math.pi/2),(0,C,0),(T,C,math.pi)):
        for o in (-.55,0,.55): pet(x,y,an+o,1.5,12.5,2.3,(Y_ if o==0 else B)+(255,))
    d.rectangle((0,0,n-1,n-1),outline=B+(120,),width=max(1,int(.6*k)))
    big=Image.new('RGBA',(w*q,h*q))
    for y in range(0,h*q,n):
        for x in range(0,w*q,n): big.paste(im,(x,y))
    p=down(big,w,h); X,Yy=grid(w,h,s); W,H=w/s,h/s
    f=np.clip((X/W-.10)/.75,0,1)**1.2*(.55+.45*np.clip(Yy/H,0,1))
    a=p[...,3]*f*.34
    yel=(p[...,0]>p[...,2]+.2); a=np.where(yel,a*1.9,a)
    return np.dstack([p[...,:3],a])
def aurora(w,h,s):
    from scipy.ndimage import gaussian_filter
    X,Y=grid(w,h,s); W,H=w/s,h/s; out=np.zeros((h,w,3)); u=X[0]/W
    def fine(seed,k,p): return np.interp(np.arange(w)/w,np.linspace(0,1,4096),noise(4096,seed,k,p))
    def ripple(seed):       # fine even rays, about one every 7 px
        r=np.random.default_rng(seed); k=int(W/7); return np.interp(np.arange(w)/w*(k-1),np.arange(k),r.random(k))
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
    for _ in range(170):
        i,j=int(r.random()*(w-4))+2,int(r.random()**1.3*(h-4))+2; st[j,i]=.2+.8*r.random()**3
    for _ in range(16):
        i,j=int(r.random()*(w-8))+4,int(r.random()*.8*(h-8))+4; st[j,i]=3.4
    out+=(blur(st,.42*s)*1.6*s*s)[...,None]*c('#dbe9ff')*.62*np.clip(1-2.2*out.max(2),0,1)[...,None]
    fade=np.clip(X/120,0,1)**1.3
    return np.clip(1-np.exp(-1.25*out),0,.85)*fade[...,None]*.72
def neon(w,h,s):
    """Three signs over a wet street: sharp tubes above the kerb, their broken reflections below it."""
    from scipy.ndimage import gaussian_filter,map_coordinates
    W,H=w/s,h/s; q=2; k=s*q; X,Y=grid(w,h,s); yh=H*.485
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
    broad=gaussian_filter(np.random.default_rng(5).standard_normal((h,w)),(9*s,46*s)); broad/=broad.std()
    ph=2*np.pi*(8.5*(dep+.01)**.62)+broad*.8; amp=(.8+4.6*dep)*s
    dx=amp*(np.sin(ph)+.25*np.sin(.47*ph+1.1+broad)); jj,ii=np.meshgrid(np.arange(h),np.arange(w),indexing='ij')
    src=(yh-(Y-yh)/st)*s-.5
    def mir(z): return np.stack([map_coordinates(z[...,i],[src,ii+dx],order=1,mode='constant') for i in range(3)],-1)
    soft=gaussian_filter(S,(7*s,1.1*s,0)); face=(.5+.5*np.cos(ph+.6))**1.5*.9+.16     # a ripple's face catches the sign, its back loses it
    pool=np.clip(.72+.42*broad_field(w,h,s,8),.25,1)
    core=(mir(gaussian_filter(S,(1.2*s,0,0)))*1.0+mir(soft)*1.3)*face[...,None]
    tail=gaussian_filter(core,(20*s,3.5*s,0))*.62+gaussian_filter(core,(36*s,16*s,0))*.95
    fall=(1-.45*dep)[...,None]
    street=(core*pool[...,None]+tail)*fall+mir(glow)*.22
    kerb=np.exp(-((Y-yh)/1.0)**2)[...,None]*(.11*c('#a9dcff')+blur(S,30*s)*2.2)
    ink=np.clip((Y-yh)*s,0,1)[...,None]
    out=wall*(1-ink)+street*ink; dark=np.exp(-np.clip(Y-yh,0,None)/5)[...,None]*ink; out=out*(1-.55*dark)+kerb
    fade=np.clip((X-6)/60,0,1)[...,None]
    return np.clip(1-np.exp(-1.25*out),0,.95)*.66*fade
def broad_field(w,h,s,seed):
    from scipy.ndimage import gaussian_filter
    z=gaussian_filter(np.random.default_rng(seed).standard_normal((h,w)),(13*s,80*s)); return z/z.std()
def put(img,rect,name,scale,power=1.0):
    """The picture with the light laid under the grid of its empty ground."""
    x0,y0,x1,y1=[int(round(v*scale)) for v in rect]; a=np.asarray(img.convert('RGB'),float)/255; r=a[y0:y1,x0:x1]
    L=globals()[name](x1-x0,y1-y0,scale)
    if L.shape[2]==4: al=L[...,3:]*power; o=r*(1-al)+np.minimum(L[...,:3],1)*al*1.0; o=np.minimum(o,r)
    else: o=1-(1-r)*(1-np.clip(L*power,0,1))
    a=a.copy(); a[y0:y1,x0:x1]=o; return Image.fromarray((np.clip(a,0,1)*255+.5).astype(np.uint8))
if __name__=='__main__':
    import sys,time
    for n in sys.argv[1:]:
        t=time.time(); im=put(Image.open(f'shots/{n}-main.png'),(933,147,1635,496),n,1); im.save(f'shots/{n}-main-light.png'); print(n,round(time.time()-t,2))
        im.crop((700,96,1640,540)).resize((1880,888),Image.LANCZOS).save(f'tmp/{n}-l.png')
