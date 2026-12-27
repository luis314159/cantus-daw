"""Each theme as a file the program imports (Theme JSON, kit::appearance::import_theme), and its track palette beside it."""
import json,os,themes
from toks import FIELDS,KEY
from col import th,ok
NAMES=dict(vitral='Stained Glass',obsidiana='Obsidian & Marigold',talavera='Talavera',aurora='Aurora',neon='Neon Rain')
FROM=dict(ink='ink',panel='panel',panel_raised='panel_raised',grid='grid',grid_strong='grid_strong',grid_bar='grid_bar',text='text',text_dim='text_dim',accent='brand',accent_bright='brand_bright',
  focus='focus',shadow='shadow',selection='selection',danger='danger',ok='led',black_key='key_black',white_key='key_white',row_black='row_black',row_white='row_white',meter_low='meter_low',meter_high='meter_high',meter_clip='meter_clip')
ORDER='amber teal violet green ruby topaz blue pink'.split()                    # the order of cantus_core::Color::PALETTE, hue by hue
SELECTED=dict(vitral='#ffd79a',obsidiana='#ffcc4d',talavera='#ffd333',aurora='#7dffc4',neon='#e4ff5e')
def theme(n):
    t=themes.ALL[n](); r,ro,de,den,tx=t['form']
    o=dict(name=NAMES[n],dark=t['dark'],corner_radius=round(r/ro)); o.update({k:th(t[v]) for k,v in FROM.items()})
    o['kit']={KEY[f]:th(t[f]) for f in sorted(FIELDS,key=lambda f:KEY[f])}
    if n=='vitral': o['kit']['surface.top_bar']=th(ok(*themes.RUBY))        # absent elsewhere: it follows the toolbar
    if n in SELECTED: o['kit']['editor.note_selected']=SELECTED[n]        # absent elsewhere: worked out from the note's own colour
    if n=='talavera': o['kit']['mixer.strip_chosen']='#fbe7a6'      # absent elsewhere: the desk's own rule
    o['light']=n; o['tracks']=[t['tracks'][k] for k in ORDER]
    o['form']=dict(depth=float(de),roundness=float(ro),density='Normal',text_size=float(tx))
    o['system']=dict(face='Barlow',keys='Recessed',cables='Flow',clips='Coloured' if t['dark'] else 'Veiled'); return o,t['tracks']
if __name__=='__main__':
    os.makedirs('files',exist_ok=True); tr={}
    for n in themes.ALL:
        o,tr[n]=theme(n); json.dump(o,open(f'files/{n}.json','w',newline='\n'),indent=1); print(n,len(o['kit']))
    json.dump(tr,open('files/track-palettes.json','w',newline='\n'),indent=1)
