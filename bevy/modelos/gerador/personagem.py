# O jogador e o vilão: a malha de poucos polígonos do Tripo presa ao esqueleto do jogo, com a textura sem
# suavização, os passos com a coluna mais dura e, no jogador, os movimentos de agachar por cinemática inversa.
#   blender -b --factory-startup --python-exit-code 1 -P personagem.py -- [jogador|vilao]
# Lê ../origem/<papel>-movimentos.glb (esqueleto e clips) e a malha (../origem/jogador-tripo.glb ou
# ../origem/vilao-tripo.glb, que o reduzir.py tira do modelo grande), e grava ../<papel>.glb.
import math
import os
import sys

import bpy
import numpy as np
from mathutils import Matrix, Quaternion, Vector as V

# As medidas são em metros, na pose da malha, do lado +X (o outro é o espelho). `vao` é onde acaba o tronco e
# começa o braço, em cada altura. `abre` são os graus a mais que os braços se afastam do corpo nos clips.
WHO = {
    'jogador': dict(
        height=1.86, target='../jogador.glb', abre=0,
        joints={'upperarm': (.180, 1.455), 'lowerarm': (.275, 1.215), 'hand': (.350, .960),
                'thigh': (.105, .960), 'calf': (.120, .500), 'foot': (.140, .100)},
        trunk={'pelvis': .985, 'neck_01': 1.550, 'head': 1.650},
        vao=[(.70, .285), (.95, .255), (1.18, .225), (1.33, .195)]),
    # O vilão: um corpo pendurado por quatro cabos, de braços compridos e pés caídos. `cabos` são os pontos de amarração
    # que ficam nas costas, dos dois lados: distância do meio e altura. `dedos` é até onde a mão desce, na régua de `ruler`.
    'vilao': dict(
        height=2.16, target='../vilao.glb', abre=5, pesado={'andando': 15, 'correndo': 12},
        passada={'correndo': .74}, cabos=(.095, 1.71), dedos=.50, clavicula=(.035, 1.80),
        joints={'upperarm': (.215, 1.754), 'lowerarm': (.335, 1.432), 'hand': (.445, 1.098),
                'thigh': (.105, 1.240), 'calf': (.118, .728), 'foot': (.118, .215)},
        trunk={'pelvis': 1.300, 'neck_01': 1.826, 'head': 1.910},
        vao=[(.70, .300), (.95, .290), (1.20, .270), (1.45, .235), (1.60, .212), (1.70, .200)]),
}
name_of = sys.argv[sys.argv.index('--') + 1] if '--' in sys.argv else 'jogador'
who = WHO[name_of]
here = os.path.dirname(os.path.abspath(__file__))
source = os.path.join(here, f'../origem/{name_of}-movimentos.glb')
model = os.path.join(here, f'../origem/{name_of}-tripo.glb')
target = os.path.join(here, who['target'])
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.render.fps = 30
bpy.ops.import_scene.gltf(filepath=source)
arm = next(o for o in bpy.data.objects if o.type == 'ARMATURE')
for o in list(bpy.data.objects):
    if o is not arm:
        bpy.data.objects.remove(o)

# ---------------------------------------------------------------- malha

before = set(bpy.data.objects)
bpy.ops.import_scene.gltf(filepath=model)
body = next(o for o in set(bpy.data.objects) - before if o.type == 'MESH')
world = body.matrix_world.copy()
body.parent = None
body.matrix_world = Matrix.Identity(4)
mesh = body.data
# O arquivo olha para +X; o personagem daqui olha para +Y, com os pés no chão.
mesh.transform(Matrix.Rotation(math.pi / 2, 4, 'Z') @ world)
# O arquivo repete os pontos nas costuras da textura: soldados, a luz não marca a costura.
import bmesh
if mesh.has_custom_normals:
    bpy.context.view_layer.objects.active = body
    bpy.ops.mesh.customdata_custom_splitnormals_clear()
soup = bmesh.new()
soup.from_mesh(mesh)
bmesh.ops.remove_doubles(soup, verts=soup.verts, dist=1e-4)
soup.to_mesh(mesh)
soup.free()
heights = [v.co.z for v in mesh.vertices]
mesh.transform(Matrix.Scale(who['height'] / (max(heights) - min(heights)), 4) @ Matrix.Translation((0, 0, -min(heights))))


def depth(x, z):
    """O meio da malha, de frente para trás, perto de um ponto visto de frente."""
    near = [v.co.y for v in mesh.vertices if abs(abs(v.co.x) - x) < .07 and abs(v.co.z - z) < .07]
    return (min(near) + max(near)) / 2 if near else 0.0


JOINTS = {n: (x, depth(x, z), z) for n, (x, z) in who['joints'].items()}
SIDES = ('l', 'r')
old = {b.name: b.head_local.copy() for b in arm.data.bones}
at, new = {}, {}
for s, sign in (('l', -1), ('r', 1)):
    for n, p in JOINTS.items():
        at[f'{n}_{s}'] = V((sign * p[0], p[1], p[2]))
# Cada osso guarda a direção que tinha no repouso (os clips são giros a partir dela) e ganha o comprimento da
# malha. O tronco desce ou sobe junto para os tornozelos ficarem na altura dos da malha.
for s in SIDES:
    for chain in (('upperarm', 'lowerarm', 'hand'), ('thigh', 'calf', 'foot')):
        names = [f'{n}_{s}' for n in chain]
        new[names[0]] = at[names[0]].copy()
        for a, b in zip(names, names[1:]):
            new[b] = new[a] + (old[b] - old[a]).normalized() * (at[b] - at[a]).length
lift = at['foot_l'].z - new['foot_l'].z
for s in SIDES:
    for n in ('thigh', 'calf', 'foot'):
        new[f'{n}_{s}'].z += lift
    new[f'ball_{s}'] = new[f'foot_{s}'] + old[f'ball_{s}'] - old[f'foot_{s}']
for n, z in who['trunk'].items():
    at[n] = V((0, depth(0, z), z))
    new[n] = at[n] + V((0, 0, lift))

bpy.context.view_layer.objects.active = arm
bpy.ops.object.mode_set(mode='EDIT')
moved = {}
for bone in arm.data.edit_bones:
    bone.use_connect = False


def shift(bone, inherited):
    delta = new[bone.name] - old[bone.name] if bone.name in new else inherited
    if bone.name.startswith(('spine', 'clavicle')):
        delta = V((0, 0, lift))
        if bone.name.startswith('clavicle') and 'clavicula' in who:
            x, z = who['clavicula']
            delta = V((-x if bone.name.endswith('_l') else x, old[bone.name].y, z + lift)) - old[bone.name]
    bone.head = bone.head + delta
    bone.tail = bone.tail + delta
    for child in bone.children:
        shift(child, delta)


