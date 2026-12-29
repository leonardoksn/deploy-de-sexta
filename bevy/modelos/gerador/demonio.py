# O manto, a luz da fenda e as poses do vilão. Lê e regrava ../vilao.glb, que o personagem.py acabou de montar:
#   blender -b --factory-startup --python-exit-code 1 -P personagem.py -- demonio
#   blender -b --factory-startup --python-exit-code 1 -P demonio.py
# O manto é uma chapa que vai do pulso de um lado ao do outro, passando por trás da cintura, com doze ossos que só mudam
# de lugar: um em cada pulso, cinco na barra e cinco a meia altura, para ele dobrar. Os furos são recorte da textura.
# Os nomes dos clips são os que `clip_of`, no personagens.rs, pede; os tempos são os quadros de cada `make`.
import math
import os

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Quaternion, Vector as V
from mathutils.bvhtree import BVHTree
from PIL import Image, ImageDraw, ImageFilter

here = os.path.dirname(os.path.abspath(__file__))
target = os.path.join(here, '../vilao.glb')
# A fenda acesa: a cor da luz, a altura do meio acima da junta da cabeça, metade do comprimento e metade da largura.
EMBER, SLIT = (2.2, .012, .008), (.146, .098, .020)
# O resto do corpo só tem um mínimo de luz própria, para a silhueta existir no escuro. A textura dela vai até GLOW.
GLOW = .11
HORN, SKIN, HAND, LINING, CLOTH = .040, .012, .11, .035, .010
COLUMNS, ROWS = 8, 6
# O comprimento do pano, do pulso e da cintura até a barra.
LONG, SKIRT = 1.34, 1.38
SIDES = (('l', -1), ('r', 1))

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.render.fps = 30
bpy.ops.import_scene.gltf(filepath=target)
arm = next(o for o in bpy.data.objects if o.type == 'ARMATURE')
body = next(o for o in bpy.data.objects if o.type == 'MESH' and o.parent is arm)
for o in list(bpy.data.objects):
    if o not in (arm, body):
        bpy.data.objects.remove(o)
animation = arm.animation_data
for track in list(animation.nla_tracks):
    animation.nla_tracks.remove(track)
animation.action = None
pose = arm.pose.bones
HUMAN = [b.name for b in arm.data.bones]


def linear(c):
    c = np.asarray(c, np.float32)
    return np.where(c <= .04045, c / 12.92, ((c + .055) / 1.055) ** 2.4)


def encoded(c):
    c = np.clip(c, 0, 1)
    return np.where(c <= .0031308, c * 12.92, 1.055 * c ** (1 / 2.4) - .055)


def picture(name, rgba):
    """Uma imagem de blocos; `rgba` de 0 a 1, com a primeira linha no alto."""
    h, w = rgba.shape[:2]
    image = bpy.data.images.new(name, w, h, alpha=True)
    image.pixels = rgba[::-1].astype(np.float32).ravel()
    image.pack()
    return image


def few_colours(rgb, count):
    small = Image.fromarray((np.clip(rgb, 0, 1) * 255).astype(np.uint8))
    return np.asarray(small.quantize(count, method=Image.MEDIANCUT, dither=Image.NONE).convert('RGB'), np.float32) / 255


def painted(name, colour, light, cut=False):
    """Material fosco com a cor e a luz própria em texturas sem suavização."""
    material = bpy.data.materials.new(name)
    material.use_nodes = True
    nodes, links = material.node_tree.nodes, material.node_tree.links
    bsdf = nodes['Principled BSDF']
    bsdf.inputs['Roughness'].default_value, bsdf.inputs['Metallic'].default_value = 1, 0
    bsdf.inputs['IOR'].default_value = 1.05
    texture = nodes.new('ShaderNodeTexImage')
    texture.image, texture.interpolation = colour, 'Closest'
    links.new(texture.outputs['Color'], bsdf.inputs['Base Color'])
    glow = nodes.new('ShaderNodeTexImage')
    glow.image, glow.interpolation = light, 'Closest'
    links.new(glow.outputs['Color'], bsdf.inputs['Emission Color'])
    bsdf.inputs['Emission Strength'].default_value = GLOW
    if cut:
        step = nodes.new('ShaderNodeMath')
        step.operation = 'GREATER_THAN'
        step.inputs[1].default_value = .5
        links.new(texture.outputs['Alpha'], step.inputs[0])
        links.new(step.outputs[0], bsdf.inputs['Alpha'])
    material.use_backface_culling = True
    return material


# ---------------------------------------------------------------- a luz do corpo

old = body.data.materials[0]
base = next(l.from_node.image for l in old.node_tree.links if l.to_socket.name == 'Base Color')
skin = np.array(base.pixels[:], np.float32).reshape(256, 256, 4)[::-1, :, :3].copy()
is_bone = (skin[..., 0] > skin[..., 2] + .025) & (skin.mean(-1) > .24)
# As mãos têm mais: erguidas, saem do facho da lanterna e somem contra o teto.
palms = Image.new('L', (256, 256), 0)
groups = {g.index for g in body.vertex_groups if g.name.startswith(('hand', 'index', 'middle', 'ring', 'pinky', 'thumb'))}
held = {v.index for v in body.data.vertices if v.groups and max(v.groups, key=lambda g: g.weight).group in groups}
for polygon in body.data.polygons:
    if all(i in held for i in polygon.vertices):
        corners = [body.data.uv_layers.active.data[i].uv for i in polygon.loop_indices]
        ImageDraw.Draw(palms).polygon([(c.x * 256, (1 - c.y) * 256) for c in corners], fill=255, outline=255)
low = linear(skin) * np.where(np.asarray(palms) > 0, HAND, np.where(is_bone, HORN, SKIN))[..., None]
print('OSSO', int(is_bone.sum()))
opaque = np.ones((256, 256, 1), np.float32)
flesh = painted('pele', picture('pele', np.concatenate([skin, opaque], -1)),
                picture('pele_luz', np.concatenate([encoded(low / GLOW), opaque], -1)))
body.data.materials.clear()
body.data.materials.append(flesh)

# ---------------------------------------------------------------- a textura do manto: em cima o pano, embaixo o forro

W, H, BIG = 256, 128, 4
rng = np.random.default_rng(21)
sheet = Image.new('L', (W * BIG, H * BIG), 255)
pen = ImageDraw.Draw(sheet)


def shape(points, fill=0):
    pen.polygon([(x * BIG, y * BIG) for x, y in points], fill=fill)


# A barra acaba em tiras de comprimentos diferentes, e entre elas o rasgo sobe em cunha.
x = 0
while x < W:
    wide = rng.uniform(7, 17)
    short = rng.uniform(0, 26)
    gap = rng.uniform(4, 9)
    rise = rng.uniform(16, 58)
    shape([(x, H + 1), (x, H - short), (x + wide * .45, H - short * .3), (x + wide, H - short - 5), (x + wide, H + 1)], 255)
    shape([(x + wide - 1, H + 1), (x + wide + 1.5, H - rise * .5), (x + wide + gap * .5, H - rise),
           (x + wide + gap * .8, H - rise * .55), (x + wide + gap, H + 1)])
    shape([(x, H + 1), (x + 1, H - short), (x + wide * .5, H - short * .35), (x + wide, H - short * .8), (x + wide, H + 1)])
    x += wide + gap
