# A criatura menor: um pano, um braço e uma máscara fechada. Lê ../origem/criatura-tripo.glb (a malha do serviço, sem
# mexer) e grava ../criatura.glb, com a textura, os ossos, o uniforme e as poses:
#   blender -b --factory-startup --python-exit-code 1 -P criatura.py
# Ela não tem pernas nem esqueleto de gente. Os ossos são todos soltos, sem pai: a cabeça, o peito, quatro no braço, e
# dois anéis de seis, na barra e a meia altura, que só mudam de lugar. É o que deixa o pano desabar no chão.
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Quaternion, Vector as V
from mathutils.bvhtree import BVHTree

from materia import few_colours, lit
from pintura import raster, smooth, spread

here = os.path.dirname(os.path.abspath(__file__))
TALL, TRIS, SIZE = 1.68, 1150, 512
# Quanto da própria cor cada parte emite.
MASK_OWN, SKIN_OWN, CLOTH_OWN = .050, .030, .30
SIX = 6
# Alturas dos anéis e das juntas, em metros.
MID, CHEST, NECK = .38 * TALL, .66 * TALL, .845 * TALL

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.render.fps = 30
bpy.ops.import_scene.gltf(filepath=os.path.join(here, '../origem/criatura-tripo.glb'))
high = next(o for o in bpy.data.objects if o.type == 'MESH')
world = high.matrix_world.copy()
high.parent = None
high.matrix_world = Matrix.Identity(4)
mesh = high.data
# O arquivo olha para +X; aqui, como o vilão, ela olha para +Y e o braço direito fica em +X.
mesh.transform(Matrix.Rotation(math.pi / 2, 4, 'Z') @ world)
at = np.array([v.co[:] for v in mesh.vertices])
grow = TALL / np.ptp(at[:, 2])
hem = at[at[:, 2] < at[:, 2].min() + .25 / grow]
middle = (hem.min(0) + hem.max(0)) / 2
mesh.transform(Matrix.Scale(grow, 4) @ Matrix.Translation((-middle[0], -middle[1], -at[:, 2].min())))

mesh.calc_loop_triangles()
points = [v.co.copy() for v in mesh.vertices]
tris = [tuple(t.vertices) for t in mesh.loop_triangles]
layer = mesh.uv_layers.active.data
uvs = np.array([[layer[i].uv[:] for i in t.loops] for t in mesh.loop_triangles])
tree = BVHTree.FromPolygons(points, tris)
photo = next(n.image for n in mesh.materials[0].node_tree.nodes if n.type == 'TEX_IMAGE')
w, h = photo.size
texels = np.array(photo.pixels[:], np.float32).reshape(h, w, 4)[::-1, :, :3]


def sampled(p, n=None):
    """A cor da malha original no ponto mais próximo."""
    hit = face = None
    if n is not None:
        hit, _, face, _ = tree.ray_cast(p + n * .03, -n, .08)
    if face is None:
        hit, _, face, _ = tree.find_nearest(p)
    a, b, c = (points[k] for k in tris[face])
    e, f, g = b - a, c - a, hit - a
    d00, d01, d11, d20, d21 = e.dot(e), e.dot(f), f.dot(f), g.dot(e), g.dot(f)
    den = d00 * d11 - d01 * d01 or 1e-12
    v, u = (d11 * d20 - d01 * d21) / den, (d00 * d21 - d01 * d20) / den
    t = uvs[face][0] * (1 - v - u) + uvs[face][1] * v + uvs[face][2] * u
    return texels[int((1 - t[1] % 1) * (h - 1)), int(t[0] % 1 * (w - 1))]


def is_arm(p, light):
    """Longe do pano é braço sempre; perto do ombro, quem diz é a cor."""
    if p[2] > .80 * TALL or p[2] < .28 * TALL:
        return False
    return p[0] > .33 or p[0] > .19 and light > .27


# ---------------------------------------------------------------- menos triângulos

body = high.copy()
body.data = mesh.copy()
scene.collection.objects.link(body)
soup = bmesh.new()
soup.from_mesh(body.data)
bmesh.ops.remove_doubles(soup, verts=soup.verts, dist=1e-4)
soup.to_mesh(body.data)
soup.free()
if body.data.has_custom_normals:
    bpy.context.view_layer.objects.active = body
    bpy.ops.mesh.customdata_custom_splitnormals_clear()
keep = body.vertex_groups.new(name='resto')
for v in body.data.vertices:
    light = sampled(v.co).mean()
    fine = .35 if v.co.z > .80 * TALL and light > .3 else .22 if is_arm(v.co, light) else .7 if v.co.z > .6 * TALL else 1.0
    keep.add([v.index], fine, 'REPLACE')
