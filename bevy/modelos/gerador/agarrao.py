# O agarrão em par: o vilão pega, o jogador se solta; três pela frente e três por trás. Lê ../vilao.glb e ../jogador.glb.
#   blender -b --factory-startup --python-exit-code 1 -P agarrao.py -- --dados              (grava movimentos_agarrao.npz)
#   blender -b --factory-startup --python-exit-code 1 -P agarrao.py -- pasta [variação...]  (prévias)
# Depois do --dados, rodar personagem.py para `jogador` e para `vilao`.
import math
import os
import sys

import bmesh
import bpy
import numpy as np
from mathutils import Matrix, Quaternion, Vector as V

args = sys.argv[sys.argv.index('--') + 1:]
here = os.path.dirname(os.path.abspath(__file__))
models = os.path.join(here, '..')
# `--dados` grava os movimentos que o personagem.py põe nos .glb; uma pasta renderiza as prévias
out = None if args[0] == '--dados' else os.path.abspath(args[0])
wanted = args[1:]
FPS = 12
UP = V((0, 0, 1))
# os mesmos das regras: a luta dura `grab_seconds`; o empurrão leva o jogador SHOVE_SPEED * SHOVE_SECONDS para trás
STRUGGLE, SHOVED, STAGGER_SHOWN, CATCH = 1.5, .6, 3.2, .95

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.render.fps = 30  # o importador de glTF usa os segundos do arquivo nesta taxa


class Actor:
    def __init__(self, file):
        before = set(bpy.data.objects)
        actions = set(bpy.data.actions)
        bpy.ops.import_scene.gltf(filepath=os.path.join(models, file))
        new = [o for o in bpy.data.objects if o not in before]
        self.arm = next(o for o in new if o.type == 'ARMATURE')
        self.body = next(o for o in new if o.type == 'MESH' and o.name.startswith('corpo'))
        for o in new:
            o.hide_render = o not in (self.arm, self.body)
        # a base de cada pose é o primeiro quadro de `parado`
        data = self.arm.animation_data
        for t in data.nla_tracks:
            t.mute = True
        idle = next(a for a in bpy.data.actions if a not in actions and a.name.startswith('parado'))
        data.action = idle
        data.action_slot = idle.slots[0]
        scene.frame_set(int(idle.frame_range[0]))
        bpy.context.view_layer.update()
        self.base = {b.name: b.matrix_basis.copy() for b in self.arm.pose.bones}
        data.action = None
        if self.arm.parent:
            raise RuntimeError('armadura com pai: o giro abaixo não vale')
        self.arm.rotation_mode = 'XYZ'
        self.reset(0, 0)
        # no rumo 0, os eixos do mundo são (direita, frente, altura)
        self.rest = {n: self.at(n).copy() for n in ('pelvis', 'foot_l', 'foot_r')}

    def update(self):
        bpy.context.view_layer.update()

    def reset(self, y, heading):
        angle = math.radians(heading)
        self.forward = V((-math.sin(angle), math.cos(angle), 0))
        self.right = self.forward.cross(UP)
        self.origin = V((0, y, 0))
        self.arm.location = self.origin
        self.arm.rotation_euler = (0, 0, angle)
        for b in self.arm.pose.bones:
            b.matrix_basis = self.base[b.name].copy()
        self.update()

    def place(self, side, fwd, height):
        return self.origin + self.right * side + self.forward * fwd + UP * height

    def at(self, bone):
        return self.arm.matrix_world @ self.arm.pose.bones[bone].head

    def turn(self, bone, quaternion):
        """Gira o osso (e o que vem depois dele) em torno da cabeça dele, em eixos do mundo."""
        pb, world = self.arm.pose.bones[bone], self.arm.matrix_world
        head = self.at(bone)
        m = Matrix.Translation(head) @ quaternion.to_matrix().to_4x4() @ Matrix.Translation(-head) @ world @ pb.matrix
        pb.matrix = world.inverted() @ m
        self.update()

    def aim(self, bone, child, target):
        self.turn(bone, (self.at(child) - self.at(bone)).rotation_difference(target - self.at(bone)))

    def limb(self, upper, lower, end, target, pole):
        """Cinemática inversa de dois ossos; `pole` é para onde o cotovelo ou o joelho aponta."""
        root = self.at(upper)
        a = (self.at(lower) - root).length
        b = (self.at(end) - self.at(lower)).length
        line = target - root
        d = max(abs(a - b) + .01, min(line.length, (a + b) * .995))
        axis = line.normalized()
        side = (pole - axis * pole.dot(axis)).normalized()
        along = (a * a - b * b + d * d) / (2 * d)
        joint = root + axis * along + side * math.sqrt(max(a * a - along * along, 0))
        self.aim(upper, lower, joint)
        self.aim(lower, end, root + axis * d)

    def torso(self, pelvis, lean, twist, nod):
        pb, world = self.arm.pose.bones['pelvis'], self.arm.matrix_world
        rest = self.rest['pelvis']
        where = self.place(rest.x + pelvis[0], rest.y + pelvis[1], rest.z + pelvis[2])
        m = (world @ pb.matrix).copy()
        m.translation = where
        pb.matrix = world.inverted() @ m
        self.update()
        for bone in ('spine_01', 'spine_02', 'spine_03'):
            self.turn(bone, Quaternion(UP, math.radians(twist / 3)) @ Quaternion(self.right, math.radians(-lean / 3)))
        for bone in ('neck_01', 'head'):
            self.turn(bone, Quaternion(self.right, math.radians(-nod / 2)))

    def legs(self, feet):
        for s, sign in (('l', -1), ('r', 1)):
            side, fwd, lift = feet[s]
            foot = self.arm.pose.bones[f'foot_{s}']
            keep = (self.arm.matrix_world @ foot.matrix).to_quaternion()
            target = self.place(side, fwd, self.rest[f'foot_{s}'].z + lift)
            self.limb(f'thigh_{s}', f'calf_{s}', f'foot_{s}', target, self.forward + self.right * sign * .15)
            now = (self.arm.matrix_world @ foot.matrix).to_quaternion()
            self.turn(f'foot_{s}', keep @ now.inverted())

    def hand(self, s, grip, weight, pole):
        """Leva a mão até `grip`; com peso 0 ela fica onde a pose do tronco a deixou."""
        if weight <= 0:
            return
        shoulder, now = self.at(f'upperarm_{s}'), self.at(f'hand_{s}')
        wrist = grip - (grip - shoulder).normalized() * .09
        self.limb(f'upperarm_{s}', f'lowerarm_{s}', f'hand_{s}', now.lerp(wrist, weight), pole)
        if weight > .5:
            self.aim(f'hand_{s}', f'middle_01_{s}', grip)