# Queimado por dentro: rasgos em pé, em gota, maiores perto do chão.
for _ in range(46):
    cx, cy = rng.uniform(4, W - 4), 26 + 78 * rng.random() ** .7
    size = 1.2 + 4.2 * (cy / H) ** 2 * rng.uniform(.4, 1.2)
    tall = size * rng.uniform(1.6, 3.6)
    bend = rng.uniform(-2, 2)
    ring = [(cx + size * math.sin(a) * (1 - .45 * math.cos(a)) + bend * math.cos(a), cy + tall * math.cos(a))
            for a in np.linspace(0, math.tau, 14)[:-1]]
    shape([(px + rng.normal(0, .35), py) for px, py in ring])
solid = np.asarray(sheet.resize((W, H), Image.BOX), np.float32) / 255 > .5
solid[:4] = True
# a borda de tudo o que está rasgado vira cinza claro: é o que separa o manto preto do fundo preto
thick = Image.fromarray((~solid * 255).astype(np.uint8))
rim = (np.asarray(thick.filter(ImageFilter.MaxFilter(3))) > 0) & solid
near = (np.asarray(thick.filter(ImageFilter.MaxFilter(7))) > 0) & solid & ~rim
down = np.linspace(0, 1, H)[:, None]
across = np.arange(W)
streak = sum(a * np.sin(across * f + p) for a, f, p in ((.5, .19, 1), (.3, .47, 2), (.2, 1.13, 5)))[None] * .5 + .5
grain = rng.random((H, W)) * .25 + .75
fold = np.clip(streak * grain, 0, 1)[..., None]
cloth = np.array([.050, .040, .052]) + fold * np.array([.120, .098, .108])
hot = np.array([.40, .028, .028]) * (1 - down[..., None]) + np.array([.21, .013, .036]) * down[..., None]
lining = hot * (.40 + .75 * fold)
# Sujo: manchas quase pretas, que escorrem, e mais delas perto do chão.
blot = np.asarray(Image.fromarray((rng.random((9, 26)) * 255).astype(np.uint8)).resize((W, H), Image.BICUBIC), np.float32) / 255
drip = np.asarray(Image.fromarray((rng.random((3, 74)) * 255).astype(np.uint8)).resize((W, H), Image.BICUBIC), np.float32) / 255
grime = np.clip((blot * .6 + drip * .55 + down * .22 - .62) * 5, 0, 1)[..., None]
lining = lining * (1 - grime * .64) + np.array([.030, .014, .012]) * grime * .64
# A borda clara vem em pedaços e só por fora: inteira, em volta de cada furo, parecia uma letra.
broken = (np.sin(across * .9 + 3 * np.sin(down * 21)) + np.sin(down * 47 + across * .23)) > .35
for paint, edge, burnt in ((cloth, [.27, .24, .23], [.03, .02, .03]), (lining, [.10, .010, .015], [.07, .008, .012])):
    paint[near | rim] = burnt
    paint[rim & broken] = edge
# Sem cor de borda por baixo dos furos: a amostra é sem suavização.
both = few_colours(np.concatenate([cloth, lining]), 48)
alpha = np.concatenate([solid, solid]).astype(np.float32)[..., None]
own = np.concatenate([np.full((H, 1, 1), CLOTH), np.full((H, 1, 1), LINING)])
fabric = painted('manto', picture('manto', np.concatenate([both, alpha], -1)),
                 picture('manto_luz', np.concatenate([encoded(linear(both) * own / GLOW), np.ones_like(alpha)], -1)), cut=True)

# ---------------------------------------------------------------- a chapa e os ossos dela

REST = {b.name: b.head_local.copy() for b in arm.data.bones}
HIP, BACK, AT = REST['pelvis'].z, REST['pelvis'].y, REST['pelvis']
# Onde cada osso está no repouso. A barra é medida com o braço caído.
SPOTS = {'manto_costas': V((0, BACK - .50, .02))}
for s, sign in SIDES:
    SPOTS[f'manto_pulso_{s}'] = REST[f'lowerarm_{s}'].lerp(REST[f'hand_{s}'], .86)
    SPOTS[f'manto_frente_{s}'] = V((sign * .84, BACK + .10, .02))
    SPOTS[f'manto_lado_{s}'] = V((sign * .60, BACK - .34, .02))
HUNG = {f'manto_frente_{s}': SPOTS[f'manto_pulso_{s}'] for s, _ in SIDES}
HUNG |= {f'manto_lado_{s}': V((sign * .165, BACK - .03, HIP + .02)) for s, sign in SIDES}
HUNG['manto_costas'] = V((0, BACK - .155, HIP + .02))
HEMS = list(HUNG)


def half_way(name):
    return name.replace('manto_', 'manto_meio_')


for name in HEMS:
    SPOTS[half_way(name)] = HUNG[name].lerp(SPOTS[name], .5)
bpy.context.view_layer.objects.active = arm
bpy.ops.object.mode_set(mode='EDIT')
for name, spot in SPOTS.items():
    bone = arm.data.edit_bones.new(name)
    bone.head, bone.tail = spot, spot + V((0, 0, .12))
bpy.ops.object.mode_set(mode='OBJECT')
for name in SPOTS:
    body.vertex_groups.new(name=name)
WAIST = .52


def strand(u, s, sign):
    """Uma linha do manto, do alto à barra; `u` vai de 0, no pulso, a 1, no meio das costas."""
    wrist, front, side, back = (f'manto_{n}' for n in (f'pulso_{s}', f'frente_{s}', f'lado_{s}', 'costas'))
    if u < WAIST:
        t = u / WAIST
        hip = V((sign * .165, BACK - .03, HIP + .02))
        top = SPOTS[wrist].lerp(hip, t) - V((0, 0, .13 * math.sin(math.pi * t)))
        return top, {wrist: 1 - t, 'pelvis': t}, SPOTS[front].lerp(SPOTS[side], t), {front: 1 - t, side: t}
    t = (u - WAIST) / (1 - WAIST)
    a = t * math.pi / 2
    top = V((sign * .165 * math.cos(a), BACK - .03 - .125 * math.sin(a), HIP + .02))
    return top, {'pelvis': 1}, SPOTS[side].lerp(SPOTS[back], t), {side: 1 - t, back: t}