body.data.calc_loop_triangles()
m = body.modifiers.new('d', 'DECIMATE')
m.ratio = TRIS / len(body.data.loop_triangles)
m.vertex_group = 'resto'
bpy.context.view_layer.update()
done = bpy.data.meshes.new_from_object(body.evaluated_get(bpy.context.evaluated_depsgraph_get()))
body.modifiers.clear()
body.data = done
# os grupos moram na malha: a de agora trouxe o dela
body.vertex_groups.clear()
bpy.data.objects.remove(high)

# ---------------------------------------------------------------- a textura

for o in scene.objects:
    o.select_set(o is body)
bpy.context.view_layer.objects.active = body
while done.uv_layers:
    done.uv_layers.remove(done.uv_layers[0])
done.uv_layers.new(name='UVMap')
bpy.ops.object.mode_set(mode='EDIT')
bpy.ops.mesh.select_all(action='SELECT')
bpy.ops.uv.smart_project(angle_limit=math.radians(66), island_margin=.004)
bpy.ops.object.mode_set(mode='OBJECT')
uv = done.uv_layers.active.data
for p in done.polygons:
    if p.center.z > .80 * TALL and p.normal.y > .1 and sampled(p.center).mean() > .3:
        for i in p.loop_indices:
            uv[i].uv = uv[i].uv * 2.2
bpy.ops.object.mode_set(mode='EDIT')
bpy.ops.uv.select_all(action='SELECT')
bpy.ops.uv.pack_islands(margin=.005, rotate=True)
bpy.ops.object.mode_set(mode='OBJECT')
uv = done.uv_layers.active.data
done.calc_loop_triangles()
loops = np.array([t.loops for t in done.loop_triangles])
corner = np.array([l.vertex_index for l in done.loops])[loops]
positions = np.array([v.co[:] for v in done.vertices], np.float32)
normals = np.array([n.vector[:] for n in done.vertex_normals], np.float32)
spots = np.array([d.uv[:] for d in uv], np.float32)[loops]
spots[..., 1] = 1 - spots[..., 1]
sheet, covered = raster(spots, np.concatenate([positions[corner], normals[corner]], -1).astype(np.float32), SIZE)
at, normal = sheet[covered][:, :3], sheet[covered][:, 3:]
normal = normal / np.maximum(np.linalg.norm(normal, axis=1, keepdims=True), 1e-6)
seen = np.array([sampled(V(p), V(n)) for p, n in zip(at, normal)], np.float32)
light = seen.mean(1)
up = at[:, 2] / TALL
arm_there = np.array([is_arm(p, l) for p, l in zip(at, light)])
mask_there = (up > .80) & (light > .30) & (at[:, 1] > .02)
print('MASCARA', int(mask_there.sum()), 'BRACO', int(arm_there.sum()), 'DE', len(at))
# O pano: quase preto, frio, com pó nas dobras que sobressaem e a barra gasta, que é o que se lê contra o escuro.
shade = np.clip((light - .10) / .16, 0, 1)[:, None]
colour = np.array([.026, .022, .028], np.float32) + shade * np.array([.080, .070, .076], np.float32)
dust = np.clip(normal[:, 2], 0, 1) * smooth(.60, .78, up)
colour += (np.array([.24, .22, .225], np.float32) - colour) * (dust * .45)[:, None]
worn = smooth(.16, .02, up) * (.45 + .55 * np.sin(at[:, 0] * 71 + 3 * np.sin(up * 90)) ** 2)
colour += (np.array([.21, .185, .18], np.float32) - colour) * (worn * .7)[:, None]
grime = np.sin(at[:, 0] * 23 + 2 * np.sin(up * 19)) * np.sin(up * 31 + 1.6 * np.sin(at[:, 1] * 27))
colour *= (1 - .30 * np.clip(grime, 0, 1))[:, None]
# Por dentro, o mesmo vermelho do forro do monstro, mais apagado.
inward = (normal[:, 0] * at[:, 0] + normal[:, 1] * at[:, 1]) / np.maximum(np.hypot(at[:, 0], at[:, 1]), 1e-3)
lining = (up < .40) & (inward < -.25) & ~arm_there
colour[lining] = np.array([.17, .014, .020], np.float32) * (.45 + .55 * shade[lining])
print('FORRO', int(lining.sum()))
# O braço é da pele do monstro: a mesma cor, com osso nas unhas e sujeira até o cotovelo.
flesh = np.clip((light - .16) / .46, 0, 1)[:, None] ** 1.15
skin = np.array([.080, .058, .098], np.float32) + flesh * np.array([.36, .345, .40], np.float32)
skin *= (.66 + .34 * smooth(.34, .62, up))[:, None]
nails = smooth(.385, .345, up)
skin += (np.array([.56, .52, .44], np.float32) - skin) * (nails * .75)[:, None]
colour = np.where(arm_there[:, None], skin, colour)
# A máscara é o que há de mais claro. A fenda está fechada: um risco escuro, sem luz.
bone = np.clip(seen * np.array([1.04, .99, .89], np.float32), 0, .74)
bone *= (1 - .30 * np.clip(np.sin(at[:, 0] * 130 + 2 * np.sin(up * 160)) * np.sin(up * 120), 0, 1))[:, None]
colour = np.where(mask_there[:, None], bone, colour)
if mask_there.any():
    face_at = at[mask_there]
    line = np.median(face_at[:, 0])
    span = face_at[:, 2].min(), face_at[:, 2].max()
    print('ROSTO meio %.3f de %.3f a %.3f' % (line, *span))
    along = (at[:, 2] - span[0]) / (span[1] - span[0])
    crack = mask_there & (np.abs(at[:, 0] - line - .003 * np.sin(up * 260)) < .0065) & (along > .05) & (along < .95)
    colour[crack] = [.035, .012, .014]
