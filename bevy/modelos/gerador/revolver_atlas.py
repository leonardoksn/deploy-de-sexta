# O revólver do vigilante a partir da malha do Tripo (Atlas Cloud): o corpo é o do serviço, reduzido; o tambor, as balas, o cão
# e o gatilho têm a forma do revolver.py, vestida com a pele do serviço, porque lá eles vêm fundidos à armação.
#   blender -b --factory-startup --python-exit-code 1 -P revolver_atlas.py
# Grava ../revolver_atlas.glb, com as mesmas partes do revolver.glb, e em rust/src/world/ a malha (revolver_atlas_malha.rs) e a
# textura de 256 px e 48 cores (revolver_atlas_pele.bin: 48 cores de 3 bytes e um índice por ponto).
#
# Aqui um ponto é (x, f, y): para a direita, para a frente do cano e para cima. É o eixo do Blender; no jogo a frente é -Z.
import math
import os
import sys

import bmesh
import bpy
import numpy as np
from mathutils import Vector as V
from mathutils.bvhtree import BVHTree
from mathutils.geometry import barycentric_transform
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from pintura import noise, raster, spread  # noqa: E402

WORLD = os.path.join(HERE, '../../../rust/src/world')
SIZE, COLOURS, BODY = 256, 48, 980  # a textura, as cores dela e os triângulos do corpo
AXIS, RADIUS = .0400, .0215
BACK, FRONT = .0200, .0634  # o tambor, de trás para a frente
CHAMBER, HOLE = .0136, .0058
HINGE = V((-.0085, 0, .0205))
HAMMER, TRIGGER = V((0, -.0060, .0400)), V((0, .0360, .0120))
STEEL, BRASS, LEAD, DARK = (.36, .36, .38), (.58, .47, .28), (.36, .345, .34), (.022, .020, .022)

# ---------------------------------------------------------------- a malha do serviço, no lugar e no tamanho do revólver em código

bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=os.path.join(HERE, '../origem/revolver-tripo.glb'))
raw = next(o for o in bpy.data.objects if o.type == 'MESH')
raw.data.transform(raw.matrix_world)
raw.parent, raw.matrix_world = None, raw.matrix_world.__class__.Identity(4)
SCALE = .1965
for v in raw.data.vertices:
    v.co = V((-v.co.x * SCALE, -v.co.y * SCALE + .1534 - .5 * SCALE, v.co.z * SCALE + .0074))
picture = next(i for i in bpy.data.images if i.size[0])
wide, tall = picture.size
seen = np.array(picture.pixels[:], np.float32).reshape(tall, wide, 4)[::-1, :, :3]
raw.data.calc_loop_triangles()
corners = [v.co.copy() for v in raw.data.vertices]
triangles = [tuple(t.vertices) for t in raw.data.loop_triangles]
maps = [[V((*raw.data.uv_layers.active.data[i].uv, 0)) for i in t.loops] for t in raw.data.loop_triangles]
tree = BVHTree.FromPolygons(corners, triangles)


def skin(p):
    """A cor do serviço no ponto da malha dele mais perto deste."""
    at, _, i, _ = tree.find_nearest(V(p))
    uv = barycentric_transform(at, *(corners[k] for k in triangles[i]), *maps[i])
    x, y = uv.x % 1 * wide - .5, (1 - uv.y % 1) * tall - .5
    # uma média em volta: na textura do jogo cada ponto cobre vários desta
    c, r = int(x), int(y)
    return seen[max(0, r - 3):r + 4, max(0, c - 3):c + 4].reshape(-1, 3).mean(0)


# ---------------------------------------------------------------- o corpo: sem o miolo do tambor, sem o cão e sem o gatilho

work = bmesh.new()
work.from_mesh(raw.data)
bmesh.ops.remove_doubles(work, verts=work.verts, dist=1e-6)


def slice_at(at, normal, near):
    faces = [f for f in work.faces if near(f.calc_center_median())]
    around = list({g for f in faces for g in (*f.verts, *f.edges, f)})
    bmesh.ops.bisect_plane(work, geom=around, plane_co=V(at), plane_no=V(normal), dist=1e-7)


