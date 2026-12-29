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
# O demônio tem chifres e dedos compridos, e gasta mais. O manto dele vem depois, no demonio.py.
DEMON = 'demonio' in os.path.basename(target)
TRIS, SIZE = (2050, 1024) if DEMON else (1700, 512)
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


def is_horn(p):
    """No arquivo do Tripo: do lado da cabeça para fora, e o que desce por fora dos ombros."""
    z, x = (p[2] - floor) / tall, abs(p[1]) / tall
    return z > .845 and x > .046 or .70 < z <= .845 and x > .130 + (.845 - z) * .10


if DEMON:
    # Mais esguio que o do serviço, com os chifres maiores a partir da raiz deles.
    for v in mesh.vertices:
        if is_horn(v.co):
            side = 1 if v.co.y > 0 else -1
            grow = min(1.0, (abs(v.co.y) / tall - .046) / .03)
            root = V((v.co.x, side * .046 * tall, floor + .93 * tall))
            v.co = root + V((0, (v.co.y - root.y) * (1 + .24 * grow), (v.co.z - root.z) * (1 + .10 * grow)))
        else:
            v.co.y *= 1 - .06 * smooth(.86, .78, (v.co.z - floor) / tall)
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
if DEMON:
    for v in low.data.vertices:
        z, x = (v.co.z - floor) / tall, abs(v.co.y) / tall
        fine = .75 if is_horn(v.co) else .30 if z > .845 else .55 if x > .17 and z < .56 else .8 if z > .42 else 1.0
        keep.add([v.index], fine, 'REPLACE')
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
if DEMON:
    # Azul-escuro some na névoa: a pele sobe para cinza, com cinza de osso nos ombros, nas clavículas e nas costelas, e os
    # chifres são o que há de mais claro. As sombras pintadas ficam, e com mais contraste que no original.
    side = np.abs(at[:, 1]) / tall
    horn = np.array([is_horn(p) for p in at]) & (colour[:, 0] > colour[:, 2] - .02)
    cloth = (light < .20) & (height < .62) & (height > .27) & (side < .13)
    flesh = np.clip((light - .10) / .42, 0, 1)[:, None] ** 1.25
    dark, pale = np.array([.075, .055, .095], np.float32), np.array([.395, .37, .455], np.float32)
    lit = dark + (pale - dark) * flesh
    # as pontas dos membros escurecem, e o alto dos ombros ganha a borda
    lit *= (.62 + .38 * smooth(.10, .62, height))[:, None]
    up = np.clip(normal[:, 2], 0, 1) * smooth(.70, .80, height)
    lit += (np.array([.56, .53, .58], np.float32) - lit) * (up * .75)[:, None]
    lit[height > .845] *= 1.10
    # O peito é o que fica mais perto da lanterna, e virava branco: mais escuro e sujo, sem tocar nos ombros.
    chest = smooth(.54, .60, height) * smooth(.835, .78, height) * smooth(.17, .11, side) * (1 - np.clip(up * 1.6, 0, 1))
    lit *= (1 - .36 * chest)[:, None]
    u, w = at[:, 1] / tall, height
    stain = np.sin(u * 61 + 2.1 * np.sin(w * 37)) * np.sin(w * 49 + 1.7 * np.sin(u * 43)) + .55 * np.sin(u * 190 + 3 * np.sin(w * 17))
    stain = np.clip(stain * 1.3 - .15, 0, 1) * smooth(.12, .30, height) * (height < .845)
    lit += (np.array([.085, .050, .058], np.float32) - lit) * (stain * (.30 + .25 * chest))[:, None]
    # O que escorre da fenda: do pescoço ao umbigo, em fios de comprimentos diferentes.
    run = (np.sin(u * 330) + .6 * np.sin(u * 771 + 1)) > .35
    ends = .66 + .07 * np.sin(u * 217) + 1.1 * side
    wet = run * (normal[:, 0] > 0) * (side < .075) * smooth(ends - .02, ends + .02, height) * (height < .85)
    lit += (np.array([.085, .022, .030], np.float32) - lit) * (wet * .62)[:, None]
    # A mão que se ergue some contra o teto: mais clara, e osso nas garras.
    hand = smooth(.165, .20, side) * smooth(.615, .585, height) * (height > .30)
    lit = np.clip(lit * (1 + .40 * hand)[:, None], 0, .62)
    claw = smooth(.440, .405, height) * (side > .165) * (height > .30)
    lit += (np.array([.60, .56, .47], np.float32) - lit) * (claw * .85)[:, None]
    bone = np.clip(colour * 1.30 + np.array([.03, .015, .0], np.float32), 0, .78)
    colour = np.where(horn[:, None], bone, np.where(cloth[:, None], colour * .10 + np.array([.010, .007, .010], np.float32), lit)).astype(np.float32)
    # o fundo queimado da fenda; a luz dela é uma peça à parte, no demonio.py
    along = (height - .908) / .043
    half = .0085 * np.clip(1 - along ** 2, 0, 1)
    front = normal[:, 0] > .15
    burnt = front & (np.abs(at[:, 1]) / tall < half + .006) & (np.abs(along) < 1.12)
    colour[burnt] = [.05, .01, .015]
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