made = bmesh.new()
layer = made.verts.layers.deform.new()
uv = made.loops.layers.uv.new('UVMap')
number = {g.name: g.index for g in body.vertex_groups}
grids = []
for lined in (False, True):
    grid = []
    for k in range(2 * COLUMNS + 1):
        s, sign = SIDES[int(k > COLUMNS)]
        u = 1 - abs(k - COLUMNS) / COLUMNS
        top, held, hem, dragged = strand(u, s, sign)
        out = V((top.x + hem.x, top.y + hem.y - 2 * BACK, 0)).normalized()
        line = []
        for row in range(ROWS + 1):
            v = row / ROWS
            # abre em sino perto do chão, e as dobras se alternam
            p = top.lerp(hem, v) - out * .10 * math.sin(math.pi * v) + out * (.035 * v * (-1) ** k)
            vert = made.verts.new(p)
            bent = {half_way(n): w for n, w in dragged.items()}
            for names, amount in ((held, max(0, 1 - 2 * v)), (bent, 1 - abs(2 * v - 1)), (dragged, max(0, 2 * v - 1))):
                for name, w in names.items():
                    if w * amount > .001:
                        vert[layer][number[name]] = vert[layer].get(number[name], 0) + w * amount
            line.append((vert, (k / (2 * COLUMNS), v)))
        grid.append(line)
    for a, b in zip(grid, grid[1:]):
        for i in range(ROWS):
            ring = [a[i], a[i + 1], b[i + 1], b[i]]
            face = made.faces.new([c[0] for c in (ring[::-1] if lined else ring)])
            face.smooth = True
            face.material_index = 1
            spot = {c[0]: c[1] for c in ring}
            for loop in face.loops:
                x, v = spot[loop.vert]
                loop[uv].uv = (x * .996 + .002, 1 - (v * .496 + (.502 if lined else .002)))
sheet_mesh = bpy.data.meshes.new('manto')
made.to_mesh(sheet_mesh)
made.free()
cape = bpy.data.objects.new('manto', sheet_mesh)
scene.collection.objects.link(cape)
for group in body.vertex_groups:
    cape.vertex_groups.new(name=group.name)
# --- as tiras da cintura, por cima do pano liso da malha, e as garras dos pés
rest_mesh = BVHTree.FromPolygons([v.co for v in body.data.vertices], [p.vertices for p in body.data.polygons])


def piece(name, verts, faces, uvs, weights, material):
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata(verts, [], faces)
    layer = mesh.uv_layers.new(name='UVMap')
    for loop in mesh.loops:
        layer.data[loop.index].uv = uvs[loop.vertex_index]
    made = bpy.data.objects.new(name, mesh)
    scene.collection.objects.link(made)
    for i, held in enumerate(weights):
        for group, w in held.items():
            (made.vertex_groups.get(group) or made.vertex_groups.new(name=group)).add([i], w, 'REPLACE')
    for polygon in mesh.polygons:
        polygon.use_smooth = True
    mesh.materials.append(material)
    return made


verts, faces, uvs, weights = [], [], [], []
STRIPS = 9
for k in range(STRIPS):
    middle_x = (k / (STRIPS - 1) - .5) * .40
    long = (.40, .62, .47, .74, .55, .83, .44, .66, .38)[k]
    start = len(verts)
    for row in range(3):
        v = row / 2
        z = HIP + .015 - long * v
        for side in (-1, 1):
            x = middle_x * (1 + .10 * v) + side * (.036 - .010 * v)
            hit = rest_mesh.ray_cast(V((x, 2, min(z, HIP + .01))), V((0, -1, 0)))[0]
            y = max(hit.y if hit and hit.y > -.05 else .06, .05) + .014 + .012 * (k % 2) + .02 * v
            verts.append(V((x, y, z)))
            uvs.append((.02 + (k * .104 + (side + 1) * .034) % .95, 1 - (.12 + .378 * v)))
            thigh = .7 * v
            right = min(1, max(0, .5 + x / .16))
            weights.append({'pelvis': 1 - thigh, 'thigh_r': thigh * right, 'thigh_l': thigh * (1 - right)})
    for row in range(2):
        a = start + row * 2
        faces.append((a, a + 1, a + 3, a + 2))
strips = piece('tiras', verts, faces, uvs, weights, fabric)

tone = np.where(is_bone, np.abs(skin.mean(-1) - .42), 9)
row, column = np.unravel_index(tone.argmin(), tone.shape)
spot = ((column + .5) / 256, 1 - (row + .5) / 256)
verts, faces, weights = [], [], []
for s, sign in SIDES:
    sole = [v.co for v in body.data.vertices if v.co.z < .11 and v.co.x * sign > .05]
    tip = max(sole, key=lambda c: c.y)
    for aside, out, thick in ((-.045, .085, .020), (.002, .115, .023), (.047, .080, .019)):
        start = len(verts)
        root = V((tip.x + aside, tip.y - .075, .030))
        verts += [root + V((-thick, 0, -.024)), root + V((thick, 0, -.024)), root + V((0, 0, .034)),
                  root + V((-thick * .7, .05 + out * .3, -.022)), root + V((thick * .7, .05 + out * .3, -.022)),
                  root + V((0, .05 + out * .3, .026)), root + V((aside * .5, .05 + out, -.026))]
        for a, b in ((0, 1), (1, 2), (2, 0)):
            faces.append(tuple(start + n for n in (a, b, b + 3, a + 3)))
            faces.append(tuple(start + n for n in (a + 3, b + 3, 6)))
        weights += [{f'ball_{s}': 1}] * 7
toes = piece('garras', verts, faces, [spot] * len(verts), weights, flesh)
fixed = bmesh.new()
fixed.from_mesh(toes.data)
bmesh.ops.recalc_face_normals(fixed, faces=fixed.faces)
fixed.to_mesh(toes.data)
fixed.free()
# A fenda: uma lasca acesa rente ao rosto. É um material à parte porque o jogo tira a névoa dela.
ember = bpy.data.materials.new('fenda')
ember.use_nodes = True
lamp = ember.node_tree.nodes['Principled BSDF']
lamp.inputs['Base Color'].default_value = (.02, 0, 0, 1)
lamp.inputs['Roughness'].default_value = 1
lamp.inputs['Emission Color'].default_value = (*(c / max(EMBER) for c in EMBER), 1)
lamp.inputs['Emission Strength'].default_value = max(EMBER)
ember.use_backface_culling = True
middle, half, wide = SLIT
edge = []
# na malha de repouso: `body.ray_cast` mede a posada
face = BVHTree.FromPolygons([v.co for v in body.data.vertices], [p.vertices for p in body.data.polygons])
for i in range(9):
    along = i / 4 - 1
    z = REST['head'].z + middle + half * along
    across = wide * (1 - along * along)
    pair = []
    for x in (-across, across):
        spot = face.ray_cast(V((x, 2, z)), V((0, -1, 0)))[0]
        assert spot, 'a fenda ficou fora do rosto'
        pair.append(V((x, spot.y + .005, z)))
    edge += pair
