"""The comparison sheets: today's default beside the new themes."""
import sys,glob
from PIL import Image,ImageDraw,ImageFont
import themes
from col import th
FT=sys.argv[1]; f=lambda s,w='SemiBold':ImageFont.truetype(glob.glob(FT.replace('*',w))[0],s)
T=dict(vitral=('Vitral','El rosetón: vidrio cobalto bajo una corona de rubí, plomos negros y el sol que cae por él'),
 obsidiana=('Obsidiana y cempasúchil','Vidrio negro volcánico, naranja de cempasúchil y papel picado a la luz de las velas'),
 talavera=('Talavera','Porcelana blanca y cobalto, con el amarillo de los azulejos de Puebla'),
 aurora=('Aurora','Noche polar: barras verde profundo sobre índigo, y una cortina de luz lenta'),
 neon=('Neón bajo la lluvia','La calle mojada: pocos letreros nítidos y su reflejo roto en el agua'))
def cell(img,name,line,sw,W,q):
    H=round(W*9/16); c=Image.new('RGB',(W,H+92*q//2),(17,18,21)); c.paste(Image.open(img).convert('RGB').resize((W,H),Image.LANCZOS),(0,0)); d=ImageDraw.Draw(c)
    d.text((4,H+10*q//2),name,font=f(17*q),fill=(244,244,246)); d.text((4,H+50*q//2),line,font=f(12*q,'Regular'),fill=(176,180,190))
    for i,h in enumerate(sw): d.rectangle((W-(len(sw)-i)*17*q,H+14*q//2,W-(len(sw)-i)*17*q+14*q,H+14*q//2+14*q),fill=tuple(int(h[j:j+2],16) for j in (1,3,5)))
    return c
def make(names,kind,cols,W,out,title,q=2,today=True):
    C=[]
    if today: C.append(cell(dict(light='base/mezclador-auto-9-calm.png',roll='shots/calm-roll.png')[kind],'Hoy: Slate Lapis Calm','El tema de fábrica actual, para comparar',[],W,q))
    for n in names:
        t=themes.ALL[n](); C.append(cell(f'shots/{n}-main-light.png' if kind=='light' else f'shots/{n}-{kind}.png',*T[n],list(t['tracks'].values()),W,q))
    g=16*q; h=C[0].height; rows=-(-len(C)//cols); S=Image.new('RGB',(cols*W+(cols+1)*g,60*q//1+rows*(h+g)),(17,18,21)); d=ImageDraw.Draw(S)
    d.text((g,14*q),title,font=f(22*q),fill=(244,244,246))
    for i,c in enumerate(C): S.paste(c,(g+(i%cols)*(W+g),58*q+(i//cols)*(h+g)))
    S.save(out,optimize=True); print(out,S.size)
def pair(rows,W,out,title,q=2):
    g=16*q; C=[[cell(p,a,b,[],W,q) for p,a,b in r] for r in rows]; h=C[0][0].height; S=Image.new('RGB',(len(rows[0])*W+(len(rows[0])+1)*g,60*q+len(rows)*(h+g)),(17,18,21)); d=ImageDraw.Draw(S); d.text((g,14*q),title,font=f(22*q),fill=(244,244,246))
    for j,r in enumerate(C):
        for i,c in enumerate(r): S.paste(c,(g+i*(W+g),58*q+j*(h+g)))
    S.save(out,optimize=True); print(out,S.size)
if __name__=='__main__':
    pair([[(f'before/{n}-main-light.png',T[n][0]+': antes',''),(f'shots/{n}-main-light.png',T[n][0]+': ahora',T[n][1])] for n in ('neon','aurora','vitral')],1440,'out/hoja-antes-ahora.png','Segunda pasada: antes y ahora')
    pair([[('tmp/vitral-A-light.png','A: rubí más profundo en las dos barras','El rubí llega también a las herramientas y a la regla'),('shots/vitral-main-light.png','B: rubí solo en la barra superior','Herramientas y regla en cobalto: mi elección')],[('tmp/vitral-A-roll.png','A en el piano roll',''),('shots/vitral-roll.png','B en el piano roll','')]],1440,'out/hoja-vitral-a-b.png','Vitral: dos maneras de llevar el rubí')
    L=list(themes.ALL)
    make(L[:3],'light',2,1440,'out/hoja-primeros-tres.png','Temas nuevos de Cantus: los primeros tres, junto al de hoy')
    make(L,'light',3,1280,'out/hoja-cinco.png','Cinco temas nuevos de Cantus, junto al de hoy')
    make(L,'roll',3,1280,'out/hoja-cinco-pianoroll.png','Los cinco en el piano roll, donde se edita: sin luz de fondo')
