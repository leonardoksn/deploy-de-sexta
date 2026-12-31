# O revólver do vigilante: calibre 38, cano médio, seis câmaras, aço gasto e cabo de madeira escura. Sem marca e sem letra.
#   blender -b --factory-startup --python-exit-code 1 -P revolver.py
# Grava a mesma malha em dois lugares: ../revolver.glb, uma parte por nó, e rust/src/world/revolver_malha.rs, que é a que o
# exame consegue desenhar. A cor é de cada canto: não há textura. Medidas em metros, de verdade: quem empunha a aumenta.
#
# Aqui um ponto é (x, y, f): para a direita, para cima e para a frente do cano. No jogo a frente é -Z.
import math
import os

import bpy
import numpy as np
from mathutils import Matrix, Vector as V
from mathutils.geometry import tessellate_polygon

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.environ.get('REVOLVER_RS', os.path.join(HERE, '../../../rust/src/world/revolver_malha.rs'))

BORE = .0530  # a altura do cano
AXIS = .0400  # a do eixo do tambor: o cano fica na linha da câmara de cima
RADIUS = .0215
BACK, FRONT = .0165, .0600  # o tambor, de trás para a frente
CHAMBER, HOLE = .0136, .0058  # do eixo ao meio da câmara, e o raio dela
HINGE = (-.0085, .0205)  # o eixo em que o tambor sai para a esquerda

# Cor vista (sRGB) de cada material, a do gasto, a da ferrugem, e quanto de cada.
STEEL = ((.330, .340, .370), (.56, .56, .57), (.30, .165, .095), .34, .30)
DRUM = ((.41, .42, .44), (.68, .67, .66), (.32, .19, .12), .42, .20)
WOOD = ((.215, .105, .055), (.40, .225, .125), (.085, .045, .03), .40, .45)
BRASS = ((.74, .54, .22), (.93, .77, .42), (.40, .26, .10), .30, .12)
LEAD = ((.40, .385, .38), (.58, .56, .54), (.25, .22, .20), .3, .2)
DARK = ((.022, .020, .022), (.022, .020, .022), (.022, .020, .022), 0, 0)


def noise(p, grain, seed):
    """Um número de 0 a 1 que muda devagar pelo espaço."""
    q = [c / grain + seed * 7.3 for c in p]
    low = [math.floor(c) for c in q]
    part = [(c - i) ** 2 * (3 - 2 * (c - i)) for c, i in zip(q, low)]
    total = 0
    for k in range(8):
        corner = [(k >> i) & 1 for i in range(3)]
        h = math.sin(sum((low[i] + corner[i]) * w for i, w in enumerate((127.1, 311.7, 74.7))) + seed) * 43758.5453
        weight = math.prod(part[i] if corner[i] else 1 - part[i] for i in range(3))
        total += (h - math.floor(h)) * weight
    return total


