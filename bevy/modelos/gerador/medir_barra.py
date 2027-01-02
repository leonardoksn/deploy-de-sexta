# Quadro a quadro, nos passos do jogador.glb com os braços de carregar, nos golpes e nas poses de fôlego: o pé de cabra
# corta a malha do corpo (fora braços e mãos)?   blender -b --factory-startup -P medir_barra.py -- ../jogador.glb
import sys
import bpy
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree

bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.context.scene.render.fps = 30
bpy.ops.import_scene.gltf(filepath=sys.argv[-1])
arm = next(o for o in bpy.data.objects if o.type == 'ARMATURE')
body = next(o for o in bpy.data.objects if o.type == 'MESH' and o.name.startswith('corpo'))
bar = bpy.data.objects['pe_de_cabra']
for t in arm.animation_data.nla_tracks:
    t.mute = True
LEGS = ('pelvis', 'thigh', 'calf', 'foot', 'ball')
ARM = ('clavicle', 'upperarm', 'lowerarm', 'hand', 'index', 'middle', 'ring', 'pinky', 'thumb')
groups = [g.name for g in body.vertex_groups]
of_arm = [sum(g.weight for g in v.groups if groups[g.group].startswith(ARM)) > .25 for v in body.data.vertices]


def use(name, frame):
    a = arm.animation_data
    a.action = bpy.data.actions[name]
    a.action_slot = a.action.slots[0]
    bpy.context.scene.frame_set(int(frame), subframe=frame % 1)
    bpy.context.view_layer.update()


def arms_of(name):
    use(name, bpy.data.actions[name].frame_range[0])
    return {b.name: b.matrix_basis.copy() for b in arm.pose.bones if b.name.startswith(ARM)}


def cuts():
    """(pares de triângulos que se cortam, folga mínima em cm dos vértices da barra à malha do corpo)."""
    deps = bpy.context.evaluated_depsgraph_get()
    e = body.evaluated_get(deps)
    verts = [e.matrix_world @ v.co for v in e.data.vertices]
    faces = [list(p.vertices) for p in e.data.polygons if not any(of_arm[i] for i in p.vertices)]
    tree = BVHTree.FromPolygons(verts, faces)
    b = bar.evaluated_get(deps)
    points = [b.matrix_world @ v.co for v in b.data.vertices]
    other = BVHTree.FromPolygons(points, [list(p.vertices) for p in b.data.polygons])
    return len(tree.overlap(other)), min(tree.find_nearest(p)[3] for p in points) * 100


def blended(k):
    """Os braços entre a pose de pé (0) e a agachada (1), como o jogo mistura."""
    out = {}
    for bone, m in STAND.items():
        (l0, q0, s0), (l1, q1, _) = m.decompose(), LOW[bone].decompose()
        out[bone] = Matrix.LocRotScale(l0.lerp(l1, k), q0.slerp(q1, k), s0)
    return out


def report(name, low=None, legs=None):
    """`low` diz quanto os braços de carregar são os agachados (None: a animação é do corpo inteiro). `legs`: o
    passo que fica com o quadril e as pernas enquanto o golpe fica com o resto."""
    first, last = (int(round(f)) for f in bpy.data.actions[name].frame_range)
    walk = []
    if legs:
        a, b = (int(round(f)) for f in bpy.data.actions[legs].frame_range)
        for f in range(a, b + 1):
            use(legs, f)
            walk.append({p.name: p.matrix_basis.copy() for p in arm.pose.bones if p.name.startswith(LEGS)})
    found = []
    for f in range(first, last + 1):
        use(name, f)
        over = None
        if low is not None:
            over = blended(low((f - first) / max(last - first, 1)))
        elif legs:
            over = walk[(f - first) % len(walk)]
        if over:
            arm.animation_data.action = None
            for bone, m in over.items():
                arm.pose.bones[bone].matrix_basis = m
            bpy.context.view_layer.update()
        found.append((*cuts(), f))
    bad = [f for n, _, f in found if n]
    print('BARRA', name, legs or '', 'quadros', len(found), 'cortando', len(bad), bad[:6],
          'folga_cm', round(min(g for _, g, _ in found), 1))


STAND, LOW = arms_of('carregando'), arms_of('carregando_agachado')
for name in ('parado', 'andando', 'correndo', 'mirando', 'mirando_andando', 'mirando_direita', 'mirando_esquerda',
             'mancando_parado', 'mancando', 'mancando_correndo'):
    report(name, low=lambda t: 0.0)
for name in ('agachado', 'agachado_andando'):
    report(name, low=lambda t: 1.0)
report('agachar', low=lambda t: t)
for name in ('ofegante_barra', 'golpe', 'golpe2', 'golpe3', 'guarda', 'bloqueio', 'aparo'):
    report(name)
for name in ('golpe', 'golpe2', 'golpe3', 'guarda'):
    report(name, legs='andando')
