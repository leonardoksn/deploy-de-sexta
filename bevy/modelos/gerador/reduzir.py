# A malha do Tripo (uns 12 mil triângulos) vira a do jogo: poucos triângulos e textura de 256 px e 48 cores, com
# mais textura na cabeça. Não precisa do MakeHuman.
#   blender -b --factory-startup --python-exit-code 1 -P reduzir.py -- entrada.glb ../origem/<papel>-tripo.glb
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Vector as V
from mathutils.bvhtree import BVHTree
from PIL import Image

from pintura import raster, smooth, spread

source, target = sys.argv[sys.argv.index('--') + 1:][:2]
# O vilão de lâminas tem quatro membros grandes, e gasta mais.
BLADES = 'laminas' in os.path.basename(target)
TRIS, SIZE = (2400, 1024) if BLADES else (1700, 512)
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.ops.import_scene.gltf(filepath=source)
high = next(o for o in bpy.data.objects if o.type == 'MESH')
world = high.matrix_world.copy()
high.parent = None
high.matrix_world = Matrix.Identity(4)
mesh = high.data
mesh.transform(world)
# o arquivo do Tripo olha para +X e é assim que o personagem.py o espera
zs = [v.co.z for v in mesh.vertices]
floor, tall = min(zs), max(zs) - min(zs)
mesh.calc_loop_triangles()
points = [v.co.copy() for v in mesh.vertices]
tris = [tuple(t.vertices) for t in mesh.loop_triangles]
layer = mesh.uv_layers.active.data
uvs = np.array([[layer[i].uv[:] for i in t.loops] for t in mesh.loop_triangles])
tree = BVHTree.FromPolygons(points, tris)
picture = next(n.image for n in mesh.materials[0].node_tree.nodes if n.type == 'TEX_IMAGE')
w, h = picture.size
texels = np.array(picture.pixels[:], np.float32).reshape(h, w, 4)[::-1, :, :3]

low = high.copy()
low.data = mesh.copy()
bpy.context.scene.collection.objects.link(low)
soup = bmesh.new()
soup.from_mesh(low.data)
bmesh.ops.remove_doubles(soup, verts=soup.verts, dist=1e-4)
soup.to_mesh(low.data)
soup.free()
if low.data.has_custom_normals:
    bpy.context.view_layer.objects.active = low
    bpy.ops.mesh.customdata_custom_splitnormals_clear()
# a cabeça perde menos triângulos que o resto
keep = low.vertex_groups.new(name='resto')
for v in low.data.vertices:
    keep.add([v.index], 1.0 if (v.co.z - floor) / tall < .845 else .12, 'REPLACE')
low.data.calc_loop_triangles()
m = low.modifiers.new('d', 'DECIMATE')
m.ratio = TRIS / len(low.data.loop_triangles)
m.vertex_group = 'resto'
bpy.context.view_layer.update()
done = bpy.data.meshes.new_from_object(low.evaluated_get(bpy.context.evaluated_depsgraph_get()))
low.modifiers.clear()
low.vertex_groups.clear()
low.data = done

for o in bpy.context.scene.objects:
    o.select_set(o is low)
bpy.context.view_layer.objects.active = low
while done.uv_layers:
    done.uv_layers.remove(done.uv_layers[0])
done.uv_layers.new(name='UVMap')
bpy.ops.object.mode_set(mode='EDIT')
bpy.ops.mesh.select_all(action='SELECT')
bpy.ops.uv.smart_project(angle_limit=math.radians(66), island_margin=.004)
bpy.ops.object.mode_set(mode='OBJECT')
uv = done.uv_layers.active.data
for p in done.polygons:
    if (p.center.z - floor) / tall > .845:
        for i in p.loop_indices:
            uv[i].uv = uv[i].uv * 2.4
bpy.ops.object.mode_set(mode='EDIT')
bpy.ops.uv.select_all(action='SELECT')
bpy.ops.uv.pack_islands(margin=.005, rotate=True)
bpy.ops.object.mode_set(mode='OBJECT')
uv = done.uv_layers.active.data