jogador = Actor('jogador.glb')
vilao = Actor('vilao.glb')


def curve(keys, t):
    """Interpola [(segundo, valores...)] com entrada e saída suaves."""
    if t <= keys[0][0]:
        return keys[0][1:]
    for a, b in zip(keys, keys[1:]):
        if t <= b[0]:
            k = (t - a[0]) / (b[0] - a[0])
            k = k * k * (3 - 2 * k)
            return tuple(x + (y - x) * k for x, y in zip(a[1:], b[1:]))
    return keys[-1][1:]


def w(keys, t):
    return curve(keys, t)[0]


SIDES = (('l', -1), ('r', 1))
OTHER = {'l': 'r', 'r': 'l'}


def blend(*targets):
    """[(peso, ponto)] -> (ponto médio, peso total até 1)."""
    total = sum(a for a, _ in targets)
    if total <= 0:
        return None, 0
    return sum((p * a for a, p in targets), V()) / total, min(total, 1)


def reach(actor, s, pole, *targets):
    point, amount = blend(*targets)
    if amount:
        actor.hand(s, point, amount, pole)


def on_shoulder(s):
    """Onde a mão `s` do vilão pega o braço do jogador, de frente."""
    o = OTHER[s]
    return jogador.at(f'upperarm_{o}').lerp(jogador.at(f'lowerarm_{o}'), .18) + jogador.forward * .03


def forearm(s, along=.4):
    return vilao.at(f'lowerarm_{s}').lerp(vilao.at(f'hand_{s}'), along)


def chest(sign):
    return vilao.at('spine_03') + vilao.forward * .14 + UP * .04 + jogador.right * sign * .12


# Corpo: (s, y, rumo, quadril lado, frente, altura, inclina, torce, cabeça)
# Pés: (s, lado, frente, altura), em relação à raiz e ao rumo de cada um


