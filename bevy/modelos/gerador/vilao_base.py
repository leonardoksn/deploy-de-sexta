"""O que os dois corpos do demônio têm em comum: a cena, o esqueleto que o personagem.py montou, o tecido do manto e as
peças soltas. Só dentro do Blender."""

import math
import os

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Quaternion, Vector as V
from PIL import Image, ImageDraw, ImageFilter

from materia import GLOW, encoded, few_colours, linear, painted, picture

source = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), 'vilao.glb')
# Quanto da própria cor cada parte emite (`materia.GLOW` é o máximo).
HORN, SKIN, HAND, LINING, CLOTH = .040, .012, .11, .035, .010
# A cor da luz da fenda.
EMBER = (2.2, .012, .008)
COLUMNS, ROWS = 8, 6
SIDES = (('l', -1), ('r', 1))

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.render.fps = 30
bpy.ops.import_scene.gltf(filepath=source)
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


def update():
    bpy.context.view_layer.update()


W, H, BIG = 256, 128, 4


def woven(name, seed, rises, holes, size_of, heat=1.0):
    """O tecido de um manto. `rises` é quanto os rasgos sobem da barra; `holes`, quantos furos; `size_of`, o tamanho deles;
    `heat`, quanto o vermelho do forro é mais vivo."""
    rng = np.random.default_rng(seed)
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
        rise = rng.uniform(*rises)
        shape([(x, H + 1), (x, H - short), (x + wide * .45, H - short * .3), (x + wide, H - short - 5), (x + wide, H + 1)], 255)
        shape([(x + wide - 1, H + 1), (x + wide + 1.5, H - rise * .5), (x + wide + gap * .5, H - rise),
               (x + wide + gap * .8, H - rise * .55), (x + wide + gap, H + 1)])
        shape([(x, H + 1), (x + 1, H - short), (x + wide * .5, H - short * .35), (x + wide, H - short * .8), (x + wide, H + 1)])
        x += wide + gap
    # Queimado por dentro: rasgos em pé, em gota, maiores perto do chão.
    for _ in range(holes):
        cx, cy = rng.uniform(4, W - 4), 26 + 78 * rng.random() ** .7
        size = size_of[0] + size_of[1] * (cy / H) ** 2 * rng.uniform(.4, 1.2)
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
    lining = hot * heat * (.40 + .75 * fold)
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
    return painted(name, picture(name, np.concatenate([both, alpha], -1)),
                     picture(f'{name}_luz', np.concatenate([encoded(linear(both) * own / GLOW), np.ones_like(alpha)], -1)), cut=True)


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


def half_way(name):
    return name.replace('manto_', 'manto_meio_')


def ember():
    """O material da fenda, à parte porque o jogo tira a névoa dele."""
    stuff = bpy.data.materials.new('fenda')
    stuff.use_nodes = True
    lamp = stuff.node_tree.nodes['Principled BSDF']
    lamp.inputs['Base Color'].default_value = (.02, 0, 0, 1)
    lamp.inputs['Roughness'].default_value = 1
    lamp.inputs['Emission Color'].default_value = (*(c / max(EMBER) for c in EMBER), 1)
    lamp.inputs['Emission Strength'].default_value = max(EMBER)
    stuff.use_backface_culling = True
    return stuff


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


def cape_of(body, strand, back, two_faced=True):
    """A chapa do manto, por fora e por dentro. `strand` dá cada linha dela."""
    made = bmesh.new()
    layer = made.verts.layers.deform.new()
    uv = made.loops.layers.uv.new('UVMap')
    number = {g.name: g.index for g in body.vertex_groups}
    for lined in (False, True):
        grid = []
        for k in range(2 * COLUMNS + 1):
            s, sign = SIDES[int(k > COLUMNS)]
            u = 1 - abs(k - COLUMNS) / COLUMNS
            top, held, hem, dragged = strand(u, s, sign)
            out = V((top.x + hem.x, top.y + hem.y - 2 * back, 0)).normalized()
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
                    loop[uv].uv = (x * .996 + .002, 1 - (v * .496 + (.502 if lined and two_faced else .002)))
    mesh = bpy.data.meshes.new('manto')
    made.to_mesh(mesh)
    made.free()
    cape = bpy.data.objects.new('manto', mesh)
    scene.collection.objects.link(cape)
    for group in body.vertex_groups:
        cape.vertex_groups.new(name=group.name)
    return cape


