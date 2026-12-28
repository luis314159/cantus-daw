import numpy as np,quiet,themes
from PIL import Image
from col import th,hx,cr
A='../a203e-theme/first/'
for n in themes.ALL:
    r=np.asarray(Image.open(A+f'song-{n}.png').convert('RGB'),float)[183:496,1097:1562]
    t=themes.ALL[n](); g=np.array(hx(th(t['row_white']))[:3])/255
    q=quiet.place(n,1317/1.25,313/1.25,844/1.25,1.25,g)[:313,846:1311]*255
    d=np.abs(r-q).mean(2); L=lambda a:a.mean(2)
    c=np.corrcoef(L(r).ravel(),L(q[:r.shape[0],:r.shape[1]]).ravel())[0,1]
    print(n,'mean diff %.1f of 255, correlation %.3f, mean real %.1f ref %.1f'%(d.mean(),c,r.mean(),q.mean()))
for n,v in dict(vitral='#ffd79a',obsidiana='#ffcc4d',talavera='#ffd333',aurora='#7dffc4',neon='#e4ff5e').items():
    t=themes.ALL[n](); f=hx(v); print(n,v,'rows',[round(cr(f,hx(th(t[k]))),2) for k in ('row_white','row_black')],'dark name',round(cr(f,hx('#0c0e14')),2),'text',round(cr(f,hx(th(t['text']))),2),'ring',round(cr(f,hx(th(t['selection']))),2))
S=[]
for n,v,sel in (('vitral','#ffd79a',(191,212,171)),('obsidiana','#ffcc4d',(172,191,126)),('talavera','#ffd333',(91,81,14)),('aurora','#7dffc4',(95,229,201)),('neon','#e4ff5e',(144,244,171))):
    im=np.asarray(Image.open(A+f'pianoroll-{n}.png').convert('RGB'),float)[640:950,80:1000].copy(); s=np.array(sel,float); f=np.array(hx(v)[:3],float)
    m=np.abs(im-s).max(2)<3
    if n=='talavera':       # light name -> ink
        box=np.zeros(m.shape,bool); 
        for y in range(m.shape[0]):
            x=np.where(m[y])[0]
            if len(x)>150: box[y,x.min():x.max()+1]=1
        lum=im.mean(2); a=np.clip((lum-62)/(235-62),0,1)[...,None]; ink=np.array(hx(th(themes.talavera()['text']))[:3],float); im=np.where(box[...,None],f*(1-a)+ink*a,im)
    else: im[m]=f
    S.append(im)
Image.fromarray(np.vstack(S).clip(0,255).astype(np.uint8)).save('tmp/sel-new.png')