class Part:
    def __init__(self, name, pivot=(0, 0, 0)):
        self.name, self.pivot = name, V(pivot)
        self.points, self.colours, self.faces = [], [], []

    def face(self, spots, paint, inside=None, worn=0.0):
        """Uma face com cantos só dela: a luz bate chapada, como no PS1. `worn` clareia: as quinas, onde a mão passa."""
        spots = [V(p) for p in spots]
        normal = sum(((spots[i] - spots[0]).cross(spots[i + 1] - spots[0]) for i in range(1, len(spots) - 1)), V())
        if normal.length < 1e-10:
            return
        normal.normalize()
        # (x, y, f) é um sistema de mão trocada: a ordem é a do jogo, que vê a face de frente contra o relógio
        middle = sum(spots, V()) / len(spots)
        out = 1 if inside is None or normal.dot(middle - V(inside)) > 0 else -1
        if out > 0:
            spots.reverse()
        base, bright, stain, scuffed, stained = paint
        first = len(self.points)
        for p in spots:
            wear = min(1, worn + scuffed * max(0, noise(p, .011, 1) - .42) * 2.2)
            dirt = min(1, stained * max(0, noise(p, .017, 2) - .45) * 4.5)
            colour = V(base).lerp(V(bright), wear).lerp(V(stain), dirt) * (.86 + .28 * noise(p, .006, 3))
            self.points.append(p)
            self.colours.append(tuple(min(1, max(0, c)) for c in colour))
        self.faces += [(first, first + i, first + i + 1) for i in range(1, len(spots) - 1)]

    def loft(self, rings, paint, caps=(True, True), worn=None, cap_paint=None):
        """Pele entre anéis com o mesmo número de pontos. `worn` é o gasto de cada trecho."""
        centres = [sum((V(p) for p in ring), V()) / len(ring) for ring in rings]
        for i, (a, b) in enumerate(zip(rings, rings[1:])):
            for k in range(len(a)):
                n = (k + 1) % len(a)
                self.face([a[k], a[n], b[n], b[k]], paint, (centres[i] + centres[i + 1]) / 2, worn[i] if worn else 0)
        whole = sum(centres, V()) / len(centres)
        for ring, wanted in ((rings[0], caps[0]), (rings[-1], caps[1])):
            if wanted:
                self.face(ring, cap_paint or paint, whole)

    def tube(self, spots, sides, paint, roll=.5, **more):
        """Um torneado ao longo de f: `spots` são (f, raio, x, y)."""
        self.loft([[(x + r * math.cos(math.tau * (k + roll) / sides), y + r * math.sin(math.tau * (k + roll) / sides), f) for k in range(sides)] for f, r, x, y in spots], paint, **more)

    def disc(self, x, y, f, radius, sides, paint, ahead):
        ring = [(x + radius * math.cos(math.tau * (k + .5) / sides), y + radius * math.sin(math.tau * (k + .5) / sides), f) for k in range(sides)]
        self.face(ring, paint, (x, y, f - ahead))

    def slab(self, outline, half, paint, bevel=.0014, middle=0.0, worn=.45):
        """Uma chapa recortada: `outline` são pontos (f, y), e a chapa vai de um lado ao outro com as quinas quebradas
        em `bevel`; com zero, retas."""
        flat = [V((f, y)) for f, y in outline]
        area = sum(a.x * b.y - b.x * a.y for a, b in zip(flat, flat[1:] + flat[:1]))
        if area < 0:
            flat.reverse()
        inner = []
        for i, p in enumerate(flat):
            before, after = (p - flat[i - 1]).normalized(), (flat[(i + 1) % len(flat)] - p).normalized()
            one, two = V((-before.y, before.x)), V((-after.y, after.x))
            inner.append(p + (one + two) * (bevel / max(.5, 1 + one.dot(two))))
        spot = lambda p, x: (middle + x, p.y, p.x)
        tris = tessellate_polygon([[V((p.x, p.y, 0)) for p in inner]])
        for side in (-1, 1):
            for three in tris:
                self.face([spot(inner[i], side * half) for i in three], paint, (middle, *reversed(sum((inner[i] for i in three), V((0, 0))) / 3)))
            for i in range(len(flat) if bevel else 0):
                n = (i + 1) % len(flat)
                a, b = (flat[i] + flat[n]) / 2, V((flat[n] - flat[i])).normalized()
                inward = a + V((-b.y, b.x)) * .004
                self.face([spot(flat[i], side * (half - bevel)), spot(flat[n], side * (half - bevel)), spot(inner[n], side * half), spot(inner[i], side * half)], paint, spot(inward, 0), worn)
        for i in range(len(flat)):
            n = (i + 1) % len(flat)
            a, b = (flat[i] + flat[n]) / 2, V((flat[n] - flat[i])).normalized()
            self.face([spot(flat[i], half - bevel), spot(flat[n], half - bevel), spot(flat[n], bevel - half), spot(flat[i], bevel - half)], paint, spot(a + V((-b.y, b.x)) * .004, 0), .12)


# ---------------------------------------------------------------- o corpo