glow = bpy.data.meshes.new('fenda')
glow.from_pydata(edge, [], [(2 * i + 1, 2 * i, 2 * i + 2, 2 * i + 3) for i in range(8)])
glow.uv_layers.new(name='UVMap')
slit = bpy.data.objects.new('fenda', glow)
scene.collection.objects.link(slit)
slit.vertex_groups.new(name='head').add(list(range(len(edge))), 1, 'REPLACE')
glow.materials.append(ember)
sheet_mesh.materials.append(flesh)
sheet_mesh.materials.append(fabric)
body.data.materials.append(fabric)
body.data.materials.append(ember)
body.data.uv_layers.active.name = 'UVMap'
bpy.ops.object.select_all(action='DESELECT')
cape.select_set(True)
slit.select_set(True)
strips.select_set(True)
toes.select_set(True)
body.select_set(True)
bpy.context.view_layer.objects.active = body
bpy.ops.object.join()
body.data.calc_loop_triangles()
print('TRIANGULOS', len(body.data.loop_triangles), 'NO_MANTO', sum(t.material_index == 1 for t in body.data.loop_triangles))
outer = [p for p in body.data.polygons if p.material_index == 1][:2 * COLUMNS * ROWS]
print('PANO_PARA_FORA', sum(p.normal.dot(V((p.center.x, p.center.y - BACK - .2, 0))) > 0 for p in outer), 'de', len(outer))

# ---------------------------------------------------------------- poses

X, Y, Z = V((1, 0, 0)), V((0, 1, 0)), V((0, 0, 1))
FLESH = [v.index for v in body.data.vertices]
cloth_verts = {i for p in body.data.polygons if p.material_index == 1 for i in p.vertices}
FLESH = np.array([i for i in FLESH if i not in cloth_verts])
part = {g.index: g.name for g in body.vertex_groups}
heaviest = [part[max(v.groups, key=lambda g: g.weight).group] if v.groups else '' for v in body.data.vertices]
LEGS = np.array([i for i in FLESH if heaviest[i].startswith(('calf', 'foot', 'ball', 'thigh'))])
TRUNK = np.array([i for i in FLESH if not heaviest[i].startswith(('head', 'neck'))])
CAPE = [tuple(p.vertices) for p in body.data.polygons if p.material_index == 1][:2 * COLUMNS * ROWS]
low_legs = set(LEGS.tolist())
SHINS = [tuple(p.vertices) for p in body.data.polygons
         if p.material_index == 0 and all(i in low_legs and not heaviest[i].startswith('thigh') for i in p.vertices)]


def update():
    bpy.context.view_layer.update()


def shown():
    data = body.evaluated_get(bpy.context.evaluated_depsgraph_get()).data
    at = np.empty(len(data.vertices) * 3, np.float32)
    data.vertices.foreach_get('co', at)
    return at.reshape(-1, 3)


def spin(name, q):
    """Gira o osso no mundo, em volta da cabeça dele."""
    bone = pose[name]
    at = bone.head.copy()
    bone.matrix = Matrix.Translation(at) @ q.to_matrix().to_4x4() @ Matrix.Translation(-at) @ bone.matrix
    update()


def turn(name, axis, degrees):
    if degrees:
        spin(name, Quaternion(axis, math.radians(degrees)))


def aim(name, child, wanted, follow=0.0):
    """Aponta o osso para `wanted`; `follow` é quanto do movimento que ele já tinha continua."""
    now = (pose[child].head - pose[name].head).normalized()
    goal = V(wanted).normalized().lerp(now, follow).normalized()
    spin(name, now.rotation_difference(goal))


def bend(upper, lower, end, goal, pole):
    """Leva a ponta de um membro de dois ossos até `goal`, com o joelho ou o cotovelo para o lado de `pole`."""
    root = pose[upper].head.copy()
    a = (pose[lower].head - root).length
    b = (pose[end].head - pose[lower].head).length
    line = V(goal) - root
    far = min(max(line.length, abs(a - b) + .01), a + b - .004)
    along = line.normalized()
    side = V(pole) - along * V(pole).dot(along)
    side.normalize()
    reach = (a * a - b * b + far * far) / (2 * far)
    joint = root + along * reach + side * math.sqrt(max(a * a - reach * reach, 0))
    aim(upper, lower, joint - root)
    aim(lower, end, root + along * far - joint)


def arms(left, right, follow=0.0):
    for s, (upper, fore) in (('l', left), ('r', right)):
        aim(f'upperarm_{s}', f'lowerarm_{s}', upper, follow)
        aim(f'lowerarm_{s}', f'hand_{s}', fore, follow)


def both_arms(upper, fore):
    return [((sign * upper[0], *upper[1:]), (sign * fore[0], *fore[1:])) for _, sign in SIDES]


def sampled(name):
    """Os ossos de um clip, quadro a quadro. O último repete o primeiro."""
    action = bpy.data.actions[name]
    animation.action = action
    animation.action_slot = action.slots[0]
    first, last = (int(round(f)) for f in action.frame_range)
    frames = []
    for f in range(first, last + 1):
        scene.frame_set(f)
        frames.append({n: pose[n].matrix_basis.copy() for n in HUMAN})
    animation.action = None
    return frames


still, walk, run = sampled('parado')[:1], sampled('andando'), sampled('correndo')
for n in HUMAN:
    pose[n].matrix_basis = still[0][n]
update()
ANKLE = {s: pose[f'foot_{s}'].head.copy() for s, _ in SIDES}
FLAT = {s: pose[f'foot_{s}'].matrix.to_quaternion() for s, _ in SIDES}
AHEAD = {n: arm.data.bones[n].matrix_local.to_quaternion() for n in ('neck_01', 'head')}
OPEN = both_arms((.50, -.04, -.86), (.40, .26, -.88))
HANG = both_arms((.24, -.02, -.97), (.16, .22, -.96))

# Uma pose chave. `hip` é quanto a cintura sai do lugar; `lean`, `twist` e `roll` inclinam o tronco para a frente, para a
# esquerda e de lado; `arch` curva só as costas; `yaw` vira o corpo todo menos o rosto, que olha para `nod` (baixo) e
# `look` (esquerda) medidos no mundo. `lf` e `rf` são os tornozelos: lado, frente, altura e quanto o bico desce.
# Os braços são duas direções ou, com três, onde a mão está e para onde vai o cotovelo. O resto é do manto: `flare`, quanto
# abre; `trail`, quanto o ar o leva para trás; `sweep`, para onde vai o que sobra no chão; `lay`, a que altura.
BASE = dict(hip=(0, 0, 0), lean=0, twist=0, roll=0, arch=0, yaw=0, nod=7, look=0, la=OPEN[0], ra=OPEN[1],
            lf=(-.20, 0, .13, 0), rf=(.20, 0, .13, 0), lk=(-.12, 1, 0), rk=(.12, 1, 0), ground=0,
            flare=.20, trail=0, sweep=(.25, -.97), lay=.02)


def at_hand(name, spot, pole):
    return ('mao', name, V(spot), V(pole))