# ---------------- 1. empurrão no peito (a primeira)
def peito_hands(t):
    hold = w([(0, 0), (.08, .1), (.33, 1), (1.12, 1), (1.33, .35), (1.5, 0)], t)
    cling = w([(0, 0), (.25, .2), (.5, 1), (1, 1), (1.17, 0)], t)
    push = w([(0, 0), (.95, 0), (1.17, 1), (1.45, 1), (1.75, .35), (2, .15)], t)
    for s, sign in SIDES:
        reach(vilao, s, vilao.right * sign - UP * .8, (hold, on_shoulder(s)))
    for s, sign in SIDES:
        reach(jogador, s, jogador.right * sign - UP * .7, (cling, forearm(OTHER[s])), (push, chest(sign)))


FEET_D = {'l': [(0, -.18, .02, 0), (.17, -.19, .18, .12), (.33, -.20, .26, 0), (1.25, -.20, .26, 0),
                (1.45, -.20, .06, .10), (1.65, -.22, -.12, 0)],
          'r': [(0, .18, -.02, 0), (.33, .22, -.22, 0), (1.58, .22, -.22, 0), (1.75, .22, -.34, .10),
                (2, .24, -.40, 0)]}
PEITO = dict(
    seconds=2.0, hands=peito_hands, middle=.45, vilao_feet=FEET_D,
    vilao=[(0, 1.30, 180, 0, 0, 0, 8, 0, 5), (.33, .80, 180, 0, .08, -.06, 26, 0, 12),
            (.58, .78, 180, .04, .10, -.08, 30, 10, 18), (.83, .76, 180, -.04, .12, -.08, 32, -10, 14),
            (1.08, .78, 180, 0, .06, -.08, 24, 4, 10), (1.33, .92, 180, 0, -.12, -.06, -14, 8, -18),
            (1.58, 1.22, 180, .05, -.14, -.12, -20, 14, -12), (2, 1.45, 180, 0, -.04, -.08, 14, 0, 16)],
    jogador=[(0, 0, 0, 0, 0, 0, 0, 0, 0), (.33, 0, 0, 0, -.08, -.08, -12, 0, -8),
         (.58, 0, 0, -.05, -.12, -.12, -20, -14, -4), (.83, 0, 0, .05, -.12, -.14, -20, 14, -6),
         (1.08, 0, 0, 0, -.06, -.20, 6, 0, 8), (1.33, 0, 0, 0, .16, -.10, 24, 0, 4),
         (1.58, 0, 0, 0, .12, -.08, 16, 0, 0), (2, 0, 0, 0, -.02, -.04, 4, 0, 0)],
    jogador_feet={'l': [(0, -.14, .04, 0), (.83, -.15, .08, 0), (1.08, -.16, .12, 0), (1.2, -.16, .22, .10),
                    (1.33, -.17, .30, 0), (2, -.17, .28, 0)],
              'r': [(0, .14, -.04, 0), (.33, .17, -.26, .08), (.5, .19, -.34, 0)]})


# ---------------- 2. pelo pescoço, joelhada e empurrão
def pescoco_hands(t):
    hold = w([(0, 0), (.33, 1), (1.08, 1), (1.25, .5), (1.45, 0)], t)
    cling = w([(0, 0), (.33, .3), (.5, 1), (1.17, 1), (1.33, 0)], t)
    push = w([(0, 0), (1.2, 0), (1.42, 1), (1.67, 1), (1.92, .35), (2.25, .15)], t)
    for s, sign in SIDES:
        neck = jogador.at('neck_01') + jogador.right * -sign * .065 + UP * .03
        reach(vilao, s, vilao.right * sign - UP * .8, (hold, neck))
    for s, sign in SIDES:
        reach(jogador, s, jogador.right * sign - UP * .7, (cling, forearm(OTHER[s], .65)), (push, chest(sign)))


