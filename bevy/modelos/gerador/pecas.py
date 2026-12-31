# Peças de cor por canto, sem textura: o que o revólver e o pé de cabra têm em comum. Cada face tem cantos só dela.
#
# Um ponto é (x, y, f): para a direita, para cima e para a frente. No jogo a frente é -Z.
import math
import os

import bpy
from mathutils import Vector as V
from mathutils.geometry import tessellate_polygon

HERE = os.path.dirname(os.path.abspath(__file__))
RUST = os.path.join(HERE, '../../../rust/src/world')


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


def linear(c):
    return c / 12.92 if c <= .04045 else ((c + .055) / 1.055) ** 2.4


def coloured(name):
    """Um material que mostra a cor de cada canto."""
    stuff = bpy.data.materials.new(name)
    stuff.use_nodes = True
    nodes, links = stuff.node_tree.nodes, stuff.node_tree.links
    bsdf = nodes['Principled BSDF']
    bsdf.inputs['Roughness'].default_value = .62
    bsdf.inputs['Metallic'].default_value = 0
    seen = nodes.new('ShaderNodeVertexColor')
    seen.layer_name = 'Color'
    links.new(seen.outputs['Color'], bsdf.inputs['Base Color'])
    return stuff


def save(name, parts, inside=(), way='o cano para\n//! -Z e a mão na origem'):
    """Grava ../<name>.glb, uma parte por nó, e rust/src/world/<name>_malha.rs. `inside` são (parte, a que a leva)."""
    stuff = coloured(name)
    for old in list(bpy.data.objects):
        bpy.data.objects.remove(old)
    for p in parts:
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
    for child, parent in inside:
        thing = bpy.data.objects[child.name]
        thing.parent, thing.location = bpy.data.objects[parent.name], (0, 0, 0)
    model = os.path.join(HERE, f'../{name}.glb')
    bpy.ops.export_scene.gltf(filepath=model, export_format='GLB', export_yup=True, export_animations=False, export_vertex_color='MATERIAL')

    lines = [f'//! Gravado por `bevy/modelos/gerador/{name}.py`: não mude à mão. Os pontos vão em centésimos de milímetro, com {way}, e a cor é a que se vê, de 0 a 255.', '', 'use super::revolver::GunPart;', '', '#[rustfmt::skip]', f'pub(super) const PARTS: [GunPart; {len(parts)}] = [']
    for p in parts:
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
    with open(os.path.join(RUST, f'{name}_malha.rs'), 'w') as out:
        out.write('\n'.join(lines))
    print('TRIANGULOS', sum(len(p.faces) for p in parts), {p.name: len(p.faces) for p in parts})
    print('GRAVADO', os.path.getsize(model) // 1024, 'KB')
