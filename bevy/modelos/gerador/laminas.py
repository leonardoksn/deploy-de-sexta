# O vilão de lâminas: prende a malha de ../origem/vilao-laminas.glb (o reduzir.py a tira do modelo do Tripo) a um
# esqueleto próprio, de quatro apoios, e grava ../vilao.glb com três poses paradas:
#   parado      as quatro lâminas no chão, abertas e viradas de chapa para quem olha
#   estreito    as lâminas juntas e de fio, para caber numa porta de 1,2 m
#   agarrando   uma lâmina da frente erguida e o tronco recuado: o aviso antes do golpe (o jogo pede por este nome)
#   blender -b --factory-startup --python-exit-code 1 -P laminas.py
import math
import os

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector as V

here = os.path.dirname(os.path.abspath(__file__))
TALL = 2.42
# As lâminas engordam no lado fino: com a espessura do modelo elas somem a 240 linhas.
THICK = 2.0
# As juntas, em fração da altura, no referencial do arquivo (olha para -Y): o lado esquerdo, e o meio do corpo.
SPINE = [('pelvis', (0, .14, .60)), ('spine_01', (0, .06, .66)), ('spine_02', (0, 0, .74)), ('neck_01', (0, -.08, .81)),
         ('head', (0, -.145, .885)), (None, (0, -.17, 1.0))]
LIMBS = {'spine_02': [('braco', (.115, -.07, .76)), ('antebraco', (.135, -.085, .565)), ('lamina', (.165, -.195, .385)),
                      (None, (.190, -.205, 0))],
         'pelvis': [('coxa', (.065, .14, .60)), ('canela', (.100, .115, .355)), ('lamina_tras', (.115, .212, .340)),
                    (None, (.150, .212, 0))]}
# Daqui para baixo a lâmina é um pedaço só, que não dobra.
RIGID = {'lamina': .365, 'lamina_tras': .325}

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.render.fps = 30
bpy.ops.import_scene.gltf(filepath=os.path.join(here, '../origem/vilao-laminas.glb'))
body = next(o for o in bpy.data.objects if o.type == 'MESH')
mesh = body.data
mesh.transform(body.matrix_world)
body.parent = None
body.matrix_world = Matrix.Identity(4)
# o arquivo separa os vértices nas emendas da textura; juntos de novo, os pesos passam de um lado ao outro
whole = bmesh.new()
whole.from_mesh(mesh)
bmesh.ops.remove_doubles(whole, verts=whole.verts, dist=1e-5)
whole.to_mesh(mesh)
whole.free()
if mesh.has_custom_normals:
    bpy.context.view_layer.objects.active = body
    bpy.ops.mesh.customdata_custom_splitnormals_clear()
soup = np.array([v.co[:] for v in mesh.vertices])
low, high = soup.min(0), soup.max(0)
size = high[2] - low[2]
soup = (soup - [(low[0] + high[0]) / 2, (low[1] + high[1]) / 2, low[2]]) / size
fine = soup.copy()
is_front = soup[:, 1] < 0
blade = {name: (soup[:, 2] < top) & (is_front == (name == 'lamina')) for name, top in RIGID.items()}
for name, mine in blade.items():
    for side in (1, -1):
        some = mine & (soup[:, 0] * side > 0)
        bend = np.polyfit(fine[some, 2], fine[some, 0], 2)
        middle = np.polyval(bend, fine[some, 2])
        wide = 1 + (THICK - 1) * np.clip((RIGID[name] - fine[some, 2]) / .04, 0, 1)
        soup[some, 0] = middle + (fine[some, 0] - middle) * wide


def placed(p):
    """Do arquivo para o jogo: em metros e virado para +Y, que o glTF grava como -Z."""
    return V((-p[0], -p[1], p[2])) * TALL


for v, p in zip(mesh.vertices, soup):
    v.co = placed(p)

# --- esqueleto
arm = bpy.data.objects.new('esqueleto', bpy.data.armatures.new('esqueleto'))
scene.collection.objects.link(arm)
bpy.context.view_layer.objects.active = arm
bpy.ops.object.mode_set(mode='EDIT')
bones = arm.data.edit_bones


def chain(joints, parent, side):
    for (name, head), (_, tail) in zip(joints, joints[1:]):
        bone = bones.new(name + {1: '_l', -1: '_r', 0: ''}[side])
        bone.head, bone.tail = (placed((p[0] * (side or 1), p[1], p[2])) for p in (head, tail))
        bone.parent = bones[parent] if parent else None
        parent = bone.name


root = bones.new('root')
root.head, root.tail = (0, 0, 0), (0, 0, .2)
root.use_deform = False
chain(SPINE, 'root', 0)
for parent, joints in LIMBS.items():
    for side in (1, -1):
        chain(joints, parent, side)
bpy.ops.object.mode_set(mode='OBJECT')
for o in bpy.data.objects:
    o.select_set(o in (arm, body))
bpy.ops.object.parent_set(type='ARMATURE_AUTO')
groups = {g.name: g for g in body.vertex_groups}
bare = [v.index for v in mesh.vertices if sum(g.weight for g in v.groups) < .01]
print('SEM_PESO', len(bare), 'de', len(mesh.vertices))
ends = {b.name: (b.head_local.copy(), b.tail_local.copy()) for b in arm.data.bones if b.use_deform}


def gap(p, ab):
    a, b = ab
    t = max(0, min(1, (p - a).dot(b - a) / (b - a).length_squared))
    return (p - a - (b - a) * t).length


def own(i, name):
    for g in body.vertex_groups:
        g.remove([i])
    groups[name].add([i], 1, 'REPLACE')


for i in bare:
    own(i, min(ends, key=lambda n: gap(mesh.vertices[i].co, ends[n])))
