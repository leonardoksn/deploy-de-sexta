# A segunda forma em `parado`, chapada, nos ângulos do desenho: para pôr ao lado dele.
#   blender -b --factory-startup -P folha.py -- pasta [arquivo.glb]
import math, os, sys
import bpy
from mathutils import Vector as V

args = sys.argv[sys.argv.index('--') + 1:]
folder = args[0]
source = args[1] if len(args) > 1 else os.path.join(os.path.dirname(os.path.abspath(__file__)), '../vilao_2.glb')
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
bpy.ops.import_scene.gltf(filepath=source)
arm = next(o for o in bpy.data.objects if o.type == 'ARMATURE')
for o in bpy.data.objects:
    o.hide_render = not (o.type == 'MESH' and o.parent is arm)
for track in arm.animation_data.nla_tracks:
    track.mute = True
action = bpy.data.actions['parado']
arm.animation_data.action, arm.animation_data.action_slot = action, action.slots[0]
scene.frame_set(0)
scene.render.engine = 'BLENDER_WORKBENCH'
scene.view_settings.view_transform = 'Standard'
shading = scene.display.shading
shading.light, shading.color_type, shading.show_backface_culling = 'FLAT', 'TEXTURE', True
scene.display.render_aa = 'OFF'
scene.world = bpy.data.worlds.new('fundo')
scene.world.color = (.097, .095, .097)
# O desenho chapado usa a textura ativa: a da cor, e não a da luz própria.
for name in ('pele', 'manto'):
    nodes = bpy.data.materials[name].node_tree.nodes
    images = [n for n in nodes if n.type == 'TEX_IMAGE']
    nodes.active = next(n for n in images if 'luz' not in n.image.name)
    nodes.active.image.alpha_mode = 'STRAIGHT'
bpy.data.materials['fenda'].diffuse_color = (.45, .012, .01, 1)
lens = bpy.data.cameras.new('camera')
lens.type = 'ORTHO'
eye = bpy.data.objects.new('camera', lens)
scene.collection.objects.link(eye)
scene.camera = eye
PIXEL = .00408  # metros por ponto do desenho
for name, angle, wide, tall, high in (('frente', 0, 560, 800, 1.53), ('lado', -90, 400, 800, 1.53), ('costas', 180, 560, 800, 1.53), ('cabeca', 12, 300, 210, 2.68)):
    scene.render.resolution_x, scene.render.resolution_y = (wide * 2, tall * 2) if tall > 300 else (wide * 4, tall * 4)
    lens.ortho_scale = max(wide, tall) * PIXEL
    a = math.radians(angle)
    eye.location = V((math.sin(a), math.cos(a), 0)) * 6 + V((0, 0, high))
    eye.rotation_euler = (math.pi / 2, 0, math.pi - a)
    scene.render.filepath = os.path.join(folder, name + '.png')
    bpy.ops.render.render(write_still=True)