PESCOCO = dict(
    seconds=2.25, hands=pescoco_hands, middle=.45, vilao_feet=FEET_D,
    vilao=[(0, 1.30, 180, 0, 0, 0, 8, 0, 5), (.33, .82, 180, 0, .06, -.04, 18, 0, 10),
            (.67, .80, 180, .03, .06, -.04, 14, 8, 6), (.92, .80, 180, -.03, .06, -.04, 16, -8, 8),
            (1.17, .84, 180, 0, -.16, -.10, 42, 0, 26), (1.42, .94, 180, 0, -.16, -.08, -8, 6, -14),
            (1.75, 1.28, 180, .05, -.14, -.12, -20, 14, -12), (2.25, 1.50, 180, 0, -.04, -.08, 14, 0, 16)],
    jogador=[(0, 0, 0, 0, 0, 0, 0, 0, 0), (.33, 0, 0, 0, -.04, -.01, -8, 0, -18),
         (.67, 0, 0, -.04, -.04, .02, -12, -10, -24), (.92, 0, 0, 0, -.06, -.04, -14, 8, -18),
         (1.17, 0, 0, -.06, .06, 0, -16, 0, 0), (1.42, 0, 0, 0, .12, -.10, 22, 0, 6),
         (1.67, 0, 0, 0, .12, -.09, 18, 0, 4), (2.25, 0, 0, 0, -.02, -.04, 4, 0, 0)],
    jogador_feet={'l': [(0, -.14, .04, 0), (.33, -.15, .04, .03), (.67, -.15, .02, .05), (.92, -.14, .04, 0),
                    (1.33, -.14, .04, 0), (1.5, -.16, .28, 0)],
              'r': [(0, .14, -.04, 0), (.67, .16, -.10, .05), (.92, .14, -.30, .06), (1.17, .09, .24, .50),
                    (1.42, .18, -.30, .05), (1.58, .19, -.34, 0)]})


# ---------------- 3. abaixa e empurra com o ombro
def ombro_hands(t):
    hold = w([(0, 0), (.33, 1), (.9, 1), (1.1, 0)], t)
    flail = w([(0, 0), (1.1, 0), (1.35, 1), (1.7, 1), (2, .2)], t)
    cling = w([(0, 0), (.33, .5), (.5, 1), (.7, 1), (.9, 0)], t)
    ram = w([(0, 0), (.8, 0), (1.05, 1), (1.3, 1), (1.6, 0)], t)
    for s, sign in SIDES:
        wide = vilao.place(sign * .75, .10, 1.55)
        reach(vilao, s, vilao.right * sign - UP * .8, (hold, on_shoulder(s)), (flail, wide))
    for s, sign in SIDES:
        belly = vilao.at('spine_01') + vilao.forward * .08 + jogador.right * sign * .22
        reach(jogador, s, jogador.right * sign - UP * .3, (cling, forearm(OTHER[s])), (ram, belly))


OMBRO = dict(
    seconds=2.0, hands=ombro_hands, middle=.7, vilao_feet=FEET_D,
    vilao=[(0, 1.30, 180, 0, 0, 0, 8, 0, 5), (.33, .80, 180, 0, .08, -.06, 26, 0, 12),
            (.75, .78, 180, -.03, .10, -.08, 30, -8, 16), (1.08, .92, 180, 0, -.06, -.04, 26, 0, 6),
            (1.33, 1.24, 180, 0, -.18, -.08, 6, 0, 16), (1.6, 1.55, 180, .04, -.18, -.12, -14, 10, -10),
            (2, 1.72, 180, 0, -.04, -.08, 14, 0, 16)],
    jogador=[(0, 0, 0, 0, 0, 0, 0, 0, 0), (.33, 0, 0, 0, -.08, -.08, -12, 0, -8),
         (.67, 0, 0, 0, -.06, -.18, 4, 10, 0), (.92, 0, 0, 0, -.04, -.38, 42, 24, -20),
         (1.17, .34, 0, 0, .14, -.30, 46, 20, -24), (1.42, .48, 0, 0, .08, -.22, 34, 8, -14),
         (2, .42, 0, 0, -.02, -.05, 6, 0, 0)],
    jogador_feet={'l': [(0, -.14, .04, 0), (.67, -.16, .14, 0), (1.17, -.16, .16, 0), (1.35, -.16, .24, .08),
                    (1.55, -.16, .14, 0)],
              'r': [(0, .14, -.04, 0), (.33, .17, -.26, .08), (.5, .19, -.34, 0), (.92, .2, -.42, 0),
                    (1.17, .2, -.58, 0), (1.5, .2, -.40, .08), (1.75, .18, -.22, 0)]})


