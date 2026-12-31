"""draw.py <theme|all> [main] [roll] [std]: real pictures in shots/. std: the songs' own track colours."""
import sys,os
from run import *
import themes
BOARD=dict(amber=0xEBB64D,blue=0x86B6F2,green=0xA3D277,violet=0xB99AF5,teal=0x4FC6C0,pink=0xEC9AC6)
DEMO=dict(ruby='E06A3A',amber='E88A3C',topaz='E6B048',pink2='D95D5D',violet='8A5CD6',teal='4FA3C7',green='5CB86E',pink='C96F9E',blue='4A8FD8',k='D8C04A')
def patches_main(tr):
    f=lambda h:int(h.strip('#'),16)
    return [(v.to_bytes(4,'little'),f(tr[k]).to_bytes(4,'little')) for k,v in BOARD.items()]
def patches_roll(tr):
    m=dict(ruby='ruby',amber='amber',topaz='topaz',pink2='pink',violet='violet',teal='blue',green='green',pink='pink',blue='teal',k='topaz')
    return [(bytes.fromhex(v)+b'\0',bytes.fromhex(tr[m[k]].strip('#'))+b'\0',0x601000) for k,v in DEMO.items()]
def go(name,what,std=False,T=None,suffix=''):
    T=T or (dict(CALM,dark=True,form=(4,1,1,1,1),tracks={}) if name=='calm' else themes.ALL[name]()); form=(T['form'][0],)+tuple(T['form'][1:]); sfx=('-std' if std else '')+suffix
    dark=T['dark']; old=CALM if dark else PAPER
    if what=='main':
        shoot(E1,['tmp','--look='+('calm' if dark else 'paper'),'9'],T,form,patches=() if std else patches_main(T['tracks']),old=old)
        os.replace(f'tmp/mezclador-auto-9-{"calm" if dark else "paper"}.png',f'shots/{name}-main{sfx}.png')
    elif what in ('dialog','picker'):
        import glob
        shoot(E2,['tmp','--lang=es','--zoom=1']+(['--theme=slate_lapis_calm'] if dark else ['--paper'])+[what],T,form,patches=[],old=old)
        g=max(glob.glob(f'tmp/{what}*.png'),key=os.path.getmtime); os.replace(g,f'shots/{name}-{what}.png')
    elif what=='x2':
        import glob
        os.environ.update(CANTUS_SHOT_W='3840',CANTUS_SHOT_H='2160')
        a=['tmp','--lang=es','--zoom=2']+(['--theme=slate_lapis_calm'] if dark else ['--paper'])+['mixer']
        shoot(E2,a,T,form,patches=[] if std or not T['tracks'] else patches_roll(T['tracks']),old=old)
        g=max(glob.glob('tmp/mixer*.png'),key=os.path.getmtime); os.replace(g,f'shots/{name}-x2{sfx}.png')
        for k in ('CANTUS_SHOT_W','CANTUS_SHOT_H'): del os.environ[k]
    else:
        import run
        p=[(b'chor',b'acor',0x60000)]+([] if std or not T['tracks'] else patches_roll(T['tracks']))
        a=['tmp','--lang=es','--zoom=1']+(['--theme=slate_lapis_calm'] if dark else ['--paper'])+['pianoroll']
        shoot(E2,a,T,form,patches=p,old=old)
        import glob
        g=max(glob.glob('tmp/pianoroll*.png'),key=os.path.getmtime); os.replace(g,f'shots/{name}-roll{sfx}.png')
if __name__=='__main__':
    n=sys.argv[1]; w=[x for x in sys.argv[2:] if x!='std'] or ['main','roll']
    for t in (themes.ALL if n=='all' else n.split(',')):
        for x in w:
            print(t,x,flush=True); go(t,x,'std' in sys.argv)