def body_of(k):
    """O tronco, a cabeça e as pernas de uma pose; os braços vêm depois."""
    for n in HUMAN:
        pose[n].matrix_basis = still[0][n]
    update()
    hips = pose['pelvis']
    hips.matrix = Matrix.Translation(V(k['hip'])) @ hips.matrix
    update()
    heading = Quaternion(Z, math.radians(k['yaw']))
    turn('pelvis', X, -k['lean'] * .5)
    turn('pelvis', Y, k['roll'] * .5)
    turn('pelvis', Z, k['yaw'])
    across = heading @ X
    for bone in ('spine_01', 'spine_02', 'spine_03'):
        turn(bone, across, -(k['lean'] * .5 + k['arch']) / 3)
        turn(bone, Z, k['twist'] / 3)
        turn(bone, Y, k['roll'] / 6)
    gaze = Quaternion(Z, math.radians(k['look'])) @ Quaternion(X, -math.radians(k['nod']))
    for bone, share in (('neck_01', .5), ('head', 1)):
        now = pose[bone].matrix.to_quaternion()
        spin(bone, now.slerp(gaze @ AHEAD[bone], share) @ now.inverted())
    for s, foot, knee in (('l', k['lf'], k['lk']), ('r', k['rf'], k['rk'])):
        goal = heading @ V(foot[:3])
        bend(f'thigh_{s}', f'calf_{s}', f'foot_{s}', goal, heading @ V(knee))
        now = pose[f'foot_{s}'].matrix.to_quaternion()
        spin(f'foot_{s}', heading @ Quaternion(X, -math.radians(foot[3])) @ FLAT[s] @ now.inverted())


def key(like=None, **changes):
    """Uma pose, a partir de outra. A mão num ponto vira as direções que a levam até lá."""
    k = {**(like or BASE), **changes}
    if any(k[a][0] == 'mao' for a in ('la', 'ra')):
        body_of(k)
        if k['ground']:
            sink(k)
            body_of(k)
        for a, s in (('la', 'l'), ('ra', 'r')):
            if k[a][0] != 'mao':
                continue
            bend(f'upperarm_{s}', f'lowerarm_{s}', f'hand_{s}', k[a][2], k[a][3])
            joints = [pose[f'{n}_{s}'].head.copy() for n in ('upperarm', 'lowerarm', 'hand')]
            k[a] = tuple(tuple((q - p).normalized()) for p, q in zip(joints, joints[1:]))
    return k


def sink(k):
    """Encosta o corpo no chão."""
    low = shown()[TRUNK, 2].min()
    k['hip'] = (k['hip'][0], k['hip'][1], k['hip'][2] - low * k['ground'])


def mix(a, b, t):
    t = t * t * (3 - 2 * t)
    k = {}
    for name, p in a.items():
        q = b[name]
        if name in ('la', 'ra'):
            k[name] = tuple(tuple(V(u).normalized().lerp(V(w).normalized(), t)) for u, w in zip(p, q))
        elif isinstance(p, tuple):
            k[name] = tuple(u + (w - u) * t for u, w in zip(p, q))
        else:
            k[name] = p + (q - p) * t
    return k


def wrist(s):
    return pose[f'lowerarm_{s}'].head.lerp(pose[f'hand_{s}'].head, .86)


def taken(cloth):
    """A pose de agora e o que o manto precisa saber dela."""
    hips = pose['pelvis'].matrix @ arm.data.bones['pelvis'].matrix_local.inverted()
    tops = {name: hips @ top for name, top in HUNG.items()}
    for s, _ in SIDES:
        tops[f'manto_frente_{s}'] = wrist(s)
    return {n: pose[n].matrix_basis.copy() for n in HUMAN}, tops, cloth, shown()[LEGS]


def keyed(timeline):
    """Os quadros de uma lista de (quadro, pose)."""
    frames = []
    for i in range(timeline[-1][0] + 1):
        for (start, a), (end, b) in zip(timeline, timeline[1:]):
            if i <= end:
                break
        k = mix(a, b, min(1, max(0, (i - start) / max(end - start, 1))))
        for _ in range(2 if k['ground'] > .01 else 1):
            body_of(k)
            arms(k['la'], k['ra'])
            if k['ground'] > .01:
                sink(k)
        frames.append(taken(k))
    return frames


def gait(frames, shape, **cloth):
    """Os quadros de um andar que já existe, com o que `shape` muda."""
    done = []
    for frame in frames:
        for n in HUMAN:
            pose[n].matrix_basis = frame[n]
        update()
        shape()
        done.append(taken({**BASE, **cloth}))
    return done


def drape(frames, loops, clear):
    """Onde o pano está em cada quadro. A barra segue a ponta de cima com atraso, e o meio com menos; o que passa do
    comprimento dele fica no chão. Com `clear`, ele não entra nas pernas."""
    count = len(frames)
    laps = count - 1 if loops else count

    def earlier(i, lag):
        return frames[(i - lag) % laps if loops else max(0, i - lag)]

    hems = []
    for i, (_, tops, k, _) in enumerate(frames):
        spots = {f'manto_pulso_{s}': tops[f'manto_frente_{s}'] for s, _ in SIDES}
        for name in HEMS:
            top, sign = tops[name], {'l': -1, 'r': 1}.get(name[-1], 0) if name != 'manto_costas' else 0
            if name.startswith('manto_frente'):
                long, out = LONG, V((sign * k['flare'], -.10 - k['trail'] * .5, 0))
            elif sign:
                long, out = SKIRT, V((sign * (.22 + k['flare']), -.24 - k['trail'] * .85, 0))
            else:
                long, out = SKIRT, V((0, -.30 - k['trail'], 0))
            # erguida pelo ar, a barra não estica
            out *= min(1, .96 * long / out.length)
            drop = min(math.sqrt(long * long - out.length_squared), max(.01, top.z - k['lay']))
            slack = max(0, long - math.hypot(out.length, drop))
            sweep = V((k['sweep'][0] * sign, k['sweep'][1], 0))
            first = long - slack
            for spot, share, lag in ((half_way(name), .5, 1), (name, 1, 3)):
                late = earlier(i, lag)[1][name]
                from_top = V((late.x, late.y, top.z))
                far = long * share
                p = from_top + (out - Z * drop) * min(1, far / first) + sweep * max(0, far - first)
                p.z = max(p.z, k['lay'])
                spots[spot] = p
        hems.append(spots)
    if clear:
        # O calcanhar de trás empurra o pano, um pouco antes e um pouco depois de chegar lá.
        for name in HEMS:
            if name.startswith('manto_frente'):
                continue
            for spot in (half_way(name), name):
                side = {'l': -1, 'r': 1}.get(name[-1], 0) if name != 'manto_costas' else 0
                limits = []
                for i, (_, _, _, legs) in enumerate(frames):
                    near = np.abs(legs[:, 2] - hems[i][spot].z) < .24
                    if side:
                        near &= legs[:, 0] * side > -.02
                    limits.append(legs[near, 1].min() - .09 if near.any() else 9)
                for i in range(count):
                    around = [(i + d) % laps if loops else min(count - 1, max(0, i + d)) for d in range(-3, 4)]
                    limit = min(limits[a] + .035 * abs(d) for a, d in zip(around, range(-3, 4)))
                    hems[i][spot].y = min(hems[i][spot].y, limit)
    return hems