own = np.where(mask_there, MASK_OWN, np.where(arm_there, SKIN_OWN, CLOTH_OWN)).astype(np.float32)


def shrunk(values):
    image = np.zeros((SIZE, SIZE, values.shape[-1]), np.float32)
    image[covered] = values
    image = spread(image, covered)
    step = SIZE // 256
    return image.reshape(256, step, 256, step, -1).mean((1, 3))


rgb = few_colours(shrunk(np.clip(colour, 0, 1)), 40)
stuff = lit('criatura', rgb, shrunk(own[:, None]))
done.materials.clear()
done.materials.append(stuff)
for p in done.polygons:
    p.material_index, p.use_smooth = 0, True
body.name = done.name = 'criatura'

# ---------------------------------------------------------------- os ossos


def ring_of(z, thick):
    """Meio e raios do pano numa altura, sem o braço."""
    here_ = positions[(np.abs(positions[:, 2] - z) < thick) & (positions[:, 0] < .30)]
    low, top = here_.min(0), here_.max(0)
    return V((*((low + top) / 2)[:2], z)), (top - low)[:2] / 2


HEM, HEM_WIDE = ring_of(.12, .12)
HEM.z = 0
WAIST, WAIST_WIDE = ring_of(MID, .10)
arm_points = np.array([p for p in positions if is_arm(p, sampled(V(p)).mean())])


def joint(z, thick=.035):
    near = arm_points[np.abs(arm_points[:, 2] - z * TALL) < thick]
    return V(near.mean(0))


SHOULDER, ELBOW, WRIST, KNUCKLES, TIPS = joint(.765), joint(.605), joint(.488), joint(.415), joint(.335)
print('BRACO', *('%s %.2f %.2f %.2f' % (n, *p) for n, p in zip('OCPDU', (SHOULDER, ELBOW, WRIST, KNUCKLES, TIPS))))
REST = {'cabeca': V((0, -.02, NECK)), 'peito': V((0, 0, CHEST)), 'braco': SHOULDER, 'antebraco': ELBOW, 'mao': WRIST, 'dedos': KNUCKLES}
ANGLES = [math.tau * (i + .5) / SIX for i in range(SIX)]
for i, a in enumerate(ANGLES):
    REST[f'barra_{i}'] = HEM + V((math.cos(a) * HEM_WIDE[0], math.sin(a) * HEM_WIDE[1], 0))
    REST[f'meio_{i}'] = WAIST + V((math.cos(a) * WAIST_WIDE[0], math.sin(a) * WAIST_WIDE[1], 0))
data = bpy.data.armatures.new('esqueleto')
arm = bpy.data.objects.new('esqueleto', data)
scene.collection.objects.link(arm)
bpy.context.view_layer.objects.active = arm
bpy.ops.object.mode_set(mode='EDIT')
for name, spot in REST.items():
    bone = data.edit_bones.new(name)
    bone.head, bone.tail = spot, spot + V((0, .1, 0))
bpy.ops.object.mode_set(mode='OBJECT')
body.parent = arm
body.modifiers.new('ossos', 'ARMATURE').object = arm
groups = {name: body.vertex_groups.new(name=name) for name in REST}


