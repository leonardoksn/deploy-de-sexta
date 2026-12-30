# Fotos de uma criatura digital sobre o cinza da imagem que ela segue, em pixels grossos, para pôr as duas lado a lado:
#   blender -b --factory-startup -P estudio.py -- criatura.glb pasta "clip:quadro giro altura largura_m alto_m olha_z [nome]" ...
# `giro` é quanto a câmera anda para a direita dela (em graus) e `altura`, quanto sobe. Um nome com `~` esconde a tela acesa.
import math
import os
import sys

import bpy
from mathutils import Vector as V

file, out, *shots = sys.argv[sys.argv.index('--') + 1:]
os.makedirs(out, exist_ok=True)
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.render.fps = 30
bpy.ops.import_scene.gltf(filepath=os.path.abspath(file))
arm = next(o for o in bpy.data.objects if o.type == 'ARMATURE')
for o in bpy.data.objects:
    if o.type == 'MESH' and not o.parent:
        o.hide_render = True
for track in arm.animation_data.nla_tracks:
    track.mute = True
scene.render.engine = 'BLENDER_EEVEE'
scene.eevee.taa_render_samples = 8
scene.view_settings.view_transform = 'Standard'
world = bpy.data.worlds.new('w')
world.use_nodes = True
back = world.node_tree.nodes['Background']
back.inputs['Color'].default_value = (.040, .038, .041, 1)
back.inputs['Strength'].default_value = 1
scene.world = world
sun = bpy.data.objects.new('sol', bpy.data.lights.new('sol', 'SUN'))
sun.data.energy = 3.2
scene.collection.objects.link(sun)
# como no jogo: sem brilho nenhum
for stuff in bpy.data.materials:
    if stuff.use_nodes and 'Principled BSDF' in stuff.node_tree.nodes:
        stuff.node_tree.nodes['Principled BSDF'].inputs['Specular IOR Level'].default_value = 0
ground = bpy.data.meshes.new('chao')
ground.from_pydata([(-9, -9, -.002), (9, -9, -.002), (9, 9, -.002), (-9, 9, -.002)], [], [(0, 1, 2, 3)])
stuff = bpy.data.materials.new('chao')
stuff.use_nodes = True
stuff.node_tree.nodes['Principled BSDF'].inputs['Base Color'].default_value = (.030, .029, .031, 1)
ground.materials.append(stuff)
scene.collection.objects.link(bpy.data.objects.new('chao', ground))
eye = bpy.data.objects.new('c', bpy.data.cameras.new('c'))
scene.collection.objects.link(eye)
scene.camera = eye
FAR = 7.0
dead = [s for s in bpy.data.materials if s.name == 'tela']
for i, shot in enumerate(shots):
    clip, turn, lift, wide, tall, look, *name = shot.split()
    clip, _, frame = clip.partition(':')
    action = bpy.data.actions[clip]
    arm.animation_data.action = action
    arm.animation_data.action_slot = action.slots[0]
    scene.frame_set(int(frame or 1))
    name = name[0] if name else f'{i:02}'
    for s in dead:
        s.node_tree.nodes['Principled BSDF'].inputs['Alpha'].default_value = 0 if '~' in name else 1
    a, b = math.radians(float(turn)), math.radians(float(lift))
    wide, tall, look = float(wide), float(tall), float(look)
    centre = V((0, 0, look))
    way = V((math.sin(a) * math.cos(b), math.cos(a) * math.cos(b), math.sin(b)))
    eye.location = centre + way * FAR
    eye.rotation_euler = (-way).to_track_quat('-Z', 'Y').to_euler()
    eye.data.sensor_fit = 'VERTICAL'
    eye.data.angle_y = 2 * math.atan(tall / 2 / FAR)
    # a luz vem do alto, da direita de quem olha e da frente
    sun.rotation_euler = (math.radians(48), 0, math.pi - a + math.radians(28))
    scene.render.resolution_y = int(tall * 100)
    scene.render.resolution_x = int(wide * 100)
    scene.render.filepath = os.path.join(out, name + '.png')
    bpy.ops.render.render(write_still=True)
