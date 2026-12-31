# O celular e a caneca que aparecem nas mãos do jogador nos gestos, e a conta de onde cada um fica na mão. O
# personagem.py os põe no jogador.glb, presos por inteiro a um osso; o jogo os acha pelo nome e só os mostra no gesto. O
# gestos.py usa a mesma conta para virar a mão do jeito certo.
import math

import bmesh
import bpy
from mathutils import Matrix, Vector as V

import pe_de_cabra
import pecas

# No eixo da mão: ao longo dos dedos, para fora da palma e na direção do polegar.
PHONE_AT = (.085, .030, .045)
MUG_AT = (.085, .050, .010)
CARD_AT = (.185, .012, .030)
KEY_AT = (.190, .010, .025)
FUSE_AT = (.165, .020, .030)
BAR_AT = (.090, .030, .000)  # o pé de cabra, na mão direita
TANK_AT = (.090, .030, .000)  # a alça do extintor, na esquerda
PHONE = (.074, .150, .012)  # largura, comprimento, espessura


def grip(head, side):
    """Os eixos da mão `side` e o punho dela, dados os pontos `head(osso)`: (punho, dedos, palma, polegar)."""
    wrist = head(f'hand_{side}')
    fingers = (head(f'middle_01_{side}') - wrist).normalized()
    thumb = head(f'thumb_01_{side}') - wrist
    thumb = (thumb - fingers * thumb.dot(fingers)).normalized()
    palm = fingers.cross(thumb) * (-1 if side == 'r' else 1)
    return wrist, fingers, palm, thumb


def held(head, side, offset):
    wrist, fingers, palm, thumb = grip(head, side)
    return wrist + fingers * offset[0] + palm * offset[1] + thumb * offset[2]


def material(name, color, glow=0.0, emission=None):
    made = bpy.data.materials.new(name)
    made.use_nodes = True
    made.diffuse_color = (*color, 1)
    bsdf = made.node_tree.nodes.get('Principled BSDF')
    bsdf.inputs['Base Color'].default_value = (*color, 1)
    bsdf.inputs['Roughness'].default_value = 1.0
    bsdf.inputs['IOR'].default_value = 1.05
    bsdf.inputs['Emission Color'].default_value = (*(emission or color), 1)
    bsdf.inputs['Emission Strength'].default_value = glow
    return made


def thing(arm, name, bone, parts):
    """Um objeto com o nome dado, inteiro preso ao osso. `parts` são (material, construtor de malha)."""
    soup = bmesh.new()
    for index, (_, build) in enumerate(parts):
        before = set(soup.faces)
        build(soup)
        for face in set(soup.faces) - before:
            face.material_index = index
    mesh = bpy.data.meshes.new(name)
    soup.to_mesh(mesh)
    soup.free()
    for mat, _ in parts:
        mesh.materials.append(mat)
    made = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(made)
    made.vertex_groups.new(name=bone).add(range(len(mesh.vertices)), 1.0, 'REPLACE')
    made.parent = arm
    made.modifiers.new('a', 'ARMATURE').object = arm
    return made


def painted(arm, part, bone, place):
    """Uma peça de `pecas.py`, com a cor em cada canto, inteira presa ao osso. `place` põe cada ponto dela no corpo."""
    mesh = bpy.data.meshes.new(part.name)
    mesh.from_pydata([place(p) for p in part.points], [], part.faces)
    layer = mesh.color_attributes.new('Color', 'FLOAT_COLOR', 'CORNER')
    for loop in mesh.loops:
        layer.data[loop.index].color = (*(pecas.linear(c) for c in part.colours[loop.vertex_index]), 1)
    mesh.materials.append(pecas.coloured(part.name))
    made = bpy.data.objects.new(part.name, mesh)
    bpy.context.scene.collection.objects.link(made)
    made.vertex_groups.new(name=bone).add(range(len(mesh.vertices)), 1.0, 'REPLACE')
    made.parent = arm
    made.modifiers.new('a', 'ARMATURE').object = arm
    return made


def box(centre, axes, size):
    turn = Matrix([[*axes[0]], [*axes[1]], [*axes[2]]]).transposed()
    matrix = Matrix.Translation(centre) @ turn.to_4x4() @ Matrix.Diagonal((*size, 1))
    return lambda soup: bmesh.ops.create_cube(soup, size=1, matrix=matrix)


def tube(centre, axes, radius, length, sides=8):
    turn = Matrix([[*axes[0]], [*axes[1]], [*axes[2]]]).transposed()
    matrix = Matrix.Translation(centre) @ turn.to_4x4()
    return lambda soup: bmesh.ops.create_cone(soup, segments=sides, radius1=radius * .9, radius2=radius,
                                              depth=length, cap_ends=True, matrix=matrix)


