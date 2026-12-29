"""The Score pane as a conductor's score: the real engraving (conductor_png) under painted chrome."""
import sys,json,re
from PIL import Image,ImageDraw,ImageFont,ImageFilter
W=sys.argv[1]           # work folder
import os;F=os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../../crates/cantus-ui/assets/fonts/')
S=2
T={'night':dict(bar0='1f376b',bar1='1a2f5e',line='061332',well='0c1a3c',field='061332',fedge='1d3060',text='e9edf6',dim='9fb0d6',accent='7d9ff5',on='33508f',play='f0b445',menu='13244d',medge='34508c',sel='8fb4ff',chev='c7d2ec',ink='e4e9f4'),
   'paper':dict(bar0='dfe5f8',bar1='d9e0f6',line='a9b7e6',well='f7f9fe',field='c8d1ef',fedge='a9b7e6',text='1b2436',dim='4a5a86',accent='2448b0',on='f4f6fd',play='b06a10',menu='edf1fc',medge='97a8dd',sel='1f49d6',chev='33416b',ink='161d2b')}
COL=['e0658f','d9596b','e08a3c','d9b23c','8f6fd6','45a8d0']
h=lambda s,a=255:tuple(int(s[i:i+2],16) for i in(0,2,4))+(a,)
def font(sz,w='Medium'): return ImageFont.truetype(F+f'BarlowSemiCondensed-{w}.ttf',int(sz*S))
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
    def div(s,x): s.d.line([(x*S,6*S),(x*S,22*S)],fill=h(s.t['dim'],110),width=1);return x
def read(m):
    sy=[];heads={}
    for l in open(m):
        k,r=l.split(' ',1)
        if k=='system': sy.append(dict(zip(['x0','x1','top','bottom'],map(float,r.split()))))
        elif k=='staves': sy[-1]['staves']=json.loads(r)
        elif k=='ticks': sy[-1]['ticks']=[tuple(map(float,q)) for q in re.findall(r'\((-?\d+), ([-\d.]+)\)',r)]
        elif k=='head': i,b=r.split(' ',1);heads.setdefault(int(i),[]).append(json.loads(b))
    return sy,heads
def x_of(s,t):
    a=None
    for q in s['ticks']:
        if q[0]>t: return a[1]+(q[1]-a[1])*(t-a[0])/(q[0]-a[0]) if a else q[1]
        a=q
    return a[1]
def bar(p,W_,mode,src,part,layout,right,open_=None):
    for y in range(28*S):
        f=y/(28*S);a,b=h(p.t['bar0']),h(p.t['bar1']);p.d.line([(0,y),(W_*S,y)],fill=tuple(int(a[i]*(1-f)+b[i]*f) for i in range(3))+(255,))
    p.d.line([(0,28*S),(W_*S,28*S)],fill=h(p.t['line']),width=S)
    pos={}
    x=12+p.tx(12,14,'Partitura',14,w='SemiBold')+12
    x=p.seg(x,['Pista','Selección','Carpeta','Canción'],mode)+6
    pos['src']=x;x=p.field(x,src[0],pre=None,folder=src[1],open_=open_=='src')+9
    x=p.div(x)+9;pos['part']=x
    x=p.field(x,part[0],chip=part[1],pre='Parte',open_=open_=='part')+9
    x=p.div(x)+9;
    x=p.led(x,'Seguir',True)+4
    for c in '−+': p.rr(x,4,20,20,h(p.t['field']),h(p.t['fedge']));p.tx(x+10,13.5,c,14,a='mm');x+=24
    x=p.field(x,'Archivos')
    p.tx(W_-12,14,right,a='rm',c=h(p.t['text']));return pos
def menu(p,x,y,w,rows):
    H=sum(9 if r=='-' else 24 for r in rows)+10
    l=Image.new('RGBA',p.im.size,(0,0,0,0));ImageDraw.Draw(l).rounded_rectangle([x*S,(y+4)*S,(x+w)*S,(y+H+4)*S],5*S,fill=(0,0,0,110));p.im.alpha_composite(l.filter(ImageFilter.GaussianBlur(8*S)));p.d=ImageDraw.Draw(p.im)
    p.rr(x,y,w,H,h(p.t['menu']),h(p.t['medge']),r=5);cy=y+5
    for r in rows:
        if r=='-': p.d.line([((x+8)*S,(cy+4)*S),((x+w-8)*S,(cy+4)*S)],fill=h(p.t['dim'],80),width=1);cy+=9;continue
        kind,label=r[0],r[1];extra=r[2] if len(r)>2 else ''
        if kind=='head': p.tx(x+12,cy+13,label,11.5,c=h(p.t['dim']),w='SemiBold');cy+=24;continue
        on=kind.endswith('*')
        if on and kind[0] in 'fv': p.rr(x+4,cy+1,w-8,22,h('c5d1f4') if p.t is T['paper'] else h('27437f'),r=3)
        tx=x+30
        if kind[0]=='r':
            c=h(p.t['accent' if on else 'dim']);p.d.ellipse([(x+12)*S,(cy+7.5)*S,(x+21)*S,(cy+16.5)*S],outline=c,width=int(1.3*S))
            if on:p.d.ellipse([(x+14.5)*S,(cy+10)*S,(x+18.5)*S,(cy+14)*S],fill=c)
        if kind[0]=='c':
            c=h(p.t['accent' if on else 'dim']);p.rr(x+12,cy+7.5,9,9,None,c,r=2)
            if on:p.d.line([((x+13.8)*S,(cy+12)*S),((x+16)*S,(cy+14.2)*S),((x+19.6)*S,(cy+9.6)*S)],fill=c,width=int(1.6*S))
        if kind[0]=='f': p.rr(x+13,cy+7,3.5,10,h(r[3]),r=1.5);tx=x+26
        if kind[0] in 'vn': tx=x+12
        if kind[0]=='n': p.rr(x+w-128,cy+2.5,120,19,h(p.t['field']),h(p.t['fedge']));p.tx(x+w-120,cy+12.5,extra);extra=''
        p.tx(tx,cy+12.5,label,w='SemiBold' if on and kind[0]=='f' else 'Medium')
        if extra: p.tx(x+w-(24 if kind[0]=='v' else 12),cy+12.5,extra,a='rm',c=h(p.t['text' if kind[0]=='v' else 'dim']))
        if kind[0]=='v': p.chev(x+w-14,cy+12.5)
        cy+=24