for bone in [b for b in arm.data.edit_bones if not b.parent]:
    shift(bone, V((0, 0, 0)))
bpy.ops.object.mode_set(mode='OBJECT')
REST = {b.name: b.head_local.copy() for b in arm.data.bones}


def ramp(value, start, end):
    t = min(max((value - start) / (end - start), 0.0), 1.0)
    return t * t * (3 - 2 * t)


def mix(*parts):
    total = {}
    for amount, weights in parts:
        for k, w in weights.items():
            total[k] = total.get(k, 0) + amount * w
    return total


def ruler(p):
    """O ponto na régua em que os limites abaixo foram medidos: um corpo de 1,86 m e ombros a 0,19 m do meio."""
    j, t = who['joints'], who['trunk']
    mine = [0, j['foot'][1], j['calf'][1], t['pelvis'], j['upperarm'][1], t['neck_01'], t['head'], who['height']]
    z = float(np.interp(p.z, mine, [0, .095, .540, 1.010, 1.455, 1.560, 1.655, 1.86]))
    return V((p.x * .19 / j['upperarm'][0], p.y, z))


def torso(p):
    w = {'pelvis': 1}
    for name, start, end in (('spine_01', 1.04, 1.12), ('spine_02', 1.12, 1.22), ('spine_03', 1.20, 1.32)):
        t = ramp(p.z, start, end)
        w = mix((1 - t, w), (t, {name: 1}))
    # cabeça: a barba desce na frente; o capuz, atrás, fica nas costas
    front = ramp(p.y, .00, .07)
    edge = 1 - ramp(abs(p.x), .11, .14)
    neck = ramp(p.z, 1.53, 1.60) * edge * ramp(p.y, -.09, -.04)
    head = max(ramp(p.z, 1.62, 1.68), front * ramp(p.z, 1.535, 1.575)) * edge
    if p.z > 1.69:
        neck = head = 1
    w = mix((1 - neck, w), (neck, {'neck_01': 1}))
    return mix((1 - head, w), (head, {'head': 1}))


def arm_weights(p, s):
    shoulder, elbow, wrist = (at[f'{n}_{s}'] for n in ('upperarm', 'lowerarm', 'hand'))
    upper = (elbow - shoulder).normalized()
    fore = (wrist - elbow).normalized()
    bend = (upper + fore).normalized()
    low = ramp((p - elbow).dot(bend), -.055, .055)
    hand = ramp((p - wrist).dot(fore), -.012, .022)
    return {f'upperarm_{s}': 1 - low, f'lowerarm_{s}': low * (1 - hand), f'hand_{s}': low * hand}


def leg_weights(p, s):
    knee = 1 - ramp(p.z, .48, .60)
    ankle = 1 - ramp(p.z, .085, .135)
    toe = ramp(p.y, .05, .12)
    w = {f'thigh_{s}': 1 - knee, f'calf_{s}': knee}
    return mix((1 - ankle, w), (ankle, {f'foot_{s}': 1 - toe, f'ball_{s}': toe}))


def weigh(p):
    s = 'l' if p.x < 0 else 'r'
    q = ruler(p)
    x = abs(q.x)
    # O vão entre a manga e o tronco: abaixo da axila, o que está fora desta linha é braço.
    if who.get('dedos', .70) < q.z < 1.33 and abs(p.x) > np.interp(p.z, *zip(*who['vao'])):
        return arm_weights(p, s)
    if q.z >= 1.33 and x > .12:
        # ombro: passa aos poucos do tronco para o braço
        t = ramp(x + .25 * (1.45 - q.z), .155, .265)
        yoke = mix((.55, torso(q)), (.45, {f'clavicle_{s}': 1}))
        near = ramp(x, .12, .19)
        return mix((1 - t, mix((1 - near, torso(q)), (near, yoke))), (t, arm_weights(p, s)))
    if q.z < 1.0:
        down = 1 - ramp(q.z, .84, 1.00)
        # no meio, entre as pernas, os dois lados dividem
        other = 'r' if s == 'l' else 'l'
        own = .5 + .5 * ramp(x, .0, .05) if q.z > .6 else 1
        legs = mix((own, leg_weights(q, s)), (1 - own, leg_weights(q, other)))
        return mix((1 - down, torso(q)), (down, legs))
    return torso(q)


weights = [{k: w for k, w in weigh(v.co).items() if w > .001} for v in mesh.vertices]
# A pele em volta da argola do ombro sobe inteira com a clavícula: é por ali que o cabo puxa.
PEAKS = {}
if 'cabos' in who:
    for s, sign in (('l', -1), ('r', 1)):
        near = [v for v in mesh.vertices if .13 < sign * v.co.x < .30]
        PEAKS[s] = max(near, key=lambda v: v.co.z).index
        peak = mesh.vertices[PEAKS[s]].co.copy()
        for v in mesh.vertices:
            pull = 1 - ramp((v.co - peak).length, .05, .14)
            if pull > 0:
                weights[v.index] = mix((1 - pull, weights[v.index]), (pull, {f'clavicle_{s}': 1}))
if 'cabos' in who:
    # Pele nua: o braço içado estica a axila aos poucos, em vez de dobrá-la numa quina.
    beside = [[] for _ in mesh.vertices]
    for e in mesh.edges:
        a, b = e.vertices
        beside[a].append(b)
        beside[b].append(a)
    loose = [i for i, v in enumerate(mesh.vertices) if 1.45 < v.co.z < 1.84 and .10 < abs(v.co.x) < .33 and beside[i]]
    for _ in range(4):
        fresh = {i: mix((.5, weights[i]), *((.5 / len(beside[i]), weights[j]) for j in beside[i])) for i in loose}
        for i, w in fresh.items():
            weights[i] = w
weights = [dict(sorted(w.items(), key=lambda i: -i[1])[:4]) for w in weights]

# A malha às vezes solda a manga ao paletó abaixo do ombro, e o braço erguido levaria uma membrana junto:
# essas faces saem, e cada lado é fechado por si.
def side_of(i):
    arm_part = sum(w for k, w in weights[i].items() if k.startswith(('upperarm', 'lowerarm', 'hand')))
    total = sum(weights[i].values())
    return 1 if arm_part > .8 * total else -1 if arm_part < .2 * total else 0