done.calc_loop_triangles()
loops = np.array([t.loops for t in done.loop_triangles])
corner = np.array([l.vertex_index for l in done.loops])[loops]
positions = np.array([v.co[:] for v in done.vertices], np.float32)
normals = np.array([n.vector[:] for n in done.vertex_normals], np.float32)
spots = np.array([d.uv[:] for d in uv], np.float32)[loops]
spots[..., 1] = 1 - spots[..., 1]
sheet, mask = raster(spots, np.concatenate([positions[corner], normals[corner]], -1).astype(np.float32), SIZE)
at = sheet[mask][:, :3]
normal = sheet[mask][:, 3:]
normal /= np.maximum(np.linalg.norm(normal, axis=1, keepdims=True), 1e-6)
colour = np.zeros((len(at), 3), np.float32)
for i, (p, n) in enumerate(zip(at, normal)):
    p, n = V(p), V(n)
    hit, _, face, _ = tree.ray_cast(p + n * .02 * tall, -n, .05 * tall)
    if face is None:
        hit, _, face, _ = tree.find_nearest(p)
    a, b, c = (points[k] for k in tris[face])
    e, f, g = b - a, c - a, hit - a
    d00, d01, d11, d20, d21 = e.dot(e), e.dot(f), f.dot(f), g.dot(e), g.dot(f)
    den = d00 * d11 - d01 * d01 or 1e-12
    v, u = (d11 * d20 - d01 * d21) / den, (d00 * d21 - d01 * d20) / den
    t = uvs[face][0] * (1 - v - u) + uvs[face][1] * v + uvs[face][2] * u
    colour[i] = texels[int((1 - t[1] % 1) * (h - 1)), int(t[0] % 1 * (w - 1))]
# A pele é cinza e sumia no escuro: a cabeça e as mãos clareiam um pouco, sem tocar no preto do fone.
height = (at[:, 2] - floor) / tall
light = colour @ np.array([.3, .59, .11], np.float32)
grey = (colour.max(1) - colour.min(1) < .09) & (light > .10)
skin = grey & ((height > .845) | ((height < .56) & (height > .36) & (np.abs(at[:, 1]) > .12 * tall)))
if BLADES:
    # A pele clara estourava sob a lanterna, e as lâminas, quase pretas, sumiam na névoa: o vermelho delas sobe e o fio,
    # gasto, fica claro até a ponta. Sem isso, a lâmina erguida não se vê contra o teto.
    pale = smooth(.30, .55, light)[:, None]
    red = np.clip((colour[:, 0] - colour[:, 1:].mean(1)) * 6, 0, 1)[:, None]
    blade = (height < .40)[:, None]
    dark = colour * np.where(blade, 1.2, .85) + blade * red * np.array([.10, .0, .0], np.float32)
    colour = np.clip(dark * (1 - pale) + colour * .66 * pale, 0, 1).astype(np.float32)
    along = np.minimum((height * 100).astype(int), 40)
    for front, top in ((at[:, 1] < 0, 39), (at[:, 1] >= 0, 34)):
        for step in range(top):
            row = front & (along == step)
            if row.any():
                back = at[row, 1].max()
                worn = np.clip(1 - (back - at[row, 1]) / (.024 * tall), 0, 1) ** .7
                worn = np.maximum(worn, .8 * smooth(.030, .0, height[row]))[:, None]
                colour[row] += (np.array([.46, .40, .36], np.float32) - colour[row]) * worn
else:
    colour[skin] = np.clip(colour[skin] * 1.45, 0, 1)

image = np.zeros((SIZE, SIZE, 3), np.float32)
image[mask] = colour
image = spread(image, mask)
small = Image.fromarray((image * 255).astype(np.uint8)).resize((256, 256), Image.BOX)
small = small.quantize(48, method=Image.MEDIANCUT, dither=Image.NONE).convert('RGB')
pixels = np.ones((256, 256, 4), np.float32)
pixels[..., :3] = np.asarray(small, np.float32)[::-1] / 255
baked = bpy.data.images.new('vilao', 256, 256, alpha=True)
baked.pixels = pixels.ravel()
baked.pack()
material = bpy.data.materials.new('vilao')
material.use_nodes = True
node = material.node_tree.nodes.new('ShaderNodeTexImage')
node.image = baked
material.node_tree.links.new(node.outputs['Color'], material.node_tree.nodes.get('Principled BSDF').inputs['Base Color'])
done.materials.clear()
done.materials.append(material)
bpy.data.objects.remove(high)
low.name = done.name = 'corpo'
done.calc_loop_triangles()
print('TRIANGULOS', len(done.loop_triangles))
bpy.ops.export_scene.gltf(filepath=os.path.abspath(target), export_format='GLB', export_animations=False)