WALL_BACK, WALL_FRONT = .0170, .0648
LOW, HIGH = .0175, .0622  # a janela do tambor, de baixo para cima
SLOPE = V((0, -.0205, -.0085)).normalized()  # as costas da armação, de onde o cão sai
lean = SLOPE.cross(V((1, 0, 0)))
for f in (WALL_BACK, WALL_FRONT):
    slice_at((0, f, 0), (0, 1, 0), lambda p: abs(p.y - f) < .006 and LOW - .004 < p.z < HIGH + .004)
for z in (LOW, HIGH):
    slice_at((0, 0, z), (0, 0, 1), lambda p: WALL_BACK - .004 < p.y < WALL_FRONT + .004 and abs(p.z - z) < .006)
slice_at((0, 0, .0105), (0, 0, 1), lambda p: .026 < p.y < .048 and abs(p.x) < .0048 and .0 < p.z < .02)
is_window = lambda p: WALL_BACK < p.y < WALL_FRONT and LOW < p.z < HIGH
is_trigger = lambda p: abs(p.x) < .0046 and .0275 < p.y < .0462 and -.0165 < p.z < .0105
BEHIND = [(-.0030, .0705), (-.0085, .0600), (-.0165, .0420), (-.0500, .0420), (-.0500, .0900), (-.0030, .0900)]
for (a, b), (c, d) in zip(BEHIND[:3], BEHIND[1:4]):
    slice_at((0, a, b), (0, b - d, c - a), lambda p: abs(p.x) < .0075 and p.y < .004 and p.z > .036)


def is_hammer(p):
    inside = False
    for (a, b), (c, d) in zip(BEHIND, BEHIND[1:] + BEHIND[:1]):
        if (b > p.z) != (d > p.z) and p.y < (c - a) * (p.z - b) / (d - b) + a:
            inside = not inside
    return inside and abs(p.x) < .0062


gone = [f for f in work.faces if any(test(f.calc_center_median()) for test in (is_window, is_trigger, is_hammer))]
bmesh.ops.delete(work, geom=gone, context='FACES')
# As sobras soltas somem, e os buracos do cão e do gatilho se fecham; o da janela ganha paredes mais abaixo.
left, islands = set(work.verts), []
while left:
    stack, one = [left.pop()], []
    while stack:
        v = stack.pop()
        one.append(v)
        for e in v.link_edges:
            other = e.other_vert(v)
            if other in left:
                left.remove(other)
                stack.append(other)
    islands.append(one)
islands.sort(key=len)
print('ILHAS', [len(i) for i in islands])
bmesh.ops.delete(work, geom=[v for one in islands[:-1] for v in one], context='VERTS')
away = [e for e in work.edges if e.is_boundary and not (WALL_BACK - .001 < e.verts[0].co.y < WALL_FRONT + .001 and LOW - .001 < e.verts[0].co.z < HIGH + .001)]
bmesh.ops.holes_fill(work, edges=away, sides=0)
bmesh.ops.triangulate(work, faces=work.faces)
mesh = bpy.data.meshes.new('corpo')
work.to_mesh(mesh)
body = bpy.data.objects.new('corpo', mesh)
bpy.context.scene.collection.objects.link(body)
bpy.context.view_layer.objects.active = body
less = body.modifiers.new('less', 'DECIMATE')
less.ratio = BODY / len(mesh.polygons)
bpy.ops.object.modifier_apply(modifier='less')
bpy.data.objects.remove(raw)

# ---------------------------------------------------------------- as partes: triângulos, e de onde vem a cor de cada um