body = Part('corpo')
# A armação, em volta da janela do tambor: a parte de trás, a barra de cima, a coluna da frente e a barra de baixo.
body.slab([(-.0125, .0120), (.0155, .0100), (.0155, .0690), (-.0040, .0690), (-.0095, .0580), (-.0170, .0400), (-.0190, .0270)], .0095, STEEL)
body.slab([(.0130, .0628), (.0640, .0628), (.0660, .0690), (.0110, .0690)], .0060, STEEL, 0)
body.slab([(.0615, .0110), (.0720, .0130), (.0790, .0270), (.0790, .0600), (.0740, .0690), (.0615, .0690)], .0082, STEEL)
body.slab([(.0130, .0085), (.0640, .0095), (.0640, .0170), (.0130, .0170)], .0072, STEEL, 0)
# O escudo atrás do tambor, redondo: é ele que faz a arma engrossar ali.
body.tube([(.0060, .0150, 0, AXIS), (.0095, .0205, 0, AXIS), (.0145, .0205, 0, AXIS)], 12, STEEL, worn=[.35, .15])
# O cano, com a nervura em cima e a vareta embaixo.
body.tube([(.0770, .0105, 0, BORE), (.0820, .0092, 0, BORE), (.1500, .0088, 0, BORE), (.1530, .0074, 0, BORE)], 8, STEEL, worn=[.3, 0, .6])
body.disc(0, BORE, .1534, .0050, 6, DARK, 1)
body.slab([(.0720, .0600), (.1480, .0598), (.1480, .0640), (.0720, .0662)], .0036, STEEL, 0)
body.slab([(.0770, .0360), (.1180, .0365), (.1210, .0400), (.1180, .0450), (.0770, .0470)], .0050, STEEL, 0)
body.tube([(.1190, .0034, 0, AXIS + .0005), (.1270, .0034, 0, AXIS + .0005), (.1275, .0046, 0, AXIS + .0005), (.1310, .0046, 0, AXIS + .0005)], 6, DRUM, worn=[0, .4, .3])
# As miras: a rampa na boca e o entalhe atrás.
body.slab([(.1240, .0630), (.1470, .0630), (.1470, .0735), (.1430, .0745)], .0019, STEEL, 0)
for side in (-1, 1):
    body.slab([(-.0010, .0680), (.0060, .0680), (.0050, .0722), (.0005, .0722)], .0014, STEEL, 0, side * .0034)
# O guarda-mato: um arco de seis lados, largo o bastante para se ver o vão.
bow = [(.0640, .0120), (.0660, -.0020), (.0590, -.0165), (.0420, -.0225), (.0220, -.0205), (.0080, -.0090), (.0020, .0100)]
rings = []
for i, p in enumerate(bow):
    a, b = V(bow[max(i - 1, 0)]), V(bow[min(i + 1, len(bow) - 1)])
    way = (b - a).normalized()
    out = V((-way.y, way.x)) * .0022
    rings.append([(x, p[1] + s * out.y, p[0] + s * out.x) for x, s in ((-.0048, 1), (.0048, 1), (.0048, -1), (-.0048, -1))])
body.loft(rings, STEEL, worn=[.1, .3, .5, .55, .3, .1])
# O botão que solta o tambor, do lado esquerdo, e os parafusos.
body.slab([(-.0060, .0420), (.0040, .0420), (.0050, .0480), (-.0060, .0480)], .0024, DRUM, 0, -.0105)
for f, y in ((.0060, .0190), (.0690, .0210)):
    for side in (-1, 1):
        x = side * (.0097 if f < .05 else .0084)
        ring = [(x, y + .0023 * math.sin(math.tau * k / 6), f + .0023 * math.cos(math.tau * k / 6)) for k in range(6)]
        body.face(ring, DRUM, (0, y, f), .5)
# O cabo: anéis de oito lados que descem para trás, finos em cima e abertos no pé.
rings = []
for (f, y), deep, half, lean in (((-.0020, .0235), .0125, .0100, -6), ((-.0085, .0085), .0140, .0132, -14), ((-.0145, -.0080), .0162, .0152, -18), ((-.0195, -.0250), .0158, .0146, -18),
                                 ((-.0250, -.0420), .0176, .0158, -14), ((-.0275, -.0545), .0182, .0156, -10), ((-.0278, -.0585), .0160, .0132, -10)):
    c, s = math.cos(math.radians(lean)), math.sin(math.radians(lean))
    ring = []
    for k in range(8):
        a = math.tau * (k + .5) / 8
        ahead = math.copysign(abs(math.cos(a)) ** .8, math.cos(a)) * deep
        ring.append((math.copysign(abs(math.sin(a)) ** .8, math.sin(a)) * half, y - ahead * s, f + ahead * c))
    rings.append(ring)
