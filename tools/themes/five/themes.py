"""The five directions: complete token sets. Planes are OKLCH, the rest hex."""
from col import *
import toks
W=(255,255,255,255); K=(0,0,0,255); CLEAR=(0,0,0,0)
def finish(t,dark):
    """What follows from the planes and inks by a rule; anything already set is kept."""
    s=t.setdefault
    s('panel_light',t['panel']); s('panel_raised',t['toolbar']); s('strip',t['toolbar']); s('deck',t['strip']); s('device_ground',t['ink'])
    s('value_pill',t['well']); s('value_pill_text',t['text']); s('header_cell',t['strip_selected']); s('label',t['text_dim'])
    s('menu',t['strip_selected']); s('menu_text',t['text']); s('menu_band',mix(t['deck_title'],t['menu'],.4)); s('step_odd',t['strip_selected'])
    pl=[t['deck'],t['panel'],t['strip'],t['toolbar']]
    s('edge',need(t['dimtone'],[t['deck']],3.3)); s('disabled',need(t['dimtone'],pl,3.05)); s('placeholder',need(t['dimtone'],pl,4.6))
    s('knob_track',need(t['dimtone'],[t['deck']],3.05)); s('knob_rim',t['knob_track'])
    s('brand',t['highlight']); s('focus',t['highlight']); s('selection',t['highlight']); s('step_odd_lit',t['highlight']); s('step_even_lit',t['brand_bright'])
    s('highlight_glyph',t['primary_ink']); s('highlight_band',t['brand_bright']); s('loop_edge',t['playhead']); s('fx_on',t['led']); s('knob_pointer',t['text'])
    s('text_select',mix(t['well'],t['selection'],.28)); s('light',W); s('dark_shade',K); s('glow',CLEAR); s('glow_cool',CLEAR); s('sheen',CLEAR)
    s('knob_body',t['strip_selected'])
    for k in ('auto','modulated','hue_source','hue_tone','hue_dynamics','hue_mod','hue_space','hue_output'):
        t[k]=need(t[k],[t['deck'],t['panel'],t['strip'],t['deck_title'],t['ink'],t['toolbar']],4.55)
    t.pop('dimtone'); t['dark']=dark
    return t
def hues(t,**k):
    for a,b in k.items(): t['hue_'+a]=hx(b)

RUBY=(.262,.080,14)   # Vitral's top bar: it needs its own token, `surface.top_bar`, absent = the toolbar's
def vitral(bars=(.262,.060,268)):
    # planes: the night in the lanes, the dawn in the bars
    t=dict(ink=ok(.150,.012,275),well=ok(.165,.030,268),meter_well=ok(.120,.012,275),row_black=ok(.152,.012,275),row_white=ok(.172,.016,272),
      panel=ok(.202,.044,268),toolbar=ok(*bars),strip=ok(.268,.078,270),strip_selected=ok(.375,.105,270),deck_title=ok(.300,.09,270),
      grid=ok(.195,.016,272),grid_strong=ok(.240,.020,272),grid_bar=ok(.335,.024,272),step_even=ok(.425,.105,270),
      menu=ok(.305,.085,270),menu_hover=ok(.45,.15,16),
      text=hx('#f7ece0'),text_dim=ok(.815,.030,70),dimtone=ok(.62,.06,290),
      highlight=hx('#ffcf87'),brand_bright=hx('#ffe6bd'),primary_ink=hx('#20101a'),playhead=hx('#ffd998'),readout=hx('#ffc978'),readout_soft=hx('#e2ab6c'),
      led=hx('#35d08a'),danger=hx('#ff5a66'),destructive=hx('#c22a44'),auto=hx('#c39bff'),modulated=hx('#ff86c0'),
      meter_low=hx('#27c98a'),meter_mid=hx('#b7d24a'),meter_high=hx('#ffb12e'),meter_clip=hx('#ff4258'),
      selection_tint=hx('#ffcf87',50),track_veil=al(ok(.172,.026,285),20),
      key_white=hx('#f1e4d4'),key_black=hx('#1b1420'),menu_text_hover=W,
      cap=ok(.36,.012,275),fcap_hi=hx('#8b8f9b'),fcap_mid=hx('#6b6f7a'),fcap_lo=hx('#2b2e37'),cap_hi=ok(.40,.014,275),cap_mid=ok(.27,.012,275),cap_lo=ok(.17,.010,275),
      sheen=hx('#ff8a4c',40),bevel=hx('#ffd9b0',34),bevel_shade=hx('#000000',84),inner_shadow=ok(.125,.02,290),lip=ok(.36,.06,300),specular=hx('#ffe9cf',44),drop=hx('#000000',110),shadow=hx('#05020a',160),scrim=hx('#0a0610',168))
    hues(t,source='#7fa6ff',tone='#34cdc6',dynamics='#ffb845',mod='#bd93ff',space='#ff86b0',output='#8fd86a')
    t=finish(t,True); t['form']=(2,.5,1,1,1)
    t['tracks']=dict(amber='#ffa626',ruby='#ff4d63',blue='#5b8cff',green='#2fcf86',violet='#b07bff',teal='#22c7d6',pink='#ff7fae',topaz='#f8e04a')
    return t
