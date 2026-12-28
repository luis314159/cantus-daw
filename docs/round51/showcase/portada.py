import json,base64,io,os
from PIL import Image
S='C:/Users/luis1/AppData/Local/Temp/claude/s/882051495305/scratchpad/'
W='F:/projects/daw-r51-showcase/web/'
O='C:/projects/winds-archive/pagina-borrador/'; os.makedirs(O,exist_ok=True)
def uri(im,w,q=84):
    im=im.convert('RGB')
    if im.width>w: im=im.resize((w,round(im.height*w/im.width)),Image.LANCZOS)
    b=io.BytesIO(); im.save(b,'WEBP',quality=q,method=6); return 'data:image/webp;base64,'+base64.b64encode(b.getvalue()).decode()
def face(p):
    im=Image.open(S+p+'.png'); f=json.load(open(S+p+'.map.json',encoding='utf8'))['focus']; return im.crop(f)
F=[('arca','facesb/r2c/night/dev-arca-bass-es-200','Arca','Amplificador','Cada válvula brilla según lo que está trabajando. La caja y el micrófono se mueven, y la curva dice qué cambia.','Amplifier','Each valve glows with the work it is doing. Move the cabinet and the microphone, and the curve says what changed.'),
('chorda','facesb/r7c/night/dev-chorda-es-200','Chorda','Piano de cola modelado','Abre la tapa, elige la sala y mueve los micrófonos. También toca pianos grabados.','Modelled grand piano','Open the lid, choose the room, move the microphones. It plays recorded pianos too.'),
('cedo','facesb/r2c/night/dev-cedo-sidechain-es-200','Cedo','Ducker','Una máquina que se agacha con cada golpe del bombo. Lo que ves moverse es lo que baja el volumen.','Ducker','A machine that bows at every hit of the kick. What you see move is the volume going down.'),
('caelum','facesb/r2c/night/dev-caelum-es-200','Caelum','Reverb shimmer','El cielo es la cola de la reverb tal como se mide: cada banda, una octava que sube.','Shimmer reverb','The sky is the reverb’s tail as measured: each band an octave on its way up.'),
('tympanum','b10/disp/night/dev-tympanum-es-200','Tympanum','Batería acústica','Un baterista con micrófonos que mueves tú.','Acoustic drummer','A drummer with microphones you move.'),
('vetus','facesb/r2c/night/dev-vetus-es-200','Vetus','Lo-fi','Gira el año y la cinta envejece: el tono, el ruido y lo que se pierde, a la vista.','Lo-fi','Turn the year and the tape ages: the pitch, the noise and what is lost, in plain sight.'),
('vinculum','facesb/r7c/night/dev-vinculum-opto-es-200','Vinculum','Compresor de bus','Las agujas marcan lo que hace el motor. Abajo está la pieza que comprime.','Bus compressor','The needles show what the engine does. Below them is the part that compresses.'),
('arcus','facesb/r8d/night/dev-arcus-es-200','Arcus','Cuerdas con arco','Violín, viola, violonchelo y contrabajo, tocados por la física del arco.','Bowed strings','Violin, viola, cello and double bass, played by the physics of the bow.')]
T=[('tema-1-vitral','Vitral','Stained glass'),('tema-2-obsidiana-y-cempasuchil','Obsidiana y cempasúchil','Obsidian and marigold'),('tema-3-talavera','Talavera','Talavera'),('tema-4-aurora','Aurora','Aurora'),('tema-5-neon-bajo-la-lluvia','Neón bajo la lluvia','Neon in the rain')]
faces=[]
for id,p,n,ke,te,kn,tn in F:
    im=face(p); r=im.width/im.height
    faces.append(dict(id=id,n=n,k=[ke,kn],t=[te,tn],big=uri(im,1560),th=uri(im,300,78),w=im.width,h=im.height)); print(id,im.size,round(r,2))
themes=[]
for f,e,n in T:
    im=Image.open('C:/projects/winds-archive/plugins-ahora/'+f+'.png').crop((250,54,1568,514)); themes.append(dict(n=[e,n],src=uri(im,1000,82)))
font=lambda n:'data:font/woff2;base64,'+base64.b64encode(open(W+'assets/fonts/barlow-semi-condensed-%s.woff2'%n,'rb').read()).decode()
logo=open(W+'assets/logo-48.svg',encoding='utf8').read()
h=open('C:/Users/luis1/AppData/Local/Temp/claude/s/962212058923/scratchpad/portada.tpl.html',encoding='utf8').read()
h=h.replace('@@PROG@@',uri(Image.open(W+'assets/program/cantus-es.webp'),1600,80)).replace('@@FACES@@',json.dumps(faces,ensure_ascii=False)).replace('@@THEMES@@',json.dumps(themes,ensure_ascii=False)).replace('@@LOGO@@',logo).replace('@@HERO@@',faces[0]['big'])
for n in ('light','regular','medium','semibold'): h=h.replace('@@F_%s@@'%n,font(n))
open(O+'portada-borrador.html','w',encoding='utf8').write(h); print(len(h)//1024,'KB')