class Part:
    def __init__(self, name, pivot=V()):
        self.name, self.pivot, self.tris, self.paints = name, pivot, [], []

    def face(self, spots, paint, inside):
        spots = [V(p) for p in spots]
        normal = sum(((spots[i] - spots[0]).cross(spots[i + 1] - spots[0]) for i in range(1, len(spots) - 1)), V())
        if normal.length < 1e-12:
            return
        if normal.dot(sum(spots, V()) / len(spots) - V(inside)) < 0:
            spots.reverse()
        for i in range(1, len(spots) - 1):
            self.tris.append((spots[0], spots[i], spots[i + 1]))
            self.paints.append(paint)

    def loft(self, rings, paint, inside, caps=(True, True)):
        for a, b in zip(rings, rings[1:]):
            for k in range(len(a)):
                n = (k + 1) % len(a)
                self.face([a[k], a[n], b[n], b[k]], paint, inside)
        for ring, wanted, other in ((rings[0], caps[0], rings[-1]), (rings[-1], caps[1], rings[0])):
            if wanted:
                self.face(ring, paint, sum((V(p) for p in other), V()) / len(other))

    def slab(self, outline, half, paint):
        """Uma chapa: `outline` são pontos (f, y)."""
        from mathutils.geometry import tessellate_polygon
        for three in tessellate_polygon([[V((f, y, 0)) for f, y in outline]]):
            for side in (-1, 1):
                self.face([(side * half, *outline[i]) for i in three], paint, (0, *outline[three[0]]))
        area = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(outline, outline[1:] + outline[:1]))
        for a, b in zip(outline, outline[1:] + outline[:1]):
            way = V((b[1] - a[1], a[0] - b[0])) * (1 if area > 0 else -1)
            middle = V(((a[0] + b[0]) / 2, (a[1] + b[1]) / 2)) - way.normalized() * .001
            self.face([(-half, *a), (-half, *b), (half, *b), (half, *a)], paint, (0, *middle))


def circle(x, y, f, radius, sides, roll=.5):
    return [(x + radius * math.cos(math.tau * (k + roll) / sides), f, y + radius * math.sin(math.tau * (k + roll) / sides)) for k in range(sides)]


def plain(colour, rough=.16):
    """Cor feita aqui, com manchas largas: o serviço não tem estas peças."""
    def paint(p):
        q = np.array([tuple(p)], np.float32)
        return np.array(colour) * (1 + rough * (.5 * noise(q, .009, 3)[0] + .3 * noise(q, .003, 5)[0]))
    return paint


def drum_steel(p):
    """Em cima e embaixo o tambor do serviço está tapado pela armação: cada sexto dele repete o do lado, que se vê."""
    x, y = p[0], p[2] - AXIS
    turn, far = math.degrees(math.atan2(y, x)), math.hypot(x, y)
    sixth = round(turn / 60)
    turn = turn - 60 * sixth
    a = math.radians((turn if sixth % 2 else -turn) + (180 if sixth % 4 > 1 else 0))
    return skin((far * math.cos(a), min(max(p[1], .0215), .0620), AXIS + .0006 + far * math.sin(a)))


def grip_or_steel(p):
    """A madeira do serviço é clara e malhada, e sob a lanterna parece osso: fica de um castanho só, com o claro e o escuro dela."""
    colour = skin(p)
    x, f, y = abs(p[0]), p[1], p[2]
    if y > .024 or f > .024 or x < .0062 or math.hypot(f + .0160, y + .0165) < .0030:
        return colour
    warm = (colour[0] - colour[2]) / max(colour[0], .01) * 5 - .25
    # A tala sobe em cunha por cima da armação.
    in_panel = y < .005 or (-.0150 + (y - .004) * .64 < f < .0060 + (y - .004) * .08 and y < .0218)
    side = (x - .0078) / .0008 if in_panel else 0
    wood = np.clip(max(warm, side), 0, 1)
    grain = .13 + .75 * colour.mean()
    return colour * (1 - wood) + wood * grain * np.array((.90, .60, .43))


frame = Part('corpo')
for p in body.data.polygons:
    frame.tris.append(tuple(body.data.vertices[i].co.copy() for i in p.vertices))
    frame.paints.append(grip_or_steel)
# As paredes de dentro da janela, que no serviço não existem.
inner = plain((.17, .165, .17), .5)
for f, half, way in ((WALL_BACK, .0092, -1), (WALL_FRONT, .0080, 1)):
    frame.face([(-half, f, LOW - .001), (half, f, LOW - .001), (half, f, HIGH + .001), (-half, f, HIGH + .001)], inner, (0, f + way, .04))
