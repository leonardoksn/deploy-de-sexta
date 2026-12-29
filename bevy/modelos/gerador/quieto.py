# Fotos limpas do vilão num quadro de um clip (sem ele, o primeiro): frente, três quartos, perfil e costas.
#   blender -b --factory-startup -P quieto.py -- pasta_de_saida [clip[:quadro]] [altura_em_pixels]
import math
import os
import sys

import bpy
from mathutils import Vector as V

args = sys.argv[sys.argv.index('--') + 1:]
out, asked, tall = os.path.abspath(args[0]), (args[1:] or ['parado'])[0], int((args[2:] or ['1200'])[0])
clip, _, frame = asked.partition(':')
os.makedirs(out, exist_ok=True)
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.render.fps = 30
bpy.ops.import_scene.gltf(filepath=os.path.join(os.path.dirname(os.path.abspath(__file__)), '../vilao.glb'))
arm = next(o for o in bpy.data.objects if o.type == 'ARMATURE')
body = next(o for o in bpy.data.objects if o.type == 'MESH' and o.parent)
for o in bpy.data.objects:
    o.hide_render = o not in (arm, body)
for track in arm.animation_data.nla_tracks:
    track.mute = True
action = bpy.data.actions[clip]
arm.animation_data.action = action
arm.animation_data.action_slot = action.slots[0]
scene.frame_set(int(frame or action.frame_range[0]))

floor = bpy.data.meshes.new('chao')
floor.from_pydata([(-3, -3, 0), (3, -3, 0), (3, 3, 0), (-3, 3, 0)], [], [(0, 1, 2, 3)])
slab = bpy.data.objects.new('chao', floor)
scene.collection.objects.link(slab)
scene.render.engine = 'BLENDER_EEVEE'
scene.view_settings.view_transform = 'Standard'
world = bpy.data.worlds.new('w')
world.use_nodes = True
world.node_tree.nodes['Background'].inputs['Color'].default_value = (.16, .165, .18, 1)
world.node_tree.nodes['Background'].inputs['Strength'].default_value = 1.6
scene.world = world
sun = bpy.data.objects.new('sol', bpy.data.lights.new('sol', 'SUN'))
sun.data.energy, sun.data.angle = 4.5, .1
scene.collection.objects.link(sun)
camera = bpy.data.cameras.new('c')
camera.type, camera.ortho_scale = 'ORTHO', 3.4
eye = bpy.data.objects.new('c', camera)
scene.collection.objects.link(eye)
scene.camera = eye
scene.render.resolution_x, scene.render.resolution_y = tall * 4 // 5, tall
for name, degrees in (('frente', 0), ('tres-quartos', 35), ('perfil', 90), ('costas', 180)):
    a = math.radians(degrees)
    eye.location = V((-6 * math.sin(a), 6 * math.cos(a), 1.55))
    eye.rotation_euler = (math.pi / 2, 0, math.pi + a)
    # a luz acompanha a câmera, do alto e de um lado
    sun.rotation_euler = (math.radians(52), 0, math.pi + a + math.radians(38))
    scene.render.filepath = os.path.join(out, f'{asked.replace(":", "-")}-{name}.png')
    bpy.ops.render.render(write_still=True)