def make(name, frames, loops=False, clear=True, step=1.0):
    hems = drape(frames, loops, clear)
    if name in bpy.data.actions:
        bpy.data.actions.remove(bpy.data.actions[name])
    action = bpy.data.actions.new(name)
    animation.action = action
    before = {}
    boxes, soles, pierced = [], [], []
    for i, ((bones, _, _, _), spots) in enumerate(zip(frames, hems)):
        frame = 1 + i * step
        for n in HUMAN:
            pose[n].matrix_basis = bones[n]
        for n, spot in spots.items():
            pose[n].matrix_basis = Matrix.Translation(arm.data.bones[n].matrix_local.to_quaternion().inverted() @ (spot - SPOTS[n]))
        for bone in pose:
            bone.rotation_mode = 'QUATERNION'
            q = bone.rotation_quaternion
            if bone.name in before and before[bone.name].dot(q) < 0:
                bone.rotation_quaternion = -q
            before[bone.name] = bone.rotation_quaternion.copy()
            bone.keyframe_insert('rotation_quaternion', frame=frame)
            if bone.name in SPOTS or bone.name == 'pelvis':
                bone.keyframe_insert('location', frame=frame)
        update()
        at = shown()
        boxes.append((np.ptp(at[:, 0]), at[:, 1].max(), at[:, 2].max()))
        soles.append(at[FLESH, 2].min())
        points = [V(p) for p in at]
        crossed = BVHTree.FromPolygons(points, CAPE).overlap(BVHTree.FromPolygons(points, SHINS))
        pierced.append(len({b for _, b in crossed}))
    animation.action = None
    track = animation.nla_tracks.new()
    track.name = name
    track.strips.new(name, 1, action)
    track.mute = True
    wide, far, tall = zip(*boxes)
    print('CLIP %-18s %3d quadros  LARGO %.2f a %.2f  ALTO %.2f a %.2f  FRENTE %.2f  CHAO %.2f a %.2f  FURA %d em %d quadros' % (
        name, len(frames), min(wide), max(wide), min(tall), max(tall), max(far), min(soles), max(soles), max(pierced),
        sum(p > 0 for p in pierced)))


# ---------------------------------------------------------------- os passos


def walking():
    arms(*both_arms((.42, -.06, -.90), (.34, .22, -.91)), .30)


def running():
    arms(*both_arms((.62, -.42, -.66), (.52, .10, -.85)), .30)


def closed():
    arms(*both_arms((.13, .02, -.99), (-.05, .34, -.94)), .15)
    # de cabeça baixa: os chifres também passam por baixo da verga
    turn('neck_01', X, -8)


stand = key()
make('parado', keyed([(0, stand), (1, stand)]), step=30)
make('andando', gait(walk, walking, flare=.16, trail=.12), True)
make('correndo', gait(run, running, flare=.20, trail=.62), True)


def charging():
    # o corpo todo para a frente, a cabeça de chifres abaixada e os dois braços abertos para agarrar
    turn('spine_01', X, -16)
    turn('spine_02', X, -8)
    turn('neck_01', X, 6)
    arms(*both_arms((.52, .72, -.30), (.10, .96, .06)), .12)


make('investindo', gait(run, charging, flare=.24, trail=.85), True)
make('estreito', gait(walk, closed, flare=.10, trail=.16), True)
make('estreito_correndo', gait(run, closed, flare=.10, trail=.50), True)

# ---------------------------------------------------------------- o golpe

WIDE = ((-.80, .10, -.55), (-.72, .42, -.50))
# Já na primeira pose a mão passa da cabeça: a segunda, um nono de segundo depois, é o aviso inteiro.
rising = key(hip=(0, -.05, -.05), lean=-5, twist=-14, la=WIDE, ra=((.80, -.25, .35), (.30, .05, .95)), flare=.30,
             lf=(-.21, .10, .13, 0), rf=(.22, -.16, .15, 10))
raised = key(rising, hip=(0, -.10, -.07), lean=-10, twist=-18, ra=((.56, -.30, .78), (.10, .06, .99)), rf=(.23, -.28, .19, 18), flare=.34)
cocked = key(raised, hip=(0, -.15, -.11), lean=-14, twist=-23, nod=12, ra=((.50, -.42, .76), (.02, -.22, .97)))
make('erguendo', keyed([(0, rising), (3, raised), (13, cocked), (24, cocked)]))
# A regra fere no instante em que o golpe começa: a primeira pose já está a meio caminho, e a segunda acerta.
# O corpo avança com o golpe: os pés vão junto, e a mão chega ao alcance que a regra usa.
going = key(cocked, hip=(0, .34, -.14), lean=6, twist=-6, ra=((.34, .40, .85), (.08, .40, .91)), trail=.25,
            lf=(-.20, .72, .24, -15), rf=(.23, -.10, .20, 35))
hits = key(hip=(0, .88, -.27), lean=30, twist=26, nod=8, la=((-.72, -.50, -.45), (-.75, -.15, -.62)),
           ra=((.10, .97, -.12), (-.08, .97, -.20)), lf=(-.20, 1.30, .13, 0), rf=(.22, .36, .29, 48), flare=.26, trail=.35)
stuck = key(hits, hip=(0, .92, -.46), lean=58, twist=20, nod=24, flare=.10, trail=.05,
            la=((-.22, -.55, -.80), (-.10, .10, -.98)), ra=at_hand('r', (.06, 1.78, .20), (1, 0, .6)))
through = mix(hits, stuck, .55)
make('golpeando', keyed([(0, mix(going, hits, .55)), (2, hits), (6, through), (10, stuck), (28, stuck)]))
tug = key(stuck, hip=(0, .84, -.40), lean=50, twist=6, nod=10, ra=at_hand('r', (.06, 1.78, .20), (1, 0, .6)))
free = key(hip=(0, .62, -.22), lean=22, twist=-12, nod=8, ra=((.45, .55, -.10), (.25, .75, .55)), la=stuck['la'],
           lf=(-.20, 1.02, .13, 0), rf=(.21, .10, .16, 20), flare=.12)
back = key(hip=(0, .26, -.10), lean=10, ra=((.40, .25, -.70), (.30, .60, -.50)), lf=(-.20, .52, .24, -10), rf=(.20, -.02, .13, 0), flare=.14)
make('presa', keyed([(0, stuck), (4, tug), (8, stuck), (12, tug), (15, stuck), (18, free), (23, back), (27, stand), (30, stand)]))

# --- a estocada, para o vão de uma porta: nada passa dos ombros nem da verga
LINE = dict(lf=(-.13, .24, .13, 0), rf=(.14, -.30, .18, 20), flare=.05)
ready = key(hip=(0, -.06, -.30), lean=12, twist=-20, nod=10, la=((-.06, -.30, -.95), (.04, .40, -.90)),
            ra=((.42, -.10, .42), (-.12, .10, .98)), **LINE)