# ---------------- 4. por trás: cotovelada, giro e empurrão
def costas_hands(t):
    hold = w([(0, 0), (.17, .1), (.42, 1), (1.0, 1), (1.17, .45), (1.33, 0)], t)
    cling = w([(0, 0), (.33, .2), (.5, 1), (.83, 1), (1.0, 0)], t)
    elbow = w([(0, 0), (.75, 0), (.92, 1), (1.17, 1), (1.42, 0)], t)
    push = w([(0, 0), (1.42, 0), (1.67, 1), (1.92, 1), (2.17, .35), (2.5, .15)], t)
    for s, sign in SIDES:
        # os braços cruzam na frente do peito do jogador, um um pouco acima do outro
        around = jogador.at('spine_03') + jogador.forward * .17 - jogador.right * sign * .13 - UP * (.08 if s == 'r' else 0)
        reach(vilao, s, vilao.right * sign - UP * .3, (hold, around))
    strike = jogador.place(*curve([(.75, .10, .32, 1.30), (.92, .10, .34, 1.30), (1.08, .24, -.02, 1.20)], t))
    for s, sign in SIDES:
        grips = [(cling, forearm(s, .35)), (push, chest(sign))]
        pole = jogador.right * sign - UP * .7
        if s == 'r':
            grips.append((elbow, strike))
            pole = pole.lerp(-jogador.forward + jogador.right * .4, elbow)
        else:
            grips.append((elbow, forearm('l', .5)))
        reach(jogador, s, pole, *grips)


COSTAS = dict(
    seconds=2.5, hands=costas_hands, middle=-.2,
    vilao=[(0, -1.35, 0, 0, 0, 0, 8, 0, 5), (.42, -.44, 0, 0, .04, -.04, 18, 0, 20),
            (.75, -.43, 0, .04, .02, -.04, 10, 10, 16), (1.0, -.43, 0, -.04, .04, -.05, 16, -8, 18),
            (1.17, -.50, 0, 0, -.14, -.12, 36, -16, 24), (1.5, -.56, 0, 0, -.08, -.08, 20, 0, 10),
            (1.75, -.68, 0, 0, -.12, -.06, -14, 0, -18), (2.08, -1.02, 0, .05, -.14, -.12, -20, 14, -12),
            (2.5, -1.22, 0, 0, -.04, -.08, 14, 0, 16)],
    vilao_feet={'l': [(0, -.18, .02, 0), (.17, -.19, .2, .12), (.42, -.24, .14, 0), (1.75, -.24, .14, 0),
                       (1.92, -.24, -.08, .10), (2.08, -.22, -.14, 0)],
                 'r': [(0, .18, -.02, 0), (.25, .2, -.1, .10), (.42, .26, -.24, 0), (2.08, .26, -.24, 0),
                       (2.25, .24, -.36, .10), (2.42, .24, -.40, 0)]},
    jogador=[(0, 0, 0, 0, 0, 0, 0, 0, 0), (.42, 0, 0, 0, .06, -.08, 8, 0, 0),
         (.67, 0, 0, .06, .02, -.14, 18, 14, 10), (.83, 0, 0, -.06, .04, -.14, 16, -6, -10),
         (1.08, .02, 0, 0, -.06, -.12, 6, -34, -14), (1.25, .16, 20, 0, .02, -.12, 14, -10, 0),
         (1.5, .36, 165, 0, -.02, -.14, 6, 0, 4), (1.75, .28, 180, 0, .18, -.10, 24, 0, 4),
         (2.0, .28, 180, 0, .12, -.08, 16, 0, 0), (2.5, .30, 180, 0, -.02, -.04, 4, 0, 0)],
    jogador_feet={'l': [(0, -.14, .04, 0), (.42, -.2, .08, 0), (1.17, -.2, .08, 0), (1.33, -.16, .06, .10),
                    (1.5, -.16, .14, 0), (1.62, -.17, .26, .06), (1.75, -.17, .30, 0)],
              'r': [(0, .14, -.04, 0), (.42, .2, -.08, 0), (1.25, .2, -.08, 0), (1.42, .2, -.2, .12),
                    (1.58, .19, -.32, 0)]})

# ---------------- 5. por trás, braço no pescoço: pisão, abaixa, gira e empurra
def mata_leao_hands(t):
    hold = w([(0, 0), (.17, .1), (.42, 1), (1.08, 1), (1.3, 0)], t)
    cling = w([(0, 0), (.33, .3), (.5, 1), (1.08, 1), (1.25, 0)], t)
    push = w([(0, 0), (1.42, 0), (1.67, 1), (1.75, 1), (2.1, .3), (2.5, .15)], t)
    neck = jogador.at('neck_01') + jogador.forward * .12 - jogador.right * .12
    shoulder = jogador.at('upperarm_l') + jogador.forward * .06 + UP * .02
    reach(vilao, 'r', vilao.right * .6 - UP, (hold, neck))
    reach(vilao, 'l', -vilao.right - UP * .5, (hold, shoulder))
    for s, sign in SIDES:
        reach(jogador, s, jogador.right * sign - UP * .8, (cling, forearm('r', .35 if s == 'r' else .6)), (push, chest(sign)))


