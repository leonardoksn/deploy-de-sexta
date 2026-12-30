"""O corpo da forma 1: a malha do Tripo, com a luz, o manto preso aos pulsos, as tiras da cintura e a fenda.

O manto é uma chapa que vai do pulso de um lado ao do outro, passando por trás da cintura, com doze ossos que só mudam de
lugar: um em cada pulso, cinco na barra e cinco a meia altura, para ele dobrar. Os furos são recorte da textura."""

import math

import bmesh
import bpy
import numpy as np
from mathutils import Vector as V
from mathutils.bvhtree import BVHTree
from PIL import Image, ImageDraw

from materia import GLOW, encoded, linear, painted, picture
from vilao_base import *

# O meio da fenda acima da junta da cabeça, metade do comprimento e metade da largura.
SLIT = (.146, .098, .020)
# O comprimento do pano, do pulso e da cintura até a barra, e em que ponto do antebraço ele se prende.
LONG, SKIRT, HELD_AT = 1.34, 1.38, .86
# Quanto a perna é maior que a da forma 1.
LEG = 1.0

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

fabric = woven('manto', 21, (16, 58), 46, (1.2, 4.2))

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


cape = cape_of(body, strand, BACK)
sheet_mesh = cape.data
# --- as tiras da cintura, por cima do pano liso da malha, e as garras dos pés
rest_mesh = BVHTree.FromPolygons([v.co for v in body.data.vertices], [p.vertices for p in body.data.polygons])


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
# A fenda: uma lasca acesa rente ao rosto.
ember = ember()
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
sheet_mesh.materials.append(ember)
body.data.materials.append(fabric)
body.data.materials.append(ember)
body.data.uv_layers.active.name = 'UVMap'
cocoon = shroud()
bpy.ops.object.select_all(action='DESELECT')
cape.select_set(True)
slit.select_set(True)
strips.select_set(True)
toes.select_set(True)
cocoon.select_set(True)
body.select_set(True)
bpy.context.view_layer.objects.active = body
bpy.ops.object.join()
still, walk, run = sampled('parado')[:1], sampled('andando'), sampled('correndo')