drawn = key(ready, hip=(0, -.12, -.36), lean=15, twist=-28, nod=14, ra=((.40, -.22, .44), (-.14, -.04, .98)))
make('erguendo_porta', keyed([(0, ready), (3, drawn), (24, drawn)]))
thrust = key(hits, twist=30, lean=28, la=((-.10, -.62, -.75), (-.02, -.10, -.99)), ra=((-.06, 1, .02), (-.10, .99, -.04)),
             lf=(-.13, 1.30, .13, 0), rf=(.14, .36, .29, 48), flare=.04, trail=.30)
leaves = key(drawn, hip=(0, .34, -.16), lean=16, twist=-8, lf=(-.13, .72, .22, -10), rf=(.14, -.08, .20, 35), trail=.2)
make('golpeando_porta', keyed([(0, mix(leaves, thrust, .55)), (2, thrust), (7, thrust), (11, stuck), (28, stuck)]))

# ---------------------------------------------------------------- os outros golpes

# A investida: desce de uma vez, com os braços para trás e o rosto em quem joga; um pé raspa o chão.
crouched = key(hip=(0, -.20, -.40), lean=50, nod=2, la=((-.62, -.66, -.30), (-.42, -.84, .12)), ra=((.62, -.66, -.30), (.42, -.84, .12)),
               lf=(-.24, .26, .13, 0), rf=(.25, -.34, .22, 36), flare=.36)
coiled = key(crouched, hip=(0, -.30, -.50), lean=58, nod=0, la=((-.60, -.72, -.10), (-.44, -.80, .34)), ra=((.60, -.72, -.10), (.44, -.80, .34)),
             rf=(.25, -.56, .24, 42))
make('preparando', keyed([(0, mix(stand, crouched, .75)), (3, crouched), (10, key(coiled, rf=(.25, -.30, .22, 36))), (16, coiled), (26, coiled)]))
# Contra a parede: a cabeça vai para trás, e ele fica de pé por pouco, de um lado para o outro.
bounced = key(hip=(0, -.20, -.10), lean=-24, roll=-9, nod=-30, look=-24, la=((-.86, .10, .25), (-.60, .45, .60)),
              ra=((.80, .20, -.25), (.55, .60, .10)), lf=(-.21, .06, .13, 0), rf=(.24, -.36, .15, 12), flare=.32)
slumped = key(bounced, hip=(-.10, -.04, -.26), lean=40, roll=12, nod=44, look=16, la=((-.30, .30, -.90), (-.12, .25, -.96)),
              ra=((.52, .55, -.10), (-.55, .30, .78)), rf=(.25, -.22, .14, 6), flare=.18)
swaying = key(slumped, hip=(.12, -.02, -.20), lean=32, roll=-12, nod=36, look=-14, la=((-.50, .30, -.80), (-.35, .45, -.82)))
make('atordoado', keyed([(0, mix(stand, bounced, .8)), (3, bounced), (12, slumped), (22, slumped), (32, swaying), (41, key(swaying, lean=18, roll=-3, nod=14)), (47, stand)]))
# A varredura: o tronco torce, com o braço da garra atravessado no peito; e solta tudo de uma vez para o lado e para trás.
wrapped = key(hip=(0, -.04, -.26), lean=16, twist=48, roll=-6, nod=8, la=((-.62, -.60, -.50), (-.50, -.40, -.77)),
              ra=((-.22, .78, -.34), (-.96, .16, .02)), lf=(-.26, .10, .13, 0), rf=(.27, -.12, .14, 8), flare=.12)
tight = key(wrapped, twist=58, hip=(0, -.06, -.31), lean=20)
make('recolhendo', keyed([(0, mix(stand, wrapped, .7)), (3, wrapped), (8, tight), (14, tight)]))
across = key(wrapped, twist=0, lean=14, ra=((.35, .92, -.05), (.10, .99, .02)), flare=.34)
swept = key(hip=(0, .02, -.22), lean=10, twist=-62, roll=6, nod=8, look=-30, la=((-.70, .62, -.20), (-.40, .88, -.10)),
            ra=((.96, .05, .02), (.99, -.08, .06)), lf=(-.28, .16, .13, 0), rf=(.28, -.10, .15, 12), flare=.46, trail=.10)
make('varrendo', keyed([(0, mix(across, swept, .45)), (2, swept), (7, key(swept, twist=-74)), (14, key(swept, twist=-70, lean=18)), (24, stand)]))
# O estilhaço: a mão vai ao peito e arranca a tira; o outro braço aponta, e o da tira recua inteiro.
torn = key(hip=(0, -.02, -.08), lean=14, twist=18, nod=10, la=((-.40, .10, -.90), (-.20, .50, -.84)),
           ra=at_hand('r', (.02, .40, 1.42), (1, -.2, .3)), flare=.22)
ripped = key(torn, lean=2, twist=-16, ra=at_hand('r', (.58, .24, 1.62), (1, -.6, .1)), la=((-.32, .72, -.55), (-.10, .96, -.10)))
drawn_back = key(hip=(0, -.16, -.16), lean=-9, twist=-44, nod=8, la=((-.42, .90, .06), (.10, .98, .12)),
                 ra=((.84, -.50, .20), (.46, -.50, .73)), lf=(-.22, .36, .13, 0), rf=(.26, -.40, .18, 16), flare=.34)
make('mirando', keyed([(0, mix(stand, torn, .7)), (3, torn), (7, torn), (12, ripped), (18, drawn_back), (32, key(drawn_back, twist=-49, lean=-12))]))
hand = pose['hand_r'].head
print('A MÃO DE QUEM MIRA (lado, frente, altura): %.2f %.2f %.2f' % tuple(hand))
loosed = key(hip=(0, .26, -.18), lean=24, twist=34, nod=8, la=((-.62, -.55, -.55), (-.50, -.50, -.70)),
             ra=((.02, .99, .04), (-.12, .98, -.10)), lf=(-.21, .56, .13, 0), rf=(.24, -.20, .24, 40), flare=.30, trail=.25)
past = key(loosed, hip=(0, .28, -.26), lean=38, twist=48, ra=((-.20, .72, -.66), (-.55, .40, -.72)), trail=.05)
make('lancando', keyed([(0, mix(drawn_back, loosed, .6)), (2, loosed), (7, past), (12, past), (20, stand)]))

# ---------------------------------------------------------------- ferido e no chão

jerk = key(hip=(0, -.12, -.08), lean=-20, twist=30, roll=8, nod=-24, look=28, la=((-.75, .35, .10), (-.55, .60, .50)),
           ra=((.70, -.45, -.25), (.60, -.10, -.75)), lf=(-.20, .06, .13, 0), rf=(.22, -.30, .16, 15), flare=.26)
hunched = key(jerk, hip=(0, -.08, -.14), lean=20, twist=14, roll=5, nod=16, look=0, la=((-.35, .35, -.85), (.55, .60, -.30)),
              ra=((.50, -.10, -.85), (.40, .30, -.85)), flare=.18)
