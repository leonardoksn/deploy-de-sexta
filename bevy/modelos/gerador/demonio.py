# O manto, a luz da fenda e as poses do vilão. Lê e regrava ../vilao.glb, que o personagem.py acabou de montar:
#   blender -b --factory-startup --python-exit-code 1 -P personagem.py -- demonio
#   blender -b --factory-startup --python-exit-code 1 -P demonio.py
# O manto é uma chapa que vai do pulso de um lado ao do outro, passando por trás da cintura, com sete ossos que só mudam
# de lugar: um em cada pulso e cinco na barra. Os furos são recorte da textura. Os clips:
#   parado, andando, correndo   os do esqueleto humano, com os braços abertos o bastante para segurar o manto
#   estreito                    o andar com os braços e o manto fechados, para uma porta de 1,2 m
#   agarrando                   o aviso: o braço direito sobe e o manto abre (o jogo pede por este nome)
#   golpe                       a garra desce; o jogo ainda não a usa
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
GLOW = .05
HORN, SKIN, LINING, CLOTH = .040, .012, .035, .010
COLUMNS, ROWS = 8, 5
# Da barra ao pulso: com o braço erguido, a barra sai do chão.
LONG = 1.34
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
low = linear(skin) * np.where(is_bone, HORN, SKIN)[..., None]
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
cloth = np.array([.055, .045, .065]) + fold * np.array([.115, .100, .125])
hot = np.array([.36, .028, .028]) * (1 - down[..., None]) + np.array([.19, .012, .035]) * down[..., None]
lining = hot * (.45 + .75 * fold)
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
            for names, amount in ((held, 1 - v), (dragged, v)):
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
body.select_set(True)
bpy.context.view_layer.objects.active = body
bpy.ops.object.join()
body.data.calc_loop_triangles()
print('TRIANGULOS', len(body.data.loop_triangles), 'NO_MANTO', sum(t.material_index == 1 for t in body.data.loop_triangles))
outer = [p for p in body.data.polygons if p.material_index == 1][:2 * COLUMNS * ROWS]
print('PANO_PARA_FORA', sum(p.normal.dot(V((p.center.x, p.center.y - BACK - .2, 0))) > 0 for p in outer), 'de', len(outer))

# ---------------------------------------------------------------- poses


def update():
    bpy.context.view_layer.update()


def spin(name, q):
    """Gira o osso no mundo, em volta da cabeça dele."""
    bone = pose[name]
    at = bone.head.copy()
    bone.matrix = Matrix.Translation(at) @ q.to_matrix().to_4x4() @ Matrix.Translation(-at) @ bone.matrix
    update()


def turn(name, axis, degrees):
    spin(name, Quaternion(axis, math.radians(degrees)))


def aim(name, child, wanted, follow=0.0):
    """Aponta o osso para `wanted`; `follow` é quanto do movimento que ele já tinha continua."""
    now = (pose[child].head - pose[name].head).normalized()
    goal = V(wanted).normalized().lerp(now, follow).normalized()
    spin(name, now.rotation_difference(goal))


def arms(left, right, follow=0.0):
    for s, (upper, fore) in (('l', left), ('r', right)):
        aim(f'upperarm_{s}', f'lowerarm_{s}', upper, follow)
        aim(f'lowerarm_{s}', f'hand_{s}', fore, follow)


def both_arms(upper, fore):
    return [((sign * upper[0], *upper[1:]), (sign * fore[0], *fore[1:])) for _, sign in SIDES]


def sampled(name):
    """Os ossos de um clip, quadro a quadro, sem o último, que repete o primeiro."""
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


def wrist(s):
    return pose[f'lowerarm_{s}'].head.lerp(pose[f'hand_{s}'].head, .86)


def put(frames, shape):
    """As poses do corpo: `frames` com o que `shape(i)` muda em cada uma."""
    done = []
    for i, frame in enumerate(frames):
        for n in HUMAN:
            pose[n].matrix_basis = frame[n]
        update()
        shape(i)
        done.append(({n: pose[n].matrix_basis.copy() for n in HUMAN}, {s: wrist(s) for s, _ in SIDES}, pose['pelvis'].head.copy()))
    return done


def drape(posed, flare, trail, loops, lag=4, sway=.0, side=None):
    """Onde a barra está em cada quadro: segue o pulso e a cintura com atraso, e nunca sobe mais do que o pano deixa."""
    count = len(posed)
    laps = count - 1 if loops else count
    hems = []
    for i in range(count):
        then = posed[(i - lag) % laps if loops else max(0, i - lag)]
        phase = math.tau * i / max(laps, 1)
        spots = {}
        for s, sign in SIDES:
            hand, hip = then[1][s], then[2]
            wide = flare[0] + sway * math.sin(phase + (0 if s == 'l' else math.pi))
            front = V((hand.x + sign * wide, hand.y - .10 - trail * .5, 0))
            front.z = max(.02, posed[i][1][s].z - LONG)
            spots[f'manto_frente_{s}'] = front
            aside = V((hip.x + sign * (side or .30 + flare[0]), hip.y - .20 - trail * .8, 0))
            aside = aside.lerp(V((front.x, front.y - .30, front.z)), flare[1])
            aside.z = max(.02, front.z * .45)
            spots[f'manto_lado_{s}'] = aside
        spots['manto_costas'] = V((then[2].x + sway * .6 * math.sin(phase), then[2].y - .42 - trail, .02))
        for s, _ in SIDES:
            spots[f'manto_pulso_{s}'] = posed[i][1][s]
        hems.append(spots)
    return hems


