# Desenha o ícone do UTSim Fluxogramas: processo, decisão e fim ligados, estilo plano da família.
import sys
from PIL import Image, ImageDraw
out = sys.argv[1]
S = 1024; k = S/256
top = (0xf0,0xc4,0x3c); bot = (0x9a,0x6c,0x08)
grad = Image.new("RGBA", (S, S))
gd = ImageDraw.Draw(grad)
for y in range(S):
    t = y/(S-1)
    gd.line([(0,y),(S,y)], fill=tuple(int(top[i]+(bot[i]-top[i])*t) for i in range(3))+(255,))
mask = Image.new("L", (S,S), 0)
ImageDraw.Draw(mask).rounded_rectangle([0,0,S-1,S-1], radius=48*k, fill=255)
img = Image.new("RGBA", (S, S), (0,0,0,0))
img.paste(grad, (0,0), mask)
d = ImageDraw.Draw(img)
W = (255,255,255,255)
def linha(*p):
    d.line([(x*k,y*k) for x,y in p], fill=W, width=int(10*k), joint="curve")
def ponta(x, y, dx, dy):
    a = 15
    p = [(x,y),(x-dx*a-dy*a*0.8,y-dy*a-dx*a*0.8),(x-dx*a+dy*a*0.8,y-dy*a+dx*a*0.8)]
    d.polygon([(u*k,v*k) for u,v in p], fill=W)
linha((92,76),(92,98)); ponta(92,110,0,1)
linha((92,176),(92,190)); ponta(92,202,0,1)
linha((140,143),(186,143),(186,176)); ponta(186,192,0,1)
d.rounded_rectangle([44*k,34*k,140*k,78*k], radius=8*k, fill=W)
d.polygon([(92*k,106*k),(144*k,143*k),(92*k,180*k),(40*k,143*k)], fill=W)
d.rounded_rectangle([50*k,198*k,134*k,230*k], radius=16*k, fill=W)
d.rounded_rectangle([154*k,188*k,218*k,230*k], radius=8*k, fill=(0x4a,0x33,0x04,255))
for n in (256, 64):
    img.resize((n,n), Image.LANCZOS).save(f"{out}/fluxogramas_{n}.png")
img.resize((256,256), Image.LANCZOS).save(f"{out}/fluxogramas.ico", sizes=[(16,16),(24,24),(32,32),(48,48),(64,64),(128,128),(256,256)])
