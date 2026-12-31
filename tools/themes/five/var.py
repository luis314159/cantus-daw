import sys,themes
from draw import go
B=dict(cob=(.262,.060,268),rub=(.262,.080,14))
for a in sys.argv[1:]:
    k,w=a.split(':'); go('vitral',w.replace('std','main'),std=w=='std',T=themes.vitral(B[k]),suffix='-'+k)
    print(a,flush=True)
