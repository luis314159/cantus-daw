"""The two flat ones as SVG, our own geometry: Obsidiana's garland (one period, 678 x 170 pt, repeats sideways) and Talavera's tile (96 x 96 pt, repeats both ways)."""
import math
f=lambda v:('%.2f'%v).rstrip('0').rstrip('.')
poly=lambda P:'M'+'L'.join(f(x)+' '+f(y) for x,y in P)+'Z'
circ=lambda x,y,r:f'M{f(x-r)} {f(y)}a{f(r)} {f(r)} 0 1 0 {f(2*r)} 0a{f(r)} {f(r)} 0 1 0 {f(-2*r)} 0Z'
def garland():
    cols=['#ff2f92','#ff9a1f','#1fcdbd','#b05cff','#ffd23f','#ff4f3c']; fw,gap,fh=102,11,132; per=6*(fw+gap); cx,cy=fw/2,64
    sag=lambda X:9+13*math.sin(math.pi*X/per)**2
    base=f'M0 0H{fw}V{fh-10}'+''.join(f'a{f(fw/16)} 10 0 0 1 {f(-fw/8)} 0' for _ in range(8))+'Z'
    base+=''.join(circ((j+.5)*fw/8,fh-9,2) for j in range(8))+''.join(poly([(x,8),(x+4,12.5),(x,17),(x-4,12.5)]) for x in ((j+.5)*fw/9 for j in range(9)))+f'M6 21H{fw-6}V22.6H6Z'
    base+=''.join(circ(x,30+l*16,1.8) for x in (5,fw-5) for l in range(5))
    P=lambda r,an:(cx+r*math.cos(an),cy+r*math.sin(an))
    A=base+circ(cx,cy,4)
    for R0,R1,m in ((8,15.5,10),(18,27,16),(29.5,38,22)):
        for j in range(m):
            t=2*math.pi*j/m+(math.pi/m if m==16 else 0); wd=.36*2*math.pi/m; A+=poly([P(R0,t-wd*.55),P(R1-2,t-wd),P(R1,t),P(R1-2,t+wd),P(R0,t+wd*.55)])
    B=base+circ(cx,cy,11)+circ(cx,cy,6)
    for j in range(12): t=2*math.pi*j/12; B+=poly([P(15,t-.12),P(27,t),P(15,t+.12)])
    for sx in (-1,1):
        for sy in (-1,1): bx,by=cx+sx*36,cy+sy*27; B+=poly([(bx-7,by),(bx,by-6),(bx+7,by),(bx,by+6)])
        for l in range(3): yy=cy-10+l*10; B+=poly([(cx+sx*31,yy),(cx+sx*38,yy-3),(cx+sx*43,yy),(cx+sx*38,yy+3)])
    dark=lambda h,k:'#%02x%02x%02x'%tuple(round(int(h[i:i+2],16)*k) for i in (1,3,5))
    o=f'<svg xmlns="http://www.w3.org/2000/svg" width="{per}" height="170" viewBox="0 0 {per} 170">\n<!-- Cantus: papel picado, drawn by formula (tools/themes/five/svgs.py). Light to add; strength 0.456. -->\n<defs>\n'
    for i,h in enumerate(cols): o+=f'<linearGradient id="g{i}" gradientUnits="userSpaceOnUse" x1="0" y1="8" x2="0" y2="132"><stop offset="0" stop-color="{dark(h,.625)}"/><stop offset="1" stop-color="{h}"/></linearGradient>\n'
    o+=f'<path id="a" fill-rule="evenodd" d="{A}"/>\n<path id="b" fill-rule="evenodd" d="{B}"/>\n</defs>\n'
    o+='<path fill="none" stroke="#8d7d66" stroke-width="1.1" d="M'+'L'.join(f'{f(x)} {f(sag(x) if 0<x<per else 9)}' for x in range(0,per+1,6))+'"/>\n'
    for i in range(-1,7):
        x0=5.5+i*(fw+gap); ya,yb=sag(x0+3),sag(x0+fw-3); an=math.degrees(math.atan2(yb-ya,fw-6))-(.5,-.4,.3,-.5,.4,-.3)[i%6]
        o+=f'<use href="#{"ab"[i%2]}" fill="url(#g{i%6})" transform="translate({f(x0)} {f(ya-1)}) rotate({f(an)})"/>\n'
    return o+'</svg>\n'
def tile():
    B,Y='#1b3fa8','#ffc400'; T=96; C=48
    def pet(r0,r1,wd):
        N=16; P=[]
        for sg in (1,-1):
            for j in (range(N+1) if sg==1 else range(N,-1,-1)): q=j/N; P.append((r0+(r1-r0)*q,sg*wd*math.sin(math.pi*q**.8)))
        return poly(P)
    rot=lambda d,x,y,an:f'<path d="{d}" transform="translate({f(x)} {f(y)}) rotate({f(an)})"/>'
    b=''.join(rot(pet(9,33 if j%2==0 else 26,6.5 if j%2==0 else 5),C,C,45*j) for j in range(8)); w=''.join(rot(pet(13,27 if j%2==0 else 21,2.6 if j%2==0 else 2),C,C,45*j) for j in range(8))
    ring=''.join(f'<circle cx="{x}" cy="{y}" r="23.4" fill="none" stroke="{B}" stroke-width="3.2"/><circle cx="{x}" cy="{y}" r="19" fill="none" stroke="{B}"/>'+''.join(rot(pet(5,17,3),x,y,45*j+22.5) for j in range(8)) for x in (0,T) for y in (0,T))
    side=((C,0,90),(C,T,-90),(0,C,0),(T,C,180)); d=math.degrees(.55)
    sb=''.join(rot(pet(1.5,12.5,2.3),x,y,an+o) for x,y,an in side for o in (-d,d)); sy=''.join(rot(pet(1.5,12.5,2.3),x,y,an) for x,y,an in side)
    return f'''<svg xmlns="http://www.w3.org/2000/svg" width="96" height="96" viewBox="0 0 96 96">
<!-- Cantus: a talavera tile, drawn by formula (tools/themes/five/svgs.py). Paint, its alpha included: cobalt 0.34, yellow 0.65. -->
<g opacity=".34"><g fill="{B}">{b}{ring}{sb}<circle cx="48" cy="48" r="2"/></g><g fill="#fffdf7">{w}</g>
<circle cx="48" cy="48" r="6.2" fill="none" stroke="{B}" stroke-width="1.6"/><rect x="0" y="0" width="96" height="96" fill="none" stroke="{B}" stroke-width=".6" stroke-opacity=".47"/></g>
<g opacity=".65" fill="{Y}"><path fill-rule="evenodd" d="{circ(C,C,5.4)}{circ(C,C,2)}"/>{sy}'''+''.join(f'<circle cx="{x}" cy="{y}" r="4.5"/>' for x in (0,T) for y in (0,T))+'</g>\n</svg>\n'
if __name__=='__main__':
    for n,s in (('obsidiana',garland()),('talavera',tile())): open(f'light/{n}.svg','w',newline='\n').write(s); print(n,len(s))