frame.face(circle(0, AXIS, WALL_BACK + .0002, .0212, 16), inner, (0, 0, AXIS))
for y, way in ((LOW, -1), (HIGH, 1)):
    frame.face([(-.0060, WALL_BACK, y), (.0060, WALL_BACK, y), (.0060, WALL_FRONT, y), (-.0060, WALL_FRONT, y)], inner, (0, .04, y + way))

drum = Part('tambor', HINGE)


def ring_at(f, scale, deep):
    ring = []
    for k in range(6):
        for turn, less in ((-16, 0), (16, 0), (23, .66), (30, 1), (37, .66)):
            a, r = math.radians(90 + 60 * k + turn), RADIUS * scale * (1 - deep * less)
            ring.append((r * math.cos(a), f, AXIS + r * math.sin(a)))
    return ring


drum.loft([ring_at(BACK, .96, 0), ring_at(BACK + .0011, 1, 0), ring_at(BACK + .0165, 1, 0), ring_at(BACK + .0215, 1, .16), ring_at(FRONT - .0016, 1, .20), ring_at(FRONT, .95, .17)], drum_steel, (0, .042, AXIS), caps=(False, False))
drum.face(ring_at(BACK, .96, 0), plain((.40, .40, .41), .7), (0, .042, AXIS))
drum.face(ring_at(FRONT, .95, .17), plain((.27, .265, .27), .8), (0, .042, AXIS))
drum.loft([circle(0, AXIS, BACK - .0010, .0060, 6), circle(0, AXIS, BACK, .0062, 6)], plain(STEEL, .5), (0, BACK + .001, AXIS), caps=(True, False))
arm = [(FRONT + .0002, .0165), (FRONT + .0012, .0165), (FRONT + .0012, .0440), (FRONT + .0002, .0440)]
drum.slab(arm, .0050, plain(STEEL, .6))
bullets = []
for k in range(6):
    a = math.radians(90 + 60 * k)
    x, y = CHAMBER * math.cos(a), AXIS + CHAMBER * math.sin(a)
    drum.face(circle(x, y, BACK - .0003, HOLE, 8), plain(DARK, 0), (x, .042, y))
    drum.face(circle(x, y, FRONT + .0003, HOLE * .92, 8), plain(DARK, 0), (x, .042, y))
    one = Part(f'bala_{k + 1}', HINGE)
    one.loft([circle(x, y, BACK - .0021, .0065, 8), circle(x, y, BACK - .0003, .0067, 8)], plain(BRASS, .5), (x, BACK, y), caps=(True, False))
    one.face(circle(x, y, BACK - .0024, .0026, 6), plain(LEAD, .5), (x, .042, y))
    one.loft([circle(x, y, FRONT + .0003, .0046, 6), circle(x, y, FRONT + .0012, .0026, 6)], plain(LEAD, .5), (x, .042, y), caps=(False, True))
    bullets.append(one)

hammer = Part('cao', HAMMER)
hammer.slab([(.0000, .0420), (-.0010, .0660), (-.0085, .0715), (-.0165, .0760), (-.0265, .0770), (-.0275, .0735), (-.0195, .0690), (-.0160, .0600), (-.0175, .0420)], .0042, skin)
trigger = Part('gatilho', TRIGGER)
trigger.slab([(.0420, .0120), (.0310, .0120), (.0315, .0010), (.0360, -.0090), (.0415, -.0135), (.0430, -.0115), (.0385, -.0060), (.0385, .0020)], .0030, skin)
PARTS = [frame, drum, *bullets, hammer, trigger]

# ---------------------------------------------------------------- a textura: uma folha só, com cada face no seu lugar