def weights_of(p, skinny, torn=.55):
    """Que ossos levam o ponto. No pano, o peso é linear na altura: assim ele desaba sem dobrar sobre si."""
    if skinny:
        for (top, a), (low, b) in zip((('braco', SHOULDER), ('antebraco', ELBOW), ('mao', WRIST)),
                                      (('antebraco', ELBOW), ('mao', WRIST), ('dedos', KNUCKLES))):
            if p.z > b.z + .05:
                return {top: 1}
            if p.z > b.z - .05:
                t = (b.z + .05 - p.z) / .10
                return {top: 1 - t, low: t}
        return {'dedos': 1}
    if p.z > NECK - .03:
        t = min(1, (p.z - NECK + .03) / .09)
        return {'peito': 1 - t, 'cabeca': t}
    if p.z > CHEST:
        # a borda do rasgo acompanha o braço
        near = max(0, 1 - (p - SHOULDER).length / .16) * torn
        return {'peito': 1 - near, 'braco': near}
    around = (math.atan2((p.y - WAIST.y) / WAIST_WIDE[1], (p.x - WAIST.x) / WAIST_WIDE[0]) / math.tau * SIX - .5) % SIX
    i, t = int(around) % SIX, around % 1
    j = (i + 1) % SIX
    if p.z > MID:
        s = (p.z - MID) / (CHEST - MID)
        return {'peito': s, f'meio_{i}': (1 - s) * (1 - t), f'meio_{j}': (1 - s) * t}
    s = max(0, p.z / MID)
    return {f'meio_{i}': s * (1 - t), f'meio_{j}': s * t, f'barra_{i}': (1 - s) * (1 - t), f'barra_{j}': (1 - s) * t}


skinny = [is_arm(v.co, sampled(v.co).mean()) for v in done.vertices]
for v, thin in zip(done.vertices, skinny):
    for name, amount in weights_of(v.co, thin).items():
        if amount > .001:
            groups[name].add([v.index], amount, 'REPLACE')

# ---------------------------------------------------------------- o uniforme: uma casca lisa por fora do pano

SHIRT = (.27 * TALL, .800 * TALL)
AROUND, UP = 16, 7
bare = [p for p in done.polygons if not all(skinny[i] for i in p.vertices)]
shell = BVHTree.FromPolygons([v.co for v in done.vertices], [p.vertices for p in bare])
radii = np.zeros((UP + 1, AROUND))
for row in range(UP + 1):
    z = SHIRT[0] + (SHIRT[1] - SHIRT[0]) * row / UP
    for k in range(AROUND):
        for dz in np.linspace(-.06, .06, 5):
            for da in np.linspace(-.24, .24, 9):
                a = math.tau * k / AROUND + da
                way = V((math.sin(a), math.cos(a), 0))
                hit = shell.ray_cast(way * 2 + V((0, 0, z + dz * (row < UP))), -way)[0]
                if hit:
                    radii[row, k] = max(radii[row, k], V((hit.x, hit.y, 0)).length)
smoothed = (np.roll(radii, 1, 1) + np.roll(radii, -1, 1) + 2 * radii) / 4
radii = np.maximum(smoothed, radii - .012) + .012
made = bmesh.new()
wear_uv = made.loops.layers.uv.new('UVMap')
deform = made.verts.layers.deform.verify()
grid = []
for row in range(UP + 1):
    z = SHIRT[0] + (SHIRT[1] - SHIRT[0]) * row / UP
    line = []
    for k in range(AROUND):
        a = math.tau * k / AROUND
        # a bainha não é reta, e a gola desce na frente
        dip = -.012 * math.sin(3 * a) if row == 0 else -.05 * max(0, math.cos(a)) if row == UP else 0
        v = made.verts.new((math.sin(a) * radii[row, k], math.cos(a) * radii[row, k], z + dip))
        for name, amount in weights_of(v.co, False, 0).items():
            if amount > .001:
                v[deform][groups[name].index] = amount
        line.append(v)
    grid.append(line)
for row in range(UP):
    for k in range(AROUND):
        n = (k + 1) % AROUND
        # u = 0,5 é a frente; o lado direito dela cresce
        ring = [(grid[row][n], k + 1, row), (grid[row][k], k, row), (grid[row + 1][k], k, row + 1), (grid[row + 1][n], k + 1, row + 1)]
        f = made.faces.new([c[0] for c in ring])
        f.material_index, f.smooth = 1, True
        base = .5 if k < AROUND // 2 else -.5
        for l, (_, turn_, high_) in zip(f.loops, ring):
            l[wear_uv].uv = (turn_ / AROUND + base, high_ / UP)