BACK_FEET_D = {'l': [(0, -.18, .02, 0), (.17, -.19, .2, .12), (.42, -.24, .14, 0), (1.75, -.24, .14, 0),
                     (1.92, -.24, -.08, .10), (2.08, -.22, -.14, 0)],
               'r': [(0, .18, -.02, 0), (.25, .2, -.1, .10), (.42, .26, -.24, 0), (2.08, .26, -.24, 0),
                     (2.25, .24, -.36, .10), (2.42, .24, -.40, 0)]}
MATA_LEAO = dict(
    seconds=2.5, release=1.75, hands=mata_leao_hands, middle=-.2, vilao_feet=BACK_FEET_D,
    vilao=[(0, -1.0, 0, 0, 0, 0, 8, 0, 5), (.42, -.42, 0, 0, .04, -.04, 16, 0, 16),
            (.75, -.43, 0, .03, 0, -.04, 6, 8, 10), (.92, -.44, 0, 0, .06, -.12, 30, 0, 26),
            (1.25, -.55, 0, 0, -.06, -.08, 16, 0, 8), (1.6, -.68, 0, 0, -.12, -.06, -14, 0, -18),
            (2.0, -1.02, 0, .05, -.14, -.12, -20, 14, -12), (2.5, -1.2, 0, 0, -.04, -.08, 14, 0, 16)],
    jogador=[(0, 0, 0, 0, 0, 0, 0, 0, 0), (.42, 0, 0, 0, -.02, -.03, -10, 0, -16),
         (.75, 0, 0, -.05, -.02, -.05, -12, -14, -14), (.92, 0, 0, .04, 0, -.08, 8, 10, 0),
         (1.2, .06, 0, -.04, .04, -.32, 34, -10, 8), (1.42, .28, 70, 0, .02, -.24, 24, 0, 0),
         (1.58, .34, 180, 0, 0, -.14, 6, 0, 4), (1.75, .26, 180, 0, .18, -.10, 24, 0, 4),
         (2.0, .26, 180, 0, .12, -.08, 16, 0, 0), (2.5, .28, 180, 0, -.02, -.04, 4, 0, 0)],
    jogador_feet={'l': [(0, -.14, .04, 0), (.42, -.2, .06, 0), (1.25, -.2, .06, 0), (1.42, -.16, .06, .10),
                    (1.58, -.17, .2, .06), (1.75, -.17, .30, 0)],
              'r': [(0, .14, -.04, 0), (.67, .2, -.02, 0), (.83, .16, -.18, .34), (.96, .14, -.28, 0),
                    (1.33, .2, -.1, .10), (1.58, .19, -.32, 0)]})


# ---------------- 6. por trás, pelos ombros: gira varrendo o braço e empurra
def giro_hands(t):
    hold = w([(0, 0), (.17, .1), (.42, 1), (.92, 1), (1.12, 0)], t)
    flail = w([(0, 0), (1.0, 0), (1.2, 1), (1.42, 1), (1.67, 0)], t)
    tug = w([(0, 0), (.42, .3), (.58, 1), (.75, 1), (.9, 0)], t)
    sweep = w([(0, 0), (.83, 0), (1.0, 1), (1.25, 1), (1.45, 0)], t)
    push = w([(0, 0), (1.33, 0), (1.62, 1), (1.75, 1), (2.1, .3), (2.5, .15)], t)
    for s, sign in SIDES:
        top = jogador.at(f'upperarm_{s}') + UP * .04 - jogador.forward * .02
        wide = vilao.place(sign * .7, .15, 1.5)
        reach(vilao, s, vilao.right * sign - UP * .8, (hold, top), (flail, wide))
    for s, sign in SIDES:
        grips = [(tug, vilao.at(f'hand_{s}')), (push, chest(sign))]
        pole = jogador.right * sign - UP * .7
        if s == 'r':
            # o braço direito aberto, varrendo por cima dos braços dele
            grips.append((sweep, jogador.place(.72, .12, 1.52)))
        reach(jogador, s, pole, *grips)