def obsidiana():
    t=dict(ink=ok(.125,.004,70),well=ok(.150,.004,70),meter_well=ok(.105,.004,70),row_black=ok(.128,.004,70),row_white=ok(.150,.005,70),
      panel=ok(.180,.005,60),toolbar=ok(.222,.006,55),strip=ok(.225,.006,55),strip_selected=ok(.325,.012,60),deck_title=ok(.255,.008,55),
      grid=ok(.180,.005,70),grid_strong=ok(.225,.006,70),grid_bar=ok(.325,.008,70),step_even=ok(.375,.012,60),
      menu=ok(.275,.009,60),menu_hover=ok(.46,.10,55),
      text=hx('#fbf3e6'),text_dim=ok(.79,.018,75),dimtone=ok(.60,.018,70),
      highlight=hx('#ff9d1e'),brand_bright=hx('#ffc566'),primary_ink=hx('#1c0d00'),playhead=hx('#ff3d9a'),readout=hx('#ffa62b'),readout_soft=hx('#e08a2e'),loop_edge=hx('#ff9d1e'),
      led=hx('#38d6a0'),danger=hx('#ff5548'),destructive=hx('#c4321f'),auto=hx('#c595ff'),modulated=hx('#ff74b6'),
      meter_low=hx('#f58a12'),meter_mid=hx('#ffb81f'),meter_high=hx('#ffe14d'),meter_clip=hx('#ff2f8e'),
      selection_tint=hx('#ff9d1e',40),track_veil=al(ok(.128,.004,70),20),
      key_white=hx('#f4e9d8'),key_black=hx('#141210'),menu_text_hover=W,
      cap=ok(.40,.012,60),fcap_hi=hx('#8d8278'),fcap_mid=hx('#70665d'),fcap_lo=hx('#38312b'),cap_hi=ok(.42,.012,60),cap_mid=ok(.27,.008,60),cap_lo=ok(.17,.005,60),
      sheen=hx('#fff1dc',30),bevel=hx('#ffe2b8',46),bevel_shade=hx('#000000',120),inner_shadow=ok(.08,.004,70),lip=ok(.33,.012,60),specular=hx('#fff6e6',70),drop=hx('#000000',140),shadow=hx('#000000',180),scrim=hx('#050302',176))
    hues(t,source='#6fb1ff',tone='#2fd0c4',dynamics='#ffae33',mod='#c08cff',space='#ff7ab8',output='#a7d94c')
    t=finish(t,True); t['form']=(3,.8,1,1,1)
    t['tracks']=dict(amber='#ff9a1f',ruby='#ff5a3c',blue='#5a9bff',green='#9ad93f',violet='#b573ff',teal='#1fcdbd',pink='#ff4fa3',topaz='#ffd23f')
    return t