soup = bmesh.new()
soup.from_mesh(mesh)
soup.verts.ensure_lookup_table()
uv = soup.loops.layers.uv.active
spot = {l.vert: l[uv].uv.copy() for f in soup.faces for l in f.loops}
# Quem não tem roupa não tem manga soldada: nada sai.
armpit = -1 if 'cabos' in who else who['joints']['upperarm'][1] - .10
bridges = [f for f in soup.faces
           if {1, -1} <= {side_of(v.index) for v in f.verts} and min(v.co.z for v in f.verts) < armpit]
rim = {e for f in bridges for e in f.edges}
bmesh.ops.delete(soup, geom=bridges, context='FACES_ONLY')
bmesh.ops.delete(soup, geom=[e for e in rim if e.is_valid and not e.link_faces], context='EDGES_FACES')
# Um leque para cada lado de cada metade do corpo: nenhum liga o braço ao tronco.
loops = {}
for e in rim:
    if e.is_valid and e.is_boundary:
        a, b = e.verts
        if side_of(a.index) == side_of(b.index) != 0:
            loop = e.link_loops[0]
            loops.setdefault((side_of(a.index), a.co.x < 0), []).append((loop.link_loop_next.vert, loop.vert))
soup.verts.index_update()
for edges in loops.values():
    # O contorno fica aberto na axila: a ponta liga de volta ao começo.
    starts = [a for a, _ in edges]
    ends = [b for _, b in edges]
    loose_starts = [v for v in starts if v not in ends]
    edges += [(end, start) for end, start in zip([v for v in ends if v not in starts], loose_starts)]
    around = list({v for pair in edges for v in pair})
    centre = soup.verts.new(sum((v.co for v in around), V()) / len(around))
    blend = mix(*((1 / len(around), weights[v.index]) for v in around))
    weights.append(dict(sorted(blend.items(), key=lambda i: -i[1])[:4]))
    spot[centre] = sum((spot[v] for v in around), V((0, 0))) / len(around)
    for a, b in edges:
        if soup.faces.get((a, b, centre)):
            continue
        face = soup.faces.new((a, b, centre))
        face.smooth = True
        for loop in face.loops:
            loop[uv].uv = spot[loop.vert]
# O que os leques não fecharam ficava como um buraco debaixo do ombro, à vista com o braço erguido.
rim = [e for e in soup.edges if e.is_boundary]
patches = bmesh.ops.holes_fill(soup, edges=rim, sides=0)['faces'] if rim else []
for face in patches:
    face.smooth = True
    for loop in face.loops:
        loop[uv].uv = spot[loop.vert]
bmesh.ops.recalc_face_normals(soup, faces=patches)
assert not any(e.is_boundary for e in soup.edges), 'sobrou buraco na malha'
print('MEMBRANAS', len(bridges), 'REMENDOS', len(patches))
soup.verts.index_update()
assert len(soup.verts) == len(weights)
soup.to_mesh(mesh)
soup.free()

# Desfaz a pose de A: cada ponto vai para onde o esqueleto em repouso o levaria de volta a ela.
skin = {}
for name in {k for w in weights for k in w}:
    base, turn, side = name, Quaternion(), name[-2:]
    if name[:-2] in ('upperarm', 'lowerarm', 'thigh', 'calf'):
        child = {'upperarm': 'lowerarm', 'lowerarm': 'hand', 'thigh': 'calf', 'calf': 'foot'}[name[:-2]] + side
        turn = (REST[child] - REST[name]).rotation_difference(at[child] - at[name])
    elif name.startswith('hand'):
        turn = (REST[name] - REST['lowerarm' + side]).rotation_difference(at[name] - at['lowerarm' + side])
    elif name.startswith(('foot', 'ball')):
        base = 'foot' + side
    if base in at:
        skin[name] = Matrix.Translation(at[base]) @ turn.to_matrix().to_4x4() @ Matrix.Translation(-REST[base])
    else:
        skin[name] = Matrix.Translation((0, 0, -lift))
for v, w in zip(mesh.vertices, weights):
    total = sum(w.values())
    blend = Matrix(((0,) * 4,) * 4)
    for name, amount in w.items():
        for i in range(4):
            for j in range(4):
                blend[i][j] += skin[name][i][j] * amount / total
    v.co = blend.inverted() @ v.co

# ---------------------------------------------------------------- argolas dos cabos

ANCHORS = {}
if 'cabos' in who:
    def ring(soup, centre, across, up, radius=.030, thick=.0085, around=8, sides=4):
        """Uma argola em pé: `up` aponta para onde o cabo puxa e `across` é o lado dela."""
        out = across.cross(up)
        rows = []
        for i in range(around):
            a = math.tau * i / around
            away = across * math.cos(a) + up * math.sin(a)
            rows.append([soup.verts.new(centre + away * (radius + thick * math.cos(b)) + out * thick * math.sin(b))
                         for b in (math.tau * (j + .5) / sides for j in range(sides))])
        return [soup.faces.new((rows[i][j], rows[(i + 1) % around][j], rows[(i + 1) % around][(j + 1) % sides],
                                rows[i][(j + 1) % sides])) for i in range(around) for j in range(sides)]

    # A cor é a de um ponto só da textura: o mais parecido com ferrugem escura.
    skin_image = next(n for n in mesh.materials[0].node_tree.nodes if n.type == 'TEX_IMAGE').image
    wide, tall = skin_image.size
    texels = np.array(skin_image.pixels[:], np.float32).reshape(tall, wide, 4)[..., :3]
    row, column = np.unravel_index(np.argmin(((texels - np.array((.27, .15, .10))) ** 2).sum(-1)), (tall, wide))
    rust = V(((column + .5) / wide, (row + .5) / tall))
    x, z = who['cabos']
    spots = []
    for s, sign in (('l', -1), ('r', 1)):
        spots.append((f'cabo_ombro_{s}', f'clavicle_{s}', mesh.vertices[PEAKS[s]].co.copy(), V((0, 0, 1))))
        # nas costas: o ponto mais de trás naquela altura
        near = [v.co for v in mesh.vertices if abs(v.co.x - sign * x) < .06 and abs(v.co.z + lift - z) < .06]
        spots.append((f'cabo_costas_{s}', 'spine_03', min(near, key=lambda p: p.y).copy(), V((0, -.75, .66)).normalized()))
    soup = bmesh.new()
    soup.from_mesh(mesh)
    uv = soup.loops.layers.uv.active
    for name, bone, foot, up in spots:
        before = len(soup.verts)
        centre = foot + up * .022
        faces = ring(soup, centre, V((1, 0, 0)), up)
        bmesh.ops.recalc_face_normals(soup, faces=faces)
        for face in faces:
            for loop in face.loops:
                loop[uv].uv = rust
        weights += [{bone: 1.0}] * (len(soup.verts) - before)
        ANCHORS[name] = (bone, centre + up * .030)
    soup.to_mesh(mesh)
    soup.free()

