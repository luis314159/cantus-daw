import json, notes as N, desk_tokens as T, oklab as K, math
old=json.load(open('tokens.amber2.json')); F=("dynamics","modulation","tone","space","source","output")
c=lambda a,b:round(N.contrast(a[:7],b[:7]),2)
for k,(l,_) in T.SETS.items():
    v=T.values(k); o={**old[l]['base'],**old[l]['derived']}; X={**o,**v}
    print("==",k); print({n:(o.get(n),x) for n,x in v.items() if o.get(n)!=x})
    assert v['desk.rack.step.lit']==(v['desk.rack.step.lit'])
    g={(f,q):v[f'desk.strip.{f}.{q}'] for f in F for q in ('t10','t18','t26','t10_sel','t18_sel')}; g[('plain','sel')]=X['mixer.strip_selected']
    for nm,ink,qs in (('name','text.primary',None),('ink18','desk.strip.ink_t18',('t18',)),('ink26','desk.strip.ink_t26',('t26',)),('inksel','desk.strip.ink_sel',('t10_sel','t18_sel','sel')),('meter','desk.meter.header',None),('solo','desk.badge.solo',None),('auto','desk.badge.auto',None),('ledM','desk.led.modulation',None),('outline','accent.highlight',('t10_sel','t18_sel','sel'))):
        a=[(c(X[ink],b),fq) for fq,b in g.items() if qs is None or fq[1] in qs]; print('  ',nm,'worst',min(a))
    print('   leds worst',min((c(X['hue.'+f],b),f,fq) for f in F if f!='modulation' for fq,b in g.items()), 'M amber badge', min((c(X['hue.dynamics'],b),fq) for fq,b in g.items()))
    dE=lambda a,b: round(math.dist(K.lab(a),K.lab(b)),3)
    print('   hover-sel 10:',min((dE(g[(f,'t18')],g[(f,'t10_sel')]),f) for f in F),'18:',min((dE(g[(f,'t26')],g[(f,'t18_sel')]),f) for f in F),'rest-sel',min((dE(g[(f,q)],g[(f,q+'_sel')]),f,q) for f in F for q in('t10','t18')))
    b=v['desk.rack.beat.dynamics']; print('   beat',b,'lit',c(v['desk.rack.step.lit'],b),'edge',c(v['desk.rack.step.edge'],b),'vs odd',dE(b,X['steps.odd']),'chroma',round(K.lch(b)[1],3),'pads key',round(K.lch(v['desk.rack.key.dynamics.sub'])[1],3))
    r='desk.rack.key.'; print('   keys18 ink',min((c(v[f'{r}{f}.ink'],v[f'{r}{f}.top18']),f) for f in F),'sub',min((c(v[f'{r}{f}.sub_ink'],v[f'{r}{f}.sub18']),f) for f in F),'plain',c(X['text.primary'],v[r+'plain.top']),c(X['text.primary'],v[r+'plain.sub']), 'lit18', min((c(v[f'{r}{f}.lit_ink'],N.mix(v[f'{r}{f}.top18'],'#FFFFFF',.08)),f) for f in F))