everything = [t for p in PARTS for t in p.tris]
flat = bpy.data.meshes.new('tudo')
flat.from_pydata([c for t in everything for c in t], [], [(3 * i, 3 * i + 1, 3 * i + 2) for i in range(len(everything))])
sheet = bpy.data.objects.new('tudo', flat)
bpy.context.scene.collection.objects.link(sheet)
bpy.ops.object.select_all(action='DESELECT')
sheet.select_set(True)
bpy.context.view_layer.objects.active = sheet
join = bmesh.new()
join.from_mesh(flat)
order = join.faces.layers.int.new('ordem')
join.faces.ensure_lookup_table()
for i, f in enumerate(join.faces):
    f[order] = i
bmesh.ops.remove_doubles(join, verts=join.verts, dist=1e-6)
join.to_mesh(flat)
flat.uv_layers.new(name='UVMap')
bpy.ops.object.mode_set(mode='EDIT')
bpy.ops.mesh.select_all(action='SELECT')
bpy.ops.uv.smart_project(angle_limit=math.radians(60), island_margin=.009, area_weight=.3)
bpy.ops.object.mode_set(mode='OBJECT')
places = [None] * len(everything)
ids = flat.attributes['ordem'].data
for p in flat.polygons:
    own = everything[ids[p.index].value]
    spots = {}
    for loop in p.loop_indices:
        at = flat.vertices[flat.loops[loop].vertex_index].co
        spots[min(range(3), key=lambda k: (own[k] - at).length)] = tuple(flat.uv_layers.active.data[loop].uv)
    places[ids[p.index].value] = [spots[k] for k in range(3)]
missing = [i for i, p in enumerate(places) if p is None]
assert not missing, f'{len(missing)} faces sem lugar na textura'
uvs = np.array(places, np.float32)
turned = uvs.copy()
turned[..., 1] = 1 - turned[..., 1]
which = np.repeat(np.arange(len(everything))[:, None, None], 3, 1).astype(np.float32)
values = np.concatenate([np.array([[tuple(c) for c in t] for t in everything], np.float32), which], 2)
grid, mask = raster(turned, values, SIZE)
paints = [paint for p in PARTS for paint in p.paints]
image = np.zeros((SIZE, SIZE, 3), np.float32)
for r, c in zip(*np.nonzero(mask)):
    image[r, c] = paints[int(round(float(grid[r, c, 3])))](tuple(float(n) for n in grid[r, c, :3]))
# Uma face mais fina que um ponto fica sem nenhum, e tomaria a cor da vizinha: ganha os dos cantos dela.
drawn = set(grid[mask][:, 3].round().astype(int))
for i in set(range(len(everything))) - drawn:
    for (u, v), p in zip(turned[i], everything[i]):
        c, r = (min(SIZE - 1, max(0, int(n * SIZE))) for n in (u, v))
        if not mask[r, c]:
            image[r, c], mask[r, c] = paints[i](tuple(p)), True
image = spread(image, mask)
# Mais contraste e mais cor: em 256 pontos o gasto das quinas, a ferrugem e a madeira se apagam.
grey = image.mean(2, keepdims=True)
image = np.clip((grey + (image - grey) * 1.55 - .30) * 1.18 + .32, 0, 1)
small = Image.fromarray((image * 255).round().astype(np.uint8)).quantize(COLOURS, method=Image.Quantize.MEDIANCUT, kmeans=4, dither=Image.Dither.NONE)
colours = (small.getpalette() + [0] * 3 * COLOURS)[:3 * COLOURS]
index = np.array(small)
with open(os.path.join(WORLD, 'revolver_atlas_pele.bin'), 'wb') as out:
    out.write(bytes(colours) + index.astype(np.uint8).tobytes())
final = np.array(colours, np.uint8).reshape(-1, 3)[index]
print('COBERTO', round(float(mask.mean()), 2))

# ---------------------------------------------------------------- os dois arquivos


def soft_normals(tris):
    """A luz é lisa entre faces quase no mesmo plano, e quebra nas quinas."""
    faces = [((b - a).cross(c - a)) for a, b, c in tris]
    near = {}
    for i, t in enumerate(tris):
        for p in t:
            near.setdefault(tuple(round(c * 1e6) for c in p), []).append(i)
    out = []
    for i, t in enumerate(tris):
        own = faces[i].normalized()
        out.append([sum((faces[k] for k in near[tuple(round(c * 1e6) for c in p)] if faces[k].normalized().dot(own) > .74), V()).normalized() for p in t])
    return out


