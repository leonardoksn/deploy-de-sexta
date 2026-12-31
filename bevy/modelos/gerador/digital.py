"""O que as criaturas digitais têm em comum: a pele de cacos, as peças, os ossos e as animações. Só dentro do Blender.

Tudo é código: nenhuma malha, foto ou textura vem de fora. Elas olham para +Y, com o braço direito em +X, em metros e com
os pés na origem. Os ossos em repouso não têm giro: um giro de pose vale nos eixos do corpo.
"""

import math
import os

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Quaternion, Vector as V

from materia import encoded, few_colours, linear, painted, picture

HERE = os.path.dirname(os.path.abspath(__file__))
SHEET = 256
TILE = 64
# Texels por metro: grossos, como na imagem que as criaturas seguem.
DENSE = 78
# Quanto da própria cor o corpo emite: só a silhueta.
OWN = .16
X, Y, Z = V((1, 0, 0)), V((0, 1, 0)), V((0, 0, 1))

# ---------------------------------------------------------------- a pele de cacos

ASH = [(.60, .53, .57), (.47, .39, .45), (.37, .30, .37), (.27, .21, .29), (.18, .14, .19), (.24, .30, .33), (.40, .26, .26), (.08, .06, .09)]
ASH_SHARE = [.16, .22, .20, .15, .10, .07, .04, .06]
COAL = [(.022, .016, .026), (.040, .030, .046), (.070, .050, .078), (.115, .086, .120), (.040, .062, .074), (.11, .040, .060), (.19, .15, .18), (.09, .08, .045)]
COAL_SHARE = [.32, .26, .16, .09, .05, .05, .04, .03]
BLOOD = [(.34, .035, .045), (.50, .07, .08), (.20, .02, .03), (.58, .30, .30), (.30, .22, .27), (.09, .03, .05), (.44, .37, .42)]
BLOOD_SHARE = [.20, .10, .18, .10, .18, .14, .10]
BROKEN = [(.05, .035, .06), (.10, .075, .12), (.55, .46, .54), (.26, .46, .52), (.24, .24, .58), (.62, .26, .28), (.60, .44, .22), (.38, .24, .46)]
BROKEN_SHARE = [.30, .22, .12, .09, .08, .08, .03, .08]
PALE = [(.92, .95, .96), (.78, .93, .92), (.95, .84, .90), (.70, .78, .92), (.98, .98, .94), (.62, .88, .74)]
PALE_SHARE = [.36, .18, .14, .08, .18, .06]


def shards(rng, wide, high, colours, share, size=7.0, long=1.0):
    """Cacos de cor chapada, tortos e de tamanhos diferentes, com um texel de cor escorrida para cada lado."""
    colours = np.array(colours, np.float32)
    y, x = np.mgrid[0:high, 0:wide].astype(np.float32)
    out = np.zeros((high, wide, 3), np.float32)
    for grain, cover in ((size, 1.0), (size * .55, .30)):
        count = max(4, int(wide * high / grain ** 2 / long))
        at = rng.random((count, 2)) * (wide, high)
        turn = rng.normal(0, .35, count)
        aspect = np.exp(rng.normal(0, .45, count)) * long
        dx, dy = x[..., None] - at[:, 0], y[..., None] - at[:, 1]
        # a folha se repete nas bordas: assim nenhum lado fica com cacos cortados
        dx, dy = (dx + wide / 2) % wide - wide / 2, (dy + high / 2) % high - high / 2
        a, b = dx * np.cos(turn) + dy * np.sin(turn), dy * np.cos(turn) - dx * np.sin(turn)
        near = np.argmin(np.maximum(np.abs(a) * aspect ** .5, np.abs(b) / aspect ** .5) + .25 * np.abs(a + b), -1)
        shade = colours[rng.choice(len(colours), count, p=np.array(share) / sum(share))] * (1 + rng.normal(0, .14, (count, 1)))
        keep = rng.random(count) < cover
        out = np.where(keep[near][..., None], shade[near], out)
    out *= 1 + rng.normal(0, .05, (high, wide, 1))
    # vermelho para um lado e azul para o outro, como um sinal fora de fase
    out[..., 0] = .55 * out[..., 0] + .45 * np.roll(out[..., 0], 1, 1)
    out[..., 2] = .55 * out[..., 2] + .45 * np.roll(out[..., 2], -1, 1)
    return np.clip(out, 0, 1)