body.name = mesh.name = 'corpo'
# Facetado só nas quinas.
for polygon in mesh.polygons:
    polygon.use_smooth = True
mesh.set_sharp_from_angle(angle=math.radians(50))
for bone in arm.data.bones:
    body.vertex_groups.new(name=bone.name)
for i, w in enumerate(weights):
    total = sum(w.values())
    for bone, amount in w.items():
        body.vertex_groups[bone].add([i], amount / total, 'REPLACE')
body.parent = arm
body.modifiers.new('a', 'ARMATURE').object = arm

# A textura já vem em 256 px e 48 cores: entra como está.
tree = mesh.materials[0].node_tree
full = next(n for n in tree.nodes if n.type == 'TEX_IMAGE').image
side_ = full.size[0]
assert side_ == 256, side_
image = bpy.data.images.new(name_of, side_, side_, alpha=True)
image.pixels = np.array(full.pixels[:], dtype=np.float32)
image.pack()

material = bpy.data.materials.new(name_of)
material.use_nodes = True
nodes = material.node_tree.nodes
bsdf = nodes.get('Principled BSDF')
picture = nodes.new('ShaderNodeTexImage')
picture.image, picture.interpolation = image, 'Closest'
material.node_tree.links.new(picture.outputs['Color'], bsdf.inputs['Base Color'])
# Um mínimo de luz própria: de costas, no escuro, ele continua legível.
material.node_tree.links.new(picture.outputs['Color'], bsdf.inputs['Emission Color'])
bsdf.inputs['Emission Strength'].default_value = .035
bsdf.inputs['Roughness'].default_value = 1.0
bsdf.inputs['Metallic'].default_value = 0.0
bsdf.inputs['IOR'].default_value = 1.05
mesh.materials.clear()
mesh.materials.append(material)
for item in list(bpy.data.materials):
    if item is not material:
        bpy.data.materials.remove(item)
bpy.data.images.remove(full)
mesh.calc_loop_triangles()
print('TRIANGULOS', len(mesh.loop_triangles))

# ---------------------------------------------------------------- movimentos

order = []


def descend(bone):
    order.append(bone.name)
    for child in bone.children:
        descend(child)


for bone in arm.data.bones:
    if not bone.parent:
        descend(bone)

animation = arm.animation_data
for track in list(animation.nla_tracks):
    track.mute = True
    if track.name.startswith(('agacha', 'mira')):
        animation.nla_tracks.remove(track)
for action in list(bpy.data.actions):
    if action.name.startswith(('agacha', 'mira')):
        bpy.data.actions.remove(action)


def use(action):
    animation.action = action
    if action and action.slots:
        animation.action_slot = action.slots[0]


# Retrô: nos passos, a coluna balança só um terço do que o Mixamo balançava.
for name in ('andando', 'correndo'):
    use(bpy.data.actions[name])
    first, last = (int(round(f)) for f in bpy.data.actions[name].frame_range)
    for bone in ('spine_01', 'spine_02', 'spine_03', 'neck_01', 'head'):
        pb, turns = arm.pose.bones[bone], []
        for f in range(first, last + 1):
            scene.frame_set(f)
            turns.append(pb.rotation_quaternion.copy())
        for q in turns:
            if q.dot(turns[0]) < 0:
                q.negate()
        mean = Quaternion([sum(q[i] for q in turns) / len(turns) for i in range(4)]).normalized()
        for f, q in zip(range(first, last + 1), turns):
            pb.rotation_quaternion = mean.slerp(q, .35)
            pb.keyframe_insert('rotation_quaternion', frame=f)


# Um homem pesado joga o tronco um pouco para a frente.
for name, degrees in who.get('pesado', {}).items():
    use(bpy.data.actions[name])
    first, last = (int(round(f)) for f in bpy.data.actions[name].frame_range)
    pb = arm.pose.bones['spine_01']
    rest = arm.data.bones[pb.name].matrix_local.to_quaternion()
    # Ele olha para +Y: inclinar para a frente é girar em torno de X no sentido negativo.
    off = rest.inverted() @ Quaternion((1, 0, 0), math.radians(-degrees)) @ rest
    turns = []
    for f in range(first, last + 1):
        scene.frame_set(f)
        turns.append(off @ pb.rotation_quaternion)
    for f, q in zip(range(first, last + 1), turns):
        pb.rotation_quaternion = q
        pb.keyframe_insert('rotation_quaternion', frame=f)


# Passada mais curta: a volta da corrida do Mixamo cobre 3,5 m e a do jogo, 2,9. Sem isto o pé escorregaria.
for name, amount in who.get('passada', {}).items():
    use(bpy.data.actions[name])
    first, last = (int(round(f)) for f in bpy.data.actions[name].frame_range)
    for bone in (f'{n}_{s}' for n in ('thigh', 'calf') for s in SIDES):
        pb, turns = arm.pose.bones[bone], []
        for f in range(first, last + 1):
            scene.frame_set(f)
            turns.append(pb.rotation_quaternion.copy())
        for q in turns:
            if q.dot(turns[0]) < 0:
                q.negate()
        mean = Quaternion([sum(q[i] for q in turns) / len(turns) for i in range(4)]).normalized()
        for f, q in zip(range(first, last + 1), turns):
            pb.rotation_quaternion = mean.slerp(q, amount)
            pb.keyframe_insert('rotation_quaternion', frame=f)


# Os braços um pouco mais abertos, para não entrarem na barriga.
if who['abre']:
    for action in list(bpy.data.actions):
        use(action)
        first, last = (int(round(f)) for f in action.frame_range)
        for s, sign in (('l', 1), ('r', -1)):
            pb = arm.pose.bones[f'upperarm_{s}']
            rest = arm.data.bones[pb.name].matrix_local.to_quaternion()
            off = rest.inverted() @ Quaternion((0, 1, 0), math.radians(sign * who['abre'])) @ rest
            turns = []
            for f in range(first, last + 1):
                scene.frame_set(f)
                turns.append(off @ pb.rotation_quaternion)
            for f, q in zip(range(first, last + 1), turns):
                pb.rotation_quaternion = q
                pb.keyframe_insert('rotation_quaternion', frame=f)


