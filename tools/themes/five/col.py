import math
def lin(v): v/=255; return v/12.92 if v<=.04045 else ((v+.055)/1.055)**2.4
def unl(v): v=max(0,min(1,v)); return 255*(12.92*v if v<=.0031308 else 1.055*v**(1/2.4)-.055)
def lum(c): return .2126*lin(c[0])+.7152*lin(c[1])+.0722*lin(c[2])
def cr(a,b):
    x,y=lum(a),lum(b); return (max(x,y)+.05)/(min(x,y)+.05)
def hx(s,a=255):
    s=s.lstrip('#'); return tuple(int(s[i:i+2],16) for i in (0,2,4))+((int(s[6:8],16),) if len(s)==8 else (a,))
def th(c): return '#%02x%02x%02x'%tuple(c[:3])+('' if c[3]==255 else '%02x'%c[3])
def oklab(c):
    r,g,b=[lin(x) for x in c[:3]]
    l=(.4122214708*r+.5363325363*g+.0514459929*b)**(1/3); m=(.2119034982*r+.6806995451*g+.1073969566*b)**(1/3); s=(.0883024619*r+.2817188376*g+.6299787005*b)**(1/3)
    return .2104542553*l+.7936177850*m-.0040720468*s,1.9779984951*l-2.4285922050*m+.4505937099*s,.0259040371*l+.7827717662*m-.8086757660*s
def lch(c):
    L,a,b=oklab(c); return L,math.hypot(a,b),math.degrees(math.atan2(b,a))%360
def _rgb(L,C,h):
    a,b=C*math.cos(math.radians(h)),C*math.sin(math.radians(h))
    l=(L+.3963377774*a+.2158037573*b)**3; m=(L-.1055613458*a-.0638541728*b)**3; s=(L-.0894841775*a-1.2914855480*b)**3
    return 4.0767416621*l-3.3077115913*m+.2309699292*s,-1.2684380046*l+2.6097574011*m-.3413193965*s,-.0041960863*l-.7034186147*m+1.7076147010*s
def ok(L,C=0,h=0,a=255):
    """An OKLCH colour, its chroma cut to what the screen shows."""
    while True:
        v=_rgb(L,C,h)
        if C<=0 or all(-1e-4<=x<=1.0001 for x in v): break
        C-=.002
    return tuple(int(unl(x)+.5) for x in v)+(a,)
def mix(a,b,t): return tuple(int(x+(y-x)*t+.5) for x,y in zip(a[:3],b[:3]))+(255,)
def over(f,b): return mix(b,f,f[3]/255)
def al(c,a): return tuple(c[:3])+(a,)
def need(c,bgs,r):
    """The nearest lightness of `c` that holds `r`:1 on every one of `bgs`."""
    if all(cr(c,b)>=r for b in bgs): return c
    L,C,h=lch(c); up=sum(lum(b) for b in bgs)/len(bgs)<.18
    while 0<L<1:
        L+=.004 if up else -.004; x=ok(L,C,h,c[3])
        if all(cr(x,b)>=r+.02 for b in bgs): return x
    return (255,255,255,255) if up else (0,0,0,255)