shirt = bpy.data.meshes.new('uniforme')
made.to_mesh(shirt)
made.free()
WIDE, HIGH = 128, 64
x = (np.arange(WIDE) + .5) / WIDE - .5
y = 1 - (np.arange(HIGH) + .5) / HIGH
x, y = np.meshgrid(x, y)
rng = np.random.default_rng(8)
cotton, apron, thread = np.array([.33, .315, .27]), np.array([.105, .140, .118]), np.array([.050, .070, .060])
paint = np.broadcast_to(cotton, (HIGH, WIDE, 3)).copy()
# o avental: peito estreito, saia larga, alças até o alto
half = np.where(y > .52, .105, .215)
cover = (np.abs(x) < half) & (y < .84)
strap = (np.abs(np.abs(x) - (.080 - .02 * (1 - y))) < .012) & (y >= .82)
tie = (np.abs(y - .52) < .022) & (np.abs(x) >= .10)
paint[cover | strap | tie] = apron
edge = cover & ((np.abs(np.abs(x) - half) < .012) | (np.abs(y - .82) < .018) | (np.abs(y - .015) < .02))
paint[edge] = thread
pocket = (np.abs(x) < .115) & (np.abs(y - .30) < .12)
paint[pocket & ((np.abs(np.abs(x) - .110) < .008) | (np.abs(y - .415) < .016) | (np.abs(y - .185) < .016) | (np.abs(x) < .005))] = thread
paint[y > .955] = [.52, .50, .43]
# o crachá, sem nada escrito
paint[(np.abs(x + .062) < .026) & (np.abs(y - .70) < .045)] = [.60, .58, .52]
paint[(np.abs(x + .062) < .026) & (np.abs(y - .728) < .012)] = [.22, .23, .24]
folds = .80 + .20 * np.sin(x * 88 + 1.5 * np.sin(y * 7))
stain = np.clip(np.sin(x * 31 + 2 * np.sin(y * 9)) * np.sin(y * 17 + 2 * np.sin(x * 19)) * 1.4 - .35, 0, 1)
paint = paint * (folds * (.86 + .14 * rng.random((HIGH, WIDE))))[..., None]
paint = paint * (1 - .72 * stain[..., None]) * (.62 + .38 * smooth(.0, .5, y))[..., None]
shirt.materials.append(stuff)
shirt.materials.append(lit('uniforme', few_colours(paint, 24), CLOTH_OWN * .4))
clothes = bpy.data.objects.new('uniforme', shirt)
scene.collection.objects.link(clothes)
for name in REST:
    clothes.vertex_groups.new(name=name)
bpy.ops.object.select_all(action='DESELECT')
clothes.select_set(True)
body.select_set(True)
bpy.context.view_layer.objects.active = body
bpy.ops.object.join()
body.data.calc_loop_triangles()
count = [sum(t.material_index == i for t in body.data.loop_triangles) for i in (0, 1)]
print('TRIANGULOS', count[0], 'UNIFORME', count[1])

# ---------------------------------------------------------------- poses

pose = arm.pose.bones
X, Y, Z = V((1, 0, 0)), V((0, 1, 0)), V((0, 0, 1))
LINKS = [('braco', SHOULDER, ELBOW), ('antebraco', ELBOW, WRIST), ('mao', WRIST, KNUCKLES), ('dedos', KNUCKLES, TIPS)]
# Quanto cada osso dos anéis foge do círculo quando o pano está no chão: raio e altura, sempre os mesmos.
WILD = [(1.12, .3), (.80, 1.0), (1.22, .1), (.90, .7), (1.05, .2), (.78, .9)]

# Uma pose. `at` é quanto o peito sai do lugar, `turn` inclina (frente, direita) e vira (esquerda), `size` o achata;
# `head` é o mesmo para a cabeça, somado ao peito, com `hat` de deslocamento e `flat` de achatamento; `mid` e `hem` são o
# meio de cada anel e quanto ele abre; `wild` desarruma os anéis. `arm` são as direções do braço, do antebraço, da mão e
# dos dedos, e `thin` quanto dele sobra.
BASE = dict(at=(0, 0, 0), turn=(2, -2, 0), size=(1, 1, 1), head=(3, 5, 0), hat=(0, 0, 0), flat=1.0, mid=(0, 0, 0, 1.0),
            hem=(0, 0, 0, 1.0), wild=0.0, up=(.15, .02, -.99), fore=(.09, .10, -.99), hand=(.02, .10, -.99),
            tips=(-.04, .20, -.98), thin=1.0)


def key(like=None, **changes):
    return {**(like or BASE), **changes}


def mix(a, b, t):
    t = t * t * (3 - 2 * t)
    k = {}
    for name, p in a.items():
        q = b[name]
        if name in ('up', 'fore', 'hand', 'tips'):
            k[name] = tuple(V(p).normalized().lerp(V(q).normalized(), t).normalized())
        elif isinstance(p, tuple):
            k[name] = tuple(u + (w_ - u) * t for u, w_ in zip(p, q))
        else:
            k[name] = p + (q - p) * t
    return k