def crouching_clips():
    def sample(name, frame):
        """A pose de um clip: giro de cada osso a partir do repouso e posição das juntas."""
        use(bpy.data.actions[name])
        scene.frame_set(frame)
        turns = {k: (arm.pose.bones[k].matrix.to_quaternion()
                     @ arm.data.bones[k].matrix_local.to_quaternion().inverted()) for k in order}
        return turns, {k: arm.pose.bones[k].head.copy() for k in order}


    standing, standing_at = sample('parado', 1)

    # Em que ponto da volta de `andando` o pé esquerdo está mais à frente.
    s0, e0 = bpy.data.actions['andando'].frame_range
    use(bpy.data.actions['andando'])
    lead = []
    for i in range(40):
        f = s0 + (e0 - s0) * i / 40
        scene.frame_set(int(f), subframe=f % 1)
        lead.append(arm.pose.bones['foot_l'].head.y - arm.pose.bones['foot_r'].head.y)
    LEAD = lead.index(max(lead)) / 40


    def pitch(deg):
        """Positivo inclina para a frente (o que está em cima vai para +Y)."""
        return Quaternion((1, 0, 0), math.radians(-deg))


    def yaw(deg):
        return Quaternion((0, 0, 1), math.radians(deg))


    def roll(deg):
        return Quaternion((0, 1, 0), math.radians(deg))


    def frame_of(direction, pole):
        d = direction.normalized()
        p = (pole - d * pole.dot(d)).normalized()
        return Matrix((d, p, d.cross(p))).transposed()


    def aimed(bone, child, direction, pole, rest_pole=V((0, 1, 0))):
        """O giro que leva o osso do repouso para `direction`, com o joelho ou cotovelo virado para `pole`."""
        rest = REST[child] - REST[bone]
        return (frame_of(direction, pole) @ frame_of(rest, rest_pole).transposed()).to_quaternion()


    def leg(hip, ankle, side_name, out, up=0):
        a = (REST[f'calf_{side_name}'] - REST[f'thigh_{side_name}']).length
        b = (REST[f'foot_{side_name}'] - REST[f'calf_{side_name}']).length
        reach = ankle - hip
        d = min(reach.length, (a + b) * .999)
        along = reach.normalized()
        pole = V((out, 1, up))
        pole = (pole - along * pole.dot(along)).normalized()
        x = (a * a - b * b + d * d) / (2 * d)
        knee = hip + along * x + pole * math.sqrt(max(a * a - x * x, 0))
        return (aimed(f'thigh_{side_name}', f'calf_{side_name}', knee - hip, pole),
                aimed(f'calf_{side_name}', f'foot_{side_name}', ankle - knee, pole))


    FOOT_REST = {s: REST[f'foot_{s}'] for s in SIDES}
    BALL_FROM_ANKLE = {s: REST[f'ball_{s}'] - REST[f'foot_{s}'] for s in SIDES}
    ANKLE_HEIGHT = FOOT_REST['l'].z


    def planted(x, y, heel, side_name, lift=0.0):
        """Pé com a planta em `y` (posição do tornozelo com o pé chato) e o calcanhar levantado `heel` graus,
        girando na ponta: a ponta não sai do lugar."""
        turn = pitch(heel)
        ball = V((x, y + BALL_FROM_ANKLE[side_name].y, ANKLE_HEIGHT + BALL_FROM_ANKLE[side_name].z + lift))
        return ball - turn @ BALL_FROM_ANKLE[side_name], turn


    def body_pose(pelvis, lean, twist, sway, look, arms):
        """Tronco inclinado `lean` graus, com o pescoço e a cabeça desfazendo quase tudo para olhar à frente."""
        turns = {}
        base = yaw(twist) @ roll(sway)
        turns['pelvis'] = base @ pitch(lean * .40)
        turns['spine_01'] = base @ pitch(lean * .62)
        turns['spine_02'] = yaw(-twist * .3) @ pitch(lean * .84)
        turns['spine_03'] = yaw(-twist) @ pitch(lean)
        turns['neck_01'] = pitch(lean * .55 + look * .5)
        turns['head'] = pitch(lean * .12 + look)
        for s, sign in (('l', -1), ('r', 1)):
            upper, fore = arms[s]
            turns[f'clavicle_{s}'] = turns['spine_03']
            u = aimed(f'upperarm_{s}', f'lowerarm_{s}', V((sign * upper[0], upper[1], upper[2])), V((0, 1, .3)))
            f = aimed(f'lowerarm_{s}', f'hand_{s}', V((sign * fore[0], fore[1], fore[2])), V((0, .3, 1)))
            turns[f'upperarm_{s}'], turns[f'lowerarm_{s}'], turns[f'hand_{s}'] = u, f, f
        return pelvis, turns


    def with_legs(pose, feet, out=.22, up=0):
        pelvis, turns = pose
        for s, sign in (('l', -1), ('r', 1)):
            hip = pelvis + turns['pelvis'] @ (REST[f'thigh_{s}'] - REST['pelvis'])
            ankle, foot = feet[s]
            turns[f'thigh_{s}'], turns[f'calf_{s}'] = leg(hip, ankle, s, sign * out, up)
            turns[f'foot_{s}'] = foot
            # A ponta do pé continua no chão quando o calcanhar sobe.
            turns[f'ball_{s}'] = Quaternion() if ankle.z > ANKLE_HEIGHT and ankle.z - ANKLE_HEIGHT < .2 else foot
        return pelvis, turns


    # Parado atrás de cobertura: joelho direito no chão, sentado quase no calcanhar, a cabeça baixa.
    STILL_HIPS, STILL_BACK, STILL_LEAN, STILL_NOD = .31, -.22, 76, 48
    STILL_ARMS = {'l': ((.13, .20, -1), (-.14, .80, -.40)), 'r': ((.15, -.08, -1), (-.12, .90, -.20))}

    def still_feet():
        return {'l': planted(-.14, .12, 0, 'l'), 'r': planted(.14, -.30, 55, 'r')}


    def kneel(pose, feet, s_=1.0):
        _, left = with_legs((pose[0], dict(pose[1])), feet, .14 * s_, .5 * s_)
        _, right_ = with_legs((pose[0], dict(pose[1])), feet, .03 * s_, 0)
        for bone in ('thigh', 'calf'):
            left[f'{bone}_r'] = right_[f'{bone}_r']
        return pose[0], left


    def crouched(phase):
        """Parado, agachado: pé esquerdo chato à frente, direito atrás na ponta. `phase` é a respiração."""
        breath = math.sin(math.tau * phase)
        arms = {side: (upper, fore) for side, (upper, fore) in STILL_ARMS.items()}
        pose = body_pose(V((0, STILL_BACK, STILL_HIPS + .006 * breath)), STILL_LEAN + 1.0 * breath, 4, 0, STILL_NOD, arms)
        return kneel(pose, still_feet())


    # Metros por volta: a planta recua a velocidade constante, e o jogo anda a volta pelo chão percorrido.
    METRES, STANCE, FRAMES = 1.15, .62, 36


    WALK_HIPS, WALK_BACK, WALK_LEAN = .43, -.12, 66

    def sneaking(phase):
        """Andando agachado. O pé esquerdo está à frente quando `andando` também está."""
        travel = METRES * STANCE
        feet, forward = {}, {}
        for s, sign, offset in (('l', -1, 0), ('r', 1, .5)):
            p = (phase - LEAD + offset) % 1
            x = sign * .15
            if p < STANCE:
                t = p / STANCE
                y = travel * (.5 - t)
                heel = 38 * max(0, (t - .6) / .4) ** 2
                feet[s] = planted(x, y + .06, heel, s)
            else:
                t = (p - STANCE) / (1 - STANCE)
                # Sai e chega com a velocidade do apoio, para não dar tranco.
                v = -METRES * (1 - STANCE)
                y0, y1 = -travel / 2, travel / 2
                y = ((2 * t ** 3 - 3 * t ** 2 + 1) * y0 + (t ** 3 - 2 * t ** 2 + t) * v
                     + (-2 * t ** 3 + 3 * t ** 2) * y1 + (t ** 3 - t ** 2) * v)
                ease = t * t * (3 - 2 * t)
                feet[s] = planted(x, y + .06, 38 * (1 - ease), s, lift=.09 * math.sin(math.pi * t) ** 2)
            forward[s] = feet[s][0].y
        swing = (forward['l'] - forward['r']) / travel
        arms = {'l': ((.14, -.08 - .18 * swing, -1), (-.12, .85, -.35 - .10 * swing)),
                'r': ((.14, -.08 + .18 * swing, -1), (-.12, .85, -.35 + .10 * swing))}
        cycle = math.tau * (phase - LEAD)
        bob = -.022 * math.cos(2 * cycle - math.tau * STANCE)
        stance_side = -math.sin(cycle + math.tau * (.25 - STANCE / 2))
        pose = body_pose(V((-.030 * stance_side, WALK_BACK, WALK_HIPS + bob)), WALK_LEAN + 1.5 * math.cos(2 * cycle), 7 * swing,
                         2.0 * stance_side, -3, arms)
        return with_legs(pose, feet)


    def smooth(t):
        return t * t * (3 - 2 * t)


    def from_standing():
        pelvis = standing_at['pelvis'].copy()
        turns = dict(standing)
        feet = {s: (standing_at[f'foot_{s}'].copy(), standing[f'foot_{s}']) for s in SIDES}
        return pelvis, turns, feet


    def lowering(k):
        """De pé (0, igual ao primeiro quadro de `parado`) até agachado (1). O pé esquerdo não sai do lugar até
        o fim do caminho que ele faz no ar; o direito dá um passo atrás."""
        start, turns0, feet0 = from_standing()
        low, turns1 = crouched(0)
        s = smooth(k)
        pelvis = start.lerp(low, s)
        turns = {n: turns0[n].slerp(turns1[n], s) for n in turns1}
        feet, moves = {}, {}
        for side_name, begin, end in (('l', .0, .55), ('r', .25, 1.0)):
            t = smooth(min(max((k - begin) / (end - begin), 0), 1))
            goal = still_feet()[side_name]
            ankle = feet0[side_name][0].lerp(goal[0], t)
            step = (goal[0] - feet0[side_name][0]).to_2d().length
            ankle.z += min(.07, step * .6) * math.sin(math.pi * t)
            feet[side_name] = (ankle, feet0[side_name][1].slerp(goal[1], t))
        _, solved = kneel((pelvis, dict(turns)), feet, s)
        # A cinemática inversa não sabe a torção das pernas de `parado`: a diferença some aos poucos.
        _, first = with_legs((start, dict(turns0)), feet0, 0)
        for n in [f'{b}_{x}' for b in ('thigh', 'calf') for x in SIDES]:
            off = turns0[n] @ first[n].inverted()
            turns[n] = off.slerp(Quaternion(), s) @ solved[n]
        for n in [f'{b}_{x}' for b in ('foot', 'ball') for x in SIDES]:
            turns[n] = turns0[n].slerp(solved[n], smooth(min(k * 2, 1)))
        return pelvis, turns


    def key(pose, frame, previous):
        pelvis, turns = pose
        world = {}
        for k in order:
            b, pb = arm.data.bones[k], arm.pose.bones[k]
            rest = b.matrix_local.to_quaternion()
            base = world[b.parent.name] @ b.parent.matrix_local.to_quaternion().inverted() @ rest if b.parent else rest
            world[k] = turns[k] @ rest if k in turns else base
            q = base.inverted() @ world[k]
            if k in previous and previous[k].dot(q) < 0:
                q.negate()
            previous[k] = q
            pb.rotation_mode = 'QUATERNION'
            pb.rotation_quaternion = q
            pb.keyframe_insert('rotation_quaternion', frame=frame)
            if k == 'pelvis':
                pb.location = rest.inverted() @ (pelvis - b.head_local)
                pb.keyframe_insert('location', frame=frame)


    def make(name, poses, metres=None):
        animation.action = None
        for pb in arm.pose.bones:
            pb.matrix_basis = Matrix.Identity(4)
        action = bpy.data.actions.new(name)
        animation.action = action
        # Os dedos ficam como em `parado`, meio fechados.
        previous = {}
        for i, (pelvis, turns) in enumerate(poses):
            full = dict(turns)
            for k in order:
                if k not in full:
                    parent = arm.data.bones[k].parent.name
                    full[k] = full[parent] @ standing[parent].inverted() @ standing[k]
            key((pelvis, full), i + 1, previous)
        if metres:
            action['metros'] = metres
        animation.action = None
        track = animation.nla_tracks.new()
        track.name = name
        track.strips.new(name, 1, action)
        track.mute = True


    def aiming_torso(pelvis, lean):
        """Os dois braços à frente, com as mãos juntas na arma, e o tronco inclinado."""
        # As mãos ficam um pouco para a direita: vistas de trás, por cima do ombro, o tronco não tapa a arma.
        arms = {'r': ((.24, .86, -.40), (-.16, 1, .12)), 'l': ((-.36, .80, -.46), (-.78, .66, .14))}
        return body_pose(pelvis, lean, 0, 0, 0, arms)


    def aiming():
        pelvis = V((0, -.03, standing_at['pelvis'].z - .045))
        feet = {'l': planted(-.15, .14, 0, 'l'), 'r': planted(.17, -.15, 12, 'r')}
        return with_legs(aiming_torso(pelvis, 14), feet, .1)


    def aiming_walk(i, count):
        """As pernas de `andando` por baixo do tronco de quem mira."""
        first, last = bpy.data.actions['andando'].frame_range
        frame = first + (last - first) * i / count
        use(bpy.data.actions['andando'])
        scene.frame_set(int(frame), subframe=frame % 1)
        turns = {k: (arm.pose.bones[k].matrix.to_quaternion()
                     @ arm.data.bones[k].matrix_local.to_quaternion().inverted()) for k in order}
        pelvis = arm.pose.bones['pelvis'].head.copy()
        _, upper = aiming_torso(pelvis, 14)
        for k, q in upper.items():
            if k != 'pelvis':
                turns[k] = q
        return pelvis, turns


    # Passo para o lado, mirando: a planta recua para o lado contrário a velocidade constante. Os pés não se
    # cruzam, e a volta começa no mesmo pé que a de `andando`, para as diagonais misturarem as duas.
    SIDE_METRES, SIDE_STANCE = 1.10, .50


    def strafing(phase, way):
        """`way` é 1 para a direita dele e -1 para a esquerda."""
        travel = SIDE_METRES * SIDE_STANCE
        feet = {}
        for s, sign, offset in (('l', -1, 0), ('r', 1, .5)):
            p = (phase - LEAD + offset) % 1
            lift = 0.0
            if p < SIDE_STANCE:
                along = travel * (.5 - p / SIDE_STANCE)
            else:
                t = (p - SIDE_STANCE) / (1 - SIDE_STANCE)
                v = -SIDE_METRES * (1 - SIDE_STANCE)
                along = ((2 * t ** 3 - 3 * t ** 2 + 1) * -travel / 2 + (t ** 3 - 2 * t ** 2 + t) * v
                         + (-2 * t ** 3 + 3 * t ** 2) * travel / 2 + (t ** 3 - t ** 2) * v)
                lift = .09 * math.sin(math.pi * t) ** 2
            feet[s] = planted(sign * .27 + way * along, -sign * .09, 0, s, lift=lift)
        bob = .018 * math.cos(2 * math.tau * (phase - LEAD - SIDE_STANCE / 2))
        pelvis = V((0, -.03, standing_at['pelvis'].z - .10 + bob))
        return with_legs(aiming_torso(pelvis, 14), feet, .1)


    raised = aiming()
    walking = [aiming_walk(i, FRAMES) for i in range(FRAMES + 1)]
    make('mirando', [raised, raised])
    make('mirando_andando', walking, 1.79)
    for name, way in (('mirando_direita', 1), ('mirando_esquerda', -1)):
        make(name, [strafing(i / FRAMES, way) for i in range(FRAMES + 1)], SIDE_METRES)
    make('agachar', [lowering(i / 20) for i in range(21)])
    make('agachado', [crouched(i / 90) for i in range(91)])
    make('agachado_andando', [sneaking(i / FRAMES) for i in range(FRAMES + 1)], METRES)

    # Confere o pé de apoio: no mundo, com o corpo avançando METRES por volta, ele não pode sair do lugar.
    use(bpy.data.actions['agachado_andando'])
    worst = 0.0
    for s, offset in (('l', 0), ('r', .5)):
        held = []
        for i in range(FRAMES):
            scene.frame_set(i + 1)
            p = (i / FRAMES - LEAD + offset) % 1
            if p < STANCE:
                ball = arm.pose.bones[f'ball_{s}'].head
                held.append((p, ball.x, ball.y + METRES * p, ball.z))
        for axis in (1, 2, 3):
            worst = max(worst, max(h[axis] for h in held) - min(h[axis] for h in held))
    print('PE_DESLIZA_MM', round(worst * 1000, 2))
    assert worst < .005
    for name, way in (('mirando_direita', 1), ('mirando_esquerda', -1)):
        use(bpy.data.actions[name])
        worst = 0.0
        for s, offset in (('l', 0), ('r', .5)):
            held = []
            for i in range(FRAMES):
                scene.frame_set(i + 1)
                p = (i / FRAMES - LEAD + offset) % 1
                if p < SIDE_STANCE:
                    ball = arm.pose.bones[f'ball_{s}'].head
                    held.append((ball.x + way * SIDE_METRES * p, ball.y, ball.z))
            for axis in range(3):
                worst = max(worst, max(h[axis] for h in held) - min(h[axis] for h in held))
        print('PE_DESLIZA_MM', name, round(worst * 1000, 2))
        assert worst < .005