body.loft(rings, WOOD, worn=[.05, .25, .1, 0, .25, .5])
for side in (-1, 1):
    ring = [(side * .0149, -.0170 + .0032 * math.sin(math.tau * k / 6), -.0170 + .0032 * math.cos(math.tau * k / 6)) for k in range(6)]
    body.face(ring, DRUM, (0, -.017, -.017), .3)
# O aço que desce por trás do cabo, em cima, onde a mão encosta.
body.slab([(-.0100, .0340), (-.0186, .0340), (-.0222, .0200), (-.0246, .0040), (-.0190, .0040), (-.0140, .0180)], .0066, STEEL)

# ---------------------------------------------------------------- o tambor: redondo atrás, com seis caneluras na frente

drum = Part('tambor', (*HINGE, 0))


def round_at(f, scale, deep):
    ring = []
    for k in range(6):
        middle = 90 + 60 * k  # a câmara `k`; a canelura fica entre ela e a próxima
        for turn, radius in ((-17, 1), (17, 1), (30, 1 - deep)):
            a = math.radians(middle + turn)
            ring.append((RADIUS * scale * radius * math.cos(a), AXIS + RADIUS * scale * radius * math.sin(a), f))
    return ring


drum.loft([round_at(BACK, .95, .02), round_at(BACK + .0012, 1, .02), round_at(BACK + .0130, 1, .02), round_at(BACK + .0175, 1, .24), round_at(FRONT - .0022, 1, .24), round_at(FRONT, .93, .20)], DRUM,
          worn=[.5, .12, .3, .0, .6])
for k in range(6):
    a = math.radians(90 + 60 * k)
    x, y = CHAMBER * math.cos(a), AXIS + CHAMBER * math.sin(a)
    drum.disc(x, y, FRONT + .0004, HOLE, 8, DARK, 1)
    drum.disc(x, y, BACK - .0004, HOLE, 8, DARK, -1)
    # o entalhe em que o tambor trava
    b, r = math.radians(90 + 60 * k + 9), RADIUS * 1.004
    ring = [(r * math.cos(b + d), AXIS + r * math.sin(b + d), f) for d, f in ((-.10, BACK + .0045), (.10, BACK + .0045), (.10, BACK + .0100), (-.10, BACK + .0100))]
    drum.face(ring, DARK, (0, AXIS, BACK + .007))
# o eixo, a estrela que puxa os estojos e o braço que segura o tambor
drum.tube([(FRONT, .0050, 0, AXIS), (FRONT + .0016, .0050, 0, AXIS)], 6, STEEL, worn=[.5])
drum.tube([(BACK - .0012, .0062, 0, AXIS), (BACK, .0062, 0, AXIS)], 6, STEEL, worn=[.5])
drum.slab([(FRONT + .0012, .0165), (FRONT + .0036, .0165), (FRONT + .0036, .0440), (FRONT + .0012, .0440)], .0050, STEEL, 0)

# ---------------------------------------------------------------- as balas: a base de latão, atrás, e a ponta de chumbo, na frente

bullets = []
for k in range(6):
    a = math.radians(90 + 60 * k)
    x, y = CHAMBER * math.cos(a), AXIS + CHAMBER * math.sin(a)
    one = Part(f'bala_{k + 1}', (*HINGE, 0))
    one.tube([(BACK - .0020, .0066, x, y), (BACK - .0002, .0068, x, y)], 8, BRASS, caps=(True, False), worn=[.5])
    one.disc(x, y, BACK - .0024, .0026, 5, LEAD, -1)
    one.tube([(FRONT + .0004, .0052, x, y), (FRONT + .0024, .0026, x, y)], 6, LEAD, caps=(False, True), worn=[.3])
    bullets.append(one)

# ---------------------------------------------------------------- o cão e o gatilho