def turned(angles):
    ahead, side, left = (math.radians(a) for a in angles)
    return Quaternion(Z, left) @ Quaternion(Y, side) @ Quaternion(X, -ahead)


def placed(spot, q, size=(1, 1, 1)):
    return Matrix.Translation(spot) @ q.to_matrix().to_4x4() @ Matrix.Diagonal((*size, 1))


def shaped(k):
    """Onde cada osso está, em relação ao repouso dele."""
    made = {}
    q = turned(k['turn'])
    chest = placed(REST['peito'] + V(k['at']), q, k['size'])
    made['peito'] = chest
    turn = q @ turned(k['head'])
    made['cabeca'] = placed(chest @ (REST['cabeca'] - REST['peito']) + V(k['hat']), turn, (1, k['flat'], 1))
    spot = chest @ (SHOULDER - REST['peito'])
    yaw = Quaternion(Z, math.radians(k['turn'][2]))
    for (name, a, b), way in zip(LINKS, ('up', 'fore', 'hand', 'tips')):
        rest = (b - a).normalized()
        goal = yaw @ V(k[way]).normalized()
        spin = rest.rotation_difference(goal)
        made[name] = placed(spot, spin, (k['thin'],) * 3)
        spot = spot + goal * (b - a).length * k['thin']
    for ring, centre, wide in (('meio', k['mid'], .0), ('barra', k['hem'], 1.0)):
        middle_ = WAIST if ring == 'meio' else HEM
        for i, (far, lump) in enumerate(WILD):
            rest = REST[f'{ring}_{i}']
            odd = 1 + (far - 1) * k['wild']
            out = (rest - middle_) * centre[3] * odd
            z = rest.z + centre[2] + k['wild'] * (lump * .055 if ring == 'meio' else lump * .012)
            made[f'{ring}_{i}'] = Matrix.Translation(V((middle_.x + centre[0] + out.x, middle_.y + centre[1] + out.y, z)))
    return made


def keyed(timeline):
    frames = []
    for i in range(timeline[-1][0] + 1):
        for (start, a), (end, b) in zip(timeline, timeline[1:]):
            if i <= end:
                break
        frames.append(mix(a, b, min(1, max(0, (i - start) / max(end - start, 1)))))
    return frames


def dragged(frames, loops=False):
    """A barra e o meio seguem o peito com atraso: `at` de antes puxa o pano de agora."""
    count = len(frames)
    laps = count - 1 if loops else count
    done_ = []
    for i, k in enumerate(frames):
        def before(lag):
            return frames[(i - lag) % laps if loops else max(0, i - lag)]['at']
        m_, b_ = before(3), before(7)
        done_.append({**k, 'mid': (k['mid'][0] + m_[0] * .6, k['mid'][1] + m_[1] * .6, *k['mid'][2:]),
                      'hem': (k['hem'][0] + b_[0] * .25, k['hem'][1] + b_[1] * .25, *k['hem'][2:])})
    return done_


animation = arm.animation_data_create()


def make(name, frames, step=1):
    action = bpy.data.actions.new(name)
    animation.action = action
    before, boxes, under = {}, [], set()
    for i, k in enumerate(frames):
        for n, wanted in shaped(k).items():
            bone = pose[n]
            bone.rotation_mode = 'QUATERNION'
            # o osso em repouso aponta para +Y sem giro: a pose é a diferença até o lugar dele
            bone.matrix = wanted @ arm.data.bones[n].matrix_local.to_quaternion().to_matrix().to_4x4()
            q = bone.rotation_quaternion
            if n in before and before[n].dot(q) < 0:
                bone.rotation_quaternion = -q
            before[n] = bone.rotation_quaternion.copy()
            for path in ('location', 'rotation_quaternion', 'scale'):
                bone.keyframe_insert(path, frame=1 + i * step)
        bpy.context.view_layer.update()
        data_ = body.evaluated_get(bpy.context.evaluated_depsgraph_get()).data
        co = np.empty(len(data_.vertices) * 3, np.float32)
        data_.vertices.foreach_get('co', co)
        co = co.reshape(-1, 3)
        boxes.append((np.ptp(co[:, 0]), co[:, 1].max(), co[:, 2].min(), co[:, 2].max()))
        if co[:, 2].min() < -.005:
            under.add(body.vertex_groups[max(body.data.vertices[int(co[:, 2].argmin())].groups, key=lambda g: g.weight).group].name)
    animation.action = None
    track = animation.nla_tracks.new()
    track.name = name
    track.strips.new(name, 1, action)
    track.mute = True
    wide, far, low, top = zip(*boxes)
    print('CLIP %-12s %3d quadros  LARGO %.2f a %.2f  FRENTE %.2f a %.2f  CHAO %.2f a %.2f  ALTO %.2f a %.2f  FURA %s' % (
        name, len(frames), min(wide), max(wide), min(far), max(far), min(low), max(low), min(top), max(top), sorted(under)))