if name_of == 'jogador':
    crouching_clips()

# ---------------------------------------------------------------- o agarrão em par (agarrao.py)


def recorded_clip(name, names, all_turns, all_pelvis, metres=None):
        animation.action = None
        for pb in arm.pose.bones:
            pb.matrix_basis = Matrix.Identity(4)
        action = bpy.data.actions.new(name)
        animation.action = action
        if metres:
            action['metros'] = metres
        previous = {}
        for frame, (turns, pelvis) in enumerate(zip(all_turns, all_pelvis)):
            turn = {n: Quaternion([float(x) for x in q]) for n, q in zip(names, turns)}
            world = {}
            for k in order:
                bone, pb = arm.data.bones[k], arm.pose.bones[k]
                rest = bone.matrix_local.to_quaternion()
                world[k] = turn[k] @ rest
                above = bone.parent
                base = world[above.name] @ above.matrix_local.to_quaternion().inverted() @ rest if above else rest
                q = base.inverted() @ world[k]
                if k in previous and previous[k].dot(q) < 0:
                    q.negate()
                previous[k] = q
                pb.rotation_mode = 'QUATERNION'
                pb.rotation_quaternion = q
                # 12 poses por segundo num arquivo de 30 quadros
                at = 1 + frame * 30 / 12
                pb.keyframe_insert('rotation_quaternion', frame=at)
                if k == 'pelvis':
                    pb.location = rest.inverted() @ (V([float(x) for x in pelvis]) - bone.head_local)
                    pb.keyframe_insert('location', frame=at)
        animation.action = None
        track = animation.nla_tracks.new()
        track.name = action.name
        track.strips.new(action.name, 1, action)
        track.mute = True


