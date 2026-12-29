"""The Score pane as a conductor's score, second pass: the real engraving (conductor_png) under
painted chrome. draw.sh makes the engravings and runs this; the first pass is compose.py."""
import sys,json,re
import numpy as np
from PIL import Image,ImageDraw,ImageFont,ImageFilter
W=sys.argv[1]           # work folder
F='F:/projects/daw-r51-conductor/crates/cantus-ui/assets/fonts/'
S=2
T={'night':dict(bar0='1f376b',bar1='1a2f5e',line='061332',well='0c1a3c',field='061332',fedge='1d3060',text='e9edf6',dim='9fb0d6',accent='7d9ff5',on='33508f',play='f0b445',menu='13244d',medge='34508c',sel='8fb4ff',chev='c7d2ec',ink='e4e9f4'),
   'paper':dict(bar0='dfe5f8',bar1='d9e0f6',line='a9b7e6',well='f7f9fe',field='c8d1ef',fedge='a9b7e6',text='1b2436',dim='4a5a86',accent='2448b0',on='f4f6fd',play='b06a10',menu='edf1fc',medge='97a8dd',sel='1f49d6',chev='33416b',ink='161d2b')}
COL=['e0658f','d9596b','e08a3c','d9b23c','8f6fd6','45a8d0']
h=lambda s,a=255:tuple(int(s[i:i+2],16) for i in(0,2,4))+(a,)
def font(sz,w='Medium'): return ImageFont.truetype(F+f'BarlowSemiCondensed-{w}.ttf',int(sz*S))
def box(p,x,y,on):
    c=h(p.t['accent' if on else 'dim']);p.rr(x,y,11,11,c if on else None,c,r=2.5)
    if on: p.d.line([((x+2.5)*S,(y+5.6)*S),((x+4.8)*S,(y+7.9)*S),((x+8.7)*S,(y+3.2)*S)],fill=h(p.t['field']),width=int(1.7*S),joint='curve')