def make(name, posed, hems, step=1.0):
    if name in bpy.data.actions:
        bpy.data.actions.remove(bpy.data.actions[name])
    action = bpy.data.actions.new(name)
    animation.action = action
    before = {}
    tall, wide = [], []
    for i, ((bones, _, _), spots) in enumerate(zip(posed, hems)):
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
        shown = body.evaluated_get(bpy.context.evaluated_depsgraph_get()).data
        at = np.array([v.co[:] for v in shown.vertices])
        wide.append(np.ptp(at[:, 0]))
        tall.append(at[:, 2].max())
    animation.action = None
    track = animation.nla_tracks.new()
    track.name = name
    track.strips.new(name, 1, action)
    track.mute = True
    print('CLIP', name, len(posed), 'LARGURA %.2f a %.2f' % (min(wide), max(wide)), 'ALTO %.2f a %.2f' % (min(tall), max(tall)))


X, Y, Z = V((1, 0, 0)), V((0, 1, 0)), V((0, 0, 1))
still, walk, run = sampled('parado')[:1], sampled('andando'), sampled('correndo')
OPEN = both_arms((.50, -.04, -.86), (.40, .26, -.88))


def standing(_):
    arms(*OPEN)
    turn('head', X, -7)


def walking(_):
    arms(*both_arms((.42, -.06, -.90), (.34, .22, -.91)), .30)


def running(_):
    arms(*both_arms((.62, -.42, -.66), (.52, .10, -.85)), .30)


def closed(_):
    arms(*both_arms((.13, .02, -.99), (-.05, .34, -.94)), .15)
    # de cabeça baixa: os chifres também passam por baixo da verga
    turn('neck_01', X, -8)


calm = put(still * 2, standing)
make('parado', calm, drape(calm, (.20, .45), 0, False), 30)
steps = put(walk, walking)
make('andando', steps, drape(steps, (.16, .40), .12, True, 4, .04))
chase = put(run, running)
make('correndo', chase, drape(chase, (.20, .35), .62, True, 3, .06))
tight = put(walk, closed)
make('estreito', tight, drape(tight, (.06, .0), .16, True, 3, .01, .33))

# O golpe, em poses chave: tempo em quadros, tronco (inclina, torce), cabeça e os dois braços.
LEFT = ((-.80, .10, -.55), (-.72, .42, -.50))
KEYS = {
    'solto': (0, 0, *OPEN),
    'erguido': (-9, -16, LEFT, ((.62, -.30, .74), (.10, .06, .99))),
    'acerta': (17, 20, ((-.70, -.45, -.50), (-.75, -.10, -.60)), ((.08, .96, -.20), (-.22, .95, -.18))),
    'passa': (26, 30, ((-.65, -.55, -.50), (-.70, -.20, -.65)), ((-.30, .72, -.62), (-.72, .45, -.52))),
}


def between(a, b, t):
    t = t * t * (3 - 2 * t)
    a, b = KEYS[a], KEYS[b]
    mixed = [tuple(tuple(V(p).normalized().lerp(V(q).normalized(), t)) for p, q in zip(m, n)) for m, n in zip(a[2:], b[2:])]
    return a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, *mixed


def struck(timeline):
    def shape(i):
        for (start, a), (end, b) in zip(timeline, timeline[1:]):
            if i <= end:
                break
        lean, twist, left, right = between(a, b, min(1, max(0, (i - start) / max(end - start, 1))))
        for bone in ('spine_01', 'spine_02', 'spine_03'):
            turn(bone, X, -lean / 3)
            turn(bone, Z, twist / 3)
        # o rosto não sai de quem ele vai bater
        turn('neck_01', Z, -twist * .8)
        turn('neck_01', X, lean * .7)
        turn('head', X, -7)
        arms(left, right)
    return shape


# Sobe em 0,4 s e fica: o jogo repete o clip, e quatro segundos passam de qualquer aviso.
HOLD = 120
warn = put(still * (HOLD + 1), struck([(0, 'solto'), (12, 'erguido'), (HOLD, 'erguido')]))
make('agarrando', warn, drape(warn, (.30, .55), .0, False, 2))
blow = put(still * 28, struck([(0, 'erguido'), (4, 'acerta'), (9, 'passa'), (27, 'solto')]))
make('golpe', blow, drape(blow, (.24, .45), .10, False, 2))
for n in HUMAN:
    pose[n].matrix_basis = blow[4][0][n]
update()
at = np.array([v.co[:] for v in body.evaluated_get(bpy.context.evaluated_depsgraph_get()).data.vertices])
far = at[at[:, 1].argmax()]
print('ALCANCE %.2f m, a %.2f do chão' % (far[1], far[2]))

for bone in pose:
    bone.matrix_basis = Matrix.Identity(4)
for track in animation.nla_tracks:
    track.mute = False
bpy.ops.export_scene.gltf(filepath=target, export_format='GLB', export_extras=True, export_animation_mode='ACTIONS')
