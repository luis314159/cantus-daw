"""The kit's own promises (kit/tokens.rs `pairings`, theme.rs tests), in Python."""
from col import *
F={'source':'hue_source','tone':'hue_tone','dynamics':'hue_dynamics','mod':'hue_mod','space':'hue_space','output':'hue_output'}
def pairings(t):
    v=[]; a=lambda w,f,b,n:v.append((w,f,b,n))
    for n in 'ink panel strip strip_selected panel_raised deck deck_title well toolbar header_cell'.split(): a(f'text on {n}',t['text'],t[n],4.5)
    for n in 'panel strip deck'.split(): a(f'text_dim on {n}',t['text_dim'],t[n],4.5)
    for n in 'strip deck deck_title'.split(): a(f'label on {n}',t['label'],t[n],4.5)
    a('menu',t['menu_text'],t['menu'],4.5); a('menu band',t['menu_text'],t['menu_band'],4.5); a('menu hover',t['menu_text_hover'],t['menu_hover'],4.5)
    a('value pill',t['value_pill_text'],t['value_pill'],4.5); a('text on its selection',t['text'],t['text_select'],4.5); a('selection fill on well',t['text_select'],t['well'],1.3)
    for k,f in F.items():
        for n in 'deck deck_title ink'.split(): a(f'{k} hue on {n}',t[f],t[n],4.5)
    a('edge on deck',t['edge'],t['deck'],3); a('knob track on deck',t['knob_track'],t['deck'],3)
    for n in 'deck panel strip'.split():
        a(f'disabled on {n}',t['disabled'],t[n],3); a(f'auto on {n}',t['auto'],t[n],4.5); a(f'modulated on {n}',t['modulated'],t[n],4.5)
    a('knob boundary',max(t['knob_rim'],t['knob_body'],key=lambda c:cr(c,t['deck'])),t['deck'],3)
    a('primary words',t['primary_ink'],t['highlight'],4.5); a('destructive words',(255,255,255,255),t['destructive'],4.5)
    for n in ('readout','readout_soft'):
        if t[n][3]:
            for b in 'toolbar well panel'.split(): a(f'{n} on {b}',t[n],t[b],4.5)
    for n in 'panel ink'.split(): a(f'focus on {n}',t['focus'],t[n],3); a(f'brand on {n}',t['brand'],t[n],4.5); a(f'selection on {n}',t['selection'],t[n],3)
    a('bright on panel',t['brand_bright'],t['panel'],3)
    a('selection on strip',t['selection'],t['strip'],3); a('selection on selected strip',t['selection'],t['strip_selected'],3); a('placeholder',t['placeholder'],t['panel_raised'],1.8)
    for n in 'toolbar panel'.split():
        if t['sheen'][3]: s=over(t['sheen'],t[n]); a(f'text on {n} sheen',t['text'],s,4.5); a(f'dim on {n} sheen',t['text_dim'],s,4.5)
    if t['glow'][3] or t['glow_cool'][3] or t['sheen'][3]:
        for n in 'panel strip'.split():
            for g,l in (('warm',over(t['glow'],t[n])),('cool',over(t['glow_cool'],t[n])),('both',over(t['glow_cool'],over(t['glow'],t[n])))):
                a(f'text on {n} {g}',t['text'],l,4.5); a(f'dim on {n} {g}',t['text_dim'],l,4.5); a(f'label on {n} {g}',t['label'],l,4.5); a(f'sel on {n} {g}',t['selection'],l,3)
    for m in 'meter_low meter_mid meter_high meter_clip'.split(): a(f'{m} on its well',t[m],t['meter_well'],3)
    for r in 'row_white row_black'.split(): a(f'playhead on {r}',t['playhead'],t[r],3)
    a('glyph on lit key',t['highlight_glyph'],t['highlight'],4.5); a('led on strip',t['led'],t['strip'],3); a('danger on strip',t['danger'],t['strip'],3); a('danger on panel',t['danger'],t['panel'],4.5)
    a('pointer on knob',t['knob_pointer'],t['knob_body'],3); a('black key on white',t['key_black'],t['key_white'],4.5); a('panel on ink',t['panel'],t['ink'],1.02); a('well on bar',t['well'],t['toolbar'],1.05)
    return v
def fails(t): return [(w,round(cr(f,b),2),n) for w,f,b,n in pairings(t) if cr(f,b)+1e-3<n]
if __name__=='__main__':
    import toks
    for n in ('CALM','NIGHT','PAPER'): print(n,fails(getattr(toks,n)))