def make(arm):
    """O celular na mão direita e a caneca na esquerda, na pose de repouso do esqueleto."""
    def head(bone):
        return arm.data.bones[bone].head_local.copy()

    # o celular: comprido para o lado do polegar, a tela virada para fora da palma
    _, fingers, palm, thumb = grip(head, 'r')
    centre = held(head, 'r', PHONE_AT)
    across = thumb.cross(palm)
    axes = (across, thumb, palm)
    shell = material('celular', (.02, .02, .025))
    screen = material('tela', (.05, .07, .09), glow=1.6, emission=(.35, .55, .75))
    lamp = material('flash', (1, .95, .8), glow=6.0)
    wide, long, thick = PHONE
    thing(arm, 'celular', 'hand_r', [
        (shell, box(centre, axes, PHONE)),
        (screen, box(centre + palm * (thick * .5), axes, (wide * .86, long * .9, .002))),
        # a lâmpada nas costas, na ponta de cima, fora dos dedos
        (lamp, box(centre - palm * (thick * .5) + thumb * (long * .38), axes, (.020, .020, .004))),
    ])
    # de onde o jogo tira o facho da lanterna: um ponto sem malha, preso à mão, na lâmpada
    point = bpy.data.objects.new('facho', None)
    bpy.context.scene.collection.objects.link(point)
    point.parent, point.parent_type, point.parent_bone = arm, 'BONE', 'hand_r'
    bpy.context.view_layer.update()
    point.matrix_world = arm.matrix_world @ Matrix.Translation(centre - palm * thick + thumb * (long * .38))
    # a caneca: de pé na direção do polegar, com a asa para os dedos
    _, fingers, palm, thumb = grip(head, 'l')
    centre = held(head, 'l', MUG_AT)
    side = thumb.cross(fingers).normalized()
    axes = (fingers, side, thumb)
    china = material('louca', (.72, .70, .62), glow=.05)
    coffee = material('cafe', (.06, .03, .015))
    thing(arm, 'caneca', 'hand_l', [
        (china, tube(centre, axes, .042, .105)),
        (coffee, tube(centre + thumb * .0535, axes, .034, .002)),
        (china, box(centre - fingers * .055, axes, (.012, .014, .062))),
    ])

    # --- o que as ações demoradas põem na mão (rust/src/world/acts.rs)
    # o crachá: a face virada para fora da palma, a tira azul em cima
    centre = held(head, 'l', CARD_AT)
    axes = (fingers, palm, thumb)
    plastic = material('plastico', (.62, .62, .58), glow=.05)
    stripe = material('tira', (.05, .12, .22))
    thing(arm, 'cracha', 'hand_l', [
        (plastic, box(centre, axes, (.086, .005, .056))),
        (stripe, box(centre + thumb * .018, axes, (.087, .007, .012))),
    ])
    # a chave: para a frente dos dedos, com o dente para baixo
    centre = held(head, 'l', KEY_AT)
    brass = material('latao', (.42, .30, .10), glow=.04)
    thing(arm, 'chave', 'hand_l', [
        (brass, box(centre - fingers * .012, axes, (.030, .006, .034))),
        (brass, box(centre + fingers * .028, axes, (.056, .007, .009))),
        (brass, box(centre + fingers * .044 - thumb * .009, axes, (.018, .005, .012))),
    ])
    # o fusível: um cartucho com as duas pontas de metal
    centre = held(head, 'l', FUSE_AT)
    along = (thumb, palm, fingers)
    paper = material('papelao', (.40, .25, .12))
    metal = material('metal', (.40, .40, .38))
    thing(arm, 'fusivel', 'hand_l', [
        (paper, tube(centre, along, .020, .070)),
        (metal, tube(centre + fingers * .042, along, .021, .018)),
        (metal, tube(centre - fingers * .042, along, .021, .018)),
    ])
    # o extintor: a alça na mão, o cilindro pendurado e o bico para a frente
    centre = held(head, 'l', TANK_AT)
    along = (fingers, palm, thumb)
    red = material('vermelho', (.38, .03, .02), glow=.03)
    black = material('borracha', (.03, .03, .03))
    thing(arm, 'extintor', 'hand_l', [
        (red, tube(centre - thumb * .27, along, .072, .36, 10)),
        (red, tube(centre - thumb * .075, along, .045, .04, 10)),
        (metal, box(centre - thumb * .035, axes, (.05, .035, .05))),
        (black, box(centre + thumb * .012, axes, (.14, .022, .014))),
        (black, box(centre + fingers * .10 - thumb * .035, axes, (.15, .024, .024))),
        (black, tube(centre + fingers * .20 - thumb * .035, (thumb, palm, fingers), .030, .07)),
    ])
    # o pé de cabra: a mão direita no meio dele, a unha para o lado do polegar
    _, fingers, palm, thumb = grip(head, 'r')
    centre = held(head, 'r', BAR_AT)
    # A garra fica na ponta do polegar e vira para onde vão os dedos: para a porta, quando ele força.
    painted(arm, pe_de_cabra.bar(), 'hand_r', lambda p: centre + fingers * p.x + palm * p.y - thumb * p.z)