def pane(theme,out,png,k,W_,H_,sel=None,marq=None,play=None,open_=None,layout='Sistemas',src=('Cuerdas y piano',True),mode=2,right='416 compases',active=0,scroll=0,strip=False):
    p=P(W_,H_,theme);t=p.t;sy,heads=read(png+'.map.txt');ox,oy=20,40-scroll
    e=Image.open(png).convert('RGBA');X=lambda v:ox+v*k;Y=lambda v:oy+v*k
    for s in sy:
        ends=s['staves']+[s['bottom']]
        groups=[[y] for y in s['staves'][:5]]+[s['staves'][5:]]
        for i,g in enumerate(groups):
            a,b=Y(g[0]),Y(g[-1]+4)
            if i==active: p.over(lambda d:d.rounded_rectangle([5*S,(a-1.6*k)*S,(W_-8)*S,(b+1.6*k)*S],4*S,fill=h(t['accent'],26 if theme=='night' else 22)))
            p.rr(7,a,3 if i!=active else 4,b-a,h(COL[i],255 if i==active else 215),r=1.5)
    if sel:
        def halo(d):
            for i,bs in heads.items():
                if any(a<=i<=b for a,b in sel):
                    for b in bs: d.ellipse([(X(b[0])-3)*S,(Y(b[1])-2.5)*S,(X(b[2])+3)*S,(Y(b[3])+2.5)*S],fill=h(t['sel'],70 if theme=='night' else 52))
        p.over(halo)
    p.im.alpha_composite(e,(int(ox*S),int(max(oy,0)*S)),(0,int(max(-oy,0)*S)));p.d=ImageDraw.Draw(p.im)
    if play is not None:
        for s in sy:
            if s['ticks'][0][0]<=play<s['ticks'][-1][0]:
                x=X(x_of(s,play));a,b=Y(s['top']-2.4),Y(s['bottom']+1.5)
                p.d.line([(x*S,a*S),(x*S,b*S)],fill=h(t['play']),width=int(1.5*S));p.d.polygon([((x-4.5)*S,(a-5)*S),((x+4.5)*S,(a-5)*S),(x*S,(a+1)*S)],fill=h(t['play']))
    if marq:
        x0,y0,x1,y1=marq(sy[0],X,Y)
        p.over(lambda d:d.rectangle([x0*S,y0*S,x1*S,y1*S],fill=h(t['accent'],24),outline=h(t['accent'],220),width=int(1.2*S)))
        c=[(0,0),(0,15.5),(3.8,12.2),(6.4,18),(8.8,16.9),(6.3,11.3),(11.2,11)]
        q=[((x1+a)*S,(y1+b)*S) for a,b in c];p.d.polygon(q,fill=(255,255,255,255));p.d.line(q+[q[0]],fill=(15,20,35,255),width=S)
    # scroll bar
    p.rr(W_-6,34,4,(H_-40)*.62,h(t['dim'],120),r=2)
    pos=bar(p,W_,mode,src,('Violines I',COL[0]) if active==0 else ('Violas',COL[2]),layout,right,open_)
    p.menu=lambda *a:menu(p,*a);return p,pos
if __name__=='__main__':
    B=3840;W_,H_,k=1344,760,6.5
    # a box over beats 1-2 of bar 3 on the upper three staves
    ids=[(1006,1006),(2004,2004),(3016,3019)]
    m=lambda s,X,Y:(X(x_of(s,2*B))-9,Y(s['staves'][0]-3.2),X(x_of(s,2*B+1440))+19,Y(s['staves'][2]+7.6))
    for th in('night','paper'):
        p,pos=pane(th,None,f'{W}/{th}-sel.png',k,W_,H_,sel=ids,marq=m,play=2400,right='6 notas en 3 pistas')
        p.im.convert('RGB').save(f'{W}/partitura-director-{th}.png')
        for op in('src','part'):
            p,pos=pane(th,None,f'{W}/{th}.png',k,W_,H_,play=2400,open_=op,right='6 partes · 16 compases',active=0 if op=='src' else 2)
            if op=='src': menu(p,pos['src'],30,236,[('head','Carpeta'),('f*','Cuerdas y piano','6 pistas',COL[0]),('f','Maderas','5 pistas','45a8d0'),('f','Metales','4 pistas','d9b23c'),('f','Percusión','3 pistas','8f6fd6'),'-',('head','Orden de las partes'),('r*','El de la canción'),('r','El de una orquesta')])
            else: menu(p,pos['part'],30,236,[('head','Violas'),('v','Clave','Do en 3.ª'),('v','Pentagramas','Uno'),('v','Altura escrita','De concierto'),('v','Leer en','Auto'),('n','Nombre','Violas'),('c*','Dinámicas por velocidad'),'-',('head','Ir a otra parte')]+[('f*' if i==2 else 'f',n,'',COL[i]) for i,n in enumerate(['Violines I','Violines II','Violas','Violonchelos','Contrabajos','Piano'])])
            p.im.convert('RGB').save(f'{W}/partitura-director-{"fuente" if op=="src" else "parte"}-{th}.png')