def talavera():
    t=dict(ink=hx('#fffdf7'),well=hx('#dfe7f6'),meter_well=hx('#14307f'),row_black=hx('#f7f5ee'),row_white=hx('#fffdf7'),
      panel=hx('#faf7ee'),toolbar=hx('#e9eefa'),strip=hx('#eef1f8'),strip_selected=hx('#fbe7a6'),deck_title=hx('#dfe7f6'),
      grid=hx('#eceef2'),grid_strong=hx('#d5deef'),grid_bar=hx('#9fb4de'),step_even=hx('#c3d1ef'),step_odd=hx('#d5dff4'),
      menu=hx('#fffdf7'),menu_band=hx('#eef1f8'),menu_hover=hx('#1b3fa8'),header_cell=hx('#fffdf7'),
      text=hx('#0f2260'),text_dim=hx('#33477f'),dimtone=hx('#5a72b0'),
      highlight=hx('#1b3fa8'),brand_bright=hx('#2f5bd0'),primary_ink=hx('#fff6d6'),highlight_glyph=hx('#ffd84a'),highlight_band=hx('#ffd84a'),
      playhead=hx('#d2400f'),readout=hx('#1b3fa8'),readout_soft=hx('#33519f'),loop_edge=hx('#c08600'),
      led=hx('#11804f'),danger=hx('#c0271b'),destructive=hx('#b3241a'),auto=hx('#7a35b8'),modulated=hx('#a82a72'),
      meter_low=hx('#ffd84a'),meter_mid=hx('#ffc21f'),meter_high=hx('#e2601a'),meter_clip=hx('#ff5c86'),
      selection_tint=hx('#ffc800',64),track_veil=hx('#fffdf7',150),
      key_white=hx('#fffefa'),key_black=hx('#1b3fa8'),menu_text_hover=hx('#fff6d6'),
      cap=hx('#ffffff'),fcap_hi=hx('#4a72dc'),fcap_mid=hx('#1b3fa8'),fcap_lo=hx('#122c7c'),cap_hi=hx('#3f68d4'),cap_mid=hx('#1f47b4'),cap_lo=hx('#142f86'),
      knob_body=hx('#1f47b4'),knob_pointer=hx('#ffe07a'),knob_rim=hx('#122c7c'),
      bevel=hx('#ffffff',220),bevel_shade=hx('#14307f',46),inner_shadow=hx('#9db3e0'),lip=hx('#ffffff'),specular=hx('#ffffff',120),drop=hx('#14307f',44),shadow=hx('#14307f',70),scrim=hx('#0f2260',110))
    hues(t,source='#1f4fc0',tone='#00707c',dynamics='#8f5a00',mod='#7034b4',space='#a92a62',output='#37700f')
    t=finish(t,False); t['form']=(6,.6,1,1,1); t['light']=W; t['dark_shade']=hx('#0f2260')
    t['tracks']=dict(amber='#c8500f',ruby='#b3271e',blue='#1f4cc4',green='#1f7a3c',violet='#6b36b0',teal='#00788a',pink='#b02d6c',topaz='#8a6a00')
    return t
def aurora():
    t=dict(ink=ok(.160,.040,275),well=ok(.170,.040,278),meter_well=ok(.130,.032,275),row_black=ok(.162,.040,275),row_white=ok(.182,.044,275),
      panel=ok(.225,.064,284),toolbar=ok(.262,.046,182),strip=ok(.275,.068,280),strip_selected=ok(.385,.056,215),deck_title=ok(.300,.072,280),
      grid=ok(.205,.044,275),grid_strong=ok(.255,.048,274),grid_bar=ok(.350,.055,270),step_even=ok(.425,.084,274),
      menu=ok(.310,.074,280),menu_hover=ok(.48,.095,165),
      text=hx('#eaf6f4'),text_dim=ok(.825,.026,235),dimtone=ok(.62,.075,276),
      highlight=hx('#5ff2ae'),brand_bright=hx('#b2ffd9'),primary_ink=hx('#020b08'),playhead=hx('#c7ffe6'),readout=hx('#7cf5bd'),readout_soft=hx('#6cc9ae'),loop_edge=hx('#b48bff'),
      led=hx('#5ff2ae'),danger=hx('#ff6076'),destructive=hx('#bf2f4c'),auto=hx('#c59dff'),modulated=hx('#f58ad6'),
      meter_low=hx('#3fe39a'),meter_mid=hx('#5a8cff'),meter_high=hx('#b98aff'),meter_clip=hx('#ff5fa8'),
      selection_tint=hx('#5ff2ae',44),track_veil=al(ok(.168,.030,262),20),
      key_white=hx('#e3eef2'),key_black=hx('#141b2c'),menu_text_hover=W,
      cap=ok(.44,.03,255),fcap_hi=hx('#dbe8f2'),fcap_mid=hx('#a9bccd'),fcap_lo=hx('#7f93a8'),cap_hi=ok(.48,.036,255),cap_mid=ok(.37,.036,262),cap_lo=ok(.28,.036,270),
      sheen=hx('#0fd48c',52),bevel=hx('#c8fff0',30),bevel_shade=hx('#000000',80),inner_shadow=ok(.12,.022,262),lip=ok(.36,.04,190),specular=hx('#e6fff8',44),drop=hx('#000000',104),shadow=hx('#02040c',160),scrim=hx('#040814',168))
    hues(t,source='#74b2ff',tone='#36d3c0',dynamics='#f3c257',mod='#b996ff',space='#f58cc8',output='#9be07a')
    t=finish(t,True); t['form']=(5,1.2,.8,1,1)
    t['tracks']=dict(amber='#4fe59c',ruby='#ff6f9f',blue='#4f95ff',green='#dcf6ff',violet='#a583ff',teal='#1fc6dc',pink='#e67cf0',topaz='#b6f2b0')
    return t