def tinted(share, amount):
    """Os mesmos pesos, com mais do que é escuro (menor que zero) ou claro."""
    return [s * math.exp(amount * (len(share) / 2 - i) / len(share)) for i, s in enumerate(share)]


# Onde está cada pele na folha: as duas primeiras fileiras de quadrados. O resto é de cada criatura.
TONES = {'escuro': [(0, 0), (1, 0)], 'meio': [(2, 0), (3, 0)], 'claro': [(0, 1), (1, 1)], 'sangue': [(2, 1)], 'partido': [(3, 1)]}


# As peles de quem precisa se ler no escuro, na terceira fileira da folha: `pele` enche o corpo, `borda` é o contorno claro.
SEEN = {'pele': [(0, 2), (1, 2)], 'borda': [(2, 2), (3, 2)]}
TONES |= SEEN
# A luz da borda. `facho.wesl` cobre, a uns metros de quem joga, o que emite menos de 0,35 no canal mais forte: o azul passa
# disso, e os outros ficam baixos para ela não parecer acesa de perto.
RIM = np.array([.17, .15, .57], np.float32)


def seen(sheet, seed):
    """Pinta em `sheet` a pele cheia e a borda, e devolve a luz delas."""
    rng = np.random.default_rng(seed)
    glow = np.zeros_like(sheet)
    for name, places in SEEN.items():
        for x, y in places:
            part = np.s_[y * TILE:(y + 1) * TILE, x * TILE:(x + 1) * TILE]
            if name == 'pele':
                sheet[part] = shards(rng, TILE, TILE, np.array(ASH + COAL) * .62, [s * .62 for s in ASH_SHARE] + [s * .38 for s in COAL_SHARE], 4.2)
                glow[part] = encoded(linear(sheet[part]) * .30)
            else:
                sheet[part] = shards(rng, TILE, TILE, ASH[:3], ASH_SHARE[:3], 4.2)
                glow[part] = encoded(RIM * np.clip(sheet[part].mean(-1, keepdims=True) / .43, .92, 1.12))
    return glow


def hide(seed):
    rng = np.random.default_rng(seed)
    sheet = np.zeros((SHEET, SHEET, 3), np.float32)

    def put(place, tile):
        x, y = place[0] * TILE, place[1] * TILE
        sheet[y:y + TILE, x:x + TILE] = tile
    for place in TONES['escuro']:
        put(place, shards(rng, TILE, TILE, COAL, COAL_SHARE, 4.2))
    for place in TONES['meio']:
        put(place, shards(rng, TILE, TILE, np.array(ASH + COAL) * .70, [s * .30 for s in ASH_SHARE] + [s * .70 for s in COAL_SHARE], 4.2))
    for place in TONES['claro']:
        put(place, shards(rng, TILE, TILE, ASH, ASH_SHARE, 4.2))
    put(TONES['sangue'][0], shards(rng, TILE, TILE, BLOOD + COAL, BLOOD_SHARE + [s * .8 for s in COAL_SHARE], 4.5))
    put(TONES['partido'][0], shards(rng, TILE, TILE, BROKEN, BROKEN_SHARE, 4.2))
    return sheet


# ---------------------------------------------------------------- as peças


