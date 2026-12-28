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
TRIS, SIZE = 1700, 1024
# Daqui para cima é cabeça, em fração da altura.
HEAD = .875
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
    keep.add([v.index], 1.0 if (v.co.z - floor) / tall < HEAD else .12, 'REPLACE')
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
    if (p.center.z - floor) / tall > HEAD:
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
# A ferrugem que escorre das argolas é pouca, e sumiria nas 48 cores: a do modelo ganha cor, e as argolas das costas,
# que o personagem.py põe, escorrem também. Ele olha para +X, com os ombros em Y.
height, side, front = (at[:, 2] - floor) / tall, np.abs(at[:, 1]) / tall, at[:, 0] / tall
stain = smooth(.05, .10, colour[:, 0] - colour[:, 2]) * (height < .92) * (height > .45)
for middle, top, end, behind in ((.044, .785, .56, True), (.088, .90, .60, False)):
    wave = middle + .004 * np.sin(height * 90) + .003 * np.sin(height * 37 + at[:, 1] * 9)
    thin = .005 + .007 * smooth(end, top, height)
    streak = np.exp(-((side - wave) / thin) ** 2) * smooth(end, end + .12, height) * (height < top)
    stain = np.maximum(stain, .85 * streak * ((front < 0) if behind else (front > 0)))
light = (colour @ np.array([.3, .59, .11], np.float32))[:, None]
colour = colour + (light * np.array([1.05, .50, .27], np.float32) - colour) * (.75 * stain[:, None])
# A lanterna do jogo é forte: com a pele clara do modelo, ele estourava em branco de perto. O metal do rosto escurece
# mais e ganha contraste, para os vincos continuarem lá e ele não virar pele.
plate = ((height > .875) & (front > .035))[:, None]
steel = np.clip((light - .30) * 1.25 + .26, .03, .8) * np.array([.50, .53, .58], np.float32)
colour = np.where(plate, steel, colour * .58)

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
