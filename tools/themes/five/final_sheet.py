"""The comparison sheets: today's default beside the new themes."""
import sys,glob
from PIL import Image,ImageDraw,ImageFont
import themes
from col import th
FT=sys.argv[1]; f=lambda s,w='SemiBold':ImageFont.truetype(glob.glob(FT.replace('*',w))[0],s)
T=dict(vitral=('Vitral','El rosetón: vidrio rubí y cobalto entre plomos negros, y el sol que cae por él'),
 obsidiana=('Obsidiana y cempasúchil','Vidrio negro volcánico, naranja de cempasúchil y papel picado a la luz de las velas'),
 talavera=('Talavera','Porcelana blanca y cobalto, con el amarillo de los azulejos de Puebla'),
 aurora=('Aurora','La noche polar: colores fríos y una cortina de luz lenta'),
 neon=('Neón bajo la lluvia','Asfalto mojado casi negro y pocos letreros encendidos, muy nítidos'))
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
if __name__=='__main__':
    L=list(themes.ALL)
    make(L[:3],'light',2,1440,'out/hoja-primeros-tres.png','Temas nuevos de Cantus: los primeros tres, junto al de hoy')
    make(L,'light',3,1280,'out/hoja-cinco.png','Cinco temas nuevos de Cantus, junto al de hoy')
    make(L,'roll',3,1280,'out/hoja-cinco-pianoroll.png','Los cinco en el piano roll, donde se edita: sin luz de fondo')