for old in list(bpy.data.objects):
    bpy.data.objects.remove(old)
stuff = bpy.data.materials.new('revolver')
stuff.use_nodes = True
nodes, links = stuff.node_tree.nodes, stuff.node_tree.links
nodes['Principled BSDF'].inputs['Roughness'].default_value = .62
painted = nodes.new('ShaderNodeTexImage')
painted.image = bpy.data.images.new('revolver', SIZE, SIZE)
painted.image.pixels = np.concatenate([final[::-1] / 255, np.ones((SIZE, SIZE, 1))], 2).astype(np.float32).ravel()
painted.image.pack()
painted.interpolation = 'Closest'
links.new(painted.outputs['Color'], nodes['Principled BSDF'].inputs['Base Color'])
lines = ['//! Gravado por `bevy/modelos/gerador/revolver_atlas.py`: não mude à mão. Cada canto é o ponto, em centésimos de milímetro, com o',
         '//! cano para -Z e a mão na origem; o lugar na textura, de 0 a 1024; e para onde a face olha, de -127 a 127.', '',
         'use super::revolver_atlas::SkinnedPart;', '', '#[rustfmt::skip]', f'pub(super) const PARTS: [SkinnedPart; {len(PARTS)}] = [']
first = 0
for part in PARTS:
    count = len(part.tris)
    own, normals = uvs[first:first + count], soft_normals(part.tris)
    first += count
    mesh = bpy.data.meshes.new(part.name)
    mesh.from_pydata([c - part.pivot for t in part.tris for c in t], [], [(3 * i, 3 * i + 1, 3 * i + 2) for i in range(count)])
    layer = mesh.uv_layers.new(name='UVMap')
    layer.data.foreach_set('uv', own.ravel())
    mesh.materials.append(stuff)
    mesh.polygons.foreach_set('use_smooth', [True] * count)
    mesh.normals_split_custom_set([tuple(n) for t in normals for n in t])
    thing = bpy.data.objects.new(part.name, mesh)
    thing.location = part.pivot
    bpy.context.scene.collection.objects.link(thing)
    groups = ([], [])
    for t, place, way in zip(part.tris, own, normals):
        x, y = np.clip((place.mean(0) * (1, -1) + (0, 1)) * SIZE, 0, SIZE - 1).astype(int)
        r, _, b = (int(c) for c in final[y, x])
        cells = '[{}]'.format(', '.join('[{}, {}, {}, {}, {}, {}, {}, {}]'.format(*(round(c * 1e5) for c in (p.x, p.z, -p.y)), round(u * 1024), round((1 - v) * 1024), *(round(c * 127) for c in (n.x, n.z, -n.y)))
                                             for p, (u, v), n in zip(t, place, way)))
        groups[r > b * 1.35 + 6].append(cells)
    lines.append(f'    SkinnedPart {{ name: "{part.name}",')
    for name, cells in zip(('steel', 'warm'), groups):
        lines.append(f'        {name}: &[')
        lines += [f'            {c},' for c in cells]
        lines.append('        ],')
    lines.append('    },')
for one in bullets:
    thing = bpy.data.objects[one.name]
    thing.parent, thing.location = bpy.data.objects['tambor'], (0, 0, 0)
lines += ['];', '']
with open(os.path.join(WORLD, 'revolver_atlas_malha.rs'), 'w') as out:
    out.write('\n'.join(lines))
model = os.path.join(HERE, '../revolver_atlas.glb')
bpy.ops.export_scene.gltf(filepath=model, export_format='GLB', export_yup=True, export_animations=False)
print('TRIANGULOS', len(everything), {p.name: len(p.tris) for p in PARTS})
print('GRAVADO', os.path.getsize(model) // 1024, 'KB')
Image.fromarray(final).save(os.environ['FOLHA']) if 'FOLHA' in os.environ else None
