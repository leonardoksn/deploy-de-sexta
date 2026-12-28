# Fotos de um personagem para conferir a malha e os pesos: frente, lado, costas e as voltas em degraus de 12
# poses por segundo, como no jogo.  blender -b --factory-startup -P renders.py -- pasta_de_saida [jogador|vilao]
import math
import os
import sys

import bpy
from mathutils import Vector as V

out = os.path.abspath(sys.argv[sys.argv.index('--') + 1])
os.makedirs(out, exist_ok=True)
name_of = (sys.argv[sys.argv.index('--') + 2:] or ['jogador'])[0]
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.render.fps = 30
bpy.ops.import_scene.gltf(filepath=os.path.join(os.path.dirname(os.path.abspath(__file__)), f'../{name_of}.glb'))
arm = next(o for o in bpy.data.objects if o.type == 'ARMATURE')
body = next(o for o in bpy.data.objects if o.type == 'MESH' and o.name.startswith('corpo'))
for o in bpy.data.objects:
    o.hide_render = o not in (arm, body)
scene.render.engine = 'BLENDER_WORKBENCH'
scene.view_settings.view_transform = 'Standard'
shading = scene.display.shading
shading.light, shading.color_type = 'STUDIO', 'TEXTURE'
scene.display.render_aa = 'OFF'
shading.show_specular_highlight = False
camera = bpy.data.cameras.new('c')
camera.type, camera.ortho_scale = 'ORTHO', 2.4 if name_of == 'vilao' else 2.1
eye = bpy.data.objects.new('c', camera)
scene.collection.objects.link(eye)
scene.camera = eye
scene.render.resolution_x, scene.render.resolution_y = 360, 560
scene.render.film_transparent = False
world = bpy.data.worlds.new('w')
world.color = (.35, .36, .38)
scene.world = world
# chão, para ver o pé
floor = bpy.data.meshes.new('chao')
floor.from_pydata([(-2, -2, -.012), (2, -2, -.012), (2, 2, -.012), (-2, 2, -.012)], [], [(0, 1, 2, 3)])
scene.collection.objects.link(bpy.data.objects.new('chao', floor))


def look(degrees):
    """0 é de frente; 90, o lado esquerdo dele."""
    a = math.radians(degrees)
    eye.location = V((-5 * math.sin(a), 5 * math.cos(a), 1.07 if name_of == 'vilao' else .95))
    eye.rotation_euler = (math.pi / 2, 0, math.pi + a)


animation = arm.animation_data
for track in animation.nla_tracks:
    track.mute = True


def pose(clip, seconds):
    action = bpy.data.actions[clip]
    animation.action = action
    animation.action_slot = action.slots[0]
    f = action.frame_range[0] + seconds * 30
    scene.frame_set(int(f), subframe=f % 1)


def shoot(path):
    scene.render.filepath = path
    bpy.ops.render.render(write_still=True)


def strip(name, shots):
    """Uma tira: cada foto é (clip, segundos, ângulo)."""
    import numpy as np
    rows = []
    for i, (clip, seconds, angle) in enumerate(shots):
        pose(clip, seconds)
        look(angle)
        path = os.path.join(out, f'_{name}{i}.png')
        shoot(path)
        picture = bpy.data.images.load(path)
        w, h = picture.size
        rows.append(np.array(picture.pixels[:], dtype=np.float32).reshape(h, w, 4))
        bpy.data.images.remove(picture)
        os.remove(path)
    across = min(len(rows), 6)
    rows += [np.full_like(rows[0], rows[0][-1, 0])] * (-len(rows) % across)
    lines = [np.hstack(rows[i:i + across]) for i in range(0, len(rows), across)]
    sheet = np.vstack(lines[::-1])
    image = bpy.data.images.new(name, sheet.shape[1], sheet.shape[0], alpha=True)
    image.pixels = sheet.ravel()
    image.filepath_raw, image.file_format = os.path.join(out, f'{name}.png'), 'PNG'
    image.save()


def loop(clip, angle):
    first, last = bpy.data.actions[clip].frame_range
    seconds = (last - first) / 30
    count = max(round(seconds * 12), 1)
    return [(clip, seconds * i / count, angle) for i in range(count)]


# o modelo de pé, no primeiro quadro de `parado`
strip('modelo', [('parado', 0, a) for a in (0, 30, 90, 180)])
for clip in sorted(a.name for a in bpy.data.actions):
    if clip in ('andando', 'correndo', 'agachado_andando', 'agarrando', 'mirando_andando'):
        strip(clip, loop(clip, 90))
        strip(clip + '_frente', loop(clip, 30)[::2])
if 'mirando' in bpy.data.actions:
    strip('mirando', [('mirando', 0, a) for a in (0, 30, 90, 180)])
if 'agachar' in bpy.data.actions:
    strip('agachar', [('agachar', i / 12, a) for a in (90, 30) for i in range(9)][:18])
    strip('agachado', [('agachado', 0, a) for a in (0, 90, 180)])
