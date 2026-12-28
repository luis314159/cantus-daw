"""Our SVGs drawn by an independent renderer (Edge, headless), with alpha. edge.render(path,w,h) -> RGBA array"""
import subprocess,os,numpy as np
from PIL import Image
E='C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe'
def render(p,w,h):
    H=os.path.abspath('tmp/r.html').replace('\\','/'); O=os.path.abspath('tmp/r.png').replace('\\','/'); src='file:///'+os.path.abspath(p).replace('\\','/')
    open(H,'w').write(f'<body style="margin:0;background:transparent;overflow:hidden"><img src="{src}" style="width:{w}px;height:{h}px;display:block"></body>')
    if os.path.exists(O): os.remove(O)
    subprocess.run([E,'--headless=new','--disable-gpu','--hide-scrollbars','--force-device-scale-factor=1','--default-background-color=00000000',f'--window-size={max(w,600)},{max(h,400)}',f'--user-data-dir={os.path.abspath("tmp/edge")}',f'--screenshot={O}','file:///'+H],timeout=90,capture_output=True)
    return np.asarray(Image.open(O).convert('RGBA').crop((0,0,w,h)))
if __name__=='__main__':
    a=render('light/obsidiana.svg',1356,340); Image.alpha_composite(Image.new('RGBA',(1356,340),(12,10,8,255)),Image.fromarray(a)).save('tmp/e1.png')
    a=render('light/talavera.svg',576,576); Image.alpha_composite(Image.new('RGBA',(576,576),(250,248,243,255)),Image.fromarray(a)).save('tmp/e2.png'); print(a[...,3].max())