GIRO = dict(
    seconds=2.5, release=1.75, hands=giro_hands, middle=-.2, vilao_feet=BACK_FEET_D,
    vilao=[(0, -1.0, 0, 0, 0, 0, 8, 0, 5), (.42, -.50, 0, 0, .04, -.04, 20, 0, 12),
            (.67, -.50, 0, .04, .02, -.04, 16, 10, 10), (.92, -.50, 0, -.03, .02, -.04, 18, -8, 10),
            (1.17, -.58, 0, -.06, -.08, -.08, 2, -30, -4), (1.45, -.64, 0, 0, -.08, -.08, 12, -8, 6),
            (1.72, -.72, 0, 0, -.12, -.06, -14, 0, -18), (2.08, -1.04, 0, .05, -.14, -.12, -20, 14, -12),
            (2.5, -1.2, 0, 0, -.04, -.08, 14, 0, 16)],
    jogador=[(0, 0, 0, 0, 0, 0, 0, 0, 0), (.42, 0, 0, 0, .02, -.08, 8, 0, 6),
         (.67, 0, 0, 0, .08, -.12, 22, 8, 8), (.92, 0, 0, 0, .04, -.14, 14, 24, 0),
         (1.08, .04, -60, 0, 0, -.12, 6, -18, 0), (1.25, .14, -150, 0, 0, -.12, 4, -24, 0),
         (1.45, .30, -180, 0, 0, -.14, 8, 0, 4), (1.72, .26, -180, 0, .18, -.10, 24, 0, 4),
         (2.0, .26, -180, 0, .12, -.08, 16, 0, 0), (2.5, .28, -180, 0, -.02, -.04, 4, 0, 0)],
    jogador_feet={'l': [(0, -.14, .04, 0), (.42, -.2, .1, 0), (.92, -.2, .1, 0), (1.08, -.18, .06, .12),
                    (1.25, -.16, .14, 0), (1.45, -.17, .26, .06), (1.72, -.17, .30, 0)],
              'r': [(0, .14, -.04, 0), (.42, .2, -.14, 0), (1.17, .2, -.14, 0), (1.33, .2, -.22, .12),
                    (1.5, .19, -.32, 0)]})

VARIANTS = {'peito': PEITO, 'pescoco': PESCOCO, 'ombro': OMBRO, 'costas': COSTAS, 'mata_leao': MATA_LEAO,
            'giro': GIRO}
BACK = ('costas', 'mata_leao', 'giro')
# o segundo, na conta de cada variação, em que o empurrão sai: no jogo, sempre no fim da luta
for _name, _release in (('peito', 1.45), ('pescoco', 1.7), ('ombro', 1.35), ('costas', 1.9)):
    VARIANTS[_name]['release'] = _release
FRONT_VIEWS = {'lado': (270, 4), '45': (315, 8), 'ombro_do_jogador': (205, 14)}
BACK_VIEWS = {'lado': (270, 4), 'frente': (335, 8), 'costas': (215, 14)}


def smooth(a, b, t):
    k = min(max((t - a) / (b - a), 0), 1)
    return k * k * (3 - 2 * k)


def pose(label, t):
    """A pose no segundo `t` do jogo: 0 é o agarrão, com o jogador na origem olhando para +Y."""
    variant = VARIANTS[label]
    behind = label in BACK
    release = variant['release']
    u = t * release / STRUGGLE if t <= STRUGGLE else release + t - STRUGGLE
    for actor, name in ((vilao, 'vilao'), (jogador, 'jogador')):
        y, heading, px, py, pz, lean, twist, nod = curve(variant[name], u)
        feet = {s: curve(k, u) for s, k in variant[f'{name}_feet'].items()}
        if name == 'jogador':
            # recua com o empurrão, até onde as regras o deixam
            k = smooth(1.05, STRUGGLE, t)
            end = variant['jogador'][-1][1]
            y += k * ((SHOVED if behind else -SHOVED) - end)
            lifts = {'l': math.sin(math.pi * min(k * 2, 1)), 'r': math.sin(math.pi * max(k * 2 - 1, 0))}
        else:
            # o primeiro passo sai de onde ele alcança; depois do tranco ele volta a essa distância
            start = -CATCH if behind else CATCH
            y += (start - variant['vilao'][0][1]) * (1 - smooth(0, .3, t))
            k = smooth(2.1, 3.0, t)
            y += k * (start - y)
            lifts = {'l': math.sin(math.pi * min(k * 2, 1)), 'r': math.sin(math.pi * max(k * 2 - 1, 0))}
        feet = {s: (v[0], v[1], v[2] + .07 * max(lifts[s], 0)) for s, v in feet.items()}
        actor.reset(y, heading)
        actor.torso((px, py, pz), lean, twist, nod)
        actor.legs(feet)
    variant['hands'](u)