def pointer(p,x,y):
    n=8;w=int(24*S*n);m=Image.new('L',(w,w),0);c=[(0,0),(0,16.2),(3.75,12.75),(6.2,18.4),(8.75,17.3),(6.35,11.75),(11.4,11.75)]
    o=3.0;ImageDraw.Draw(m).polygon([((o+a)*S*n,(o+b)*S*n) for a,b in c],fill=255)
    fat=m.resize((w//4,w//4)).filter(ImageFilter.MaxFilter(int(2*S)+1)).resize((w//n,w//n),Image.LANCZOS);m=m.resize((w//n,w//n),Image.LANCZOS)
    at=(int((x-o)*S),int((y-o)*S))
    p.im.paste(Image.new('RGBA',fat.size,(15,20,35,255)),at,fat);p.im.paste(Image.new('RGBA',m.size,(255,255,255,255)),at,m);p.d=ImageDraw.Draw(p.im)
class P:
    def __init__(s,w,hh,t):
        s.t=T[t];s.im=Image.new('RGBA',(w*S,hh*S),h(s.t['well']));s.d=ImageDraw.Draw(s.im)
    def over(s,f):
        l=Image.new('RGBA',s.im.size,(0,0,0,0));f(ImageDraw.Draw(l));s.im.alpha_composite(l);s.d=ImageDraw.Draw(s.im)
    def rr(s,x,y,w,hh,fill,edge=None,r=3): s.d.rounded_rectangle([x*S,y*S,(x+w)*S-1,(y+hh)*S-1],r*S,fill=fill,outline=edge,width=S//2 if edge else 0)
    def tx(s,x,y,t,sz=13,c=None,w='Medium',a='lm'):
        s.d.text((x*S,y*S),t,font=font(sz,w),fill=c or h(s.t['text']),anchor=a); return s.d.textlength(t,font=font(sz,w))/S
    def wd(s,t,sz=13,w='Medium'): return s.d.textlength(t,font=font(sz,w))/S
    def chev(s,x,y): s.d.line([((x-3.5)*S,(y-2)*S),(x*S,(y+2)*S),((x+3.5)*S,(y-2)*S)],fill=h(s.t['chev']),width=int(1.5*S),joint='curve')
    def field(s,x,label,chip=None,pre=None,folder=False,open_=False):
        w=18+s.wd(label)+18+(9 if chip else 0)+((s.wd(pre)+6) if pre else 0)+(18 if folder else 0)
        s.rr(x,4,w,20,h(s.t['field']),h(s.t['accent' if open_ else 'fedge']));cx=x+8
        if folder:
            d=s.d;c=h(s.t['dim']);d.line([(cx*S,10*S),((cx+4)*S,10*S),((cx+5.5)*S,11.7*S),((cx+12)*S,11.7*S),((cx+12)*S,18.5*S),(cx*S,18.5*S),(cx*S,10*S)],fill=c,width=int(1.2*S));cx+=17
        if chip: s.rr(cx,9.5,3,9,h(chip),r=1);cx+=9
        if pre: s.tx(cx,14,pre,c=h(s.t['dim']));cx+=s.wd(pre)+6
        s.tx(cx,14,label);s.chev(x+w-11,14);return x+w
    def led(s,x,label,on):
        w=18+s.wd(label)+10;s.rr(x,4,w,20,h(s.t['field']),h(s.t['fedge']));c=s.t['accent' if on else 'dim']
        s.d.ellipse([(x+7.5)*S,(11.7)*S,(x+12)*S,16.2*S],fill=h(c,255 if on else 150));s.tx(x+18,14,label,c=h(s.t['text' if on else 'dim']));return x+w
    def seg(s,x,labels,k):
        ws=[s.wd(l)+20 for l in labels];s.rr(x,4,sum(ws),20,h(s.t['field']),h(s.t['fedge']));cx=x
        for i,(l,w) in enumerate(zip(labels,ws)):
            if i==k: s.rr(cx+1,5,w-2,18,h(s.t['on']),h(s.t['accent'],140),r=2.5)
            elif i and i-1!=k: s.d.line([(cx*S,9*S),(cx*S,19*S)],fill=h(s.t['dim'],90),width=1)
            s.tx(cx+w/2,14,l,c=h(s.t['text' if i==k else 'dim']),a='mm',w='SemiBold' if i==k else 'Medium');cx+=w
        return cx
    def check(s,x,label,on):
        w=8+11+6+s.wd(label)+9;s.rr(x,4,w,20,h(s.t['field']),h(s.t['fedge']));box(s,x+8,8.5,on);s.tx(x+25,14,label,c=h(s.t['text' if on else 'dim']));return x+w
    def size(s,x,label,value):
        lw=(s.wd(label)+5 if label else 0);w=20+7+lw+s.wd(value)+7+20
        s.rr(x,4,w,20,h(s.t['field']),h(s.t['fedge']))
        for c,cx in(('−',x+10),('+',x+w-10)): s.tx(cx,13.5,c,14,a='mm')
        for cx in(x+20,x+w-20): s.d.line([(cx*S,8*S),(cx*S,20*S)],fill=h(s.t['dim'],90),width=1)
        if label: s.tx(x+27,14,label,c=h(s.t['dim']))
        s.tx(x+27+lw,14,value);return x+w
    def more(s,x):
        s.rr(x,4,24,20,h(s.t['field']),h(s.t['fedge']))
        for i in(-1,0,1): s.d.ellipse([(x+12+i*5-1.3)*S,12.7*S,(x+12+i*5+1.3)*S,15.3*S],fill=h(s.t['chev']))
        return x+24
    def div(s,x): s.d.line([(x*S,6*S),(x*S,22*S)],fill=h(s.t['dim'],110),width=1);return x
def read(m):
    sy=[];heads={}
    for l in open(m):
        k,r=l.split(' ',1)
        if k=='system': sy.append(dict(zip(['x0','x1','top','bottom'],map(float,r.split()))))
        elif k=='staves': sy[-1]['staves']=json.loads(r)
        elif k=='ticks': sy[-1]['ticks']=[tuple(map(float,q)) for q in re.findall(r'\((-?\d+), ([-\d.]+)\)',r)]
        elif k=='bars': sy[-1]['bars']=json.loads(r)
        elif k=='ink': sy[-1]['ink']=tuple(map(float,r.split()))
        elif k=='head': i,b=r.split(' ',1);heads.setdefault(int(i),[]).append(json.loads(b))
    return sy,heads
def x_of(s,t):
    a=None
    for q in s['ticks']:
        if q[0]>t: return a[1]+(q[1]-a[1])*(t-a[0])/(q[0]-a[0]) if a else q[1]
        a=q
    return a[1]
def menu(p,x,y,w,rows):
    H=sum(9 if r=='-' else 24 for r in rows)+10
    l=Image.new('RGBA',p.im.size,(0,0,0,0));ImageDraw.Draw(l).rounded_rectangle([x*S,(y+4)*S,(x+w)*S,(y+H+4)*S],5*S,fill=(0,0,0,110));p.im.alpha_composite(l.filter(ImageFilter.GaussianBlur(8*S)));p.d=ImageDraw.Draw(p.im)
    p.rr(x,y,w,H,h(p.t['menu']),h(p.t['medge']),r=5);cy=y+5
    for r in rows:
        if r=='-': p.d.line([((x+8)*S,(cy+4)*S),((x+w-8)*S,(cy+4)*S)],fill=h(p.t['dim'],80),width=1);cy+=9;continue
        kind,label=r[0],r[1];extra=r[2] if len(r)>2 else ''
        if kind=='head': p.tx(x+12,cy+13,label,11.5,c=h(p.t['dim']),w='SemiBold');cy+=24;continue
        if kind=='note':
            c=h(p.t['play']);p.d.ellipse([(x+12)*S,(cy+7)*S,(x+22)*S,(cy+17)*S],outline=c,width=int(1.2*S));p.tx(x+17,cy+12.2,'i',10,c=c,w='SemiBold',a='mm')
            p.tx(x+30,cy+12.5,label,c=h(p.t['text']));p.note=(x,cy);cy+=24;continue
        on=kind.endswith('*')
        if on and kind[0] in 'fv': p.rr(x+4,cy+1,w-8,22,h('c5d1f4') if p.t is T['paper'] else h('27437f'),r=3)
        tx=x+30
        if kind[0]=='r':
            c=h(p.t['accent' if on else 'dim']);p.d.ellipse([(x+12)*S,(cy+7.5)*S,(x+21)*S,(cy+16.5)*S],outline=c,width=int(1.3*S))
            if on:p.d.ellipse([(x+14.5)*S,(cy+10)*S,(x+18.5)*S,(cy+14)*S],fill=c)
        if kind[0]=='c':
            box(p,x+11,cy+6.5,on)
        if kind[0]=='f': p.rr(x+13,cy+7,3.5,10,h(r[3]),r=1.5);tx=x+30
        if kind[0] in 'vn': tx=x+12
        if kind[0]=='n': p.rr(x+w-118,cy+2.5,110,19,h(p.t['field']),h(p.t['fedge']));p.tx(x+w-110,cy+12.5,extra);extra=''
        p.tx(tx,cy+12.5,label,w='SemiBold' if on and kind[0]=='f' else 'Medium')
        if extra: p.tx(x+w-(24 if kind[0]=='v' else 12),cy+12.5,extra,a='rm',c=h(p.t['text' if kind[0]=='v' else 'dim']))
        if kind[0]=='v': p.chev(x+w-14,cy+12.5)
        cy+=24
MODES=['Pista','Selección','Carpeta','Canción']
def ground(p,W_):
    for y in range(28*S):
        f=y/(28*S);a,b=h(p.t['bar0']),h(p.t['bar1']);p.d.line([(0,y),(W_*S,y)],fill=tuple(int(a[i]*(1-f)+b[i]*f) for i in range(3))+(255,))
    p.d.line([(0,28*S),(W_*S,28*S)],fill=h(p.t['line']),width=S)
def bar(p,W_,mode,src,part,right,open_=None,size='100 %',follow=True,step=None):
    """The bar in the widest of its steps that fits `W_`; what goes first is what is said elsewhere:
    1 the count, 2 the title (the tab has it), 3 the word Tamaño, 4 the four choices into the source's field,
    5 Seguir and Exportar into the ⋯ menu, 6 the word Parte."""
    def lay(p,n):
        pos={};x=12
        if n<2: x+=p.tx(x,14,'Partitura',14,w='SemiBold')+12
        if n<4: x=p.seg(x,MODES,mode)+6
        pos['src']=x
        x=p.field(x,src[0],pre=MODES[mode] if n>=4 else None,folder=src[1] and n<4,open_=open_=='src')+9
        x=p.div(x)+9;pos['part']=x
        if part: x=p.field(x,part[0],chip=part[1],pre='Parte' if n<6 else None,open_=open_=='part')+9;x=p.div(x)+9
        if n<5: x=p.check(x,'Seguir',follow)+6
        x=p.size(x,'Tamaño' if n<3 else None,size)+6
        x=p.more(x) if n>=5 else p.field(x,'Exportar')
        end=x+12
        if n<1 and right: end+=p.wd(right)+16;p.tx(W_-12,14,right,a='rm')
        return end,pos
    for n in range(7) if step is None else [step]:
        q=P(1600,28,'night' if p.t is T['night'] else 'paper')
        if lay(q,n)[0]<=W_: break
    ground(p,W_);p.step=n;return lay(p,n)[1]
def clear(e,k,a,b,lo,hi):
    """The middle of the tallest run of rows in a..b (points) with no ink but the bar lines' in lo..hi."""
    al=np.asarray(e)[...,3];v=lambda q:int(q*S);cut=al[v(a):v(b),v(lo):v(hi)]>8
    cut=cut[:,~cut.all(axis=0)];row=cut.any(axis=1);best=(0,0);n=0
    for i,r in enumerate(row):
        n=0 if r else n+1
        if n>best[0]: best=(n,i-n/2)
    assert best[0]>4,'no clear rows';return a+best[1]/S
def barlines(e,s,Xk):
    """Where the bar lines of a system stand, in points of the engraving: the columns inked from top to bottom."""
    al=np.asarray(e)[...,3]>120;n=len(s['staves']);k=Xk
    rows=[int((y+.5)*k*S) for y in s['staves']]
    full=al[rows].all(axis=0);xs=np.where(full)[0];out=[]
    for x in xs:
        if not out or x-out[-1][-1]>6: out.append([x])
        else: out[-1].append(x)
    return [sum(o)/len(o)/S for o in out]
def pane(theme,png,k,W_,H_,src=('Cuerdas y piano',True),mode=2,part=('Violines I',COL[0]),right='',active=0,counts=(1,1,1,1,1,2),cols=COL,
         sel=None,box_=None,ghost=None,play=None,scroll=0,cell=2.15,open_=None,size='100 %',follow=True,top=40):
    p=P(W_,H_,theme);t=p.t;sy,heads=read(png+'.map.txt');ox,oy=10,top-scroll
    e=Image.open(png).convert('RGBA');X=lambda v:ox+v*k;Y=lambda v:oy+v*k
    for s in sy:
        i=0;ends=s['staves']+[0]
        for g,n in enumerate(counts):
            a,b=Y(s['staves'][i]),Y(s['staves'][i+n-1]+4);i+=n
            # The part being set: its name's own cell in the margin, never a band through the music.
            if g==active: p.over(lambda d:d.rounded_rectangle([5*S,(a-5)*S,(X(s['x0']-cell))*S,(b+5)*S],4*S,fill=h(t['accent'],46 if theme=='night' else 34)))
            p.rr(8,a,3,b-a,h(cols[g]),r=1.5)
    if sel:
        def halo(d):
            for i,bs in heads.items():
                if any(a<=i<=b for a,b in sel):
                    for b in bs: d.ellipse([(X(b[0])-3)*S,(Y(b[1])-2.5)*S,(X(b[2])+3)*S,(Y(b[3])+2.5)*S],fill=h(t['sel'],70 if theme=='night' else 52))
        p.over(halo)
    at=(int(ox*S),int(max(oy,0)*S));off=(0,int(max(-oy,0)*S))
    if ghost:
        # Where they were: the heads alone, pale, each under its new one.
        g=Image.open(ghost).convert('RGBA');_,old=read(ghost+'.map.txt');q=lambda v:int(v*k*S)
        for i,bs in old.items():
            if any(a<=i<=b for a,b in sel):
                for b,n in zip(bs,heads[i]):
                    m=g.crop((q(b[0])-1,q(b[1])-1,q(b[2])+2,q(b[3])+2));p.im.alpha_composite(m,(at[0]+q(n[0])-1,at[1]+q(b[1])-1))
    p.im.alpha_composite(e,at,off);p.d=ImageDraw.Draw(p.im)
    if play is not None:
        for s in sy:
            if s['ticks'][0][0]<=play<s['ticks'][-1][0]:
                x=X(x_of(s,play));a,b=Y(s['top']-2.4),Y(s['bottom']+1.5)
                p.d.line([(x*S,a*S),(x*S,b*S)],fill=h(t['play']),width=int(1.5*S));p.d.polygon([((x-4.5)*S,(a-5)*S),((x+4.5)*S,(a-5)*S),(x*S,(a+1)*S)],fill=h(t['play']))
    if box_:
        # From one bar line to another, over the first staves: its edges in the white between notes.
        b0,b1,st=box_;s=sy[0];xb=lambda i:s['ticks'][-1][1] if i>=len(s['bars']) else x_of(s,s['bars'][i])
        def edge(i):
            xs=[(h_[0]+h_[2])/2 for bs in heads.values() for h_ in bs if s['top']-8<h_[1]<s['staves'][st]+6]
            nxt=min(x for x in xs if x>xb(i)-.1);prev=max(x for x in xs if x<xb(i)-.1);return prev,nxt
        bl=barlines(e,s,k);at_=lambda i:min((ox+q for q in bl),key=lambda q:abs(q-X(xb(i)-1.4)))
        l=(X(edge(b0)[0]+.6)+at_(b0))/2;r=(X(edge(b1)[0]+.6)+at_(b1))/2
        ey=lambda v:v-oy;y1=clear(e,k,ey(Y(s['staves'][st]+4)),ey(Y(s['staves'][st+1]))+0,l-ox+1,r-ox-1)+oy;y0=Y(s['ink'][0])-3
        p.over(lambda d:d.rounded_rectangle([l*S,y0*S,r*S,y1*S],2*S,fill=h(t['accent'],24),outline=h(t['accent'],220),width=int(1.2*S)))
        pointer(p,r,y1);p.box=(l,y0,r,y1)
    vis=(H_-28)/max(Y(sy[-1]['bottom']+5)-Y(0)+top,1)
    if vis<1: p.rr(W_-6,32+(H_-40)*scroll/((H_-28)/vis),4,(H_-40)*vis,h(t['dim'],120),r=2)
    p.X,p.Y,p.sy,p.heads=X,Y,sy,heads
    p.pos=bar(p,W_,mode,src,part,right,open_,size,follow)
    return p
def tip(p,x,y,lines,arrow=None,sz=12.5,h_=None):
    w=max(p.wd(l,sz) for l in lines)+20;H=h_ or len(lines)*17+11
    l=Image.new('RGBA',p.im.size,(0,0,0,0));ImageDraw.Draw(l).rounded_rectangle([x*S,(y+3)*S,(x+w)*S,(y+H+3)*S],4*S,fill=(0,0,0,100));p.im.alpha_composite(l.filter(ImageFilter.GaussianBlur(6*S)));p.d=ImageDraw.Draw(p.im)
    p.rr(x,y,w,H,h(p.t['menu']),h(p.t['medge']),r=4)
    for i,t in enumerate(lines): p.tx(x+10,y+(H/2+.5 if h_ else 14)+i*17,t,sz,w='SemiBold' if i==0 and len(lines)>1 and arrow=='head' else 'Medium')
    return w,H
def skeleton(theme,png,k,W_,H_,names,counts,cols):
    """The first engraving on its way: the names are known at once, the staves are empty."""
    p=P(W_,H_,theme);t=p.t;sy,_=read(png+'.map.txt');s=sy[0];X=lambda v:10+v*k;Y=lambda v:40+v*k;i=0
    for g,n in enumerate(counts):
        a,b=s['staves'][i],s['staves'][i+n-1]+4
        p.rr(8,Y(a),3,Y(b)-Y(a),h(cols[g]),r=1.5)
        for q in range(i,i+n):
            for l in range(5): p.over(lambda d:d.line([(X(s['x0'])*S,Y(s['staves'][q]+l)*S),(X(s['x1'])*S,Y(s['staves'][q]+l)*S)],fill=h(t['ink'],70),width=2))
        i+=n
    m=Image.open(png).convert('RGBA').crop((0,0,int((s['x0']-.1)*k*S),int(s['bottom']*k*S)));p.im.alpha_composite(m,(10*S,40*S));p.d=ImageDraw.Draw(p.im)
    whole=Image.open(png).convert('RGBA');q=lambda v:int(v*k*S)
    for y in s['staves']:
        for a,b in((y-1.3,y-.06),(y+4.16,y+5.3)):   # the wings of the brackets
            m=whole.crop((q(s['x0']-.1),q(a),q(s['x0']+.95),q(b)));p.im.alpha_composite(m,(10*S+q(s['x0']-.1),40*S+q(a)))
    p.d=ImageDraw.Draw(p.im);x=int(X(s['x0'])*S);p.d.rectangle([x,Y(s['staves'][0])*S,x+int(.16*k*S),Y(s['staves'][-1]+4)*S],fill=h(t['ink']))
    return p
ORQ=['Flautín','Flautas','Oboes','Corno inglés','Clarinetes','Clarinete bajo','Fagotes','Contrafagot','Trompas','Trompetas','Trombones','Tuba','Timbales','Arpa','Violines I','Violines II','Violas','Violonchelos','Contrabajos']
OC=['45a8d0']*8+['d9b23c']*4+['8f6fd6','4fb38c']+COL[:5]
ON=[1]*13+[2]+[1]*5
SEL=[(1006,1010),(2004,2007),(3016,3031)]
MOV=[(1006,1007),(2004,2005),(3016,3019)]
def middle(p,W_,H_,title,line,y=None):
    y=y or H_/2-10
    p.tx(W_/2,y,title,17,a='mm',w='SemiBold');p.tx(W_/2,y+25,line,13.5,a='mm',c=h(p.t['dim']))
def out(p,name): p.im.convert('RGB').save(f'{W}/{name}.png');print(name,getattr(p,'step',''))
if __name__=='__main__':
    only=sys.argv[2:]
    want=lambda n:not only or n in only
    W_,H_,k=1344,760,7
    ALL='6 partes, 16 compases'
    for th in('night','paper'):
        f=lambda n:f'{W}/{th}-{n}.png'
        N=lambda n:f'partitura2-{n}-{th}'
        if want('caja'):
            p=pane(th,f('sel'),k,W_,H_,sel=SEL,box_=(2,4,2),play=2400,right='25 notas en 3 pistas');out(p,N('caja'))
        if want('elegidas'):
            p=pane(th,f('sel'),k,W_,H_,sel=SEL,play=2400,right='25 notas en 3 pistas');out(p,N('elegidas'))
        if want('mover'):
            p=pane(th,f('moved'),k,W_,H_,sel=MOV,play=2400,right='8 notas en 3 pistas',ghost=f('was'))
            b=p.heads[3018][0];x,y=p.X(b[2]),p.Y(b[3]);s=p.sy[0]
            y1=clear(Image.open(f('moved')),k,p.Y(s['staves'][2]+4)-40,p.Y(s['staves'][3])-40,x-10,x+110)+40
            pointer(p,x-3,y-2);tip(p,x+4,y1-12.5,['+4 semitonos'],h_=24);out(p,N('mover'))
        if want('fuente'):
            p=pane(th,f('all'),k,W_,H_,play=2400,open_='src',right=ALL);x=p.pos['src']
            menu(p,x,30,258,[('head','Carpeta'),('f*','Cuerdas y piano','6 pistas',COL[0]),('f','Maderas','5 pistas','45a8d0'),('f','Metales','4 pistas','d9b23c'),('f','Percusión','1 pista','8f6fd6'),('note','1 batería no se muestra'),'-',('head','Orden de las partes'),('r*','El de la canción'),('r','El de una orquesta')])
            pointer(p,p.note[0]+196,p.note[1]+8)
            tip(p,x+266,p.note[1]-3,['Una batería se escribe en un pentagrama de percusión,','que Cantus todavía no dibuja. Se sigue oyendo.']);out(p,N('fuente'))
        if want('parte'):
            p=pane(th,f('all'),k,W_,H_,play=2400,open_='part',part=('Violas',COL[2]),active=2,right=ALL)
            menu(p,p.pos['part'],30,268,[('head','Violas'),('v','Clave','Do en 3.ª'),('v','Pentagramas','Uno'),('v','Altura escrita','Sonidos reales'),('v','Ritmo escrito en','Automático'),('n','Nombre','Violas'),('c*','Dinámicas por velocidad'),'-',('head','Ir a otra parte')]+[('f*' if i==2 else 'f',n,'',COL[i]) for i,n in enumerate(['Violines I','Violines II','Violas','Violonchelos','Contrabajos','Piano'])]);out(p,N('parte'))
        if want('estrecha'):
            p=pane(th,f('narrow'),k,620,H_,play=2400,right=ALL);out(p,N('estrecha'))
        if want('estrecha-menu'):
            p=pane(th,f('narrow'),k,620,H_,play=2400,open_='src',right=ALL)
            menu(p,p.pos['src'],30,258,[('head','Mostrar'),('r','Pista'),('r','Selección'),('r*','Carpeta'),('r','Canción'),'-',('head','Carpeta'),('f*','Cuerdas y piano','6 pistas',COL[0]),('f','Maderas','5 pistas','45a8d0'),('f','Metales','4 pistas','d9b23c'),('f','Percusión','1 pista','8f6fd6'),('note','1 batería no se muestra'),'-',('head','Orden de las partes'),('r*','El de la canción'),('r','El de una orquesta')]);out(p,N('estrecha-menu'))
        if want('orquesta-50'):
            p=pane(th,f('orq50'),3.5,W_,H_,src=('Orquesta',True),part=('Flautas',OC[1]),active=1,counts=ON,cols=OC,play=2400,right='19 partes, 16 compases',size='50 %',top=36);out(p,N('orquesta-50'))
        if want('largos'):
            p=pane(th,f('long'),k,W_,H_,cell=1.75,part=('Violines primeros con sordina…',COL[0]),play=2400,right=ALL);out(p,N('nombres-largos'))
        for n,sc in(('orquesta',0),('orquesta-bajada',700)):
            if not want(n): continue
            p=pane(th,f('orq'),k,W_,H_,src=('Orquesta',True),part=('Flautas',OC[1]) if not sc else ('Trompetas',OC[9]),active=1 if not sc else 9,counts=ON,cols=OC,play=2400,right='19 partes, 16 compases',scroll=sc,follow=False)
            if sc:
                # The bar numbers of the system in view, over its bars, once its top is out of sight.
                s=p.sy[0];p.d.rectangle([0,28*S,W_*S,46*S],fill=h(p.t['well']));p.d.line([(0,46*S),(W_*S,46*S)],fill=h(p.t['dim'],110),width=1)
                bl=[10+q for q in barlines(Image.open(f('orq')),s,k)]
                for i,b in enumerate(s['bars']):
                    x=p.X(s['x0']) if i==0 else min(bl,key=lambda q:abs(q-p.X(x_of(s,b)-1.4)))
                    p.d.line([(x*S,40*S),(x*S,46*S)],fill=h(p.t['dim'],160),width=S);p.tx(x+5,38,str(i+1),11.5,c=h(p.t['dim']))
                p.tx(p.X(s['x0'])-19,38,'Compás',11.5,a='rm',c=h(p.t['dim']))
            out(p,N(n))
        if want('vacia'):
            p=P(W_,H_,th);p.pos=bar(p,W_,1,('Ninguna pista',False),None,'')
            middle(p,W_,H_,'No hay pistas elegidas','Elige una en el arreglo; con Ctrl+clic sumas otras, y aquí se leen juntas.');out(p,N('seleccion-vacia'))
        if want('preparando'):
            p=skeleton(th,f('orq'),k,W_,H_,ORQ,ON,OC)
            p.pos=bar(p,W_,2,('Orquesta',True),('Flautín',OC[0]),'Dibujando 19 partes…');out(p,N('preparando'))
        if want('barra'):
            q=[1344,1040,900,780,620,470];p=P(1344,len(q)*50+16,th)
            for i,w in enumerate(q):
                b=P(w,29,th);bar(b,w,2,('Cuerdas y piano',True),('Violines I',COL[0]),ALL)
                p.im.paste(b.im,(0,(i*50+20)*S));p.d=ImageDraw.Draw(p.im);p.tx(6,i*50+11,f'{w} puntos',11.5,c=h(p.t['dim']))
            out(p,N('barra'))
