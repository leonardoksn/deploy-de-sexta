"""Monta um personagem e grava em glTF. Rode por construir.sh.

blender -b --python montar.py -- <vilao|monstro|michel> <pasta de saída>
"""

import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import bpy
import numpy as np
from mathutils import Vector
from mathutils.bvhtree import BVHTree
from mathutils.kdtree import KDTree
from PIL import Image
from scipy import ndimage
from scipy.spatial import cKDTree

import andar
import ual
import corpo
import foto
import glb
from pintura import bump, height_normals, noise, norm, raster, screen, smooth, spots, spread, strands

NAME, OUT = sys.argv[sys.argv.index("--") + 1 :][:2]
IS_VILAO = NAME in ("vilao", "monstro")
IS_BRIAN = NAME == "brian"
IS_JOGADOR = NAME == "jogador"
IS_MICHEL = NAME == "michel"
IS_GABRIEL = NAME == "gabriel"
IS_BENHUR = NAME == "benhur"
IS_MONSTER = NAME == "monstro"
# Só o jogador, e só quando a foto é passada: ela não fica no repositório.
FACE = foto.Face(os.environ["FOTO_JOGADOR"]) if IS_JOGADOR and os.environ.get("FOTO_JOGADOR") else None
# RASCUNHO=4 pinta com um quarto do tamanho, para experimentar.
DRAFT = int(os.environ.get("RASCUNHO", "1"))
rng = np.random.default_rng(11)



class Piece:
    """Uma malha pronta: cantos com posição, normal, textura (zero no alto), ossos e sombra."""

    def __init__(self, at, normal, uv, bones, weights, faces, extra=None):
        self.at, self.normal, self.uv = np.asarray(at, float), np.asarray(normal, float), np.asarray(uv, float)
        self.bones, self.weights = np.asarray(bones, int), np.asarray(weights, float)
        self.faces = np.asarray(faces, int).reshape(-1, 3)
        self.shade = np.ones(len(self.at))
        self.extra = extra or {}

    def keep(self, faces):
        used, back = np.unique(self.faces[faces], return_inverse=True)
        p = Piece(
            self.at[used], self.normal[used], self.uv[used], self.bones[used], self.weights[used], back.reshape(-1, 3)
        )
        p.shade = self.shade[used]
        p.extra = {k: v[used] for k, v in self.extra.items()}
        return p


def join(pieces):
    first, faces = 0, []
    for p in pieces:
        faces.append(p.faces + first)
        first += len(p.at)
    whole = lambda name: np.concatenate([getattr(p, name) for p in pieces])
    out = Piece(whole("at"), whole("normal"), whole("uv"), whole("bones"), whole("weights"), np.concatenate(faces))
    out.shade = whole("shade")
    return out


body, rig, parts = corpo.make(NAME)
names = [b.name for b in rig.data.bones if b.name != "Root"]
bones = [
    (n, names.index(b.parent.name) if b.parent and b.parent.name in names else -1, np.array(b.head_local), np.array(b.tail_local))
    for n in names
    for b in [rig.data.bones[n]]
]


def evaluated(o, only_mask=True):
    """A malha com as medidas aplicadas e, na pele, sem o que a roupa cobre."""
    for m in o.modifiers:
        m.show_viewport = m.type == "MASK" and only_mask
    bpy.context.view_layer.update()
    return bpy.data.meshes.new_from_object(o.evaluated_get(bpy.context.evaluated_depsgraph_get()))


def weights_of(mesh, groups):
    table = {g.index: names.index(g.name) for g in groups if g.name in names}
    which, much = np.zeros((len(mesh.vertices), 4), int), np.zeros((len(mesh.vertices), 4))
    for v in mesh.vertices:
        found = sorted(((g.weight, table[g.group]) for g in v.groups if g.group in table), reverse=True)[:4]
        for k, (w, b) in enumerate(found):
            which[v.index, k], much[v.index, k] = b, w
        if not found:
            which[v.index, 0], much[v.index, 0] = names.index("spine_02"), 1.0
    return which, much / np.maximum(much.sum(1, keepdims=True), 1e-9)


def piece_of(mesh, groups, marks=()):
    """Um canto por par de vértice e ponto da textura."""
    mesh.calc_loop_triangles()
    corners = np.array([t.loops for t in mesh.loop_triangles]).reshape(-1)
    vertex = np.array([l.vertex_index for l in mesh.loops])
    uv = np.array([d.uv[:] for d in mesh.uv_layers.active.data])
    uv = np.stack([uv[:, 0], 1.0 - uv[:, 1]], 1)
    key = np.column_stack([vertex, np.round(uv * 16384).astype(int)])
    unique, first, back = np.unique(key[corners], axis=0, return_index=True, return_inverse=True)
    pick = corners[first]
    v = vertex[pick]
    at = np.array([p.co[:] for p in mesh.vertices])
    normal = np.array([p.vector[:] for p in mesh.vertex_normals])
    which, much = weights_of(mesh, groups)
    extra = {"vertex": v}
    for mark in marks:
        index = groups[mark].index
        value = np.array([max((g.weight for g in p.groups if g.group == index), default=0.0) for p in mesh.vertices])
        extra[mark] = value[v]
    return Piece(at[v], normal[v], uv[pick], which[v], much[v], back.reshape(-1, 3), extra)


def components(mesh):
    """De que peça solta é cada vértice."""
    label = np.arange(len(mesh.vertices))
    edges = np.array([e.vertices[:] for e in mesh.edges])
    from scipy.sparse import coo_matrix
    from scipy.sparse.csgraph import connected_components

    graph = coo_matrix((np.ones(len(edges)), (edges[:, 0], edges[:, 1])), shape=(len(label),) * 2)
    return connected_components(graph, directed=False)[1]


def tree_of(*pieces):
    first, points, faces = 0, [], []
    for p in pieces:
        points.append(p.at)
        faces.append(p.faces + first)
        first += len(p.at)
    return BVHTree.FromPolygons(np.concatenate(points).tolist(), np.concatenate(faces).tolist())


def copy_weights(source, at):
    # A árvore do scipy cai aqui, só dentro do Blender e só com o monstro; a do Blender serve.
    tree = KDTree(len(source.at))
    for i, point in enumerate(source.at):
        tree.insert(point, i)
    tree.balance()
    near = np.array([tree.find(point)[1] for point in at])
    return source.bones[near], source.weights[near]


def held_by(bone, count):
    which, much = np.zeros((count, 4), int), np.zeros((count, 4))
    which[:, 0], much[:, 0] = names.index(bone), 1.0
    return which, much


# --- O tecido cai sobre o corpo, com um pouco de pano sobrando: daí vêm as dobras.
def draped(mesh, loose, held, levels, spare, frames):
    """Devolve a malha fina antes e depois de cair, com os mesmos vértices."""
    o = bpy.data.objects.new("pano", mesh)
    bpy.context.scene.collection.objects.link(o)
    group = o.vertex_groups.new(name="preso")
    for i, value in enumerate(held):
        group.add([i], float(value), "REPLACE")
    fine = o.modifiers.new("fina", "SUBSURF")
    fine.levels, fine.render_levels, fine.boundary_smooth = levels, levels, "PRESERVE_CORNERS"
    dg = bpy.context.evaluated_depsgraph_get()
    dg.update()
    thin = bpy.data.meshes.new_from_object(o.evaluated_get(dg), preserve_all_data_layers=True, depsgraph=dg)
    before = np.array([v.co[:] for v in thin.vertices])
    o.modifiers.clear()
    o.data = thin
    skin = evaluated(body, only_mask=False)
    whole = body.vertex_groups["body"].index
    is_body = np.array([any(g.group == whole for g in v.groups) for v in skin.vertices])
    solid = [p.vertices[:] for p in skin.polygons if is_body[list(p.vertices)].all()]
    wall = bpy.data.meshes.new("parede")
    wall.from_pydata([v.co[:] for v in skin.vertices], [], solid)
    wall = bpy.data.objects.new("parede", wall)
    bpy.context.scene.collection.objects.link(wall)
    wall.modifiers.new("bate", "COLLISION")
    wall.collision.thickness_outer = 0.004
    cloth = o.modifiers.new("cai", "CLOTH")
    s = cloth.settings
    s.quality, s.mass = 6, 0.35
    s.tension_stiffness = s.compression_stiffness = 22.0
    s.shear_stiffness, s.bending_stiffness = 6.0, loose
    s.vertex_group_mass, s.pin_stiffness = "preso", 1.0
    s.shrink_min = -spare
    s.effector_weights.gravity = 0.8
    cloth.collision_settings.distance_min = 0.004
    cloth.point_cache.frame_end = frames
    for frame in range(1, frames + 1):
        bpy.context.scene.frame_set(frame)
    dg = bpy.context.evaluated_depsgraph_get()
    after = np.array([v.co[:] for v in o.evaluated_get(dg).to_mesh().vertices])
    bad = ~np.isfinite(after).all(1) | (np.linalg.norm(after - before, axis=1) > 0.14)
    print(f"  pano: {len(after)} vértices, {bad.sum()} fora do lugar, andou {np.linalg.norm(after - before, axis=1).mean() * 1000:.1f} mm")
    after[bad] = before[bad]
    o.modifiers.clear()
    for v, p in zip(thin.vertices, after):
        v.co = p
    thin.update()
    bpy.data.objects.remove(wall)
    return thin, before


# --- Marcos do rosto
skin = piece_of(evaluated(body), body.vertex_groups, ["lips", "scalp", "ears", "fingernails"])
groups_at = {}
everything = evaluated(body, only_mask=False)
for g in body.vertex_groups:
    if g.name.startswith("joint-") or g.name == "lips":
        points = [v.co[:] for v in everything.vertices if any(x.group == g.index and x.weight > 0.5 for x in v.groups)]
        if points:
            groups_at[g.name] = np.array(points)
lips = groups_at["lips"]
mouth = lips.mean(0)
eye_l, eye_r = groups_at["joint-l-eye"].mean(0), groups_at["joint-r-eye"].mean(0)
eyes_z = (eye_l[2] + eye_r[2]) / 2
in_face = (np.abs(skin.at[:, 0]) < 0.02) & (skin.at[:, 2] < eyes_z) & (skin.at[:, 2] > mouth[2])
nose = skin.at[in_face][np.argmin(skin.at[in_face][:, 1])]
chin_z = groups_at["joint-jaw"].mean(0)[2]
head_top = skin.at[:, 2].max()
face_high = eyes_z - mouth[2] if not IS_MONSTER else (eyes_z - nose[2]) * 1.75
print(f"{NAME}: boca {mouth.round(3)}, nariz {nose.round(3)}, olhos {eyes_z:.3f}, alto {head_top:.3f}")
_, normal_near = cKDTree(skin.at).query(mouth)

# --- A pele num quadro só: a cabeça quase inteira nele, as mãos ao lado
middle = skin.uv[skin.faces].mean(1)
is_head = (middle[:, 0] > 0.62) & (middle[:, 1] < 0.86)
is_hand = (middle[:, 0] > 0.33) & (middle[:, 0] < 0.80) & (middle[:, 1] > 0.80) & ~is_head


def moved(p, faces, corner, scale, to):
    q = p.keep(faces)
    q.uv = (q.uv - corner) * scale + to
    q.uv = np.clip(q.uv, 0.001, 0.999)
    return q


skins = [
    moved(skin, is_head, (0.62, 0.16), 1.40, (0.005, 0.005)),
    moved(skin, is_hand, (0.33, 0.80), 0.95, (0.545, 0.47)),
    moved(skin, ~is_head & ~is_hand, (0.0, 0.0), 0.45, (0.545, 0.005)),
]
original_uv = np.concatenate([skin.keep(f).uv for f in (is_head, is_hand, ~is_head & ~is_hand)])
marks = {k: np.concatenate([skin.keep(f).extra[k] for f in (is_head, is_hand, ~is_head & ~is_hand)]) for k in skin.extra}
skin = join(skins)
skin.extra = marks


def drips(p, start_z, seed, longest, fine=0.006):
    """Sangue que escorre: cada fio, pela largura do corpo, desce até onde quer."""
    q = np.column_stack([p[:, 0], p[:, 1] * 0.35, np.zeros(len(p))])
    long = np.clip(noise(q, fine, seed, 2) * 0.75 + noise(q, fine * 4, seed + 1) * 0.8, 0.0, 1.0) * longest
    below = start_z - p[:, 2]
    return smooth(0.0, 0.004, long - below) * smooth(-0.004, 0.004, below)


BLOOD, OLD_BLOOD = (0.235, 0.020, 0.014), (0.135, 0.032, 0.02)


