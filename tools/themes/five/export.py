"""Each theme as a file the program imports (Theme JSON, kit::appearance::import_theme), and its track palette beside it."""
import json,os,themes
from toks import FIELDS,KEY
from col import th,ok
NAMES=dict(vitral='Vitral',obsidiana='Obsidiana',talavera='Talavera',aurora='Aurora',neon='Neon')
FROM=dict(ink='ink',panel='panel',panel_raised='panel_raised',grid='grid',grid_strong='grid_strong',grid_bar='grid_bar',text='text',text_dim='text_dim',accent='brand',accent_bright='brand_bright',
  focus='focus',shadow='shadow',selection='selection',danger='danger',ok='led',black_key='key_black',white_key='key_white',row_black='row_black',row_white='row_white',meter_low='meter_low',meter_high='meter_high',meter_clip='meter_clip')
def theme(n):
    t=themes.ALL[n](); r,ro,de,den,tx=t['form']
    o=dict(name=NAMES[n],dark=t['dark'],corner_radius=round(r/ro)); o.update({k:th(t[v]) for k,v in FROM.items()})
    o['kit']={KEY[f]:th(t[f]) for f in sorted(FIELDS,key=lambda f:KEY[f])}
    o['kit']['surface.top_bar']=th(ok(*themes.RUBY) if n=='vitral' else t['toolbar'])
    o['form']=dict(depth=float(de),roundness=float(ro),density='Normal',text_size=float(tx))
    o['system']=dict(face='Barlow',keys='Recessed',cables='Flow',clips='Coloured' if t['dark'] else 'Veiled'); return o,t['tracks']
if __name__=='__main__':
    os.makedirs('files',exist_ok=True); tr={}
    for n in themes.ALL:
        o,tr[n]=theme(n); json.dump(o,open(f'files/{n}.json','w',newline='\n'),indent=1); print(n,len(o['kit']))
    json.dump(tr,open('files/track-palettes.json','w',newline='\n'),indent=1)