def neon():
    t=dict(ink=ok(.105,.006,250),well=ok(.130,.008,250),meter_well=ok(.09,.006,250),row_black=ok(.108,.006,250),row_white=ok(.128,.008,250),
      panel=ok(.150,.008,250),toolbar=ok(.195,.010,250),strip=ok(.205,.010,250),strip_selected=ok(.315,.014,240),deck_title=ok(.235,.012,250),
      grid=ok(.160,.008,250),grid_strong=ok(.210,.010,250),grid_bar=ok(.330,.014,245),step_even=ok(.36,.014,240),
      menu=ok(.255,.012,250),menu_hover=ok(.45,.10,120),
      text=hx('#f1f6f8'),text_dim=ok(.78,.014,235),dimtone=ok(.60,.018,235),
      highlight=hx('#dcff2e'),brand_bright=hx('#f0ff9a'),primary_ink=hx('#040600'),playhead=hx('#35eaff'),readout=hx('#35eaff'),readout_soft=hx('#22b6cf'),loop_edge=hx('#dcff2e'),
      led=hx('#2bff9d'),danger=hx('#ff4658'),destructive=hx('#c8203c'),auto=hx('#bd8cff'),modulated=hx('#ff6fc0'),
      meter_low=hx('#17d9f5'),meter_mid=hx('#9cf060'),meter_high=hx('#dcff2e'),meter_clip=hx('#ff2f7d'),
      selection_tint=hx('#dcff2e',34),track_veil=al(ok(.108,.006,250),20),
      key_white=hx('#dfe7ea'),key_black=hx('#0c0e11'),menu_text_hover=W,
      cap=ok(.40,.012,245),fcap_hi=hx('#8b979e'),fcap_mid=hx('#5d676d'),fcap_lo=hx('#2a3035'),cap_hi=ok(.38,.012,245),cap_mid=ok(.24,.010,250),cap_lo=ok(.14,.008,250),
      sheen=hx('#c9f6ff',34),bevel=hx('#d6faff',52),bevel_shade=hx('#000000',130),inner_shadow=ok(.06,.004,250),lip=ok(.34,.014,240),specular=hx('#ffffff',84),drop=hx('#000000',150),shadow=hx('#000000',190),scrim=hx('#000000',180))
    hues(t,source='#5aa2ff',tone='#22ddd8',dynamics='#ffb52e',mod='#b987ff',space='#ff6fb0',output='#b6ef3a')
    t=finish(t,True); t['form']=(1,.2,1,1,1)
    t['tracks']=dict(amber='#ff3fa0',ruby='#ff5a3c',blue='#3f8cff',green='#2dfb93',violet='#ae5cff',teal='#1be4ff',pink='#ffa52e',topaz='#d6fb2e')
    return t
ALL=dict(vitral=vitral,obsidiana=obsidiana,talavera=talavera,aurora=aurora,neon=neon)
if __name__=='__main__':
    import sys
    from check import fails
    for n,f in ALL.items():
        t=f(); miss=set(toks.FIELDS)-set(t); print(n,'missing',miss,'extra',set(t)-set(toks.FIELDS)-{'dark','form','tracks'}); print('  ',fails(t) if not miss else '')