# ---------------------------------------------------------------- o casulo

# Na troca de forma o manto se fecha em volta dele e se rasga de cima a baixo. É a mesma peça nos dois arquivos, nas medidas
# da forma 1: no quadro da troca só ela aparece. De baixo para cima: altura, raio e quanto o meio dela vai para a frente.
FOLDS = [(0, .70, .14), (.30, .66, .14), (.62, .65, .16), (.95, .63, .20), (1.25, .62, .25), (1.48, .50, .28), (1.62, .06, .28)]
SHUT_COLUMNS, SMALL = 8, .01


def fold_name(s, row):
    return f'casulo_{s}_{row}'


def hinge(row):
    """Onde uma fileira do casulo se prende, atrás dele."""
    z, wide, ahead = FOLDS[row]
    return V((0, ahead - wide, z))


def shroud():
    """As duas metades, cada fileira num osso próprio. No repouso são tão pequenas que não se veem."""
    rng = np.random.default_rng(12)
    streaks = np.repeat(rng.random(24), 4)[:64] * .6 + np.repeat(rng.random(40), 2)[:64] * .4
    value = streaks[None, :, None] * .6 + rng.random((32, 64, 1)) * .4
    outer = np.array([.12, .040, .050]) + value * np.array([.30, .070, .080])
    inner = np.array([.16, .016, .022]) + value * np.array([.32, .030, .040])
    rgb = few_colours(np.concatenate([outer, inner]), 32)
    solid = np.ones((64, 64, 1), np.float32)
    stuff = painted('manto_casulo', picture('manto_casulo', np.concatenate([rgb, solid], -1)),
                    picture('manto_casulo_luz', np.concatenate([encoded(linear(rgb) * LINING / GLOW), solid], -1)))
    bpy.context.view_layer.objects.active = arm
    bpy.ops.object.mode_set(mode='EDIT')
    for s, _ in SIDES:
        for row in range(len(FOLDS)):
            bone = arm.data.edit_bones.new(fold_name(s, row))
            bone.head = V((0, -.02, 1.0))
            bone.tail = bone.head + V((0, 0, .12))
    bpy.ops.object.mode_set(mode='OBJECT')
    verts, faces, uvs, weights = [], [], [], []
    for inside in (False, True):
        for s, sign in SIDES:
            start = len(verts)
            for row, (z, wide, _) in enumerate(FOLDS):
                for c in range(SHUT_COLUMNS + 1):
                    # a borda da frente é rasgada, e uma metade passa por cima da outra
                    a = math.pi * c / SHUT_COLUMNS + (.13 + .10 * (-1) ** row if c == SHUT_COLUMNS else 0)
                    r = wide * (1 + (.10 - .012 * row if c % 2 else -.02) + .03 * math.sin(c * 2.3 + row * 1.7 + sign) + (.03 if sign > 0 else 0)) - (.006 if inside else 0)
                    p = V((sign * r * math.sin(a), wide - r * math.cos(a), .05 * (c % 2) if row == 0 else 0))
                    verts.append(V((0, -.02, 1.0)) + p * SMALL)
                    uvs.append((.02 + .96 * c / SHUT_COLUMNS, (.99 - .48 * row / len(FOLDS)) - (.5 if inside else 0)))
                    weights.append({fold_name(s, row): 1})
            for row in range(len(FOLDS) - 1):
                for c in range(SHUT_COLUMNS):
                    a = start + row * (SHUT_COLUMNS + 1) + c
                    ring = (a, a + 1, a + SHUT_COLUMNS + 2, a + SHUT_COLUMNS + 1)
                    faces.append(ring if (sign < 0) == inside else ring[::-1])
    return piece('casulo', verts, faces, uvs, weights, stuff)