stand = key()
make('parado', [stand, stand], step=30)

# O pano no chão, com o braço dobrado embaixo dele e a máscara para baixo.
heap = key(at=(.02, .02, -CHEST + .055), turn=(0, 0, 24), size=(1.36, 1.36, .13), head=(84, 0, -14), hat=(-.05, .0, .005), flat=.42,
           mid=(0, 0, -MID + .030, 1.55), hem=(0, .02, .004, 1.80), wild=1.0,
           up=(-.75, -.62, -.02), fore=(.30, .95, .03), hand=(.90, .42, .03), tips=(.95, .20, -.02), thin=.80)
make('caido', [heap, heap], step=30)
# Algo se mexe embaixo: um lado sobe e assenta, e os dedos aparecem.
lump = key(heap, at=(.05, .04, -CHEST + .14), size=(1.20, 1.20, .30), mid=(.03, .02, -MID + .075, 1.28))
peep = key(heap, at=(.03, .05, -CHEST + .085), size=(1.26, 1.26, .20), up=(.45, .60, .0), fore=(.35, .93, .0), hand=(.10, .97, -.03), tips=(-.05, .98, -.08))
make('mexendo', keyed([(0, heap), (10, lump), (18, key(heap, at=(.02, .03, -CHEST + .07))), (30, peep), (42, peep), (52, heap), (75, heap)]))

# Sobe pela máscara, como se a puxassem por ela; a mão empurra o chão e fica para trás.
reach = key(peep, up=(.25, .80, .22), fore=(.35, .90, -.10), hand=(.10, .96, -.10), tips=(.05, .97, -.12), thin=1.0)
pulled = key(at=(-.03, .02, -.78), turn=(26, 14, 14), size=(1.05, 1.05, .70), head=(-22, 20, -8), hat=(0, 0, .02), flat=.85,
             mid=(0, 0, -.52, 1.28), hem=(0, 0, .004, 1.35), wild=.8, up=(.62, .60, .10), fore=(.20, .62, -.70), hand=(.05, .90, -.25), tips=(0, .98, -.06))
drawn_up = key(at=(.0, .05, -.36), turn=(30, -14, 6), size=(1, 1, .92), head=(18, -16, 0), mid=(0, 0, -.22, 1.14), hem=(0, 0, 0, 1.18), wild=.45,
               up=(.48, .40, -.70), fore=(.10, .45, -.88), hand=(0, .40, -.90), tips=(-.05, .50, -.85))
swing = key(at=(.03, -.03, .015), turn=(-6, 7, -4), head=(-10, -14, 0), hem=(0, 0, 0, 1.03))
make('levantando', dragged(keyed([(0, heap), (8, reach), (16, reach), (30, pulled), (36, pulled), (50, drawn_up), (62, swing), (72, stand), (78, stand)])))

# De manequim a bicho: primeiro só a máscara vira; depois o braço desprende.
turned_face = key(head=(4, -9, 38))
found = key(head=(8, 14, -4))
loose = key(at=(.03, .04, -.05), turn=(9, 8, -4), head=(10, 15, 2), up=(.34, .34, -.88), fore=(.05, .66, -.75), hand=(-.05, .60, -.80), tips=(-.10, .30, -.95))
make('acordando', dragged(keyed([(0, stand), (9, turned_face), (24, turned_face), (32, found), (44, found), (54, loose), (60, loose)])))

# Anda aos arrancos: o ombro do braço vai na frente e puxa; o pano vazio do outro lado se arrasta e alcança.
haul = key(at=(.03, .10, -.055), turn=(17, 9, 13), head=(-4, 14, -11), mid=(0, -.03, -.03, 1.0), hem=(0, -.05, 0, 1.04),
           up=(.32, .66, -.68), fore=(.02, .82, -.57), hand=(-.05, .60, -.80), tips=(-.10, .35, -.93))
catch = key(at=(-.025, -.03, -.010), turn=(5, -8, -10), head=(2, -6, 9), mid=(0, -.05, 0, 1.0), hem=(0, -.09, 0, 1.0),
            up=(.36, .12, -.92), fore=(.10, .42, -.90), hand=(0, .35, -.94), tips=(-.05, .25, -.97))
haul_low = key(haul, at=(.04, .12, -.085), turn=(22, 12, 10), head=(-10, 9, -6), up=(.42, .55, -.72), fore=(.10, .74, -.66))
make('andando', dragged(keyed([(0, haul), (13, catch), (18, catch), (30, haul_low), (43, key(catch, turn=(4, -10, -6))), (48, key(catch, turn=(4, -10, -6))), (60, haul)]), True))