def grab_clips():
    data = np.load(os.path.join(here, 'movimentos_agarrao.npz'))
    if f'{name_of}|ossos' not in data.files:
        # corpo novo: o agarrao.py ainda vai medir o par
        return
    names = [str(n) for n in data[f'{name_of}|ossos']]
    for clip in sorted({k.split('|')[1] for k in data.files if k.startswith(name_of + '|') and k.count('|') == 2}):
        recorded_clip('agarrao_' + clip, names, data[f'{name_of}|{clip}|giros'], data[f'{name_of}|{clip}|quadril'])


# Os gestos do jogador (gestos.py): celular, café, mancar e embaixo da mesa.
def gesture_clips():
    data = np.load(os.path.join(here, 'movimentos_gestos.npz'))
    names = [str(n) for n in data['ossos']]
    clips = sorted({k.split('|')[0] for k in data.files if k.endswith('|giros')})
    for clip in clips:
        for old in [t for t in animation.nla_tracks if t.name == clip]:
            animation.nla_tracks.remove(old)
        if clip in bpy.data.actions:
            bpy.data.actions.remove(bpy.data.actions[clip])
        metres = float(data[f'{clip}|metros']) if f'{clip}|metros' in data.files else None
        recorded_clip(clip, names, data[f'{clip}|giros'], data[f'{clip}|quadril'], metres)