def paint_skin(size=2048 // DRAFT):
    values = np.column_stack([skin.at, skin.normal, original_uv, skin.extra["lips"], skin.extra["scalp"], skin.extra["fingernails"]])
    image, mask = raster(skin.uv[skin.faces], values[skin.faces], size)
    p, n = image[mask][:, :3].astype(np.float64), norm(image[mask][:, 3:6])
    lip, scalp, nail = image[mask][:, 8], image[mask][:, 9], image[mask][:, 10]
    path = corpo.PEOPLE[NAME]["skin"]
    folder = os.path.join(corpo.DADOS, os.path.dirname(path))
    source = next(f for f in sorted(os.listdir(folder)) if f.endswith(".png"))
    old = np.asarray(Image.open(os.path.join(folder, source)).convert("RGB"), np.float32) / 255
    at = image[mask][:, 6:8] * old.shape[0] - 0.5
    color = np.stack([ndimage.map_coordinates(old[..., c], [at[:, 1], at[:, 0]], order=3, mode="nearest") for c in range(3)], 1)
    x, y, z = p.T
    u = face_high
    front = smooth(-0.1, 0.35, -n[:, 1])
    up = (z - eyes_z) / u
    is_face = z > chin_z - 0.05
    hands = z < chin_z - 0.25

    # Mais contraste do que a textura original, que foi feita para ser neutra.
    grey = color.mean(1, keepdims=True)
    color = grey + (color - grey) * 0.92
    soft = noise(p, 0.05, 1, 3)
    blotch = noise(p, 0.012, 2, 3)
    fine = noise(p, 0.0032, 3, 2)
    color *= (1.0 + 0.05 * soft + (0.02 * blotch))[:, None]
    if not IS_MONSTER:
        # A textura de origem tem grão fino: a pintura quer manchas largas.
        flat_skin = np.zeros((size, size, 3), np.float32)
        flat_skin[mask] = color
        color = ndimage.gaussian_filter(spread(flat_skin, mask), (size / 700, size / 700, 0))[mask]
    # Sangue perto da pele: nariz, bochechas, orelhas, queixo e juntas das mãos.
    cheek = sum(bump(np.hypot((x - s * 0.62 * u), (z - eyes_z + 0.62 * u) * 1.25), 0.40 * u) for s in (-1, 1)) * front
    tip = bump(np.linalg.norm(p - nose, axis=1), 0.27 * u)
    red = 0.55 * cheek + 0.75 * tip + 0.45 * skin_ear(p) + 0.25 * bump(z - chin_z, 0.02) * front
    if IS_VILAO:
        red = red * 1.35
    red = np.clip(red * (0.85 + 0.2 * blotch), 0, 1)
    color = screen(color, color * [1.02, 0.66, 0.60], red * 0.75)
    # Testa mais amarela, queixo e boca mais frios.
    color *= 1.0 + smooth(0.45, 1.0, up)[:, None] * np.array([0.02, 0.0, -0.05])

    height = 0.00022 * fine + 0.00030 * blotch
    # Sardas e manchas de sol.
    many = front * (0.25 + np.clip(cheek + 0.8 * tip, 0, 1)) * is_face * (lip < 0.3) + 0.12 * hands
    freckles = spots(p, 1500 if IS_VILAO else 1100, 0.0004, 0.0013, 5, many + 1e-6)
    color = screen(color, color * [0.66, 0.47, 0.36], freckles * (0.5 if IS_MONSTER else 0.0))
    if IS_VILAO:
        color = screen(color, color * [0.72, 0.56, 0.45], spots(p, 70, 0.0015, 0.0050, 6, many + 0.05 * is_face) * 0.65)
    moles = spots(p, 9, 0.0008, 0.0017, 8, front * is_face + 1e-6) * (1.0 if IS_VILAO else 0.0)
    color = screen(color, (0.22, 0.12, 0.09), moles * 0.85)
    height += moles * 0.0005
    # Poros: furos pequenos, maiores no nariz e nas bochechas.
    pores = spots(p, 26000, 0.00028, 0.00055, 7, front * is_face * (0.3 + tip + cheek) + 1e-7)
    color *= (1.0 - (0.20 if IS_MONSTER else 0.0) * pores)[:, None]
    height -= pores * 0.00016

    # --- Rugas: linhas na testa, entre os olhos, pés de galinha, bolsas e pescoço.
    def crease(distance, wide, deep, where):
        nonlocal height, color
        line = bump(distance, wide) * where
        height -= line * deep
        height += bump(np.abs(distance) - wide * 2.0, wide * 1.2) * where * deep * 0.45
        color = screen(color, color * [0.66, 0.50, 0.44], line * min(deep * 900, 0.8))

    age = 1.0 if IS_VILAO else 0.38
    if IS_MONSTER:
        age = 1.5
    for k, level in enumerate((0.62, 0.80, 0.98, 1.15)):
        wave = 0.045 * np.sin(x / u * 3.1 + k) + 0.05 * (x / u) ** 2 + 0.03 * noise(p, 0.02, 20 + k)
        broken = smooth(-0.25, 0.25, noise(p, 0.028, 30 + k) + 0.25)
        crease((up - level - wave) * u, 0.0010, 0.00075 * age, front * broken * smooth(0.95, 0.55, np.abs(x) / u))
    for s in (-1, 1):
        crease(x - s * 0.13 * u + s * 0.05 * (z - eyes_z), 0.0011, 0.0005 * age, front * bump(up - 0.24, 0.13))
        eye = eye_l if s > 0 else eye_r
        side = s * (x - eye[0]) / u
        for k in range(4):
            slope = (k - 1.4) * 0.42
            crease((up + 0.02 - slope * (side - 0.36)) * u, 0.0008, 0.0006 * age, smooth(0.38, 0.46, side) * smooth(0.80, 0.58, side))
        for k, low in enumerate((0.23, 0.33)):
            bag = up + low - 0.35 * side**2 + 0.05 * side
            crease(bag * u, 0.0010, (0.0007 - 0.0002 * k) * age, front * smooth(0.36, 0.22, np.abs(side)))
        # Do nariz ao canto da boca.
        t = np.clip((nose[2] + 0.10 * u - z) / (nose[2] - mouth[2] + 0.35 * u), 0, 1)
        fold = s * x - (0.24 + 0.27 * t**0.8) * u
        inside = smooth(0.0, 0.12, t) * smooth(1.0, 0.75, t) * front
        if not IS_MONSTER:
            crease(fold, 0.0014, 0.0010 * age, inside)
    if IS_VILAO:
        for k in range(3):
            line = z - (chin_z - 0.030 - 0.021 * k) + 0.10 * np.abs(x) + 0.002 * noise(p, 0.02, 60 + k)
            crease(line, 0.0011, 0.0007, smooth(0.02, -0.02, z - chin_z) * (1 - hands))

    # Olheiras.
    for eye in (eye_l, eye_r):
        ring = np.hypot((x - eye[0]) / 1.25, z - eye[2] + 0.15 * u)
        color = screen(color, color * [0.80, 0.62, 0.66], bump(ring, 0.34 * u) * front * (0.75 if IS_VILAO else 0.5))
        rim = bump(np.hypot((x - eye[0]) / 1.4, z - eye[2]) - 0.0085, 0.0028) * front
        color = screen(color, (0.50, 0.23, 0.20), rim * 0.45)
    # Lábios secos.
    color = screen(color, (0.50, 0.27, 0.25) if IS_VILAO else (0.60, 0.33, 0.30), lip * 0.55)
    height -= lip * 0.00030 * np.abs(noise(p * [1, 1, 0.12], 0.0016, 41))
    # Barba por fazer: pontos escuros sob um azulado.
    jaw = smooth(-0.62, -0.80, up + 0.50 * np.exp(-(((np.abs(x) - 1.02 * u) / (0.26 * u)) ** 2)))
    beard = (0 if IS_BRIAN or IS_VILAO else 1.5 if IS_JOGADOR or IS_GABRIEL or IS_BENHUR else 1.25 if IS_MICHEL else 1) * np.clip(jaw * smooth(chin_z - 0.045, chin_z - 0.015, z) * (1 - smooth(0.25, 0.6, lip)), 0, 1) * smooth(0.25, -0.1, n[:, 1])
    hair_seed = smooth(-0.3, 0.5, noise(p * [1, 1, 0.35], 0.0028, 50))
    if IS_BRIAN or IS_MICHEL:
        color = screen(color, (0.20, 0.12, 0.08), moustache(p, n) * (0.60 + 0.35 * hair_seed))
    if IS_VILAO:
        color = screen(color, color * [0.76, 0.78, 0.82], beard * 0.62)
        color = screen(color, (0.24, 0.22, 0.21), beard * hair_seed * 0.34)
    else:
        edge = np.clip(beard * (0.95 + 0.30 * noise(p, 0.006, 51, 2)), 0, 1)
        color = screen(color, color * [0.55, 0.46, 0.42], edge * 0.75)
        color = screen(color, (0.11, 0.065, 0.045), edge * hair_seed * 0.62)
    # A pele escura embaixo das sobrancelhas e do bigode, para os fios não ficarem soltos no ar.
    brow_at = evaluated(parts["sobrancelhas"])
    brow_at = np.array([v.co[:] for v in brow_at.vertices])
    gap = cKDTree(brow_at[:, [0, 2]]).query(p[:, [0, 2]])[0]
    color = screen(color, (0.17, 0.13, 0.11), smooth(0.0040, 0.0012, gap) * front * (y < eye_l[1]) * (0.62 if IS_VILAO else 0.38))
    if IS_VILAO:
        color = screen(color, (0.12, 0.075, 0.050), moustache(p, n) * 0.85)
    # A pintura: a luz vem de cima, e cada feição tem o seu traço.
    def paint(tone, where):
        nonlocal color
        color = screen(color, color * np.asarray(tone), np.clip(where, 0, 1))

    skin_face = is_face * (1 - hands)
    paint((0.62, 0.50, 0.47), smooth(0.05, -0.75, n[:, 2]) * skin_face * 0.85)
    for eye in (eye_l, eye_r):
        dx, dz = (x - eye[0]) / u, (z - eye[2]) / u
        # A órbita funda, a dobra da pálpebra, a linha dos cílios e a luz embaixo do olho.
        paint((0.66, 0.52, 0.48), bump(np.hypot(dx / 1.3, dz - 0.10), 0.22) * front * 0.75)
        paint((0.45, 0.30, 0.27), bump(dz - 0.115 + 0.55 * dx**2, 0.028) * smooth(0.34, 0.20, np.abs(dx)) * front * 0.85)
        paint((0.24, 0.17, 0.15), bump(dz - 0.055 + 0.80 * dx**2, 0.022) * smooth(0.30, 0.20, np.abs(dx)) * front)
        paint((0.62, 0.45, 0.42), bump(dz + 0.075 - 0.55 * dx**2, 0.020) * smooth(0.28, 0.18, np.abs(dx)) * front * 0.7)
        color = screen(color, color * 1.14, bump(np.hypot(dx / 1.5, dz + 0.30), 0.14) * front * 0.7)
    # Lados do nariz na sombra, dorso na luz, narinas e sombra embaixo.
    down_nose = smooth(nose[2] - 0.02 * u, nose[2] + 0.12 * u, z) * smooth(eyes_z + 0.05 * u, eyes_z - 0.20 * u, z) * front
    paint((0.70, 0.56, 0.52), bump(np.abs(x) - 0.20 * u, 0.07 * u) * down_nose * 0.8)
    color = screen(color, color * 1.16, bump(x, 0.07 * u) * down_nose * 0.75)
    paint((0.45, 0.30, 0.28), bump(np.hypot(x / 1.7, z - nose[2] + 0.11 * u), 0.085 * u) * front)
    paint((0.20, 0.13, 0.12), bump(np.hypot((np.abs(x) - 0.11 * u) / 1.4, z - nose[2] + 0.075 * u), 0.035 * u) * front)
    # A boca: a linha entre os lábios, o de cima mais escuro, a sombra embaixo do de baixo.
    paint((0.85, 0.70, 0.70), lip * (z > mouth[2]) * 0.8)
    paint((0.34, 0.20, 0.19), bump(z - mouth[2], 0.0017) * smooth(0.031, 0.022, np.abs(x)) * front)
    paint((0.66, 0.52, 0.48), bump(z - mouth[2] + 0.016, 0.0050) * smooth(0.028, 0.010, np.abs(x)) * front * 0.8)
    # Testa, maçãs e queixo na luz.
    light_on = bump(np.hypot(x / 2.0, z - eyes_z - 0.75 * u), 0.30 * u) + bump(np.hypot(x / 1.4, z - chin_z - 0.022), 0.012)
    light_on = light_on + sum(bump(np.hypot(x - s_ * 0.62 * u, z - eyes_z + 0.40 * u), 0.20 * u) for s_ in (-1, 1))
    color = screen(color, color * 1.10, light_on * front * 0.6)
    paint((0.80, 0.70, 0.66), smooth(0.75, 1.25, np.abs(x) / u) * skin_face * 0.6)

    # Couro cabeludo escuro embaixo do cabelo.
    crown = scalp * smooth(0.95, 1.35, up + 1.1 * smooth(-0.02, 0.05, y - eye_l[1] - 0.03))
    base = np.where((np.abs(n[:, 2]) < 0.72)[:, None] & IS_VILAO, [0.36, 0.34, 0.33], [0.13, 0.10, 0.085])
    color = screen(color, base, crown * 0.80)
    # Veias e nós dos dedos.
    vein = bump(noise(p + 0.004 * noise(p, 0.012, 70)[:, None], 0.024, 71), 0.045) * hands
    color = screen(color, color * [0.80, 0.90, 0.98], vein * 0.55)
    height += vein * 0.0005
    color = screen(color, (0.80, 0.60, 0.53), nail * 0.5)
    if IS_BRIAN:
        color = color * np.array([0.86, 0.76, 0.68])
    oil = 0.30 + 0.35 * tip + 0.25 * smooth(0.4, 0.9, up) * front + 0.10 * soft + 0.30 * lip + 0.35 * nail

    if IS_MONSTER:
        # A cor foi embora: cinza esverdeado, com veias e hematomas.
        grey = color @ np.array([0.3, 0.59, 0.11])
        color = grey[:, None] * [0.99, 0.965, 0.87] * 0.60 + color * 0.36
        mottle = noise(p, 0.022, 80, 4)
        color = screen(color, color * [0.70, 0.74, 0.72], smooth(0.0, 0.5, mottle) * 0.8)
        color = screen(color, color * [0.88, 0.58, 0.62], smooth(0.1, 0.55, -mottle) * 0.7)
        warped = p + 0.007 * np.stack([noise(p, 0.02, 81 + k) for k in range(3)], 1)
        for k, (scale, wide) in enumerate(((0.045, 0.030), (0.022, 0.035))):
            web = bump(noise(warped, scale, 84 + k), wide) * smooth(-0.35, 0.25, noise(p, 0.05, 87 + k))
            color = screen(color, (0.17, 0.13, 0.19), web * 0.55)
            height += web * 0.0006
        for eye in (eye_l, eye_r):
            ring = np.hypot((x - eye[0]) / 1.2, z - eye[2] + 0.05 * u)
            color = screen(color, (0.13, 0.055, 0.06), bump(ring, 0.42 * u) * front * 0.88)
        # Pele rachada nos cantos da boca.
        gap = np.linalg.norm(p - lips[:, :][cKDTree(lips).query(p)[1]], axis=1)
        raw = np.clip(smooth(0.020, 0.0, gap) + 0.5 * noise(p, 0.007, 90, 2) * smooth(0.035, 0.0, gap), 0, 1) * is_face
        color = screen(color, (0.27, 0.045, 0.035), raw * 0.85)
        cut = bump(noise(warped, 0.034, 91), 0.05) * smooth(0.25, 0.55, noise(p, 0.05, 92)) * is_face
        color = screen(color, (0.21, 0.02, 0.018), cut * 0.95)
        height -= cut * 0.0016 + raw * 0.0009 * np.abs(noise(p, 0.003, 93, 2))
        fresh = np.clip(drips(p, mouth[2] + 0.004, 95, 0.17) * smooth(0.052, 0.034, np.abs(x)) * (z < mouth[2] + 0.02), 0, 1)
        for eye, long in ((eye_l, 0.055), (eye_r, 0.085)):
            fresh = np.maximum(fresh, drips(p, eye[2] - 0.006, 97, long, 0.004) * smooth(0.017, 0.009, np.abs(x - eye[0])) * front)
        fresh = np.maximum(fresh, spots(p, 240, 0.0007, 0.0042, 98, front * is_face + 0.35 * hands + 1e-6))
        glove = hands * smooth(-0.15, 0.30, noise(p, 0.05, 99, 3) + 3.2 * (hand_low(p) - 0.42))
        fresh = np.maximum(fresh, glove * (0.80 + 0.18 * blotch))
        color = screen(color, np.where((noise(p, 0.02, 100) > 0)[:, None], BLOOD, OLD_BLOOD), fresh * 0.94)
        color = screen(color, (0.10, 0.075, 0.05), nail * 0.92)
        height += fresh * 0.0004
        oil = np.maximum(oil * 0.8, fresh * (0.62 + 0.25 * fine) + raw * 0.5)

    inner = np.linalg.norm(p - mouth, axis=1) < 0.05
    if IS_MONSTER:
        # Por dentro da boca, longe da pele de fora.
        deep = inner & (y > lips[:, 1].min() + 0.016) & (np.abs(x) < 0.034) & (n[:, 1] * 1.0 > -0.2)
        color = screen(color, (0.23, 0.035, 0.035), deep * 0.85)
        oil = np.where(deep, 0.9, oil)
    if FACE:
        corners = [lips[lips[:, 0].argmin()], lips[lips[:, 0].argmax()]]
        half = np.abs(skin.at[(np.abs(skin.at[:, 2] - eyes_z) < 0.01) & (skin.at[:, 1] < eye_l[1] + 0.04), 0]).max()
        points = [eye_r, eye_l, nose, mouth, *corners, [0, mouth[1], chin_z], [0, eye_l[1], eyes_z + 1.25 * u], [-half, eye_l[1], eyes_z], [half, eye_l[1], eyes_z]]
        color = FACE.project(color, p, n, points)
    flat = np.zeros((size, size), np.float32)
    flat[mask] = height
    relief = height_normals(ndimage.gaussian_filter(flat, 0.6), image[..., :3].astype(np.float64), mask)
    out = np.zeros((size, size, 3), np.float32)
    out[mask] = color
    shine = np.zeros((size, size, 1), np.float32)
    shine[mask, 0] = np.clip(oil, 0, 1)
    save("pele", spread(np.clip(out, 0, 1), mask))
    save_relief("pele", spread(np.concatenate([relief * 0.5 + 0.5, shine], -1), mask))


def moustache(p, n):
    """De 0 a 1, onde nasce o bigode: do nariz ao lábio, mais baixo nos cantos."""
    line = 0.70 * face_high
    side = np.clip(np.abs(p[:, 0]) / line, 0, 1.2)
    top_lip = lips[np.abs(lips[:, 0]) < 0.01][:, 2].max() if IS_MONSTER else lips[:, 2].max()
    low = top_lip + 0.0015 - 0.013 * side**2
    high = nose[2] - 0.15 * face_high - 0.008 * side**2
    inside = smooth(low - 0.001, low + 0.001, p[:, 2]) * smooth(high + 0.001, high - 0.002, p[:, 2])
    return inside * smooth(1.0, 0.88, side) * (n[:, 1] < -0.1) * (p[:, 1] < lips[:, 1].min() + 0.026)


def skin_ear(p):
    out = np.abs(p[:, 0]) > np.abs(skin.at[skin.at[:, 2] > chin_z + 0.02][:, 0]).max() - 0.022
    return out * (p[:, 2] > chin_z)


def hand_low(p):
    """De 0 no punho a 1 na ponta dos dedos."""
    wrist = np.linalg.norm(p - np.where((p[:, 0] > 0)[:, None], bone_at("hand_l"), bone_at("hand_r")), axis=1)
    return np.clip(wrist / 0.19, 0, 1)


def bone_at(name):
    return bones[names.index(name)][2]


def bone_end(name):
    return bones[names.index(name)][3]


file = glb.File()
pictures = {}


def half(image):
    """Metade do tamanho, pela média."""
    side = image.shape[0] // 2
    return image.reshape(side, 2, side, 2, -1).mean((1, 3))


def save(key, image):
    pictures[key] = file.picture(key, image)


def save_relief(key, image):
    """Os três primeiros canais são o relevo, com o Y para baixo como na figura; o quarto, o brilho."""
    image = half(np.asarray(image, np.float32))
    # No glTF o verde aponta para cima, e a aspereza fica no verde de outra figura.
    pictures[f"{key}_relevo"] = file.picture(f"{key}_relevo", image[..., :3] * [1, -1, 1] + [0, 1, 0], 94)
    rough = 0.92 - 0.62 * image[..., 3]
    zero = np.zeros_like(rough)
    pictures[f"{key}_brilho"] = file.picture(f"{key}_brilho", np.stack([zero + 1, rough, zero], -1), 85)


paint_skin()

# --- Roupa
suit = parts["terno" if IS_VILAO else "roupa"]
low_mesh = evaluated(suit)
label = components(low_mesh)
low_at = np.array([v.co[:] for v in low_mesh.vertices])
loop_uv = np.array([d.uv[:] for d in low_mesh.uv_layers.active.data])
loop_vertex = np.array([l.vertex_index for l in low_mesh.loops])
vertex_uv = np.zeros((len(low_at), 2))
vertex_uv[loop_vertex] = loop_uv
SHIRT, JACKET, PANTS, BUTTON, TIE = range(5)
kind_of = {}
for c in np.unique(label):
    of = label == c
    lo, hi, (u0, v0) = low_at[of].min(0), low_at[of].max(0), vertex_uv[of].min(0)
    if hi[2] < bone_at("spine_01")[2] + 0.15 and lo[2] < 0.4:
        kind_of[c] = PANTS
    elif of.sum() > 1000:
        kind_of[c] = JACKET
    elif u0 > 0.84 and v0 > 0.5 and v0 < 0.8:
        kind_of[c] = TIE
    elif u0 > 0.75 and v0 > 0.8:
        kind_of[c] = SHIRT
    else:
        kind_of[c] = BUTTON
kinds = np.array([kind_of[c] for c in label])
print("  peças da roupa:", {k: int((kinds == k).sum()) for k in range(5)})


def submesh(mesh, keep):
    """Só as faces cujos vértices ficam, com textura e pesos."""
    import bmesh

    copy = mesh.copy()
    b = bmesh.new()
    b.from_mesh(copy)
    b.verts.ensure_lookup_table()
    bmesh.ops.delete(b, geom=[b.verts[i] for i in np.nonzero(~keep)[0]], context="VERTS")
    b.to_mesh(copy)
    b.free()
    return copy


chosen = np.isin(kinds, (JACKET, PANTS))
moving = submesh(low_mesh, chosen)
own_kind = kinds[chosen]
at = low_at[chosen]
shoulder_z = bone_at("upperarm_l")[2]
neck = bone_at("neck_01")
waist = bone_at("spine_01")[2]
near_neck = smooth(0.16, 0.10, np.linalg.norm((at - neck) * [1, 1, 0.7], axis=1))
cuffs = np.maximum(
    smooth(0.10, 0.03, np.linalg.norm(at - bone_at("hand_l"), axis=1)), smooth(0.10, 0.03, np.linalg.norm(at - bone_at("hand_r"), axis=1))
)
belt = (own_kind == PANTS) * smooth(waist - 0.10, waist - 0.02, at[:, 2])
hem = (own_kind == PANTS) * smooth(0.12, 0.05, at[:, 2])
held = np.maximum.reduce([near_neck, cuffs * 0.6, belt, hem * 0.85])
if IS_VILAO:
    # A frente do paletó fica presa no botão e nas lapelas.
    front = (own_kind == JACKET) * (np.abs(at[:, 0]) < 0.075) * (at[:, 1] < 0)
    held = np.maximum(held, front * 0.9)
fine_mesh, fine_before = draped(moving, 0.25 if IS_VILAO else 0.06, held, 1 if IS_VILAO else 2, 0.045 if IS_VILAO else 0.05, 26)
fine_after = np.array([v.co[:] for v in fine_mesh.vertices])


def follow(points, how=1):
    """O que estava preso ao pano vai com ele."""
    gap, near = cKDTree(fine_before).query(points, k=how)
    if how == 1:
        return points + (fine_after - fine_before)[near]
    part = 1.0 / np.maximum(gap, 1e-5)
    return points + ((fine_after - fine_before)[near] * (part / part.sum(1, keepdims=True))[..., None]).sum(1)


fine_label = components(fine_mesh)
nearest_kind = own_kind[cKDTree(at).query(fine_before)[1]]
# Cada peça solta é de um tipo só: o que a maioria dos vértices dela diz.
vote = lambda labels, found: np.array([np.bincount(found[labels == k]).argmax() for k in range(labels.max() + 1)])[labels]
fine_own = vote(fine_label, nearest_kind)
fine_mesh.calc_loop_triangles()
fine_faces = np.array([t.vertices[:] for t in fine_mesh.loop_triangles])
under = BVHTree.FromPolygons(fine_after.tolist(), fine_faces[(fine_own[fine_faces] == PANTS).all(1)].tolist())


def over_pants(points, kind, gap=0.008):
    """O que veste por cima fica por cima: o paletó e a camiseta não deixam a calça atravessar."""
    out = points.copy()
    for i in np.nonzero(kind == JACKET)[0]:
        place, normal, _, far = under.find_nearest(Vector(points[i]), 0.07)
        if place is not None and (Vector(points[i]) - place).dot(normal) < gap:
            out[i] = np.array(place + normal * gap)
    return out


fine_after = over_pants(fine_after, fine_own)
for v, p in zip(fine_mesh.vertices, fine_after):
    v.co = p
fine_mesh.update()
gap, back = cKDTree(fine_before).query(at)
print(f"  pano fino e grosso batem a {gap.max() * 1000:.1f} mm")
if IS_VILAO:
    base_mesh = moving
    for v, p in zip(base_mesh.vertices, over_pants(follow(at), own_kind)):
        v.co = p
    base_mesh.update()
else:
    # A malha do MakeHuman é grossa: o jogo leva uma subdivisão dela.
    o = bpy.data.objects.new("meia", moving)
    for g in suit.vertex_groups:
        o.vertex_groups.new(name=g.name)
    bpy.context.scene.collection.objects.link(o)
    m = o.modifiers.new("fina", "SUBSURF")
    m.levels, m.boundary_smooth = 1, "PRESERVE_CORNERS"
    dg = bpy.context.evaluated_depsgraph_get()
    base_mesh = bpy.data.meshes.new_from_object(o.evaluated_get(dg), preserve_all_data_layers=True, depsgraph=dg)
    middle_at = np.array([v.co[:] for v in base_mesh.vertices])
    middle_kind = vote(components(base_mesh), own_kind[cKDTree(at).query(middle_at)[1]])
    for v, p in zip(base_mesh.vertices, over_pants(follow(middle_at, 3), middle_kind)):
        v.co = p
    base_mesh.update()
cloth = piece_of(base_mesh, suit.vertex_groups)
fine = piece_of(fine_mesh, suit.vertex_groups)
cloth_kind = (own_kind if IS_VILAO else middle_kind)[cloth.extra["vertex"]]
fine_kind = fine_own[fine.extra["vertex"]]
if IS_VILAO:
    rest_mesh = submesh(low_mesh, np.isin(kinds, (SHIRT, BUTTON)))
    rest_kind = kinds[np.isin(kinds, (SHIRT, BUTTON))]
    still = piece_of(rest_mesh, suit.vertex_groups)
    is_button = rest_kind[still.extra["vertex"]] == BUTTON
    still.at[is_button] = follow(still.at[is_button])
    still_kind = np.where(is_button, BUTTON, SHIRT)
    cloth = join([cloth, still])
    cloth_kind = np.concatenate([cloth_kind, still_kind])
    fine = join([fine, still])
    fine_kind = np.concatenate([fine_kind, still_kind])


def tangents(p):
    """Para onde cresce o U da textura em cada canto."""
    a, b, c = (p.at[p.faces[:, k]] for k in range(3))
    ua, ub, uc = (p.uv[p.faces[:, k]] for k in range(3))
    e1, e2, d1, d2 = b - a, c - a, ub - ua, uc - ua
    det = d1[:, 0] * d2[:, 1] - d2[:, 0] * d1[:, 1]
    det = np.where(np.abs(det) < 1e-12, 1e-12, det)[:, None]
    tangent = (e1 * d2[:, 1:] - e2 * d1[:, 1:]) / det
    down = (e2 * d1[:, :1] - e1 * d2[:, :1]) / det
    t, d = np.zeros_like(p.at), np.zeros_like(p.at)
    for k in range(3):
        np.add.at(t, p.faces[:, k], norm(tangent))
        np.add.at(d, p.faces[:, k], norm(down))
    n = p.normal
    t = norm(t - n * (t * n).sum(1, keepdims=True))
    sign = np.where((np.cross(n, t) * d).sum(1) < 0, -1.0, 1.0)
    return t, sign


def vertex_shade(p, tree, rays=40, far=0.35):
    """Quanto céu cada canto vê, com o corpo todo na frente."""
    way = norm(np.random.default_rng(2).normal(size=(rays, 3)))
    where = np.unique(np.round(p.at, 5), axis=0, return_inverse=True)
    points, back = where
    normal = np.zeros_like(points)
    np.add.at(normal, back.reshape(-1), p.normal)
    normal = norm(normal)
    out = np.zeros(len(points))
    for i, (at_, n) in enumerate(zip(points, normal)):
        start = Vector(at_ + n * 0.003)
        total = seen = 0.0
        for d in way:
            c = float(d @ n)
            if c < 0:
                d, c = -d, -c
            hit = tree.ray_cast(start, Vector(d), far)[3]
            total += c
            seen += c if hit is None else c * (hit / far) ** 0.7
        out[i] = seen / total
    return out[back.reshape(-1)]


def seams(mask, scale):
    """A distância de cada ponto à borda da peça de pano, em pixels."""
    return ndimage.distance_transform_edt(ndimage.binary_erosion(mask, iterations=1)) / scale


def paint_cloth(size=2048 // DRAFT):
    t, sign = tangents(cloth)
    low, mask = raster(cloth.uv[cloth.faces], np.column_stack([cloth.at, cloth.normal, t, sign])[cloth.faces], size)
    # Cada peça com a sua cor: o tipo não se mistura entre triângulos.
    of_face = cloth_kind[cloth.faces][:, :1, None].repeat(3, 1).astype(float)
    which, _ = raster(cloth.uv[cloth.faces], of_face, size)
    smooth_fine = fine.normal
    high, high_mask = raster(fine.uv[fine.faces], np.column_stack([fine.at, smooth_fine])[fine.faces], size)
    high = spread(high, high_mask)
    p, n = low[mask][:, :3].astype(np.float64), norm(low[mask][:, 3:6])
    tx = norm(low[mask][:, 6:9])
    ty = np.cross(n, tx) * np.sign(low[mask][:, 9:10])
    nh = norm(high[mask][:, 3:6])
    bent = np.stack([(tx * nh).sum(1), (ty * nh).sum(1), np.maximum((n * nh).sum(1), 0.15)], 1)
    kind = np.round(which[mask][:, 0]).astype(int)
    x, y, z = p.T
    # Vincos: onde o pano fino afunda em relação à média em volta.
    blurred = np.stack([ndimage.gaussian_filter(np.where(high_mask, high[..., k], 0), 14) for k in range(3)], -1)
    weight = ndimage.gaussian_filter(high_mask.astype(np.float32), 14)
    hollow = ((blurred[mask] / np.maximum(weight[mask], 0.01)[:, None] - high[mask][:, :3]) * nh).sum(1)
    hollow *= smooth(0.55, 0.9, weight[mask])
    folds = np.clip(hollow / 0.0035, -1, 1)
    edge = np.full((size, size), 0.0, np.float32)
    for k in np.unique(kind):
        of = np.zeros_like(mask)
        of[mask] = kind == k
        edge = np.where(of, seams(of, size / 2048), edge)
    edge = edge[mask]
    row, column = np.nonzero(mask)
    grain = np.random.default_rng(4).normal(size=len(p)).astype(np.float32)
    thread = noise(np.column_stack([column, row * 0.08, row * 0]) * 1.0, 1.6, 5) + noise(np.column_stack([column * 0.08, row, row * 0]) * 1.0, 1.6, 6)
    worn = noise(p, 0.06, 7, 4)
    color = np.zeros((len(p), 3), np.float32)
    height = 0.00004 * thread
    gloss = np.full(len(p), 0.10, np.float32)
    stitch = ((row + column) % 11 < 7) * 1.0
    sewn = bump(edge - 9.0, 1.3)
    if IS_VILAO:
        coat, legs_, shirt, button = (kind == k for k in (JACKET, PANTS, SHIRT, BUTTON))
        color[coat] = [0.585, 0.585, 0.580]
        color[legs_] = [0.215, 0.215, 0.235]
        color[shirt] = [0.83, 0.83, 0.815]
        color[button] = [0.12, 0.11, 0.105]
        # Lã de dois tons.
        fleck = np.clip(noise(np.column_stack([column, row, row * 0.0]) * 1.0, 2.2, 8) * 1.4, -1, 1)
        color *= (1.0 + (coat * 0.07 + legs_ * 0.08) * fleck + 0.05 * thread + 0.02 * grain)[:, None]
        # A carcela e os botões da camisa.
        placket = shirt * (np.abs(np.abs(x) - 0.0155) < 0.0011)
        color[placket] *= 0.55
        for k in range(5):
            spot = shirt * bump(np.hypot(x, z - (neck[2] - 0.050 - 0.062 * k)), 0.0052)
            color = screen(color, (0.55, 0.55, 0.54), spot * 0.95)
            height += spot * 0.0008
        gloss[button] = 0.5
        # O colarinho aberto: um V de pele, com a borda das duas golas.
        open_ = np.clip(0.50 * (z - (neck[2] - 0.120)), 0, 0.050)
        front_shirt = shirt & (y < neck[1]) & (z > neck[2] - 0.120)
        color[front_shirt & (np.abs(x) < open_)] = [0.42, 0.40, 0.33] if IS_MONSTER else [0.64, 0.43, 0.33]
        color[front_shirt] *= (1.0 - 0.40 * bump(np.abs(x[front_shirt]) - open_[front_shirt] - 0.002, 0.0028))[:, None]
        # Os bolsos do paletó, com a aba.
        for s in (-1, 1):
            across, down = s * x - 0.145, z - (waist - 0.045)
            inside = coat * (y < neck[1]) * (np.abs(across) < 0.062)
            border = np.minimum(np.abs(np.abs(across) - 0.060), np.minimum(np.abs(down), np.abs(down + 0.052)))
            line = inside * (down < 0.002) * (down > -0.054) * bump(border, 0.0013)
            color *= (1.0 - 0.55 * line)[:, None]
            height -= line * 0.0012
            height += inside * smooth(0.0, -0.004, down) * smooth(-0.054, -0.050, down) * 0.0012
    else:
        shirt, legs_ = kind == JACKET, kind == PANTS
        # O raglã: a cor da manga sobe na diagonal até a gola.
        arm = np.abs(x) - (0.085 + 0.42 * np.clip(shoulder_z + 0.045 - z, 0, 0.35))
        sleeve = shirt * smooth(-0.0012, 0.0012, arm)
        collar = shirt * smooth(0.082, 0.078, np.linalg.norm((p - neck - [0, -0.018, 0.0]) * [1, 1, 1.0], axis=1))
        color[shirt] = [0.735, 0.690, 0.610]
        color = np.where((shirt * np.maximum(sleeve, collar) > 0.5)[:, None], [0.115, 0.145, 0.265], color)
        if IS_BRIAN:
            color[shirt] = [0.065, 0.11, 0.40]
            # Manga curta: do meio do braço para baixo, a própria peça vira pele.
            bare = shirt & (np.abs(x) > 0.085 + 0.42 * np.clip(shoulder_z + 0.045 - z, 0, 0.35) + 0.06) & (z < shoulder_z - 0.17)
            color[bare] = [0.55, 0.36, 0.26]
            arm = np.ones_like(arm)
        if IS_JOGADOR:
            color[shirt] = [0.045, 0.060, 0.135]
            arm = np.ones_like(arm)
        if IS_GABRIEL:
            # Xadrez: listras cruzadas, mais escuras onde se encontram.
            a_ = (np.sin(x * 2 * np.pi / 0.07) > 0.25) * 1.0 + (np.sin(z * 2 * np.pi / 0.07) > 0.25)
            color[shirt] = (np.array([0.27, 0.07, 0.06]) * (1.0 - 0.34 * a_)[:, None])[shirt]
            arm = np.ones_like(arm)
        if IS_BENHUR:
            reach = np.abs(x) - (0.085 + 0.42 * np.clip(shoulder_z + 0.045 - z, 0, 0.35))
            color[shirt] = [0.040, 0.040, 0.045]
            color[shirt & (reach > 0.07) & (z < shoulder_z - 0.15)] = [0.55, 0.37, 0.27]
            front = y < neck[1]
            vest = shirt & (reach < 0.022) & (z < shoulder_z + 0.05) & ~(front & (np.abs(x) < 0.018 + 0.22 * np.clip(z - shoulder_z + 0.14, 0, 1)))
            color[vest] = [0.105, 0.085, 0.070]
            down = shoulder_z - z
            for at_z, wide_, tall, side in ((0.07, 0.13, 0.022, 0), (0.17, 0.075, 0.055, 0), (0.29, 0.12, 0.020, 0),
                                            (0.11, 0.028, 0.022, 1), (0.22, 0.035, 0.016, 1)):
                across = np.abs(np.abs(x) - 0.095) if side else np.abs(x)
                patch = vest & (front if side else ~front) & (across < wide_) & (np.abs(down - at_z) < tall)
                color[patch] = [0.66, 0.63, 0.55]
            arm = np.ones_like(arm)
        seam = shirt * bump(arm, 0.0016)
        color *= (1.0 - 0.40 * seam)[:, None]
        height -= seam * 0.0008
        rib = shirt * collar * np.sin(np.arctan2(x, -(y - neck[1])) * 160)
        height += rib * 0.00025
        path = os.path.join(corpo.SISTEMA, "clothes/male_casualsuit02/male_casualsuit02_diffuse.png")
        old = np.asarray(Image.open(path).convert("RGB").resize((size, size), Image.LANCZOS), np.float32)[mask] / 255
        denim = old @ np.array([0.3, 0.59, 0.11])
        color[legs_] = (old * [0.80, 0.80, 0.86] * 0.86)[legs_]
        height += legs_ * (denim - 0.4) * 0.0006
        color *= (1.0 + shirt * (0.05 * thread + 0.02 * grain))[:, None]
        color = screen(color, color * [0.90, 0.84, 0.72], shirt * smooth(0.0, 0.7, worn) * 0.5)
    # Costuras: a borda de cada peça escura, e o pesponto ao lado.
    if IS_VILAO:
        color *= (1.0 - 0.45 * bump(edge, 2.6) * (kind != BUTTON))[:, None]
        color = screen(color, color * 1.5, sewn * stitch * (kind == JACKET) * 0.55)
        height -= (bump(edge, 3.0) * 0.0007 + sewn * 0.0003) * (kind != BUTTON)
    folds = folds * (1.0 - smooth(0.075, 0.025, np.abs(x)) * (y > neck[1]) * (kind == JACKET))
    color *= (1.0 - 0.48 * np.clip(folds, 0, 1) + 0.24 * np.clip(-folds, 0, 1))[:, None]
    color *= (0.90 + 0.22 * np.clip(nh[:, 2], -0.6, 0.8))[:, None]
    legs_of = kind == PANTS
    stroke, shine_ = np.zeros(len(p)), np.zeros(len(p))
    for s in (-1, 1):
        # Bolsos de trás, com a ponta embaixo, e os da frente em curva.
        across, down = s * x - 0.085, waist - 0.085 - z
        back_ = legs_of & (y > neck[1] + 0.01)
        floor_ = 0.105 - 0.5 * np.abs(across)
        border = np.minimum(np.abs(np.abs(across) - 0.052) + (down < 0) + (down > floor_), np.abs(down - floor_) + (np.abs(across) > 0.052))
        border = np.minimum(border, np.abs(down) + (np.abs(across) > 0.052))
        stroke += back_ * bump(border, 0.0022)
        shine_ += back_ * bump(border - 0.006, 0.0022)
        sweep = waist - 0.03 - z - 0.085 * np.clip((s * x - 0.065) / 0.085, 0, 1) ** 2
        pocket = legs_of & (y < neck[1]) & (s * x > 0.065) & (s * x < 0.17)
        stroke += pocket * bump(sweep, 0.0025)
        shine_ += pocket * bump(sweep - 0.007, 0.0025)
    fly = legs_of & (y < neck[1]) & (z < waist - 0.02) & (z > waist - 0.19)
    stroke += fly * bump(x - 0.016, 0.0022) + legs_of * bump(z - waist + 0.045, 0.0028)
    color *= (1.0 - 0.55 * np.clip(stroke, 0, 1))[:, None]
    color *= (1.0 + 0.30 * np.clip(shine_, 0, 1))[:, None]
    color *= (1.0 + 0.07 * worn)[:, None]
    # O uso: joelhos, cotovelos e bainhas.
    dust = smooth(0.25, 0.0, z) * 0.35 + 0.25 * smooth(0.2, 0.8, noise(p, 0.03, 9, 3))
    color = screen(color, color * [0.86, 0.80, 0.72], dust)
    alpha = np.ones(len(p), np.float32)
    if IS_MONSTER:
        dirt = smooth(-0.05, 0.6, noise(p, 0.09, 10, 4)) * 0.75
        color = screen(color, color * [0.52, 0.46, 0.36], dirt)
        color = screen(color, color * [0.45, 0.40, 0.34], smooth(0.75, 0.25, z) * 0.5)
        chest = drips(p, mouth[2] - 0.02, 95, 0.46, 0.010) * smooth(0.11, 0.05, np.abs(x) + 0.02 * worn) * (y < neck[1])
        soaked = smooth(-0.10, 0.25, noise(p, 0.035, 11, 3) + 1.6 * bump(np.hypot(x * 1.15, (z - mouth[2] + 0.20) * 0.62), 0.12) - 0.55) * (y < neck[1] + 0.02)
        hands_ = [np.linalg.norm(p - bone_at(f"hand_{s}"), axis=1) for s in "lr"]
        sleeves = smooth(0.20, 0.02, np.minimum(*hands_) + 0.05 * noise(p, 0.02, 12, 2))
        wet = np.maximum.reduce([chest, soaked, sleeves * 0.95, spots(p, 420, 0.0012, 0.010, 13, (y < neck[1]) * smooth(0.35, 1.2, z) + 1e-6)])
        tone = np.where((noise(p, 0.03, 14, 2) > 0.05)[:, None], [0.215, 0.018, 0.014], [0.125, 0.026, 0.018])
        color = screen(color, tone, wet * np.where(kind == SHIRT, 0.45, 0.93))
        gloss = np.maximum(gloss, wet * 0.75)
        # Barra e punhos rasgados.
        coat = kind == JACKET
        low_z = z[coat].min()
        ragged = noise(p * [1, 1, 0.3], 0.018, 15, 3) * 0.055 + noise(p, 0.006, 16) * 0.012
        torn = coat * (z - low_z < 0.035 + ragged)
        torn = torn | (coat & (np.minimum(*hands_) < 0.045 + ragged * 0.6))
        alpha = np.where(torn, 0.0, 1.0)
        near = np.zeros((size, size), np.float32)
        near[mask] = alpha
        frayed = ndimage.gaussian_filter(near, 5)[mask]
        color = screen(color, [0.60, 0.57, 0.52], (alpha > 0) * smooth(0.95, 0.6, frayed) * 0.35)
    flat = np.zeros((size, size), np.float32)
    flat[mask] = height
    relief = height_normals(flat, low[..., :3].astype(np.float64), mask)[mask]
    bent = norm(bent * [1.25, 1.25, 1] + relief * [1, 1, 0])
    out = np.zeros((size, size, 4), np.float32)
    out[mask] = np.column_stack([np.clip(color, 0, 1), alpha])
    turned = np.zeros((size, size, 4), np.float32)
    turned[mask] = np.column_stack([bent * 0.5 + 0.5, gloss])
    out = spread(out, mask)
    save("roupa", out if IS_MONSTER else out[..., :3])
    save_relief("roupa", spread(turned, mask))


paint_cloth()

# --- Olhos, sapatos e, no monstro, a boca
eyes = piece_of(evaluated(parts["olhos"]), parts["olhos"].vertex_groups)
eyes = eyes.keep((eyes.uv[eyes.faces][..., 0] < 0.87).all(1) | (eyes.uv[eyes.faces][..., 1] < 0.85).all(1))
for center in (eye_l, eye_r):
    side = np.sign(eyes.at[:, 0]) == np.sign(center[0])
    eyes.normal[side] = norm(eyes.at[side] - eyes.at[side].mean(0))
shoes = piece_of(evaluated(parts["sapato"]), parts["sapato"].vertex_groups)


def file_picture(path, size):
    return np.asarray(Image.open(os.path.join(corpo.SISTEMA, path)).convert("RGB").resize((size, size), Image.LANCZOS), np.float32) / 255


def paint_eyes(size=512):
    color = file_picture("eyes/materials/brown_eye.png", size)
    grey = color @ np.array([0.3, 0.59, 0.11], np.float32)
    white = smooth(0.42, 0.62, grey)
    yy, xx = np.mgrid[0:size, 0:size]
    q = np.stack([xx.ravel(), yy.ravel(), xx.ravel() * 0], 1).astype(float)
    veins = bump(noise(q + 9 * noise(q, 40, 3)[:, None], 34, 4, 2), 0.05).reshape(size, size)
    if IS_MONSTER:
        color = screen(color, np.array([0.62, 0.58, 0.44]), white * 0.9)
        color = screen(color, (0.50, 0.03, 0.02), veins * white)
        # A íris leitosa, com a pupila pequena.
        color = screen(color, (0.60, 0.62, 0.58), (1 - white) * smooth(0.03, 0.14, grey) * 0.75)
    else:
        color = color * (1 - white[..., None] * [0.06, 0.09, 0.13])
        color = screen(color, (0.62, 0.22, 0.17), veins * white * 0.18)
    save("olhos", color)


def paint_shoes(size=512):
    path = corpo.PEOPLE[NAME]["clothes"]["sapato"]
    folder = os.path.join(corpo.DADOS, os.path.dirname(path))
    source = next(f for f in sorted(os.listdir(folder)) if "diffuse" in f and f.endswith(".png"))
    color = file_picture(os.path.join(folder, source), size)
    save("sapato", color * (0.55 if IS_MONSTER else 0.9))


paint_eyes()
paint_shoes()
teeth = None
if IS_BRIAN:
    # Dentes brancos para o sorriso.
    teeth = piece_of(evaluated(parts["dentes"]), parts["dentes"].vertex_groups)
    size = 512
    color = file_picture("teeth/teeth_base/teeth.png", size)
    save("boca", np.concatenate([np.concatenate([color, color * 0], 1), np.zeros((size, size * 2, 3))], 0).astype(np.float32))
    teeth.uv = np.clip(teeth.uv % 1.0, 0.003, 0.997) * 0.5
if IS_MONSTER:
    teeth = piece_of(evaluated(parts["dentes"]), parts["dentes"].vertex_groups)
    tongue = piece_of(evaluated(parts["lingua"]), parts["lingua"].vertex_groups)
    # Dentes de tamanhos errados.
    tooth = np.floor((teeth.at[:, 0] - teeth.at[:, 0].min()) / 0.0072).astype(int)
    is_upper = teeth.at[:, 2] > np.median(teeth.at[:, 2])
    ends = teeth.at[:, 2]
    middle_z = (ends[is_upper].min() + ends[~is_upper].max()) / 2
    for up_, sign in ((is_upper, -1.0), (~is_upper, 1.0)):
        root = ends[up_].max() if sign < 0 else ends[up_].min()
        far_ = np.abs(ends[up_] - root)
        part = smooth(0.35, 1.0, far_ / far_.max())
        longer = np.random.default_rng(int(5 + sign)).uniform(0.0, 0.0085, 40)[tooth[up_]]
        teeth.at[up_, 2] += sign * part * longer
    size = 512
    color = file_picture("teeth/teeth_base/teeth.png", size)
    yy, xx = np.mgrid[0:size, 0:size]
    q = np.stack([xx.ravel(), yy.ravel(), xx.ravel() * 0], 1).astype(float)
    rot = smooth(-0.2, 0.5, noise(q, 40, 3, 4)).reshape(size, size)
    grey = color @ np.array([0.3, 0.59, 0.11], np.float32)
    is_tooth = smooth(0.12, 0.05, color[..., 0] - color[..., 2]) * (grey > 0.4)
    color = np.where(is_tooth[..., None] > 0.5, screen(color * [0.70, 0.58, 0.36], (0.20, 0.10, 0.05), rot * 0.85), color * [0.42, 0.22, 0.22])
    wide = np.concatenate([color, np.clip(file_picture("tongue/tongue01/tongue01_diffuse.png", size) * [0.42, 0.24, 0.26], 0, 1)], 1)
    save("boca", np.concatenate([wide, wide * 0], 0)[: size * 2, : size * 2])
    teeth.uv = np.clip(teeth.uv % 1.0, 0.003, 0.997) * 0.5
    tongue.uv = np.clip(tongue.uv % 1.0, 0.003, 0.997) * 0.5 + [0.5, 0]
    teeth = join([teeth, tongue])

# --- Pelos: o volume do MakeHuman por baixo e mechas de fios por cima


def scattered(count, wanted, seed, base=skin):
    """Raízes sobre a pele, ou sobre outra malha, onde `wanted(posição, normal)` deixar."""
    r = np.random.default_rng(seed)
    triangles = base.at[base.faces]
    face_area = np.linalg.norm(np.cross(triangles[:, 1] - triangles[:, 0], triangles[:, 2] - triangles[:, 0]), axis=1)
    center, normal = triangles.mean(1), norm(base.normal[base.faces].mean(1))
    chance = face_area * np.clip(wanted(center, normal), 0, None)
    if chance.sum() <= 0:
        raise SystemExit("sem lugar para os pelos")
    pick = r.choice(len(chance), count, p=chance / chance.sum())
    a, b = r.random(count), r.random(count)
    flip = a + b > 1
    a, b = np.where(flip, 1 - a, a), np.where(flip, 1 - b, b)
    corner = triangles[pick]
    at_ = corner[:, 0] + (corner[:, 1] - corner[:, 0]) * a[:, None] + (corner[:, 2] - corner[:, 0]) * b[:, None]
    n = base.normal[base.faces[pick]]
    return at_, norm(n[:, 0] * (1 - a - b)[:, None] + n[:, 1] * a[:, None] + n[:, 2] * b[:, None])


def cards(at_, normal, way, long, wide, column, droop, seed, steps=4, sink=0.004):
    """Uma tira por mecha, da raiz à ponta, que cai com o peso; a luz a trata como parte da cabeça."""
    r = np.random.default_rng(seed)
    count = len(at_)
    way = norm(way)
    across = norm(np.cross(way, normal) + r.normal(0, 0.25, (count, 3)))
    points, normals, uvs, faces = [], [], [], []
    here = at_ - normal * sink
    for k in range(steps + 1):
        t = k / steps
        half = wide * (1.0 - 0.45 * t)
        for s in (-1, 1):
            points.append(here + across * (half * s)[:, None] * 0.5)
            normals.append(norm(normal * 0.9 + way * 0.25 + across * s * 0.45))
            uvs.append(np.stack([(column + 0.5 + s * 0.47) / 8, np.full(count, 0.005 + 0.985 * t)], 1))
        here = here + way * (long / steps)[:, None]
        way = norm(way + np.array([0, 0, -1.0]) * (droop / steps)[:, None])
    n = count
    for k in range(steps):
        a, b, c, d = (np.arange(n) + n * (2 * k + j) for j in range(4))
        faces += [np.stack([a, b, d], 1), np.stack([a, d, c], 1)]
    at_all = np.concatenate(points)
    return Piece(at_all, np.concatenate(normals), np.concatenate(uvs), *held_by("head", len(at_all)), np.concatenate(faces))


u = face_high
ear_y = np.median(skin.at[skin.extra["ears"] > 0.5][:, 1])
cap = piece_of(evaluated(parts["cabelo"]), parts["cabelo"].vertex_groups)
tufts = []
if IS_VILAO:
    # Escuro e espetado em cima; grisalho e curto dos lados.
    def on_top(p, n):
        hairline = eyes_z + 1.08 * u + 0.25 * np.clip(np.abs(p[:, 0]) / u - 0.7, 0, 1) * u + 0.05 * u * noise(p, 0.007, 20)
        return (p[:, 2] > hairline) * smooth(-0.05, 0.35, n[:, 2]) * (p[:, 1] < ear_y + 0.10)

    def on_sides(p, n):
        side = (np.abs(p[:, 0]) > 0.5 * u) | (p[:, 1] > ear_y + 0.03)
        return side * (p[:, 1] > ear_y - 0.036) * (p[:, 2] > eyes_z - 0.55 * u) * (p[:, 2] < eyes_z + 1.55 * u) * (skin.at[:, 2].max() > 0)

    messy = 1.5 if IS_MONSTER else 1.0
    a, n = scattered(760, on_top, 21)
    r = np.random.default_rng(22)
    way = n * 1.0 + [0, -0.22, 0.45] + r.normal(0, 0.27 * messy, a.shape)
    count = len(a)
    tufts.append(cards(a, n, way, r.uniform(0.018, 0.034, count) * (0.75 + 0.45 * np.clip(n[:, 2], 0, 1)) * (1.35 if IS_MONSTER else 1), r.uniform(0.009, 0.016, count), r.integers(0, 4, count), r.uniform(-0.1, 0.5, count), 23))
    a, n = scattered(420, on_sides, 24)
    r = np.random.default_rng(25)
    count = len(a)
    way = n * 0.42 + [0, 0.55, -0.55] + r.normal(0, 0.22 * messy, a.shape)
    tufts.append(cards(a, n, way, r.uniform(0.014, 0.028, count) * messy, r.uniform(0.010, 0.018, count), r.integers(5, 7, count), r.uniform(0.0, 0.5, count), 26, 3, 0.002))
    # O bigode cheio, que cai pelos cantos da boca: fios soltos sobre uma base mais fechada.
    a, n = scattered(900, moustache, 27)
    r = np.random.default_rng(28)
    count = len(a)
    way = n * 0.38 + np.stack([np.sign(a[:, 0]) * (0.18 + 12.0 * np.abs(a[:, 0])), np.zeros(count), np.full(count, -0.95)], 1) + r.normal(0, 0.13, a.shape)
    column = np.where(r.random(count) < 0.22, 7, np.where(r.random(count) < 0.75, 4, r.integers(0, 4, count)))
    tufts.append(cards(a, n, way, r.uniform(0.009, 0.017, count), r.uniform(0.004, 0.008, count), column, r.uniform(0.1, 0.5, count), 29, 3, 0.001))
else:
    # As mechas nascem na superfície do volume do MakeHuman e o cobrem inteiro: ele só tapa os vãos.
    top_z = cap.at[:, 2].max()
    out_of_head = norm(cap.at - [0, ear_y, eyes_z + 0.4 * u])
    cap.normal = np.where(((cap.normal * out_of_head).sum(1) < 0)[:, None], -cap.normal, cap.normal)
    outer = lambda p, n: (n * norm(p - [0, ear_y, eyes_z + 0.4 * u])).sum(1) > 0.35

    def quiff(p, n):
        return outer(p, n) * smooth(top_z - 0.060, top_z - 0.025, p[:, 2])

    # Em cima, penteado para trás e para o lado, com a frente levantada.
    a, n = scattered(720, quiff, 31, cap)
    r = np.random.default_rng(32)
    count = len(a)
    back_ = smooth(ear_y - 0.11, ear_y - 0.04, a[:, 1])
    way = n * (0.50 - 0.25 * back_)[:, None] + np.stack([np.full(count, 0.30), 0.55 + 0.6 * back_, 0.70 * (1 - back_)], 1) + r.normal(0, 0.13, a.shape)
    long = r.uniform(0.034, 0.054, count) * (1.0 - 0.15 * back_)
    tufts.append(cards(a, n, way, long, r.uniform(0.010, 0.018, count), r.integers(0, 4, count), r.uniform(0.6, 1.3, count), 33, 5))

    # Dos lados e atrás, curto e deitado.
    a, n = scattered(1100, lambda p, n: outer(p, n) * smooth(top_z - 0.025, top_z - 0.060, p[:, 2]), 37, cap)
    r = np.random.default_rng(38)
    count = len(a)
    way = n * 0.20 + [0, 0.60, -0.65] + r.normal(0, 0.15, a.shape)
    tufts.append(cards(a, n, way, r.uniform(0.018, 0.030, count), r.uniform(0.010, 0.016, count), r.integers(0, 4, count), r.uniform(0.0, 0.5, count), 39, 3, 0.002))

    def on_jaw(p, n):
        side = np.exp(-(((np.abs(p[:, 0]) - 1.02 * u) / (0.24 * u)) ** 2))
        off_lip = cKDTree(lips).query(p)[0]
        return (p[:, 2] < eyes_z - (0.88 - 0.50 * side) * u) * (p[:, 2] > chin_z - 0.020) * (off_lip > 0.0055) * (n[:, 1] < 0.35)

    a, n = scattered(2600, on_jaw, 34)
    r = np.random.default_rng(35)
    count = len(a)
    way = n * 0.45 + [0, 0.1, -0.9] + r.normal(0, 0.22, a.shape)
    tufts.append(cards(a, n, way, r.uniform(0.0045, 0.0085, count), r.uniform(0.004, 0.007, count), np.where(r.random(count) < 0.5, 4, 7), r.uniform(0.0, 0.4, count), 36, 2, 0.0005))

if IS_JOGADOR:
    top = smooth(eyes_z + 0.95 * u, eyes_z + 1.45 * u, cap.at[:, 2])
    front = top * smooth(ear_y - 0.010, ear_y - 0.080, cap.at[:, 1])
    cap.at = cap.at + cap.normal * (top * 0.006)[:, None] + front[:, None] * np.array([0.0, 0.004, 0.012])
    # Testa à mostra: sem franja abaixo da linha do cabelo da foto.
    low = (cap.at[:, 1] < eye_l[1] + 0.035) & (cap.at[:, 2] < eyes_z + 1.22 * u + 0.012 * smooth(0.03, 0.0, np.abs(cap.at[:, 0])))
    cap = cap.keep(~low[cap.faces].any(1))
if IS_BRIAN:
    # Como no Silent Hill 3: uma malha fechada, com os cachos no relevo e na pintura.
    top = smooth(eyes_z + 0.95 * u, eyes_z + 1.45 * u, cap.at[:, 2])
    curls = np.abs(noise(cap.at, 0.017, 77))
    cap.at = cap.at + cap.normal * (top * (0.003 + 0.015 * np.clip(curls * 1.8, 0, 1)))[:, None]
    front = top * smooth(ear_y - 0.020, ear_y - 0.085, cap.at[:, 1])
    cap.at = cap.at + front[:, None] * np.array([0.0, -0.008, 0.004])
if IS_MICHEL:
    # O topete: alto na frente, jogado para um lado; dos lados continua rente.
    top = smooth(eyes_z + 1.0 * u, eyes_z + 1.5 * u, cap.at[:, 2])
    front = top * smooth(ear_y - 0.010, ear_y - 0.085, cap.at[:, 1])
    cap.at = cap.at + cap.normal * (top * 0.010)[:, None] + front[:, None] * np.array([0.018, -0.004, 0.034])
if IS_VILAO:
    # Espetado em cima, na própria malha.
    top = smooth(eyes_z + 0.95 * u, eyes_z + 1.35 * u, cap.at[:, 2])
    spike = np.clip(np.abs(noise(cap.at, 0.013, 91)) * 2.0, 0, 1)
    cap.at = cap.at + cap.normal * (top * (0.005 + (0.018 if IS_MONSTER else 0.013) * spike))[:, None]
tuft = join(tufts)


def plates(count, seed, long, wide, way_of):
    top_ = cap.at[:, 2].max()
    a, n = scattered(count, lambda p, n: smooth(top_ - 0.075, top_ - 0.035, p[:, 2]) * ((n * norm(p - [0, ear_y, eyes_z + 0.4 * u])).sum(1) > 0.35), seed, cap)
    r = np.random.default_rng(seed + 1)
    way = way_of(a, n, r)
    return cards(a, n, way, r.uniform(*long, count), r.uniform(*wide, count), r.integers(0, 8, count), r.uniform(0.3, 0.9, count) * (0.2 if IS_JOGADOR else 1.0), seed + 2, 4, 0.002)


locks = None
if IS_MICHEL:
    locks = plates(70, 301, (0.042, 0.062), (0.038, 0.052), lambda a, n, r: n * 0.25 + np.stack([np.full(len(a), 0.75), np.full(len(a), 0.25), np.full(len(a), 0.12)], 1) + r.normal(0, 0.06, a.shape))
elif IS_VILAO:
    locks = plates(64, 311, (0.024, 0.038), (0.028, 0.040), lambda a, n, r: n * 0.8 + [0, -0.25, 0.55] + r.normal(0, 0.35 if IS_MONSTER else 0.2, a.shape))
elif IS_JOGADOR or IS_BENHUR:
    locks = plates(44, 321, (0.055, 0.085), (0.026, 0.040), lambda a, n, r: n * 0.20 + [0, 0.95, 0.05] + r.normal(0, 0.08, a.shape))


def painted_hair(at_):
    """Os fios que descem do redemoinho, juntos em mechas claras e escuras, com uma faixa de brilho pintada."""
    d = at_ - [0, ear_y + 0.02, eyes_z]
    turn = np.arctan2(d[:, 0], -d[:, 1])
    high = np.arctan2(d[:, 2], np.hypot(d[:, 0], d[:, 1]))
    around = np.stack([np.cos(turn), np.sin(turn)], 1) * 0.095
    def streaks(wide, long, seed):
        return noise(np.column_stack([around / wide, high * 0.095 / long]).astype(float), 1.0, seed)
    lock = np.clip(streaks(0.013, 0.07, 201) * 2.2, -1, 1)
    strand = np.clip(streaks(0.0032, 0.04, 202) * 2.2, -1, 1)
    band = bump(high - 0.85 + 0.12 * streaks(0.008, 0.2, 203), 0.16)
    return np.clip(1.20 + 0.80 * lock + 0.65 * strand + 1.4 * band * (0.6 + 0.4 * strand), 0.3, 3.6)


def paint_hair():
    light, alpha = strands(1024, 8, 3 if IS_VILAO else 9, 0.7, 1.0, sparse=(4, 7))
    column = np.arange(1024) * 8 // 1024
    if IS_VILAO:
        dark, pale = np.array([0.150, 0.125, 0.115]), np.array([0.56, 0.55, 0.54])
        tone = np.where((column >= 5)[:, None], pale, dark)
    else:
        tone = np.tile(np.array([0.235, 0.150, 0.098]), (1024, 1))
    root = np.linspace(0, 1, 1024)[:, None, None]
    color = tone[None] * (0.42 + 0.85 * light[..., None]) * (0.62 + 0.5 * root)
    if IS_MONSTER:
        color *= [0.85, 0.80, 0.76]
    empty = alpha < 0.02
    color = spread(color.astype(np.float32), ~empty)
    save("mechas", np.concatenate([color, np.clip(alpha * 1.25, 0, 1)[..., None]], -1))
    # O volume de baixo: o desenho dos fios é do MakeHuman, e a cor vai pela altura na cabeça.
    folder = os.path.join(corpo.DADOS, os.path.dirname(corpo.PEOPLE[NAME]["hair"]))
    source = next(f for f in os.listdir(folder) if "diffuse" in f)
    old = np.asarray(Image.open(os.path.join(folder, source)).convert("RGBA").resize((1024, 1024), Image.LANCZOS), np.float32) / 255
    place, mask = raster(cap.uv[cap.faces], cap.at[cap.faces], 1024)
    place = spread(place, mask)
    grey = old[..., :3] @ np.array([0.3, 0.59, 0.11], np.float32)
    solid = old[..., 3] > 0.5
    grey = grey / max(np.median(grey[solid]), 0.02)
    if IS_VILAO:
        up = (place[..., 2] - eyes_z) / u
        above = smooth(0.80, 1.12, up + 0.12 * noise(place.reshape(-1, 3), 0.012, 5, 2).reshape(up.shape))
        mix = np.array([0.30, 0.295, 0.29]) * (1 - above[..., None]) + np.array([0.115, 0.095, 0.088]) * above[..., None]
    else:
        mix = np.array([0.045, 0.030, 0.022] if IS_MICHEL or IS_BENHUR else [0.085, 0.055, 0.038])
    color = np.clip(mix * np.clip(grey, 0.15, 3.0)[..., None] ** 0.3, 0, 1)
    if IS_JOGADOR:
        ring = noise(place.reshape(-1, 3) * [6, 1, 1], 0.012, 41).reshape(grey.shape)
        color = np.clip(np.array([0.040, 0.028, 0.022]) * (0.8 + 1.1 * np.clip(np.abs(ring) * 1.8, 0, 1))[..., None], 0, 1)
    if IS_BRIAN:
        ring = noise(place.reshape(-1, 3), 0.011, 77).reshape(grey.shape)
        color = np.array([0.105, 0.068, 0.042]) * (0.55 + 1.7 * np.clip(np.abs(ring) * 1.8, 0, 1))[..., None]
        color = np.clip(color, 0, 1)
    if not IS_BRIAN:
        color = color * np.clip(painted_hair(place.reshape(-1, 3)), 0.5, 1.3 if IS_VILAO else 3.6).reshape(*grey.shape, 1)
    full = smooth(0.12, 0.35, ndimage.gaussian_filter(old[..., 3], 2.5))
    save("cabelo", np.concatenate([np.clip(color, 0, 1), full[..., None]], -1).astype(np.float32))


paint_hair()


def paint_plates(size=256):
    yy, xx = np.mgrid[0:size, 0:size].astype(float)
    column = (xx * 8 // size).astype(int)
    across, down = (xx * 8 / size) % 1.0, yy / size
    q = np.column_stack([xx.ravel() / 2.2, yy.ravel() / 46.0, column.ravel() * 7.0])
    strand = np.clip(noise(q, 1.0, 211) * 2.4, -1, 1).reshape(size, size)
    q = np.column_stack([xx.ravel() / 8.0, yy.ravel() / 80.0, column.ravel() * 13.0])
    lock = np.clip(noise(q, 1.0, 212) * 2.2, -1, 1).reshape(size, size)
    base = np.array([0.045, 0.030, 0.022] if IS_MICHEL or IS_BENHUR else [0.085, 0.055, 0.038])
    if IS_VILAO:
        base = np.array([0.115, 0.095, 0.088])
    if IS_JOGADOR:
        base = np.array([0.050, 0.035, 0.028])
    tone = base * np.clip(1.25 + 0.95 * strand + 0.55 * lock + 1.8 * bump(down - 0.35 + 0.08 * lock, 0.14), 0.4, 1.7 if IS_VILAO else 4.0)[..., None]
    # A ponta em dentes: cada fio acaba numa altura.
    end = (0.94 + 0.04 * strand - 0.18 * (np.abs(across - 0.5) * 2) ** 2) if IS_VILAO else 0.80 + 0.16 * strand - 0.35 * (np.abs(across - 0.5) * 2) ** 2
    alpha = ((down < end) & (np.abs(across - 0.5) < 0.49 - (0.04 if IS_VILAO else 0.12) * down)) * 1.0
    if FACE:
        hair = FACE.patch((310, 25, 600, 90), (size, size), (0.080, 0.058, 0.047))
        tone = np.clip(hair * ((1.0 + 0.9 * bump(down - 0.35, 0.16)) * (1.0 + 0.55 * strand))[..., None], 0, 1)
    save("placas", np.concatenate([np.clip(tone, 0, 1), alpha[..., None]], -1).astype(np.float32))


paint_plates()
brows = piece_of(evaluated(parts["sobrancelhas"]), parts["sobrancelhas"].vertex_groups)
brows.at += brows.normal * 0.0008
folder = os.path.join(corpo.DADOS, os.path.dirname(corpo.PEOPLE[NAME]["brows"]))
source = next(f for f in sorted(os.listdir(folder)) if f.endswith(".png"))
brow = np.asarray(Image.open(os.path.join(folder, source)).convert("RGBA").resize((512, 512), Image.LANCZOS), np.float32) / 255
grey = brow[..., :3].mean(-1, keepdims=True)
tone = np.array([0.15, 0.13, 0.12] if IS_VILAO else [0.13, 0.085, 0.06])
save("sobrancelhas", np.concatenate([np.clip(tone * (0.7 + 0.9 * grey), 0, 1), np.clip(brow[..., 3:] * 1.35, 0, 1)], -1).astype(np.float32))
lashes = piece_of(evaluated(parts["cilios"]), parts["cilios"].vertex_groups)
lash = np.asarray(Image.open(os.path.join(corpo.SISTEMA, "eyelashes/eyelashes02/eyelashes02.png")).convert("RGBA").resize((512, 512), Image.LANCZOS), np.float32) / 255
save("cilios", np.concatenate([lash[..., :3] * 0.25, lash[..., 3:] * 0.8], -1))

# --- Crachá, cordão e o que vai na mão. Um quadro de cores e desenhos serve a todos.
SHEET = 512
sheet = np.zeros((SHEET, SHEET, 3), np.float32) + 0.5


def rectangle(x0, y0, x1, y1, color):
    sheet[int(y0 * SHEET) : int(y1 * SHEET), int(x0 * SHEET) : int(x1 * SHEET)] = color


def swatch(x0, y0):
    """O meio de um quadrado liso do quadro."""
    return np.array([x0 + 0.06, y0 + 0.06])


rectangle(0.0, 0.0, 0.40, 0.56, (0.86, 0.87, 0.88))
rectangle(0.0, 0.0, 0.40, 0.13, (0.10, 0.27, 0.58))
rectangle(0.05, 0.045, 0.24, 0.085, (0.90, 0.92, 0.95))
rectangle(0.04, 0.17, 0.19, 0.39, (0.62, 0.66, 0.70))
yy, xx = np.mgrid[0:SHEET, 0:SHEET] / SHEET
sheet[np.hypot(xx - 0.115, (yy - 0.25) * 0.8) < 0.034] = (0.72, 0.52, 0.43)
sheet[(np.hypot(xx - 0.115, (yy - 0.232) * 1.1) < 0.036) & (yy < 0.236)] = (0.15, 0.12, 0.11)
sheet[(np.hypot((xx - 0.115) * 0.8, yy - 0.385) < 0.058) & (yy < 0.39)] = (0.30, 0.31, 0.34) if IS_VILAO else (0.14, 0.18, 0.32)
for k, long in enumerate((0.15, 0.11, 0.13)):
    rectangle(0.22, 0.19 + 0.06 * k, 0.22 + long, 0.215 + 0.06 * k, (0.25, 0.27, 0.31))
for k in range(26):
    if rng.random() < 0.62:
        rectangle(0.05 + 0.0115 * k, 0.45, 0.057 + 0.0115 * k, 0.52, (0.08, 0.08, 0.09))
RIBBON, BLACK, METAL, MUG, RIM = (0.44, 0.0), (0.58, 0.0), (0.72, 0.0), (0.86, 0.0), (0.44, 0.15)
rectangle(0.42, 0.0, 0.57, 0.14, (0.36, 0.20, 0.60) if IS_BRIAN else (0.07, 0.22, 0.62))
sheet[:72, 215:292] *= (0.86 + 0.14 * ((np.arange(72)[:, None] + np.arange(77)) % 4 < 2))[..., None]
rectangle(0.57, 0.0, 0.71, 0.14, (0.045, 0.045, 0.05))
rectangle(0.71, 0.0, 0.85, 0.14, (0.55, 0.56, 0.58))
rectangle(0.85, 0.0, 1.0, 0.14, (0.62, 0.075, 0.06))
rectangle(0.42, 0.14, 0.57, 0.28, (0.20, 0.12, 0.07))
if IS_MONSTER:
    q = np.stack([xx.ravel(), yy.ravel(), xx.ravel() * 0], 1)
    stain = smooth(0.05, 0.3, noise(q, 0.13, 7, 4)).reshape(SHEET, SHEET)
    sheet[:] = screen(sheet, (0.19, 0.016, 0.013), stain * 0.9)
if IS_BRIAN:
    # Crachá verde-limão com a faixa branca do nome.
    tall, wide_ = int(0.56 * sheet.shape[0]), int(0.40 * sheet.shape[1])
    sheet[:tall, :wide_] = (0.62, 0.72, 0.16)
    sheet[int(0.40 * tall) : int(0.66 * tall), :wide_] = (0.92, 0.92, 0.90)
    sheet[int(0.50 * tall) : int(0.56 * tall), int(0.25 * wide_) : int(0.75 * wide_)] = (0.10, 0.10, 0.12)
if IS_JOGADOR:
    rectangle(0.57, 0.14, 0.71, 0.28, (0.045, 0.030, 0.024))
save("objetos", sheet)

things, glowing = [], []


def solid(at_, faces, uv, bones_, weights_, soften=False):
    """Triângulos com quinas vivas, ou lisas se `soften`."""
    at_, faces = np.asarray(at_, float), np.asarray(faces, int).reshape(-1, 3)
    uv = np.broadcast_to(np.asarray(uv, float), (len(at_), 2))
    face_normal = np.cross(at_[faces[:, 1]] - at_[faces[:, 0]], at_[faces[:, 2]] - at_[faces[:, 0]])
    if soften:
        n = np.zeros_like(at_)
        for k in range(3):
            np.add.at(n, faces[:, k], face_normal)
        return Piece(at_, norm(n), uv, bones_, weights_, faces)
    pick = faces.reshape(-1)
    return Piece(at_[pick], norm(face_normal).repeat(3, 0), uv[pick], np.asarray(bones_)[pick], np.asarray(weights_)[pick], np.arange(len(pick)))


def slab(center, across, up_, out, size, uv, hold_, picture=None, soft=0.18, sides=8):
    """Uma placa de cantos cortados; `picture` é o pedaço do quadro na face da frente. Com mais lados, uma lente."""
    w, h, d = np.asarray(size) / 2
    c = min(w, h) * soft
    ring = np.array([(-w + c, -h), (w - c, -h), (w, -h + c), (w, h - c), (w - c, h), (-w + c, h), (-w, h - c), (-w, -h + c)])
    if sides > 8:
        t = np.linspace(0, 2 * np.pi, sides, endpoint=False)
        ring = np.stack([w * np.sign(np.cos(t)) * np.abs(np.cos(t)) ** 0.8, h * np.sign(np.sin(t)) * np.abs(np.sin(t)) ** 0.8], 1)
    n = len(ring)
    place = lambda q, z_: center + np.outer(q[:, 0], across) + np.outer(q[:, 1], up_) + out * z_
    at_ = np.concatenate([place(ring, d), place(ring, -d)])
    faces = [(0, k, k + 1) for k in range(1, n - 1)] + [(n, n + k + 1, n + k) for k in range(1, n - 1)]
    for k in range(n):
        j = (k + 1) % n
        faces += [(k, n + k, j), (j, n + k, n + j)]
    b, w_ = hold_
    if np.cross(across, up_) @ out < 0:
        faces = [f[::-1] for f in faces]
    p = solid(at_, faces, uv, np.tile(b, (2 * n, 1)), np.tile(w_, (2 * n, 1)))
    if picture is None:
        return [p]
    (x0, y0), (x1, y1) = picture
    front_uv = np.stack([x0 + (ring[:, 0] / (2 * w) + 0.5) * (x1 - x0), y1 + (ring[:, 1] / (2 * h) + 0.5) * (y0 - y1)], 1)
    order = [(0, k, k + 1) for k in range(1, n - 1)]
    if np.cross(across, up_) @ out < 0:
        order = [f[::-1] for f in order]
    return [p, solid(place(ring, d + 0.0004), order, front_uv, np.tile(b, (n, 1)), np.tile(w_, (n, 1)))]


outside = tree_of(cloth)
front_way = Vector((0, 1, 0))


def on_chest(x_, z_):
    hit = outside.ray_cast(Vector((x_, -1.0, z_)), front_way)[0]
    return np.array(hit) if hit else np.array([x_, neck[1] - 0.08, z_])


card_top = chin_z - (0.375 if IS_VILAO else 0.34)
low_point = on_chest(0.0, card_top)
for s in (-1, 1):
    line = []
    for t in np.linspace(0, 1, 22):
        x_ = s * (0.062 * (1 - t) ** 0.8 + 0.004)
        z_ = (neck[2] - 0.012) * (1 - t) + card_top * t
        line.append(on_chest(x_, z_))
    line = np.array(line)
    line[:, 1] = np.minimum(ndimage.gaussian_filter1d(line[:, 1], 1.2, mode="nearest"), line[:, 1]) - 0.0035
    along = norm(np.gradient(line, axis=0))
    wide = norm(np.cross(along, [0, -1, 0]))
    at_ = np.concatenate([line + wide * 0.0075, line - wide * 0.0075])
    m = len(line)
    faces = [f for k in range(m - 1) for f in ((k, k + 1, m + k), (m + k, k + 1, m + k + 1))]
    if np.cross(at_[1] - at_[0], at_[m] - at_[0]) @ [0, -1, 0] < 0:
        faces = [f[::-1] for f in faces]
    b, w_ = copy_weights(cloth, at_)
    things.append(solid(at_, faces, swatch(*RIBBON), b, w_, True))
b, w_ = copy_weights(cloth, low_point[None])
# O crachá se apoia no ponto mais saliente do pano atrás dele.
behind = np.array([on_chest(x_, card_top - z_) for x_ in (-0.035, 0.0, 0.035) for z_ in (0.02, 0.05, 0.08, 0.11, 0.13)])
low_point = np.array([0.0, min(low_point[1], behind[[0, 5, 10], 1].min()), card_top])
slope = np.min((behind[:, 1] - low_point[1]) / (low_point[2] - behind[:, 2]))
hang_way = norm(np.array([0.0, min(slope, 0.05), -1.0]))
out = norm(np.cross(hang_way, [-1.0, 0, 0]))
out = out if out[1] < 0 else -out
things += slab(low_point + out * 0.007 + hang_way * 0.012, np.array([1.0, 0, 0]), -hang_way, out, (0.012, 0.028, 0.006), swatch(*METAL), (b, w_))
things += slab(low_point + out * 0.007 + hang_way * 0.076, np.array([1.0, 0, 0]), -hang_way, out, (0.070, 0.102, 0.004), swatch(*METAL), (b, w_), ((0.0, 0.0), (0.40, 0.56)), 0.10)

jogador_beard = []
if IS_JOGADOR or IS_GABRIEL or IS_BENHUR:
    # A barba: uma casca fechada sobre o queixo e as faces, que engrossa e desce no queixo.
    x, y, z = skin.at.T
    low = mouth[2] + 0.012 + 0.75 * np.clip(np.abs(x) - 0.030, 0, None)
    lip_gap = (np.abs(x) < 0.030) & (np.abs(z - mouth[2]) < 0.010)
    wants = (z < low) & (z > chin_z - 0.038) & (y < ear_y - 0.012) & (np.abs(x) < 0.080) & ~lip_gap
    faces = skin.faces[wants[skin.faces].all(1)]
    used, faces = np.unique(faces, return_inverse=True)
    faces = faces.reshape(-1, 3)
    base, nrm = skin.at[used], norm(skin.normal[used])
    deep = smooth(mouth[2] - 0.005, chin_z - 0.010, base[:, 2]) * smooth(0.055, 0.015, np.abs(base[:, 0]))
    drop = np.array([0.0, -0.032, -0.135] if IS_BENHUR else [0.0, -0.002, -0.010 if IS_GABRIEL else -0.018])
    out_ = base + nrm * (0.005 + 0.006 * deep + 0.002 * noise(base, 0.006, 61))[:, None] + (deep ** (1.6 if IS_BENHUR else 1.0))[:, None] * drop
    held_b = copy_weights(skin, base)
    out_ = out_ + nrm * (0.0028 * noise(base, 0.0045, 62))[:, None]
    uv_of = lambda q: np.clip(np.stack([(q[:, 0] + 0.09) / 0.18, (mouth[2] + 0.03 - q[:, 2]) / 0.16], 1), 0.01, 0.99)
    jogador_beard = [solid(out_, faces, uv_of(out_), *held_b, True)]
    yy_, xx_ = np.mgrid[0:256, 0:256]
    grid = np.stack([xx_.ravel() * 1.0, yy_.ravel() * 0.22, xx_.ravel() * 0.0], 1)
    fibre = np.clip(np.abs(noise(grid, 2.2, 63)) * 2.2, 0, 1).reshape(256, 256)
    save("barba", (np.array([0.028, 0.018, 0.013]) + fibre[..., None] * np.array([0.085, 0.058, 0.040])).astype(np.float32))
    if FACE:
        save("barba", FACE.patch((360, 950, 560, 1080), (256, 256), (0.085, 0.060, 0.047)))
    # O bigode.
    for s_ in (-1, 1):
        jogador_beard += slab(mouth + np.array([s_ * 0.015, -0.006, 0.009]), np.array([1.0, 0, -0.32 * s_]) / 1.05, np.array([0.32 * s_, 0, 1.0]) / 1.05, np.array([0, -1.0, 0]), (0.034, 0.008, 0.006), np.array([0.5, 0.3]), held_by("head", 1), sides=10)
    # Óculos retangulares pretos (só o jogador): quatro lados de cada aro, a ponte e as hastes.
    front_y = min(eye_l[1], eye_r[1]) - 0.024
    X, Y, Z = np.eye(3)
    bar = lambda c, size: slab(c, X, Z, -Y, size, swatch(*BLACK), held_by("head", 1), sides=4, soft=0.05)
    for eye in (eye_l, eye_r) if IS_JOGADOR else ():
        c = np.array([eye[0] * 1.08, front_y, eyes_z - 0.006])
        for dz in (-0.018, 0.018):
            things += bar(c + Z * dz, (0.052, 0.005, 0.004))
        for dx in (-0.025, 0.025):
            things += bar(c + X * dx, (0.005, 0.040, 0.004))
        side = np.sign(c[0])
        start, end = c + X * side * 0.026 + Z * 0.012, np.array([side * 0.078, ear_y, eyes_z + 0.004])
        way_ = norm(end - start)
        across_ = norm(np.cross(way_, Z))
        things += slab((start + end) / 2, way_, norm(np.cross(across_, way_)), across_, (np.linalg.norm(end - start), 0.005, 0.004), swatch(*BLACK), held_by("head", 1))
    if IS_JOGADOR:
        things += bar(np.array([0.0, front_y, eyes_z + 0.004]), (0.020, 0.005, 0.004))
# A mão direita: eixos da palma no repouso, iguais aos de andar.hold.
wrist, knuckle = bone_at("hand_r"), bone_at("middle_01_r")
along = norm(knuckle - wrist)
across_hand = norm(bone_at("index_01_r") - bone_at("pinky_01_r"))
palm = norm(np.cross(across_hand, along))
hand = held_by("hand_r", 1)
in_palm = (wrist * 0.25 + knuckle * 0.75)
if IS_VILAO:
    up_ = norm(along * 0.80 + across_hand * 0.55)
    side_ = norm(np.cross(up_, palm))
    center = in_palm + palm * 0.027 + along * 0.034
    slabs = slab(center, side_, up_, palm, (0.074, 0.152, 0.0095), swatch(*BLACK), hand)
    things += slabs
    size_x, size_y = 0.066, 0.140
    corner = lambda a_, b_: center + palm * 0.0052 + side_ * a_ * size_x / 2 + up_ * b_ * size_y / 2
    quad = np.array([corner(-1, -1), corner(1, -1), corner(1, 1), corner(-1, 1)])
    order = [(0, 1, 2), (0, 2, 3)]
    if np.cross(quad[1] - quad[0], quad[2] - quad[0]) @ palm < 0:
        order = [f[::-1] for f in order]
    glowing.append(solid(quad, order, [(0.01, 0.99), (0.99, 0.99), (0.99, 0.01), (0.01, 0.01)], np.tile(hand[0], (4, 1)), np.tile(hand[1], (4, 1))))
    chat = np.zeros((256, 128, 3), np.float32) + [0.10, 0.15, 0.20]
    chat[:26] = [0.12, 0.42, 0.40]
    r = np.random.default_rng(6)
    top = 36
    while top < 232:
        tall, wide_ = int(r.integers(12, 26)), int(r.integers(46, 88))
        mine = r.random() < 0.4
        left = 122 - wide_ if mine else 6
        chat[top : top + tall, left : left + wide_] = [0.45, 0.72, 0.55] if mine else [0.72, 0.80, 0.84]
        for line_ in range(top + 4, top + tall - 3, 6):
            chat[line_ : line_ + 2, left + 5 : left + int(wide_ * r.uniform(0.6, 0.92))] = [0.15, 0.2, 0.22]
        top += tall + 7
    save("tela", chat)
elif IS_MICHEL:
    axis = across_hand
    center = in_palm + palm * 0.050 + along * 0.014 + axis * 0.024
    first, second = norm(np.cross(axis, along)), None
    second = norm(np.cross(axis, first))
    profile = [(0.0, -0.046), (0.034, -0.046), (0.039, -0.042), (0.040, 0.046), (0.0385, 0.049), (0.036, 0.046), (0.035, 0.030), (0.0, 0.030)]
    count = 28
    points = np.array([center + axis * h + (first * np.cos(a_) + second * np.sin(a_)) * r_ for r_, h in profile for a_ in np.arange(count) / count * 2 * np.pi])
    faces = []
    for k in range(len(profile) - 1):
        for j in range(count):
            a_, b_ = k * count + j, k * count + (j + 1) % count
            faces += [(a_, a_ + count, b_), (b_, a_ + count, b_ + count)]
    uv = np.concatenate([np.tile(swatch(*(RIM if k >= 6 else MUG)), (count, 1)) for k in range(len(profile))])
    held_ = np.tile(hand[0], (len(points), 1)), np.tile(hand[1], (len(points), 1))
    # Por fora e o café por dentro, cada um com a sua curva.
    outer_, coffee = faces[: 2 * count * 6], faces[2 * count * 6 :]
    made = solid(points, outer_, uv, *held_, True)
    if made.normal[3 * count] @ (points[3 * count] - center) < 0:
        outer_, coffee = [f[::-1] for f in outer_], [f[::-1] for f in coffee]
        made = solid(points, outer_, uv, *held_, True)
    things += [made, solid(points, [f for f in coffee if len({tuple(points[i].round(6)) for i in f}) == 3], uv, *held_)]
    # A alça, do lado de fora dos dedos.
    loop = np.array([center + first_ * (0.039 + 0.024 * np.sin(t)) - axis * 0.027 * np.cos(t) for t in np.linspace(0, np.pi, 9) for first_ in [norm(along * 0.9 + palm * 0.5)]])
    for a_, b_ in zip(loop[:-1], loop[1:]):
        way_ = norm(b_ - a_)
        things += slab((a_ + b_) / 2, norm(np.cross(way_, palm)), way_, norm(np.cross(norm(np.cross(way_, palm)), way_)), (0.008, np.linalg.norm(b_ - a_) * 1.25, 0.010), swatch(*MUG), hand)
    # Os óculos pendurados na gola, por uma haste, um pouco tortos.
    hung = on_chest(0.012, neck[2] - 0.075)
    tilt = np.radians(11)
    right_, high_ = np.array([np.cos(tilt), 0, np.sin(tilt)]), np.array([-np.sin(tilt), -0.10, np.cos(tilt)])
    high_ = norm(high_)
    out_ = norm(np.cross(right_, high_))
    b, w_ = copy_weights(cloth, hung[None])
    middle_ = hung + out_ * 0.012
    for s in (-1, 1):
        lens = middle_ + right_ * s * 0.031 - high_ * 0.004
        things += slab(lens, right_, high_, out_, (0.054, 0.043, 0.0025), swatch(*METAL), (b, w_), sides=24)
        things += slab(lens + out_ * 0.0012, right_, high_, out_, (0.050, 0.039, 0.0025), swatch(*BLACK), (b, w_), sides=24)
        fold_ = middle_ + right_ * s * 0.030 + high_ * 0.009 - out_ * 0.007
        things += slab(fold_, right_, high_, out_, (0.060, 0.004, 0.0025), swatch(*METAL), (b, w_))
    things += slab(middle_ + high_ * 0.007, right_, high_, out_, (0.016, 0.003, 0.003), swatch(*METAL), (b, w_))
thing = join(things)


def tube(line, radii, sides=12):
    """Uma mecha grossa e fechada: anéis ao longo de `line`, achatados de frente para trás."""
    line, faces = np.asarray(line, float), []
    turns_ = np.arange(sides) / sides * 2 * np.pi
    ring = np.stack([np.cos(turns_), 0.65 * np.sin(turns_), turns_ * 0], 1)
    points = np.concatenate([p + ring * r_ for p, r_ in zip(line, radii)])
    for k in range(len(line) - 1):
        for j in range(sides):
            a_, b_ = k * sides + j, k * sides + (j + 1) % sides
            faces += [(a_, b_, a_ + sides), (b_, b_ + sides, a_ + sides)]
    return points, faces


top_of_head = skin.at[:, 2].max()
if IS_VILAO:
    # O bigode cheio, que cai pelos cantos da boca.
    for s_ in (-1, 1):
        line = [mouth + [s_ * a_, b_, c_] for a_, b_, c_ in ((0.0, -0.012, 0.013), (0.018, -0.010, 0.011), (0.033, -0.002, 0.002), (0.040, 0.006, -0.016))]
        points, faces = tube(line, (0.0105, 0.0125, 0.0090, 0.003), 8)
        jogador_beard.append(solid(points, faces, (0.5, 0.5), *held_by("head", len(points)), True))
    # O tufo logo abaixo do labio.
    middle_lip = lips[np.abs(lips[:, 0]) < 0.006]
    under = middle_lip[middle_lip[:, 2].argmin()]
    line = [under + [0.0, b_, c_] for b_, c_ in ((-0.001, -0.003), (-0.005, -0.010), (-0.002, -0.019))]
    points, faces = tube(line, (0.0050, 0.0062, 0.0015), 8)
    jogador_beard.append(solid(points, faces, (0.5, 0.5), *held_by("head", len(points)), True))
    save("barba", np.tile(np.array([0.082, 0.050, 0.032], np.float32), (8, 8, 1)))
if IS_BENHUR:
    back = skin.at[(np.abs(skin.at[:, 0]) < 0.02) & (np.abs(skin.at[:, 2] - eyes_z) < 0.02), 1].max()
    line = [(0, back - 0.005, eyes_z + 0.03), (0, back + 0.040, eyes_z - 0.015), (0, back + 0.040, eyes_z - 0.085),
            (0, back + 0.045, eyes_z - 0.16), (0, back + 0.055, eyes_z - 0.23)]
    points, faces = tube(line, (0.020, 0.040, 0.034, 0.026, 0.004))
    b, w_ = held_by("head", len(points))
    jogador_beard.append(solid(points, faces, np.stack([np.linspace(0, 6, len(points)) % 1, points[:, 2] % 1], 1), b, w_, True))
if IS_GABRIEL:
    # O capuz levantado: uma casca em volta da cabeça, aberta no rosto, que desce até os ombros.
    around_, up_count = 28, 18
    center = np.array([0.0, ear_y - 0.012, eyes_z + 0.01])
    theta = np.linspace(0.02, np.pi * 0.86, up_count)
    phi = np.arange(around_) / around_ * 2 * np.pi
    T, P = np.meshgrid(theta, phi, indexing="ij")
    way_ = np.stack([np.sin(T) * np.sin(P), -np.sin(T) * np.cos(P), np.cos(T)], -1)
    wide_ = 1.0 + 0.55 * smooth(1.9, 2.7, T)
    points = (center + way_ * np.array([0.118, 0.138, top_of_head - center[2] + 0.035]) * np.stack([wide_, wide_, wide_ ** 0], -1)).reshape(-1, 3)
    faces = []
    for k in range(up_count - 1):
        for j in range(around_):
            a_, b_ = k * around_ + j, k * around_ + (j + 1) % around_
            for face in ((a_, a_ + around_, b_), (b_, a_ + around_, b_ + around_)):
                m_ = points[list(face)].mean(0) - center
                m_ /= np.linalg.norm(m_)
                if not (m_[1] < -0.50 and m_[2] < 0.62):
                    faces.append(face)
    hood_uv = np.stack([points[:, 0] / 0.28 + 0.5, (top_of_head + 0.05 - points[:, 2]) / 0.42], 1)
    hood = solid(points, faces, np.clip(hood_uv, 0, 1), *held_by("head", len(points)), True)
    yy_, xx_ = np.mgrid[0:256, 0:256]
    a_ = (np.sin(xx_ * 2 * np.pi / 64) > 0.25) * 1.0 + (np.sin(yy_ * 2 * np.pi / 42) > 0.25)
    save("capuz", (np.array([0.27, 0.07, 0.06]) * (1.0 - 0.34 * a_)[..., None]).astype(np.float32))

# --- Sombra de cada canto, uma vez, na pose de repouso
wall = tree_of(skin, cloth, shoes)
pieces = [
    ("pele", 1.0, skin),
    ("roupa", 1.0, cloth),
    ("sapato", 0.5, shoes),
    ("olhos", 0.08, eyes),
    ("objetos", 0.42, thing),
    ("cabelo", 0.62, cap),
    ("mechas", 0.52, tuft),
    ("cilios", 0.8, lashes),
    ("sobrancelhas", 0.7, brows),
]
if glowing:
    pieces.insert(5, ("tela", 0.2, join(glowing)))
if teeth is not None:
    pieces.insert(5, ("boca", 0.25, teeth))
if jogador_beard:
    pieces.append(("barba", 1.0, join(jogador_beard)))
pieces = [x for x in pieces if x[0] != "mechas"]
if locks is not None:
    pieces.append(("placas", 0.9, locks))
if IS_GABRIEL:
    pieces = [x for x in pieces if x[0] != "cabelo"] + [("capuz", 1.0, hood)]
for key, _, p in pieces:
    if key in ("pele", "roupa"):
        p.shade = vertex_shade(p, wall)
        if key == "roupa":
            p.shade = np.clip(p.shade, 0.6, 1.0)
    elif key == "boca":
        p.shade = np.clip(1.0 - smooth(mouth[1] + 0.004, mouth[1] + 0.045, p.at[:, 1]) * 0.85, 0.1, 1.0)
    elif key == "olhos":
        p.shade = 1.0 - 0.35 * smooth(0.002, 0.012, p.at[:, 2] - np.where(p.at[:, 0] > 0, eye_l[2], eye_r[2]))

if IS_MONSTER:
    # Braços e dedos compridos demais: cada osso estica ao longo dele, e o que vem depois vai junto.
    longer = {"upperarm": 1.10, "lowerarm": 1.20, "index": 1.30, "middle": 1.30, "ring": 1.30, "pinky": 1.35, "thumb": 1.20, "neck": 1.12}
    moved_to, stretch = [], []
    for i, (n_, parent, head, tail) in enumerate(bones):
        s = next((v for k, v in longer.items() if n_.startswith(k)), 1.0)
        ends_at = [b[2] for b in bones if b[1] == i]
        axis = norm((ends_at[0] if ends_at and "arm" in n_ else tail) - head)
        stretch.append((axis, s))
        if parent < 0:
            moved_to.append(head)
        else:
            a_, q_ = stretch[parent]
            d_ = head - bones[parent][2]
            moved_to.append(moved_to[parent] + d_ + a_ * (q_ - 1) * (a_ @ d_))
    for _, _, p in pieces:
        total = np.zeros_like(p.at)
        for k in range(4):
            for i in np.unique(p.bones[:, k]):
                of = (p.bones[:, k] == i) & (p.weights[:, k] > 0)
                a_, q_ = stretch[i]
                d_ = p.at[of] - bones[i][2]
                total[of] += (moved_to[i] + d_ + a_ * (q_ - 1) * (d_ @ a_)[:, None]) * p.weights[of, k : k + 1]
        p.at = total
    bones = [
        (n_, parent, moved_to[i], moved_to[i] + (tail - head) + stretch[i][0] * (stretch[i][1] - 1) * (stretch[i][0] @ (tail - head)))
        for i, (n_, parent, head, tail) in enumerate(bones)
    ]


# --- O arquivo
def picture(key):
    return {"index": pictures[key]}


def look(key, rough, **more):
    surface = {"baseColorTexture": picture(key), "metallicFactor": 0.0, "roughnessFactor": rough}
    if key not in ("olhos", "objetos", "sapato"):
        # Fosco de verdade: sem isto, o pano escuro brilha como plástico visto de raspão.
        surface["roughnessFactor"] = 1.0
        more["extensions"] = {"KHR_materials_ior": {"ior": 1.05}}
    return {"pbrMetallicRoughness": surface, **more}


ready = []
for key, rough, p in pieces:
    t, hand = tangents(p)
    if key == "tela":
        black = {"baseColorFactor": [0, 0, 0, 1], "metallicFactor": 0.0, "roughnessFactor": 0.2}
        made = {"pbrMetallicRoughness": black, "emissiveTexture": picture(key), "emissiveFactor": [1, 1, 1]}
        ready.append((p, t, hand, file.material(key, **made)))
    elif key in ("cabelo", "mechas", "cilios", "sobrancelhas"):
        # Duas camadas com a mesma malha: o miolo dos fios tapa e as pontas se misturam com o fundo.
        if key in ("cabelo", "mechas"):
            solid_part = look(key, rough, alphaMode="MASK", alphaCutoff=0.5, doubleSided=True)
            ready.append((p, t, hand, file.material(key, **solid_part)))
        ready.append((p, t, hand, file.material(f"{key}_pontas", **look(key, rough, alphaMode="BLEND", doubleSided=True))))
    elif key == "placas":
        ready.append((p, t, hand, file.material(key, **look(key, rough, alphaMode="MASK", alphaCutoff=0.5, doubleSided=True))))
    elif key == "capuz":
        ready.append((p, t, hand, file.material(key, **look(key, rough, doubleSided=True))))
    elif key == "roupa" and IS_MONSTER:
        ready.append((p, t, hand, file.material(key, **look(key, rough, alphaMode="MASK", alphaCutoff=0.5, doubleSided=True))))
    else:
        ready.append((p, t, hand, file.material(key, **look(key, rough))))
    print(f"  {key}: {len(p.at)} vértices, {len(p.faces)} triângulos")

# Segundos e metros de uma volta: a passada é a do jogo, e o pé fica onde pisou.
PACE = {"parado": (4.0, 0.0), "andando": (1.10, 1.24), "correndo": (0.72, 2.0), "agarrando": (1.2, 0.0)}
doll = andar.Doll(bones)
if IS_JOGADOR or IS_BRIAN:
    movements = ual.clips(doll)
elif IS_VILAO:
    # As pernas e o corpo vêm da captura; o braço do celular (e, no monstro, o tronco torto) do gesto de antes.
    hand_made = andar.clips(NAME, doll)
    movements = ual.clips(doll, {k: ual.CLIPS[k] for k in ("parado", "andando", "correndo")})
    mine = ("clavicle_r", "upperarm_r", "lowerarm_r", "hand_r", "index", "middle", "ring", "pinky", "thumb")
    if IS_MONSTER:
        mine += ("spine", "neck", "head", "clavicle_l", "upperarm_l", "lowerarm_l", "hand_l")
    over = [i for i, b in enumerate(bones) if b[0].startswith(mine) and (IS_MONSTER or not b[0].endswith("_l"))]
    for clip, (_, _, frames) in movements.items():
        for f, (_, q) in enumerate(frames):
            q[over] = hand_made[clip][int(f / len(frames) * len(hand_made[clip]))][1][over]
    if IS_MONSTER:
        movements["agarrando"] = (*PACE["agarrando"], hand_made["agarrando"])
else:
    movements = ual.clips(doll, {k: ual.CLIPS[k] for k in ("parado", "andando")})
    movements |= ual.gestures(doll, NAME, movements["parado"])
size = glb.save(os.path.join(OUT, f"{NAME}.glb"), NAME, bones, (file, ready), movements)
print(f"{NAME}.glb: {size / 1e6:.1f} MB, {sum(len(p.at) for _, _, p in pieces)} vértices, {sum(len(p.faces) for _, _, p in pieces)} triângulos")