# O golpe curto: recolhe a mão ao ombro e a joga de cima para baixo. O alcance é só o do braço.
cock = key(at=(.02, -.07, -.02), turn=(-9, 10, -20), head=(6, -10, 16), hem=(0, 0, 0, 1.04), up=(.70, -.35, .55), fore=(.18, .25, .95), hand=(.02, .55, .83), tips=(0, .95, .20))
cocked = key(cock, at=(.03, -.10, -.03), turn=(-13, 12, -26), up=(.62, -.46, .62))
make('erguendo', dragged(keyed([(0, mix(stand, cock, .8)), (3, cock), (10, cocked), (18, cocked)])))
chop = key(at=(-.02, .19, -.09), turn=(27, -4, 20), head=(-14, 6, -14), mid=(0, .06, -.03, 1), hem=(0, 0, 0, 1.02),
           up=(-.02, .97, -.12), fore=(-.10, .97, -.18), hand=(-.10, .86, -.50), tips=(-.10, .60, -.80))
spent = key(at=(-.05, .17, -.16), turn=(35, -8, 26), head=(-10, 4, -12), mid=(0, .06, -.05, 1), up=(-.12, .66, -.74), fore=(-.30, .45, -.84), hand=(-.25, .20, -.95), tips=(-.2, 0, -.98))
make('golpeando', dragged(keyed([(0, mix(cocked, chop, .55)), (2, chop), (4, chop), (9, spent), (14, spent), (24, stand)])))

# Um golpe a dobra: o pano cede onde bateu, e ela quase cai para trás.
dent = key(at=(-.10, -.20, -.10), turn=(-24, -20, 18), head=(-22, -16, 10), mid=(.02, -.11, -.03, .88), hem=(0, 0, 0, 1.05),
           up=(.62, .62, .20), fore=(.45, .85, .10), hand=(.35, .75, -.50), tips=(.2, .5, -.85))
bent = key(at=(.04, .02, -.20), turn=(38, 10, -6), head=(24, 12, 0), mid=(0, -.02, -.08, 1.06), hem=(0, 0, 0, 1.06),
           up=(.22, .30, -.93), fore=(-.10, .35, -.93), hand=(-.10, .1, -.99))
make('ferido', dragged(keyed([(0, mix(stand, dent, .75)), (2, dent), (5, dent), (12, bent), (18, bent), (27, stand)])))

# Morre vazia: o que havia dentro some de cima para baixo. O braço murcha para dentro, a máscara tomba, o pano assenta.
struck = key(dent, at=(-.05, -.14, -.05), turn=(-16, -10, 8), head=(-34, -10, 0), thin=.92)
hollow = key(at=(.0, -.03, -.34), turn=(10, -8, 10), size=(.80, .74, .88), head=(30, -14, 0), flat=.8, mid=(0, 0, -.13, .86), hem=(0, 0, 0, 1.12), wild=.3,
             up=(.25, .25, -.94), fore=(-.35, .30, -.88), hand=(-.3, .2, -.93), tips=(-.2, .2, -.95), thin=.62)
sinking = key(at=(.02, .03, -.84), turn=(16, -4, 18), size=(1.05, 1.0, .55), head=(62, -8, -8), hat=(-.02, .08, .02), flat=.6, mid=(0, 0, -.50, 1.18), hem=(0, .01, .003, 1.30), wild=.75,
              up=(-.45, -.20, -.70), fore=(-.10, .50, -.60), hand=(.30, .60, -.50), tips=(.5, .5, -.5), thin=.35)
# mais raso que o pano que ainda tem algo dentro: é como se sabe que acabou
empty = key(heap, thin=.12, size=(1.42, 1.42, .06), flat=.20, mid=(0, 0, -MID + .012, 1.62), hem=(0, .02, .003, 1.90), at=(.02, .02, -CHEST + .035))
swollen = key(empty, at=(.02, .02, -CHEST + .10), size=(1.26, 1.26, .24), mid=(0, 0, -MID + .06, 1.33))
make('murchando', keyed([(0, mix(stand, struck, .75)), (3, struck), (13, hollow), (24, sinking), (32, swollen), (45, empty), (48, empty)]))

for bone in pose:
    bone.matrix_basis = Matrix.Identity(4)
for track in animation.nla_tracks:
    track.mute = False
for o in list(scene.objects):
    if o not in (arm, body):
        bpy.data.objects.remove(o)
bpy.ops.export_scene.gltf(filepath=os.path.join(here, '../criatura.glb'), export_format='GLB', export_animation_mode='ACTIONS')