for track in list(animation.nla_tracks):
    if track.name.startswith('agarrao_'):
        animation.nla_tracks.remove(track)
for action in list(bpy.data.actions):
    if action.name.startswith('agarrao_'):
        bpy.data.actions.remove(action)
grab_clips()
if name_of == 'jogador':
    gesture_clips()

# O vilão parado: pendurado pelos ombros. O tronco pesa, a cabeça tomba para um lado e só as pontas dos pés tocam o chão.
def hanging_clip():
    for track in [t for t in animation.nla_tracks if t.name == 'parado']:
        animation.nla_tracks.remove(track)
    bpy.data.actions.remove(bpy.data.actions['parado'])

    def turn(forward=0, right=0, around=0):
        """Graus: o alto para a frente, o alto para a direita dele (+X), e em volta do eixo em pé."""
        return (Quaternion((0, 0, 1), math.radians(around)) @ Quaternion((0, 1, 0), math.radians(right))
                @ Quaternion((1, 0, 0), math.radians(-forward)))

    def along(bone, child, x, y, z=-1):
        """O osso do repouso até esta direção, pelo caminho mais curto."""
        return (REST[child] - REST[bone]).rotation_difference(V((x, y, z)))

    turns = {'pelvis': turn(-4, 2, 3), 'spine_01': turn(2, 1, 2), 'spine_02': turn(8, 0, 0), 'spine_03': turn(12, -2, -2),
             'neck_01': turn(24, 12, 0), 'head': turn(30, 30, 8)}
    # os ombros içados, um mais que o outro: sobem inteiros, porque só o giro os levaria para o meio
    turns['clavicle_l'] = turn(6, 8)
    turns['clavicle_r'] = turn(6, -11)
    hoist = {'clavicle_l': .075, 'clavicle_r': .105}
    for s, sign, upper, fore in (('l', -1, (.17, .05), (.09, .13)), ('r', 1, (.15, .00), (.11, .07))):
        turns[f'upperarm_{s}'] = along(f'upperarm_{s}', f'lowerarm_{s}', sign * upper[0], upper[1])
        turns[f'lowerarm_{s}'] = along(f'lowerarm_{s}', f'hand_{s}', sign * fore[0], fore[1])
        turns[f'hand_{s}'] = turn(-6) @ turns[f'lowerarm_{s}']
    # as pernas moles, uma mais dobrada que a outra, e os pés caídos para trás
    for s, sign, upper, lower, foot in (('l', -1, .10, -.12, 26), ('r', 1, .17, -.24, 34)):
        turns[f'thigh_{s}'] = along(f'thigh_{s}', f'calf_{s}', sign * .035, upper)
        turns[f'calf_{s}'] = along(f'calf_{s}', f'foot_{s}', sign * .02, lower)
        turns[f'foot_{s}'] = turns[f'ball_{s}'] = turn(foot)
    for k in order:
        if k not in turns:
            above = arm.data.bones[k].parent
            turns[k] = turns[above.name] if above else Quaternion()
    hips = REST['pelvis'].copy()
    # A altura é a que deixa o ponto mais baixo encostado no chão.
    for _ in range(2):
        if 'parado' in bpy.data.actions:
            animation.nla_tracks.remove(next(t for t in animation.nla_tracks if t.name == 'parado'))
            bpy.data.actions.remove(bpy.data.actions['parado'])
        recorded_clip('parado', order, [[turns[k][:] for k in order]] * 2, [hips[:]] * 2)
        use(bpy.data.actions['parado'])
        first, last = bpy.data.actions['parado'].frame_range
        for name, up in hoist.items():
            bone = arm.data.bones[name]
            above = bone.parent
            # em volta do pai já girado: o que se quer é subir no mundo
            base = (turns[above.name] @ bone.matrix_local.to_quaternion()).inverted()
            for f in (first, last):
                arm.pose.bones[name].location = base @ V((0, 0, up))
                arm.pose.bones[name].keyframe_insert('location', frame=f)
        scene.frame_set(1)
        posed = body.evaluated_get(bpy.context.evaluated_depsgraph_get()).data
        hips.z -= min(v.co.z for v in posed.vertices)


if 'cabos' in who:
    hanging_clip()

# A sola nos clips de pé: o ponto mais baixo da malha em cada um.
for name in sorted(a.name for a in bpy.data.actions if a.name != 'agachar' and not a.name.startswith('agarrao_')):
    use(bpy.data.actions[name])
    first, last = (int(round(f)) for f in bpy.data.actions[name].frame_range)
    low = []
    for f in range(first, last + 1, 2):
        scene.frame_set(f)
        posed = body.evaluated_get(bpy.context.evaluated_depsgraph_get()).data
        low.append(min(v.co.z for v in posed.vertices))
        top = max(v.co.z for v in posed.vertices)
    print('SOLA_CM', name, round(min(low) * 100, 1), round(max(low) * 100, 1), 'TOPO_CM', round(top * 100))

animation.action = None
for pb in arm.pose.bones:
    pb.matrix_basis = Matrix.Identity(4)
# Depois das contas com a malha do corpo: o celular e a caneca, presos às mãos. Com o esqueleto em repouso,
# antes de as trilhas voltarem.
if name_of == 'jogador':
    sys.path.insert(0, here)
    import objetos
    objetos.make(arm)
# De onde o jogo puxa os cabos: pontos sem malha, presos aos ossos.
for name, (bone, place) in ANCHORS.items():
    point = bpy.data.objects.new(name, None)
    scene.collection.objects.link(point)
    point.parent, point.parent_type, point.parent_bone = arm, 'BONE', bone
    bpy.context.view_layer.update()
    point.matrix_world = arm.matrix_world @ Matrix.Translation(place)
for track in animation.nla_tracks:
    track.mute = False
bpy.ops.export_scene.gltf(filepath=target, export_format='GLB', export_extras=True, export_animation_mode='ACTIONS')