make('ferido', keyed([(0, mix(stand, jerk, .7)), (3, jerk), (10, hunched), (30, hunched)]))
buckle = key(hunched, hip=(0, -.04, -.30), lean=26, rf=(.20, -.34, .20, 40))
kneeling = key(hip=(0, -.02, -.70), lean=34, twist=-6, nod=30, la=at_hand('l', (-.30, .42, .74), (-1, -.3, .2)),
               ra=at_hand('r', (.42, .52, .17), (1, -.4, .3)), lf=(-.22, .36, .13, 0), rf=(.20, -.50, .25, 74),
               rk=(.10, 1, -.4), flare=.24)
heaving = key(kneeling, hip=(0, -.02, -.66), lean=28, nod=4)
make('ajoelhando', keyed([(0, buckle), (6, kneeling), (24, kneeling), (44, heaving), (60, heaving)]))

DOWN = dict(ground=1, sweep=(.12, .99), lay=.015, flare=.08)
lying = key(hip=(0, -1.00, -1.14), lean=-88, nod=-62, look=14, la=((-.62, .78, -.08), (-.30, .95, -.05)),
            ra=((.66, .72, -.08), (.10, .98, .10)), lf=(-.24, .11, .12, -62), rf=(.20, .08, .12, -70), lk=(-.5, .2, 1), rk=(.4, 0, 1), **DOWN)
reel = key(hip=(0, -.12, -.10), lean=-18, nod=-22, la=((-.80, .30, .20), (-.60, .50, .60)), ra=((.80, .20, -.10), (.60, .40, .40)), flare=.30)
folding = key(reel, hip=(0, -.42, -.48), lean=-32, nod=-12, lf=(-.22, .06, .13, 0), rf=(.21, .04, .13, 0))
dropping = key(folding, hip=(0, -.82, -.98), lean=-58, nod=-34, sweep=(.45, .89), ground=.6,
               lf=(-.23, .10, .13, -20), rf=(.20, .08, .13, -25))
make('caindo', keyed([(0, reel), (8, folding), (15, dropping), (20, lying), (23, key(lying, nod=-54)), (26, lying), (30, lying)]), clear=False)

# De bruços: um braço puxa enquanto o outro vai buscar o chão adiante.
PRONE = dict(hip=(0, -.62, -1.12), lean=84, arch=-34, nod=4, ground=1, sweep=(.30, -.95), lay=.20, flare=.10,
             lk=(-1, .1, -.1), rk=(1, .1, -.1))
OUT, IN = (.30, 1.02, .16), (.50, .42, .14)


def crawling(reaching):
    sign = {'l': -1, 'r': 1}
    hands = {s: at_hand(s, (sign[s] * (OUT if s == reaching else IN)[0], *(OUT if s == reaching else IN)[1:]), (sign[s], 0, .8)) for s in 'lr'}
    legs = {f'{s}f': (sign[s] * (.20 if s == reaching else .30), -1.70 if s == reaching else -1.48, .10, 168) for s in 'lr'}
    lead = sign[reaching]
    return key(**PRONE, la=hands['l'], ra=hands['r'], twist=lead * 12, look=-lead * 6, roll=lead * 4, **legs)


right, left = crawling('r'), crawling('l')
make('arrastando', keyed([(0, right), (6, right), (20, left), (26, left), (40, right)]), True, clear=False)
sitting = key(hip=(0, -.72, -1.08), lean=-28, nod=0, la=at_hand('l', (-.42, -1.02, .16), (-1, -.4, .3)),
              ra=at_hand('r', (.42, -1.02, .16), (1, -.4, .3)), lf=(-.22, .02, .13, 0), rf=(.21, -.12, .13, 0), ground=.9, sweep=(.6, -.6))
gathered = key(hip=(0, -.24, -.76), lean=44, nod=18, la=at_hand('l', (-.36, .50, .30), (-1, -.3, .3)),
               ra=at_hand('r', (.38, .46, .17), (1, -.4, .3)), lf=(-.22, .08, .13, 0), rf=(.21, -.20, .19, 30))
heavy = key(hip=(0, -.06, -.30), lean=34, nod=16, la=HANG[0], ra=HANG[1], rf=(.20, -.10, .14, 6))
make('levantando', keyed([(0, lying), (4, lying), (16, sitting), (28, gathered), (33, gathered), (43, heavy), (54, stand), (58, stand)]), clear=False)

# ---------------------------------------------------------------- procurar, encarar e o fim

touch = key(hip=(0, .02, -.03), lean=6, ra=at_hand('r', (.26, .66, 1.46), (1, -.2, -.6)), la=HANG[0], flare=.14)
pull = key(touch, hip=(0, .0, -.04), twist=-16, ra=at_hand('r', (.70, .38, 1.42), (1, -.6, -.4)))
peer = key(pull, hip=(0, .14, -.10), lean=22, twist=-6, nod=10, look=20, lf=(-.20, .22, .13, 0), rf=(.20, -.12, .14, 6))
make('agarrando', keyed([(0, mix(stand, touch, .6)), (6, touch), (12, touch), (20, pull), (32, peer), (52, peer), (62, key(peer, look=-24, nod=16)),
                         (86, key(peer, look=-24, nod=16)), (96, key(peer, look=4, nod=26)), (120, key(peer, look=4, nod=26))]))
under = key(hip=(0, -.16, -.68), lean=62, nod=20, look=18, la=at_hand('l', (-.40, .62, .25), (-1, -.3, .4)),
            ra=at_hand('r', (.40, .60, .80), (1, -.3, .3)), lf=(-.26, .16, .13, 0), rf=(.25, -.26, .24, 35), flare=.16)
make('abaixando', keyed([(0, mix(stand, under, .35)), (9, under), (34, under), (44, key(under, look=-26)), (70, key(under, look=-26)),
                         (80, key(under, look=0, nod=30)), (120, key(under, look=0, nod=30))]))

# O corpo ainda aponta para outro lado; o rosto chega primeiro, espera, e só então o resto vem.
aside = key(yaw=48, look=44, la=HANG[0], ra=HANG[1], flare=.10)
found = key(aside, look=0, nod=9)
facing = key(found, yaw=0, lean=4)
make('encarando', keyed([(0, mix(aside, found, .35)), (4, found), (16, found), (27, facing), (45, facing)]))

upright = key(hip=(0, .70, -.08), lean=8, nod=44, la=HANG[0], ra=HANG[1], lf=(-.20, .98, .13, 0), rf=(.20, .52, .15, 10), flare=.14)
over = key(upright, hip=(0, .86, -.12), lean=26, nod=54, look=7, rf=(.20, .70, .13, 0))
bowed = key(over, hip=(0, .84, -.48), lean=46, nod=40, look=0, la=at_hand('l', (-.42, 1.45, .62), (-1, -.4, .2)),
            ra=at_hand('r', (.20, 1.62, .78), (1, -.4, .4)), rf=(.21, .48, .20, 32), flare=.22)
make('derrota', keyed([(0, stuck), (12, upright), (24, over), (34, over), (52, bowed), (75, bowed)]))

for bone in pose:
    bone.matrix_basis = Matrix.Identity(4)
for track in animation.nla_tracks:
    track.mute = False
bpy.ops.export_scene.gltf(filepath=target, export_format='GLB', export_extras=True, export_animation_mode='ACTIONS')