class Body:
    """A malha que cresce peça por peça. Cada ponto é de um osso, ou de dois."""

    def __init__(self, seed):
        self.rng = np.random.default_rng(seed)
        self.points, self.weights, self.faces = [], [], []

    def point(self, at, bone):
        self.points.append(V(at))
        self.weights.append(bone if isinstance(bone, dict) else {bone: 1.0})
        return len(self.points) - 1

    def face(self, ids, tone='escuro', stuff='corpo', region=None, turn=0, dense=DENSE, spots=None):
        """`region` estica um retângulo da folha (x0, y0, x1, y1 em texels) na face; sem ela, um pedaço qualquer da pele."""
        at = [self.points[i] for i in ids]
        if spots is not None:
            pass
        elif region:
            x0, y0, x1, y1 = region
            corners = [(x0, y1), (x1, y1), (x1, y0), (x0, y0)][:len(ids)]
            spots = [corners[(i + turn) % len(corners)] for i in range(len(ids))]
        else:
            across = (at[1] - at[0]).normalized()
            normal = (at[1] - at[0]).cross(at[-1] - at[0])
            up = normal.cross(across).normalized() if normal.length > 1e-9 else across.orthogonal()
            flat = np.array([((p - at[0]).dot(across), (p - at[0]).dot(up)) for p in at]) * dense
            flat -= flat.min(0)
            flat *= np.minimum(1, (TILE - 2) / np.maximum(flat.max(0), 1e-6))
            places = TONES[tone]
            tile = np.array(places[self.rng.integers(len(places))]) * TILE
            room = TILE - 1 - flat.max(0)
            spots = flat + tile + .5 + np.floor(self.rng.random(2) * room)
        self.faces.append((list(ids), [tuple(s) for s in spots], stuff))

    def solid(self, rings, tones, skip=(), stuff='corpo', caps=True, regions=None):
        """Um tubo fechado por anéis de pontos já criados. `tones` escolhe a pele pela normal de cada face."""
        sides = len(rings[0])
        regions = regions or {}
        for r, (low, high) in enumerate(zip(rings, rings[1:])):
            middle = sum((self.points[i] for i in low + high), V()) / (2 * sides)
            for k in range(sides):
                n = (k + 1) % sides
                self.outward([low[k], low[n], high[n], high[k]], middle, tones, stuff, regions.get((r, k)))
        if caps:
            whole = sum((self.points[i] for ring in rings for i in ring), V()) / (sides * len(rings))
            for name, ring in (('baixo', rings[0]), ('alto', rings[-1])):
                if name not in skip:
                    self.outward(list(ring), whole, tones, stuff, regions.get(name))

    def outward(self, ids, inside, tones, stuff='corpo', region=None):
        a, b, c = (self.points[ids[i]] for i in (0, 1, 2))
        normal = (b - a).cross(c - a)
        middle = sum((self.points[i] for i in ids), V()) / len(ids)
        if normal.dot(middle - inside) < 0:
            ids = [ids[1], ids[0], *reversed(ids[2:])]
            normal = -normal
        self.face(ids, tones(normal.normalized(), middle) if callable(tones) else tones, stuff, region)

    def box(self, at, size, bone, tones='escuro', turn=None, taper=(1, 1), **more):
        """Uma caixa; `taper` é quanto o alto dela é mais largo e mais fundo que o baixo."""
        turn = (turn or Quaternion()).to_matrix()
        rings = []
        for z, (kx, ky) in ((-.5, (1, 1)), (.5, taper)):
            ring = [(-.5, .5), (.5, .5), (.5, -.5), (-.5, -.5)]
            rings.append([self.point(V(at) + turn @ V((x * size[0] * kx, y * size[1] * ky, z * size[2])), bone) for x, y in ring])
        self.solid(rings, tones, **more)

    def beam(self, a, b, start, end, bone, tones='escuro', roll=0.0, caps=True):
        """Um bloco comprido de `a` a `b`, com a largura e a fundura de cada ponta."""
        a, b = V(a), V(b)
        along = (b - a).normalized()
        side = (X - along * X.dot(along))
        side = (side if side.length > .2 else Y - along * Y.dot(along)).normalized()
        front = side.cross(along).normalized()
        if front.y < 0:
            front = -front
        spin = Quaternion(along, roll)
        side, front = spin @ side, spin @ front
        rings = []
        for spot, (wide, deep), who in ((a, start, bone), (b, end, bone)):
            rings.append([self.point(spot + side * x * wide / 2 + front * y * deep / 2, who) for x, y in ((-1, 1), (1, 1), (1, -1), (-1, -1))])
        self.solid(rings, tones, caps=caps)

    def tube(self, path, sides, tones='escuro', rough=.12, caps=True, flat=1.0):
        """Um galho torto: `path` é uma lista de (ponto, raio, osso). O giro de um anel para o outro é o menor possível."""
        rings, side = [], None
        spots = [V(p) for p, _, _ in path]
        for i, (_, radius, bone) in enumerate(path):
            along = (spots[min(i + 1, len(spots) - 1)] - spots[max(i - 1, 0)]).normalized()
            side = (side if side is not None else (X if abs(along.x) < .8 else Y))
            side = (side - along * side.dot(along)).normalized()
            front = along.cross(side)
            ring = []
            for k in range(sides):
                a = math.tau * (k + .5) / sides
                r = radius * (1 + self.rng.normal(0, rough))
                ring.append(self.point(spots[i] + side * math.cos(a) * r + front * math.sin(a) * r * flat, bone))
            rings.append(ring)
        self.solid(rings, tones, caps=caps)
        return rings

    def edged(self, path, out, wide=36, flat=1.0, fill='pele', edge='borda'):
        """Um galho cheio, com uma faixa de borda, contínua de ponta a ponta, do lado que dá para `out`. `path` é como no
        `tube`; `wide` é meia largura da faixa, em graus."""
        rings, spots = [], [V(p) for p, _, _ in path]
        for i, (_, radius, bone) in enumerate(path):
            along = (spots[min(i + 1, len(spots) - 1)] - spots[max(i - 1, 0)]).normalized()
            away = (V(out) - along * V(out).dot(along)).normalized()
            side = along.cross(away)
            rings.append([self.point(spots[i] + (away * math.cos(math.radians(a)) + side * math.sin(math.radians(a)) / flat) * radius * self.rng.uniform(.94, 1.06), bone)
                          for a in (-wide, wide, 120, 240)])
        for low, high in zip(rings, rings[1:]):
            middle = sum((self.points[i] for i in low + high), V()) / 8
            for k in range(4):
                n = (k + 1) % 4
                self.outward([low[k], low[n], high[n], high[k]], middle, edge if k == 0 else fill)

    def spike(self, base, tip, tones='escuro', stuff='corpo'):
        """Fecha um anel numa ponta."""
        inside = sum((self.points[i] for i in base), V()) / len(base)
        for k in range(len(base)):
            self.outward([base[k], base[(k + 1) % len(base)], tip], inside, tones, stuff)

    def plate(self, at, wide, high, bone, turn, region=None, back='escuro', stuff='corpo', tone='escuro', back_stuff='corpo', back_region=None):
        """Uma chapa sem espessura de frente para +Y antes do giro, com verso."""
        m = turn.to_matrix()
        # vista de frente, a esquerda da folha é +X
        ids = [self.point(V(at) + m @ V((x * wide / 2, 0, z * high / 2)), bone) for x, z in ((1, -1), (-1, -1), (-1, 1), (1, 1))]
        self.face(ids, tone, stuff, region)
        if back:
            # com vértices próprios: o Blender joga fora uma face que repete os de outra
            behind = [self.point(self.points[i], bone) for i in (ids[1], ids[0], ids[3], ids[2])]
            self.face(behind, back, back_stuff, back_region)

    def triangles(self):
        return sum(len(ids) - 2 for ids, _, _ in self.faces)

    def built(self, name, stuffs, sizes):
        """A malha no Blender. `stuffs` é o material de cada nome, `sizes` a largura e a altura da folha dele."""
        order = list(stuffs)
        mesh = bpy.data.meshes.new(name)
        mesh.from_pydata([p[:] for p in self.points], [], [ids for ids, _, _ in self.faces])
        layer = mesh.uv_layers.new(name='UVMap').data
        for polygon, (_, spots, stuff) in zip(mesh.polygons, self.faces):
            wide, high = sizes[stuff]
            polygon.material_index, polygon.use_smooth = order.index(stuff), False
            for loop, (x, y) in zip(polygon.loop_indices, spots):
                layer[loop].uv = x / wide, 1 - y / high
        for stuff in order:
            mesh.materials.append(stuffs[stuff])
        thing = bpy.data.objects.new(name, mesh)
        bpy.context.scene.collection.objects.link(thing)
        for bone in sorted({b for w in self.weights for b in w}):
            group = thing.vertex_groups.new(name=bone)
            for i, w in enumerate(self.weights):
                if w.get(bone, 0) > .001:
                    group.add([i], w[bone], 'REPLACE')
        return thing


