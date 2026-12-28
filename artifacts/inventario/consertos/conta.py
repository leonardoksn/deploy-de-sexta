import sys, glob, os
from PIL import Image
folder = sys.argv[1]
# regiões em fração da imagem (x0,y0,x1,y1)
regions = {'1-giro': (0.2,0.1,0.8,0.6), '2-zoom': (0.2,0.1,0.8,0.6), '3-mochila': (0.05,0.05,0.95,0.65), '4-celular': (0.62,0.2,0.98,0.98)}
for key, r in regions.items():
    vals = []
    for f in sorted(glob.glob(os.path.join(folder, f'pisca-{key}*.png'))):
        im = Image.open(f).convert('L')
        w, h = im.size
        c = im.crop((int(r[0]*w), int(r[1]*h), int(r[2]*w), int(r[3]*h)))
        hist = c.histogram()
        lit = sum(hist[40:]) / (c.size[0]*c.size[1])
        vals.append((os.path.basename(f), lit))
    if not vals: continue
    med = sorted(v for _, v in vals)[len(vals)//2]
    bad = [(n, round(v,3)) for n, v in vals if v < 0.015]
    print(key, 'quadros', len(vals), 'mediana', round(med,3), 'sem figura', len(bad))
    print('  ', ' '.join(f'{v:.2f}' for _, v in vals))