def sample(actor, names):
    """A pose como o personagem.py a grava: o giro de cada osso desde o repouso, em eixos do mundo, e onde está o quadril."""
    world = actor.arm.matrix_world
    turns = [(world @ actor.arm.pose.bones[n].matrix).to_quaternion()
             @ actor.arm.data.bones[n].matrix_local.to_quaternion().inverted() for n in names]
    return [tuple(q) for q in turns], tuple(actor.at('pelvis'))


def length(name):
    return STRUGGLE if name == 'jogador' else STAGGER_SHOWN


if out is None:
    data = {}
    for actor, name in ((jogador, 'jogador'), (vilao, 'vilao')):
        names = [b.name for b in actor.arm.data.bones]
        data[f'{name}|ossos'] = np.array(names)
        for label in VARIANTS:
            frames = []
            for i in range(round(length(name) * FPS) + 1):
                pose(label, i / FPS)
                frames.append(sample(actor, names))
            data[f'{name}|{label}|giros'] = np.array([f[0] for f in frames], dtype=np.float32)
            data[f'{name}|{label}|quadril'] = np.array([f[1] for f in frames], dtype=np.float32)
    np.savez_compressed(os.path.join(here, 'movimentos_agarrao.npz'), **data)
    print('PRONTO movimentos_agarrao.npz')
    sys.exit(0)


# ---------------------------------------------------------------- fotos
floor = bpy.data.meshes.new('chao')
floor.from_pydata([(-3, -3, -.012), (3, -3, -.012), (3, 3, -.012), (-3, 3, -.012)], [], [(0, 1, 2, 3)])
scene.collection.objects.link(bpy.data.objects.new('chao', floor))
scene.render.engine = 'BLENDER_WORKBENCH'
scene.view_settings.view_transform = 'Standard'
shading = scene.display.shading
shading.light, shading.color_type = 'STUDIO', 'TEXTURE'
shading.show_specular_highlight = False
scene.display.render_aa = '5'
world = bpy.data.worlds.new('w')
world.color = (.35, .36, .38)
scene.world = world
camera = bpy.data.cameras.new('c')
camera.type, camera.ortho_scale = 'ORTHO', 3.3
eye = bpy.data.objects.new('c', camera)
scene.collection.objects.link(eye)
scene.camera = eye


def look(degrees, tall, middle_y):
    """0 é a câmera em +Y (na frente do jogador, no começo); 270, de lado, com o jogador à esquerda na foto."""
    a = math.radians(degrees)
    middle = V((0, middle_y, 1.08))
    offset = V((math.sin(a), math.cos(a), 0)) * 6 + UP * (6 * math.tan(math.radians(tall)))
    eye.location = middle + offset
    eye.rotation_euler = (-offset).to_track_quat('-Z', 'Y').to_euler()


def load(path):
    image = bpy.data.images.load(path)
    w_, h = image.size
    pixels = np.array(image.pixels[:], dtype=np.float32).reshape(h, w_, 4)
    bpy.data.images.remove(image)
    return pixels


scene.render.resolution_x, scene.render.resolution_y = 480, 480
for label in wanted or VARIANTS:
    variant = VARIANTS[label]
    count = round(STAGGER_SHOWN * FPS)
    for view, (degrees, tall) in (BACK_VIEWS if label in BACK else FRONT_VIEWS).items():
        frames = os.path.join(out, label, 'quadros', view)
        os.makedirs(frames, exist_ok=True)
        look(degrees, tall, variant['middle'])
        for i in range(count):
            pose(label, i / FPS)
            scene.render.filepath = os.path.join(frames, f'{i:02}.png')
            bpy.ops.render.render(write_still=True)
        tiles = [load(os.path.join(frames, f'{round(k * (count - 1) / 7):02}.png')) for k in range(8)]
        sheet = np.vstack([np.hstack(tiles[4:]), np.hstack(tiles[:4])])
        image = bpy.data.images.new(view, sheet.shape[1], sheet.shape[0], alpha=True)
        image.pixels = sheet.ravel()
        image.filepath_raw, image.file_format = os.path.join(out, label, f'tira_{view}.png'), 'PNG'
        image.save()
        bpy.data.images.remove(image)
print('PRONTO', out)