def lamp(light=.55, up=.55, front=.5):
    """A pele pela direção da face: clara no que olha para o alto e para a frente, como a luz da imagem."""
    def tone(normal, _):
        lit_ = normal.z * up + normal.y * front
        return 'claro' if lit_ > light else 'meio' if lit_ > light * .35 else 'escuro'
    return tone


# ---------------------------------------------------------------- os materiais


def body_stuff(name, sheet, own=OWN, colours=64, glow=None):
    """A pele: quase sem luz própria. `glow` soma a de partes acesas, na mesma folha."""
    rgb = few_colours(sheet, colours)
    light = linear(rgb) * own
    if glow is not None:
        light = np.maximum(light, linear(glow))
    return finished(name, rgb, encoded(light), 1.0)


def screen_stuff(name, colour, glow, cover=None):
    """Uma tela: a cor de quando a lanterna bate nela e a luz que ela dá."""
    return finished(name, colour, glow, 1.0, cover)


def finished(name, colour, glow, strength, cover=None):
    """`cover` é onde a folha existe; sem ela, inteira."""
    solid = np.ones((*colour.shape[:2], 1), np.float32)
    seen = solid if cover is None else cover[..., None].astype(np.float32)
    stuff = painted(name, picture(name, np.concatenate([colour, seen], -1)), picture(f'{name}_luz', np.concatenate([glow, solid], -1)), cover is not None)
    stuff.node_tree.nodes['Principled BSDF'].inputs['Emission Strength'].default_value = strength
    return stuff