HAMMER, TRIGGER = (0, .0400, -.0060), (0, .0120, .0360)
hammer = Part('cao', HAMMER)
hammer.slab([(-.0030, .0400), (-.0040, .0640), (-.0085, .0715), (-.0165, .0760), (-.0265, .0770), (-.0275, .0735), (-.0195, .0690), (-.0160, .0600), (-.0165, .0400)], .0042, DRUM, .0010, worn=.6)
trigger = Part('gatilho', TRIGGER)
trigger.slab([(.0400, .0120), (.0310, .0120), (.0315, .0010), (.0360, -.0090), (.0415, -.0135), (.0430, -.0115), (.0385, -.0060), (.0365, .0020)], .0030, DRUM, 0)

PARTS = [body, drum, *bullets, hammer, trigger]
print('TRIANGULOS', sum(len(p.faces) for p in PARTS), {p.name: len(p.faces) for p in PARTS})

# ---------------------------------------------------------------- o que se grava


def linear(c):
    return c / 12.92 if c <= .04045 else ((c + .055) / 1.055) ** 2.4


stuff = bpy.data.materials.new('revolver')
stuff.use_nodes = True
nodes, links = stuff.node_tree.nodes, stuff.node_tree.links
bsdf = nodes['Principled BSDF']
bsdf.inputs['Roughness'].default_value = .62
bsdf.inputs['Metallic'].default_value = 0
seen = nodes.new('ShaderNodeVertexColor')
seen.layer_name = 'Color'
links.new(seen.outputs['Color'], bsdf.inputs['Base Color'])
for old in list(bpy.data.objects):
    bpy.data.objects.remove(old)
for p in PARTS:
    # O Blender guarda o Z para cima e a frente em +Y: na volta, o arquivo sai com a frente em -Z.
    to = lambda v: V((v[0], v[2], v[1]))
    mesh = bpy.data.meshes.new(p.name)
    mesh.from_pydata([to(q - p.pivot) for q in p.points], [], p.faces)
    layer = mesh.color_attributes.new('Color', 'FLOAT_COLOR', 'CORNER')
    for loop in mesh.loops:
        layer.data[loop.index].color = (*(linear(c) for c in p.colours[loop.vertex_index]), 1)
    mesh.materials.append(stuff)
    thing = bpy.data.objects.new(p.name, mesh)
    thing.location = to(p.pivot)
    bpy.context.scene.collection.objects.link(thing)
drum_node = bpy.data.objects['tambor']
for one in bullets:
    thing = bpy.data.objects[one.name]
    thing.parent, thing.location = drum_node, (0, 0, 0)
bpy.ops.export_scene.gltf(filepath=os.path.join(HERE, '../revolver.glb'), export_format='GLB', export_yup=True, export_animations=False, export_vertex_color='MATERIAL')

lines = ['//! Gravado por `bevy/modelos/gerador/revolver.py`: não mude à mão. Os pontos vão em centésimos de milímetro, com o cano para',
         '//! -Z e a mão na origem, e a cor é a que se vê, de 0 a 255.', '', 'use super::revolver::GunPart;', '', '#[rustfmt::skip]', f'pub(super) const PARTS: [GunPart; {len(PARTS)}] = [']
for p in PARTS:
    lines.append(f'    GunPart {{ name: "{p.name}", corners: &[')
    cells = ['[{}, {}, {}, {}, {}, {}]'.format(*(round(c * 1e5) for c in (q[0], q[1], -q[2])), *(round(c * 255) for c in colour)) for q, colour in zip(p.points, p.colours)]
    for i in range(0, len(cells), 4):
        lines.append('        ' + ', '.join(cells[i:i + 4]) + ',')
    lines.append('    ], faces: &[')
    cells = ['[{}, {}, {}]'.format(*f) for f in p.faces]
    for i in range(0, len(cells), 8):
        lines.append('        ' + ', '.join(cells[i:i + 8]) + ',')
    lines.append('    ] },')
lines += ['];', '']
open(OUT, 'w').write('\n'.join(lines))
print('GRAVADO', os.path.getsize(os.path.join(HERE, '../revolver.glb')) // 1024, 'KB')