for name, mine in blade.items():
    for i in np.nonzero(mine)[0]:
        own(int(i), name + ('_l' if soup[i, 0] > 0 else '_r'))

# --- as lâminas brilham um pouco sob a lanterna; o resto do corpo é fosco
skin = mesh.materials[0]
edge = skin.copy()
skin.name, edge.name = 'pele', 'lamina'
for paint, rough in ((skin, 1.0), (edge, .38)):
    paint.node_tree.nodes['Principled BSDF'].inputs['Roughness'].default_value = rough
    for node in paint.node_tree.nodes:
        if node.type == 'TEX_IMAGE':
            node.interpolation = 'Closest'
mesh.materials.append(edge)
hard = np.any(list(blade.values()), 0)
for p in mesh.polygons:
    p.material_index = int(all(hard[i] for i in p.vertices))
    p.use_smooth = p.material_index == 0

# --- poses
pose = arm.pose.bones
X, Y, Z = V((1, 0, 0)), V((0, 1, 0)), V((0, 0, 1))


def update():
    bpy.context.view_layer.update()


def turn(name, axis, degrees):
    """Gira o osso em volta da cabeça dele, num eixo do mundo. Os filhos vão junto."""
    bone = pose[name]
    at = bone.head.copy()
    bone.matrix = Matrix.Translation(at) @ Matrix.Rotation(math.radians(degrees), 4, axis) @ Matrix.Translation(-at) @ bone.matrix
    update()


def twist(name, degrees):
    turn(name, (pose[name].tail - pose[name].head).normalized(), degrees)


def lowest(name):
    """A altura do ponto mais baixo de uma lâmina."""
    side = soup[:, 0] > 0 if name.endswith('_l') else soup[:, 0] < 0
    mine = blade[name[:-2]] & side
    at = pose[name].matrix @ arm.data.bones[name].matrix_local.inverted()
    return min((at @ mesh.vertices[i].co).z for i in np.nonzero(mine)[0])


def plant(side, front):
    """Dobra a junta do meio até a ponta tocar o chão, sem mudar a inclinação da lâmina."""
    middle, end = (('antebraco', 'lamina') if front else ('canela', 'lamina_tras'))
    middle, end = middle + side, end + side
    for _ in range(12):
        off = lowest(end)
        if abs(off) < .002:
            break
        turn(middle, X, .5)
        turn(end, X, -.5)
        slope = (lowest(end) - off) / .5
        step = max(-12, min(12, -off / slope - .5)) if abs(slope) > 1e-5 else 0
        turn(middle, X, step)
        turn(end, X, -step)
    print('PONTA', end, round(lowest(end) * 100, 1), 'cm')


def clip(name, shape):
    for bone in pose:
        bone.matrix_basis = Matrix.Identity(4)
        bone.rotation_mode = 'QUATERNION'
    update()
    shape()
    action = bpy.data.actions.new(name)
    arm.animation_data_create().action = action
    for frame in (0, 30):
        for bone in pose:
            for path in ('location', 'rotation_quaternion'):
                bone.keyframe_insert(path, frame=frame)
    posed = body.evaluated_get(bpy.context.evaluated_depsgraph_get()).data
    at = np.array([v.co[:] for v in posed.vertices])
    print('POSE', name, 'largura %.2f fundo %.2f alto %.2f chao %.3f' % (*np.ptp(at, 0)[:2], at[:, 2].max(), at[:, 2].min()))


def sides(front, back, open_front, open_back):
    """Abre os membros para os lados e vira as lâminas de chapa."""
    for side, out in (('_l', 1), ('_r', -1)):
        turn('braco' + side, Y, open_front * out)
        turn('lamina' + side, Y, -open_front * .7 * out)
        twist('lamina' + side, front * out)
        turn('coxa' + side, Y, open_back * out)
        turn('lamina_tras' + side, Y, -open_back * .7 * out)
        twist('lamina_tras' + side, back * out)


def still():
    sides(55, 50, 15, 9)
    # nada alinhado: uma lâmina adiante da outra, e a cabeça caída de lado
    turn('braco_l', X, 7)
    turn('braco_r', X, -7)
    turn('coxa_l', X, -5)
    turn('coxa_r', X, 5)
    turn('neck_01', Y, 9)
    turn('head', Y, 12)
    for side in ('_l', '_r'):
        plant(side, True)
        plant(side, False)


def narrow():
    sides(0, 0, -3, 0)
    turn('neck_01', X, -8)
    for side in ('_l', '_r'):
        plant(side, True)
        plant(side, False)


def raised():
    sides(55, 50, 15, 11)
    pose['pelvis'].matrix = Matrix.Translation((0, -.05, -.10)) @ pose['pelvis'].matrix
    update()
    turn('spine_01', X, 7)
    turn('spine_02', X, 6)
    turn('neck_01', X, -8)
    turn('head', Y, -10)
    # a esquerda sobe acima da cabeça, aberta para o lado; a direita segura o peso
    turn('braco_l', X, 50)
    turn('braco_l', Y, 22)
    turn('antebraco_l', X, 62)
    turn('lamina_l', X, 45)
    turn('lamina_l', Y, 18)
    plant('_r', True)
    plant('_l', False)
    plant('_r', False)


clip('parado', still)
clip('estreito', narrow)
clip('agarrando', raised)
arm.animation_data.action = bpy.data.actions['parado']
mesh.calc_loop_triangles()
print('TRIANGULOS', len(mesh.loop_triangles), 'NAS_LAMINAS', sum(t.material_index for t in mesh.loop_triangles))
bpy.ops.export_scene.gltf(filepath=os.path.join(here, '../vilao.glb'), export_format='GLB', export_animation_mode='ACTIONS',
                          export_force_sampling=True)