# ---------------------------------------------------------------- os ossos e as animações


def turned(angles):
    """Graus: quanto o alto tomba para a frente, quanto para a direita, e quanto vira para a esquerda."""
    ahead, side, left = (math.radians(a) for a in angles)
    return Quaternion(Z, left) @ Quaternion(Y, side) @ Quaternion(X, -ahead)


class Rig:
    """Um esqueleto em árvore. `bones` é nome -> (ponto, pai); `legs`, nome -> (coxa, canela, pé), que alcançam um ponto.
    `looks` é nome -> giro de repouso, só para ossos sem filhos: a pose deles vale nos eixos do próprio osso."""

    def __init__(self, body, bones, legs=None, looks=None):
        self.body, self.bones, self.legs = body, {n: (V(p), up) for n, (p, up) in bones.items()}, legs or {}
        data = bpy.data.armatures.new('esqueleto')
        self.arm = bpy.data.objects.new('esqueleto', data)
        bpy.context.scene.collection.objects.link(self.arm)
        bpy.context.view_layer.objects.active = self.arm
        bpy.ops.object.mode_set(mode='EDIT')
        for name, (at, up) in self.bones.items():
            bone = data.edit_bones.new(name)
            look = (looks or {}).get(name, Quaternion())
            bone.head, bone.tail = at, at + look @ V((0, .1, 0))
            if looks and name in looks:
                bone.align_roll(look @ Z)
            bone.parent = data.edit_bones[up] if up else None
        bpy.ops.object.mode_set(mode='OBJECT')
        body.parent = self.arm
        body.modifiers.new('ossos', 'ARMATURE').object = self.arm
        self.animation = self.arm.animation_data_create()

    def solved(self, key):
        """De uma pose para o que cada osso guarda. A pose: osso -> giro; `osso@` -> deslocamento; `osso*` -> tamanho;
        `perna!` -> quanto o pé sai do lugar dele, e `perna~` -> o giro do pé."""
        worlds, local = {}, {}

        def place(name, q, shift, size):
            at, up = self.bones[name]
            rest = at - (self.bones[up][0] if up else V())
            basis = Matrix.Translation(shift) @ q.to_matrix().to_4x4() @ Matrix.Scale(size, 4)
            worlds[name] = (worlds[up] if up else Matrix()) @ Matrix.Translation(rest) @ basis
            local[name] = (shift, q, size)
        in_leg = {b: (leg, i) for leg, chain in self.legs.items() for i, b in enumerate(chain)}
        for name, (_, up) in self.bones.items():
            shift, q, size = V(key.get(name + '@', (0, 0, 0))), turned(key.get(name, (0, 0, 0))), key.get(name + '*', 1.0)
            leg, i = in_leg.get(name, (None, 0))
            if leg and leg + '!' in key:
                thigh, shin, foot = (self.bones[b][0] for b in self.legs[leg])
                over = worlds[up].to_quaternion()
                if i == 0:
                    hip = worlds[up] @ (thigh - self.bones[up][0])
                    goal = foot + V(key[leg + '!'])
                    one, two = (shin - thigh).length, (foot - shin).length
                    way = goal - hip
                    far = min(way.length, (one + two) * .999)
                    way.normalize()
                    bend = over @ (shin - (thigh + foot) / 2)
                    bend = (bend - way * bend.dot(way)).normalized()
                    along = (one ** 2 - two ** 2 + far ** 2) / (2 * far)
                    knee = hip + way * along + bend * math.sqrt(max(one ** 2 - along ** 2, 0))
                    turns = []
                    for rest, wish in ((shin - thigh, knee - hip), (foot - shin, hip + way * far - knee)):
                        turns.append((over @ rest).rotation_difference(wish) @ over)
                    self._leg = turns + [turned(key.get(leg + '~', (0, 0, 0)))]
                q = over.inverted() @ self._leg[i]
            place(name, q, shift, size)
        return local

    def make(self, name, keys, loops=False):
        """Grava uma animação de `keys`, uma lista de (quadro, pose), a 30 por segundo."""
        pose = self.arm.pose.bones
        action = bpy.data.actions.new(name)
        self.animation.action = action
        before, boxes = {}, []
        for frame in range(keys[-1][0] + 1):
            for (start, a), (end, b) in zip(keys, keys[1:]):
                if frame <= end:
                    break
            t = min(1, max(0, (frame - start) / max(end - start, 1)))
            for bone, (shift, q, size) in self.solved(mix(a, b, t)).items():
                bone_ = pose[bone]
                bone_.rotation_mode = 'QUATERNION'
                if bone in before and before[bone].dot(q) < 0:
                    q = -q
                before[bone] = q.copy()
                bone_.location, bone_.rotation_quaternion, bone_.scale = shift, q, (size,) * 3
                for path in ('location', 'rotation_quaternion', 'scale'):
                    bone_.keyframe_insert(path, frame=1 + frame)
            if frame % 3 == 0:
                bpy.context.view_layer.update()
                shape = self.body.evaluated_get(bpy.context.evaluated_depsgraph_get()).data
                co = np.empty(len(shape.vertices) * 3, np.float32)
                shape.vertices.foreach_get('co', co)
                co = co.reshape(-1, 3)
                boxes.append((np.ptp(co[:, 0]), co[:, 1].max(), co[:, 2].min(), co[:, 2].max()))
        self.animation.action = None
        track = self.animation.nla_tracks.new()
        track.name = name
        track.strips.new(name, 1, action)
        track.mute = True
        wide, far, low, top = zip(*boxes)
        print('CLIP %-10s %3d quadros  LARGO %.2f a %.2f  FRENTE ate %.2f  CHAO %.2f a %.2f  ALTO %.2f a %.2f' % (
            name, keys[-1][0] + 1, min(wide), max(wide), max(far), min(low), max(low), min(top), max(top)))

    def lamp(self, name, at, bone, colour, watts, far):
        """Uma luz presa a um osso, sem sombra: o jogo a acende junto com o modelo."""
        data = bpy.data.lights.new(name, 'POINT')
        data.color, data.energy, data.use_custom_distance, data.cutoff_distance = colour, watts, True, far
        thing = bpy.data.objects.new(name, data)
        bpy.context.scene.collection.objects.link(thing)
        thing.parent, thing.parent_type, thing.parent_bone = self.arm, 'BONE', bone
        # um filho de osso se mede da ponta dele
        thing.location = V(at) - self.bones[bone][0] - V((0, .1, 0))

    def save(self, file):
        for bone in self.arm.pose.bones:
            bone.matrix_basis = Matrix.Identity(4)
        for track in self.animation.nla_tracks:
            track.mute = False
        bpy.ops.export_scene.gltf(filepath=os.path.join(HERE, '..', file), export_format='GLB', export_animation_mode='ACTIONS', export_lights=True)
        print('GRAVADO', file, os.path.getsize(os.path.join(HERE, '..', file)) // 1024, 'KB')


def mix(a, b, t):
    """Entre duas poses; o que falta numa é o repouso. Uma pose com `linear` anda no mesmo passo até a seguinte."""
    t = t if a.get('linear') else t * t * (3 - 2 * t)
    out = {}
    for name in {*a, *b} - {'linear'}:
        plain = 1.0 if name.endswith('*') else (0, 0, 0)
        p, q = a.get(name, plain), b.get(name, plain)
        out[name] = p + (q - p) * t if isinstance(plain, float) else tuple(u + (v - u) * t for u, v in zip(p, q))
    return out


def key(like=None, **changes):
    """Uma pose a partir de outra. Nos nomes, `__` vira `@` (deslocamento) quando está no fim."""
    return {**(like or {}), **{(k[:-2] + '@' if k.endswith('__') else k): v for k, v in changes.items()}}


def fresh():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.scene.render.fps = 30
