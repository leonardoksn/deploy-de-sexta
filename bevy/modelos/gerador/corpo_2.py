"""O corpo da forma 2, feito só de código pelas medidas do desenho que o dono do projeto aprovou.

As medidas são os pixels daquele desenho: de frente, `x` a partir do meio do corpo; de lado, `side`; `y` desce a partir do
alto. `at` leva isso a metros. Do desenho só saíram medidas e tons; nenhum pixel dele está nas texturas daqui.
Usa os ossos da forma 1, com outros lugares, e os passos dela, com os pés nos mesmos pontos do chão."""

import math

import bmesh
import bpy
import numpy as np
from mathutils import Quaternion, Vector as V
from PIL import Image, ImageDraw

from materia import GLOW, encoded, few_colours, linear, painted, picture
from vilao_base import *

PIXEL, SOLE, AXIS = .00408, 775, 690
# O comprimento do pano, do antebraço e da cintura até a barra, e em que ponto do antebraço ele se prende.
LONG, SKIRT, HELD_AT = 1.98, 1.90, .42


def at(x, side, y):
    """Um ponto do lado direito dele, do desenho para metros."""
    return V((x * PIXEL, (AXIS - side) * PIXEL, (SOLE - y) * PIXEL))


# ---------------------------------------------------------------- os passos da forma 1, antes de o esqueleto mudar

old_steps = {name: sampled(name) for name in ('parado', 'andando', 'correndo')}


def seen(frame):
    for n in HUMAN:
        pose[n].matrix_basis = frame[n]
    update()
    return {n: pose[n].matrix.copy() for n in HUMAN}


OLD = seen(old_steps['parado'][0])
old_steps = {name: [seen(frame) for frame in old_steps[name]] for name in ('andando', 'correndo')}
OLD_HIP = OLD['thigh_l'].translation.z
# Do tornozelo à junta dos dedos, na forma 1: é por ela que se sabe onde o pé pisa.
OLD_BALL = {s: OLD[f'ball_{s}'].translation - OLD[f'foot_{s}'].translation for s, _ in SIDES}

# ---------------------------------------------------------------- os ossos

MIDDLE = {'pelvis': at(0, 692, 334), 'spine_01': at(0, 688, 312), 'spine_02': at(0, 685, 278), 'spine_03': at(0, 682, 240),
          'neck_01': at(0, 675, 152), 'head': at(0, 646, 98)}
FINGERS = {'thumb': ((.68, .27, 1.50), (.590, .35, 1.38), (.575, .37, 1.31), (.565, .38, 1.15)),
           'index': ((.78, .34, 1.46), (.860, .47, 1.31), (.865, .50, 1.22), (.780, .47, 1.06)),
           'middle': ((.80, .28, 1.43), (.885, .36, 1.25), (.875, .37, 1.15), (.790, .37, .95)),
           'ring': ((.785, .21, 1.42), (.860, .25, 1.24), (.850, .26, 1.15), (.765, .26, .96))}
# As mãos, um pouco menores que as medidas.
WRIST, SMALLER = V((.690, .19, 1.640)), .90
FINGERS = {n: tuple(tuple(WRIST.lerp(V(j), SMALLER)) for j in joints) for n, joints in FINGERS.items()}
RIGHT = {'clavicle': V((.05, -.02, 2.47)), 'upperarm': V((.250, -.03, 2.425)), 'lowerarm': V((.470, -.09, 2.080)),
         'hand': V((.690, .19, 1.640)), 'thigh': at(26, 690, 345), 'calf': at(50, 650, 537), 'foot': at(62, 702, 642),
         'ball': at(66, 688, 757)}
for finger, joints in FINGERS.items():
    for i, joint in enumerate(joints[:3]):
        RIGHT[f'{finger}_0{i + 1}'] = V(joint)
for i in (1, 2, 3):
    RIGHT[f'pinky_0{i}'] = RIGHT[f'ring_0{i}'] + V((-.01, -.03, .01))
# A ponta de cada garra, por mão.
TIPS = {s: [V((sign * joints[3][0], *joints[3][1:])) for joints in FINGERS.values()] for s, sign in SIDES}
PLACE = dict(MIDDLE)
for s, sign in SIDES:
    PLACE |= {f'{n}_{s}': V((sign * p.x, p.y, p.z)) for n, p in RIGHT.items()}
for n in HUMAN:
    pose[n].matrix_basis.identity()
bpy.context.view_layer.objects.active = arm
bpy.ops.object.mode_set(mode='EDIT')
for bone in arm.data.edit_bones:
    bone.use_connect = False
for bone in arm.data.edit_bones:
    moved = PLACE[bone.name] - bone.head
    bone.head, bone.tail = bone.head + moved, bone.tail + moved
bpy.ops.object.mode_set(mode='OBJECT')
REST = {b.name: b.head_local.copy() for b in arm.data.bones}
HIP, BACK, AT = REST['pelvis'].z, REST['pelvis'].y, REST['pelvis']
LEG = REST['thigh_l'].z / OLD_HIP
NEW_BALL = {s: REST[f'ball_{s}'] - REST[f'foot_{s}'] for s, _ in SIDES}

# ---------------------------------------------------------------- a textura: um retalho por face, em blocos irregulares

SIZE, TEXEL = 256, .0185
RAMPS = {
    # Mais escura que no desenho: a lanterna do jogo clareia e amarela.
    'pele': ((9, 7, 10), (26, 20, 27), (48, 39, 47), (74, 62, 71), (102, 88, 97)),
    'osso': ((38, 33, 34), (92, 86, 83), (150, 138, 127), (190, 179, 164), (220, 211, 198)),
    'garra': ((52, 44, 40), (92, 81, 71), (130, 118, 102), (166, 153, 134), (196, 185, 165)),
    'casco': ((22, 19, 19), (38, 33, 32), (56, 49, 46), (74, 65, 60), (92, 82, 75)),
    'breu': ((9, 3, 5), (16, 4, 7), (26, 6, 10), (40, 8, 12), (52, 9, 14)),
}
# O rosto e as canelas têm mais luz própria: sem ela a fenda e os cascos pareciam soltos no escuro.
OWN = {'pele': SKIN, 'rosto': .034, 'canela': .034, 'casco': .016, 'labio': .034, 'mao': HAND, 'osso': HORN, 'garra': HAND, 'breu': 0}
SUN = V((.18, .62, .76)).normalized()
rng = np.random.default_rng(29)
colour = np.zeros((SIZE, SIZE, 3), np.float32)
own_light = np.zeros((SIZE, SIZE), np.float32)
faces = []  # (cantos, material, tom, quanto do tom vem da luz, riscas)


def patch(corners, stuff, tone, shade=.30, streaks=0.0):
    faces.append(([V(c) for c in corners], stuff, tone, shade, streaks))


def mosaic(h, w):
    """Blocos de um a três pontos, sem grade certa."""
    coarse = rng.random((h // 2 + 3, w // 2 + 3))
    rows, columns = np.mgrid[0:h, 0:w]
    rows = (rows + rng.integers(0, 2, (h, w))) // 2
    columns = (columns + rng.integers(0, 2, (h, w))) // 2
    return coarse[rows, columns] * .86 + rng.random((h, w)) * .14


def bake():
    """Pinta cada face num canto da folha, e devolve os pontos dela na folha."""
    sizes = []
    for corners, *_ in faces:
        a, b, c = corners[:3]
        d = corners[3] if len(corners) == 4 else c
        w = max((b - a).length, (c - d).length)
        h = max((c - b).length, (d - a).length)
        sizes.append((max(2, round(h / TEXEL)), max(2, round(w / TEXEL))))
    x = y = shelf = 0
    spots = [None] * len(faces)
    for i in sorted(range(len(faces)), key=lambda i: -sizes[i][0]):
        h, w = sizes[i]
        if x + w > SIZE:
            x, y, shelf = 0, y + shelf, 0
        assert y + h <= SIZE, 'a folha da pele encheu'
        shelf = max(shelf, h)
        corners, stuff, tone, shade, streaks = faces[i]
        a, b, c = (np.array(p) for p in corners[:3])
        d = np.array(corners[3]) if len(corners) == 4 else c
        u, v = np.meshgrid((np.arange(w) + .5) / w, (np.arange(h) + .5) / h)
        u, v = u[..., None], v[..., None]
        p = (a * (1 - u) + b * u) * (1 - v) + (d * (1 - u) + c * u) * v
        normal = (corners[1] - corners[0]).cross(corners[-1] - corners[0]).normalized()
        facing = normal.dot(V((SUN.x * (1 if a[0] >= 0 else -1), SUN.y, SUN.z)))
        if callable(tone):
            tone = tone(p)
        value = tone + shade * facing + (mosaic(h, w) - .5) * .44
        if streaks:
            value = value - streaks * (np.sin(p[..., 0] * 118 + p[..., 2] * 7) > .25)
        ramp = np.array(RAMPS['pele' if stuff in ('mao', 'rosto', 'canela', 'labio') else stuff], np.float32) / 255
        k = np.clip(value, 0, .999) * (len(ramp) - 1)
        low = k.astype(int)
        colour[y:y + h, x:x + w] = ramp[low] + (ramp[np.minimum(low + 1, len(ramp) - 1)] - ramp[low]) * (k - low)[..., None]
        own_light[y:y + h, x:x + w] = OWN[stuff]
        e = .04
        box = [(x + e, y + e), (x + w - e, y + e), (x + w - e, y + h - e), (x + e, y + h - e)][:len(corners)]
        spots[i] = [(px / SIZE, 1 - py / SIZE) for px, py in box]
        x += w
    print('FOLHA', y + shelf, 'de', SIZE)
    return spots


# ---------------------------------------------------------------- a malha

points, held = [], []  # os cantos, e de que ossos cada um é
panels = []


def add(p, weights):
    points.append(V(p))
    held.append(weights)
    return len(points) - 1


def panel(ring, stuff, tone, shade=.30, streaks=0.0):
    panels.append(tuple(ring))
    patch([points[i] for i in ring], stuff, tone, shade, streaks)


def loft(rings, stuff, tones, shade=.24, streaks=None, closed=(True, True)):
    """Liga anéis de pontos já postos. `tones` é o tom de cada trecho."""
    for i, (a, b) in enumerate(zip(rings, rings[1:])):
        n = len(a)
        kind = stuff[i] if isinstance(stuff, (list, tuple)) else stuff
        tone = tones[i] if isinstance(tones, (list, tuple)) else tones
        for k in range(n):
            m = (k + 1) % n
            ring = [a[k], a[m], b[m], b[k]]
            if (points[ring[2]] - points[ring[3]]).length < 1e-5:
                ring = ring[:3]
            panel(ring, kind, tone(k) if callable(tone) and tone.__name__ == 'by_side' else tone, shade, streaks[i] if streaks else 0)
    for ring, wanted in ((rings[0][::-1], closed[0]), (rings[-1], closed[1])):
        if wanted and (points[ring[0]] - points[ring[1]]).length > 1e-5:
            middle = add(sum((points[i] for i in ring), V()) / len(ring), held[ring[0]])
            for a, b in zip(ring, ring[1:] + ring[:1]):
                panel((a, b, middle), stuff[-1] if isinstance(stuff, (list, tuple)) else stuff, tones[-1] if isinstance(tones, (list, tuple)) else tones, shade)


def tube(line, sides=5, ahead=(0, 1, 0), start=0.0, fat=1.0):
    """Os anéis de um membro. `line` é (ponto, meia largura, meia fundura, pesos); o primeiro canto olha para `ahead`."""
    rings = []
    for i, (p, wide, deep, weights) in enumerate(line):
        p = V(p)
        way = (V(line[min(i + 1, len(line) - 1)][0]) - V(line[max(i - 1, 0)][0])).normalized()
        front = V(ahead) - way * V(ahead).dot(way)
        front.normalize()
        aside = way.cross(front)
        ring = []
        for k in range(sides):
            a = math.tau * k / sides + start
            ring.append(add(p + front * math.cos(a) * deep * fat + aside * math.sin(a) * wide * fat, weights))
        rings.append(ring)
    return rings


def both(build):
    """O mesmo dos dois lados: `build` faz o direito, e o esquerdo é o espelho."""
    first, first_panel = len(points), len(panels)
    build()
    last, last_panel = len(points), len(panels)
    for i in range(first, last):
        add((-points[i].x, points[i].y, points[i].z), {(f'{n[:-2]}_l' if n.endswith('_r') else n): w for n, w in held[i].items()})
    for i in range(first_panel, last_panel):
        ring = [k + last - first for k in panels[i][::-1]]
        _, stuff, tone, shade, streaks = faces[i]
        panel(ring, stuff, tone, shade, streaks)


# --- o tronco: peito em quilha, cintura de vespa. (y, frente, costas, meia largura, ossos)
TRUNK = [
    (340, 652, 724, 34, {'pelvis': 1}),
    (318, 653, 722, 35, {'pelvis': .7, 'spine_01': .3}),
    (300, 657, 716, 29, {'pelvis': .3, 'spine_01': .7}),
    (280, 662, 709, 21, {'spine_01': .5, 'spine_02': .5}),
    (262, 654, 711, 25, {'spine_02': .8, 'spine_03': .2}),
    (240, 645, 717, 37, {'spine_02': .4, 'spine_03': .6}),
    (216, 634, 721, 45, {'spine_03': 1}),
    (194, 631, 722, 50, {'spine_03': 1}),
    (176, 642, 720, 57, {'spine_03': 1}),
    (162, 649, 716, 56, {'spine_03': 1}),
    (150, 655, 705, 38, {'spine_03': .8, 'neck_01': .2}),
    (138, 655, 692, 22, {'spine_03': .4, 'neck_01': .6}),
]
trunk = []
for y, front, back, half, weights in TRUNK:
    middle, deep = (front + back) / 2, (back - front) / 2
    shape = [(0, front), (.52, front + deep * .34), (.98, middle - deep * .10), (.80, middle + deep * .62), (.30, back - deep * .06)]
    ring = [at(x * half, side, y) for x, side in shape]
    ring += [V((-p.x, p.y, p.z)) for p in ring[::-1][:-1]]
    sway = []
    for p in ring:
        wide = min(1, abs(p.x) / (55 * PIXEL))
        w = dict(weights)
        if y < 200 and wide > .5:
            s = 'r' if p.x > 0 else 'l'
            part_ = .55 * (wide - .5) * 2
            w = {n: v * (1 - part_) for n, v in w.items()} | {f'clavicle_{s}': part_}
        sway.append(add(p, w))
    trunk.append(sway)


def of_the_trunk(level):
    """O peito é claro, os flancos e a axila são quase pretos."""
    def tone(p):
        x, y = np.abs(p[..., 0]), p[..., 1]
        flank = np.clip((x - .085) / .10, 0, 1) * np.clip(1 - np.abs(p[..., 2] - 2.24) / .30, 0, 1)
        return level - .34 * flank
    return tone


loft(trunk, 'pele', [of_the_trunk(t) for t in (.30, .40, .46, .40, .36, .38, .43, .48, .52, .50, .40)], .20,
     [0, 0, .03, .08, .14, .20, .22, .22, .16, .10, .04], (False, False))
# --- o pescoço, comprido e curvado para a frente
NECK = [(154, 676, 24, 29, {'spine_03': .6, 'neck_01': .4}), (138, 667, 18, 21, {'neck_01': 1}), (120, 655, 15, 18, {'neck_01': .7, 'head': .3}),
        (102, 645, 15, 17, {'neck_01': .2, 'head': .8}), (82, 639, 14, 17, {'head': 1})]
neck = [[add(at(half * math.sin(math.tau * k / 6), side - deep * math.cos(math.tau * k / 6), y), w) for k in range(6)]
        for y, side, deep, half, w in NECK]
loft(neck, 'rosto', [.36, .28, .24, .22], .22, closed=(False, False))
# --- a cabeça em cunha: (meia largura, lado, altura)
HEAD = {'top': (0, 624, 36), 'crown': (0, 648, 38), 'top_side': (17, 626, 38), 'crown_side': (16, 650, 42), 'nape': (0, 657, 74), 'under_nape': (0, 650, 104), 'brow': (0, 604, 56), 'ridge': (0, 589, 94),
        'chin': (0, 598, 143), 'throat': (0, 624, 121), 'temple': (30, 630, 55), 'temple_back': (24, 652, 60), 'cheek': (22, 612, 92),
        'cheek_back': (18, 643, 96), 'jaw': (10, 607, 122), 'jaw_back': (13, 633, 118)}
SKULL = [(('top', 'crown', 'crown_side', 'top_side'), .50), (('top_side', 'crown_side', 'temple_back', 'temple'), .48),
         (('top', 'top_side', 'brow'), .62), (('top_side', 'temple', 'brow'), .62), (('brow', 'temple', 'cheek', 'ridge'), .60),
         (('ridge', 'cheek', 'jaw', 'chin'), .48), (('temple', 'temple_back', 'cheek_back', 'cheek'), .34), (('cheek', 'cheek_back', 'jaw_back', 'jaw'), .22),
         (('jaw', 'jaw_back', 'throat', 'chin'), .10), (('crown', 'nape', 'temple_back', 'crown_side'), .36), (('nape', 'under_nape', 'cheek_back', 'temple_back'), .22),
         (('under_nape', 'throat', 'jaw_back', 'cheek_back'), .12)]


def skull():
    spot = {n: add(at(x, side, y), {'head': 1}) for n, (x, side, y) in HEAD.items()}
    for ring, tone in SKULL:
        panel([spot[n] for n in ring], 'rosto', tone, .20)


both(skull)


# --- os chifres: arco largo, para fora e para baixo, em poucos trechos retos
def horns():
    line = [((14, 642, 54), 15), ((34, 655, 33), 15.5), ((63, 678, 28), 14.5), ((101, 701, 64), 12.5), ((100, 709, 112), 10), ((106, 713, 152), 7),
            ((128, 711, 206), .3)]
    rings = tube([(at(*p), r * PIXEL, r * PIXEL * 1.05, {'head': 1}) for p, r in line], 5, (0, .5, 1), math.tau / 10)
    loft(rings, 'osso', [.40, .44, .42, .44, .50, .58], .46, closed=(False, False))


both(horns)


# --- os braços, as mãos e as garras
def arm_and_hand():
    shoulder, elbow, wrist_ = (RIGHT[n] for n in ('upperarm', 'lowerarm', 'hand'))
    up, fore = {'upperarm_r': 1}, {'lowerarm_r': 1}
    rings = tube([
        (V((.120, -.020, 2.490)), .060, .080, {'clavicle_r': 1}), (V((.215, -.025, 2.470)), .070, .074, {'clavicle_r': .5, 'upperarm_r': .5}),
        (shoulder + V((.022, 0, -.030)), .066, .068, up),
        (shoulder.lerp(elbow, .42), .046, .050, up), (shoulder.lerp(elbow, .80), .046, .048, up),
        (elbow + V((.006, -.016, .004)), .062, .068, {'upperarm_r': .5, 'lowerarm_r': .5}), (elbow.lerp(wrist_, .16), .062, .060, fore),
        (elbow.lerp(wrist_, .52), .043, .044, fore), (elbow.lerp(wrist_, .92), .031, .031, fore)], 6, fat=1.10)
    loft(rings, ['pele'] * 8, [.50, .48, .46, .36, .28, .27, .30, .38], .24, closed=(False, False))
    palm = tube([
        (elbow.lerp(wrist_, .90), .032, .032, fore), (wrist_, .042, .034, {'hand_r': 1}), (WRIST.lerp(V((.742, .245, 1.525)), SMALLER), .068, .036, {'hand_r': 1}),
        (WRIST.lerp(V((.790, .285, 1.425)), SMALLER), .079, .029, {'hand_r': 1})], 6, (1, -.3, .3), fat=1.16)
    loft(palm, 'mao', [.52, .62, .66], .20, closed=(False, True))
    for finger, joints in FINGERS.items():
        thick = .027 if finger != 'thumb' else .024
        names = [f'{finger}_0{i}_r' for i in (1, 2, 3)]
        a, b, c, d = (V(j) for j in joints)
        rings = tube([(a, thick, thick, {'hand_r': 1}), (b, thick * .92, thick * .92, {names[0]: .5, names[1]: .5}), (c, thick * .84, thick * .84, {names[2]: 1}),
                      (c.lerp(d, .45) + V((.012, .010, 0)), thick * .55, thick * .55, {names[2]: 1}), (d, .0002, .0002, {names[2]: 1})], 4, (1, 0, .2), fat=1.14)
        loft(rings, ['mao', 'garra', 'garra', 'garra'], [.56, .40, .44, .52], .24, closed=(False, False))


both(arm_and_hand)


# --- as pernas, finas, de jarrete alto, e os cascos claros
def leg():
    hip, knee, hock, ball = (RIGHT[n] for n in ('thigh', 'calf', 'foot', 'ball'))
    thigh, shin, shank = {'thigh_r': 1}, {'calf_r': 1}, {'foot_r': 1}
    rings = tube([
        (hip + V((-.01, -.01, .06)), .078, .100, {'pelvis': .5, 'thigh_r': .5}), (hip.lerp(knee, .30), .068, .084, thigh), (hip.lerp(knee, .66), .057, .066, thigh),
        (hip.lerp(knee, .92), .058, .062, thigh), (knee + V((0, .012, -.012)), .066, .070, {'thigh_r': .5, 'calf_r': .5}), (knee.lerp(hock, .24), .066, .068, shin),
        (knee.lerp(hock, .68), .050, .054, shin), (hock + V((0, -.006, .006)), .046, .066, {'calf_r': .5, 'foot_r': .5}),
        (hock.lerp(ball, .22), .048, .060, shank), (hock.lerp(ball, .62), .056, .066, shank), (ball + V((0, -.004, .098)), .070, .080, {'foot_r': .6, 'ball_r': .4}),
        (ball + V((0, -.004, .010)), .060, .068, {'foot_r': .3, 'ball_r': .7})], 6, fat=1.12)
    loft(rings, ['pele'] * 4 + ['canela'] * 7, [.52, .60, .56, .48, .44, .42, .40, .40, .42, .42, .40], .24, closed=(False, False))
    # o esporão do jarrete
    spur = [add(hock + V(d), {'calf_r': .5, 'foot_r': .5}) for d in ((-.034, -.030, .040), (.034, -.030, .040), (0, -.034, -.070), (0, -.098, .006))]
    for ring in ((0, 1, 3), (1, 2, 3), (2, 0, 3)):
        panel([spur[i] for i in ring[::-1]], 'canela', .34)
    # o bloco do pé e os três dedos de casco
    foot = {'ball_r': 1}
    top = [add(ball + V(d), foot) for d in ((-.070, -.082, .100), (.070, -.082, .100), (.066, .075, .090), (-.066, .075, .090))]
    low = [add(V((ball.x + x, ball.y + y, 0)), foot) for x, y in ((-.078, -.096), (.078, -.096), (.086, .130), (-.086, .130))]
    for k in range(4):
        m = (k + 1) % 4
        panel((top[k], top[m], low[m], low[k])[::-1], 'canela', .36)
    panel(low, 'pele', .05)
    for aside, turned, long, wide in ((-.060, -.22, .165, .034), (0, 0, .195, .038), (.060, .22, .165, .034)):
        way, across = V((math.sin(turned), math.cos(turned), 0)), V((math.cos(turned), -math.sin(turned), 0))
        root = V((ball.x + aside, ball.y + .075, 0))
        base = [add(root + across * dx * wide + V((0, 0, z)), foot) for dx, z in ((-1.1, 0), (1.1, 0), (.8, .098), (-.8, .098))]
        middle = [add(root + way * long * .55 + across * dx * wide + V((0, 0, z)), foot) for dx, z in ((-1, 0), (1, 0), (.6, .070), (-.6, .070))]
        tip = add(root + way * long + V((0, 0, .004)), foot)
        for k in range(4):
            m = (k + 1) % 4
            panel((base[k], base[m], middle[m], middle[k])[::-1], 'casco', .52)
            panel((middle[k], middle[m], tip)[::-1], 'casco', .58)


both(leg)

# --- o queimado em volta da fenda; a luz é outra peça
SLIT_ROWS = [(y, math.sin(math.pi * (y - 50) / 78) ** .8 if 50 < y < 128 else 0) for y in (50, 56, 66, 80, 94, 106, 116, 123, 128)]


def on_the_face(x, y, lift):
    """Um ponto rente à quilha do rosto, a `x` pixels do meio."""
    ridge = np.interp(y, [36, 56, 94, 143], [624, 604, 589, 598])
    cheek, wide = np.interp(y, [55, 92, 122, 143], [630, 612, 607, 598.5]), np.interp(y, [55, 92, 122, 143], [30, 22, 10, .8])
    return at(x, ridge + (cheek - ridge) * min(1, abs(x) / wide) - lift, y)


for side in (-1, 1):
    column = [[add(on_the_face(x * open_ * side, y, .4), {'head': 1}) for x in (0, 4.0)] for y, open_ in SLIT_ROWS]
    for a, b in zip(column, column[1:]):
        ring = [a[0], a[1], b[1], b[0]]
        panel(ring[::-1] if side < 0 else ring, 'breu', .7, 0)
    # A pele em volta faz uma beira alta: a luz fica no fundo do corte e, de lado, não salta do rosto.
    brim = [[add(on_the_face(x * open_ * side, y, lift * min(1, open_ * 2)), {'head': 1}) for x, lift in ((3.4, .4), (4.8, 4.6), (10, -.6))]
            for y, open_ in SLIT_ROWS]
    for a, b in zip(brim, brim[1:]):
        for k, (stuff, tone) in enumerate((('breu', .9), ('labio', .46))):
            ring = [a[k], a[k + 1], b[k + 1], b[k]]
            if (points[ring[0]] - points[ring[1]]).length < 1e-5:
                ring = ring[1:]
            elif (points[ring[2]] - points[ring[3]]).length < 1e-5:
                ring = ring[:3]
            panel(ring[::-1] if side < 0 else ring, stuff, tone, .1)


def outwards():
    """Vira para fora as faces que foram feitas ao contrário, antes de a luz ser pintada nelas."""
    solid = bmesh.new()
    corners = [solid.verts.new(p) for p in points]
    made = [solid.faces.new([corners[i] for i in ring]) for ring in panels]
    before = [f.normal.copy() for f in made if not f.normal_update()]
    bmesh.ops.recalc_face_normals(solid, faces=made)
    for i, (face, was) in enumerate(zip(made, before)):
        wrong = face.normal.dot(was) < 0 if faces[i][1] not in ('breu', 'labio') else was.y < 0
        if wrong:
            panels[i] = panels[i][::-1]
            faces[i] = ([points[k] for k in panels[i]], *faces[i][1:])
    solid.free()


outwards()
spots = bake()
rgb = few_colours(colour, 56)
opaque = np.ones((SIZE, SIZE, 1), np.float32)
flesh = painted('pele', picture('pele', np.concatenate([rgb, opaque], -1)),
                picture('pele_luz', np.concatenate([encoded(linear(rgb) * own_light[..., None] / GLOW), opaque], -1)))
mesh = bpy.data.meshes.new('corpo')
# Cada face tem cantos próprios: a luz marca os planos.
corners_of = [i for ring in panels for i in ring]
mesh.from_pydata([points[i] for i in corners_of], [], [tuple(range(s, s + len(r))) for s, r in zip(np.cumsum([0] + [len(r) for r in panels]), panels)])
layer = mesh.uv_layers.new(name='UVMap')
for polygon, spot in zip(mesh.polygons, spots):
    for i, uv_ in zip(polygon.loop_indices, spot):
        layer.data[i].uv = uv_
bpy.data.objects.remove(body)
body = bpy.data.objects.new('corpo', mesh)
scene.collection.objects.link(body)
body.parent = arm
body.modifiers.new('esqueleto', 'ARMATURE').object = arm
for n in HUMAN:
    body.vertex_groups.new(name=n)
for i, corner in enumerate(corners_of):
    for n, w in held[corner].items():
        body.vertex_groups[n].add([i], w, 'REPLACE')
mesh.materials.append(flesh)

# ---------------------------------------------------------------- o manto vermelho e a saia preta em tiras

W2, H2, BIG = 256, 128, 4


def rags(rng, first, holes):
    """O recorte de uma faixa da folha: barra em tiras compridas, e furos em pé. `first` é onde os rasgos podem começar."""
    sheet = Image.new('L', (W2 * BIG, H2 * BIG), 255)
    pen = ImageDraw.Draw(sheet)

    def cut(points):
        pen.polygon([(x * BIG, y * BIG) for x, y in points], fill=0)

    x = -3.0
    while x < W2:
        wide, gap = rng.uniform(12, 27), rng.uniform(6, 15)
        short, rise = rng.uniform(0, 30), rng.uniform(first * .35, first)
        a, b = x + wide, x + wide + gap
        lean = rng.uniform(-4, 4)
        # o vão entre duas tiras, em cunha torta
        cut([(a - 2, H2 + 1), (a + 1, H2 - rise * .4), (a + gap * .2 + lean, H2 - rise * .75), (a + gap * .5 + lean, H2 - rise),
             (a + gap * .8 + lean, H2 - rise * .6), (b + 1, H2 - rise * .3), (b + 2, H2 + 1)])
        # a ponta da tira, em bico e de comprimento próprio
        point = x + wide * rng.uniform(.25, .75)
        cut([(x - 1, H2 + 1), (x - 1, H2 - short - rng.uniform(4, 14)), (point - 2, H2 - short * .5), (point, H2 - short * .2),
             (point + 2, H2 - short * .55), (a + 1, H2 - short - rng.uniform(2, 12)), (a + 1, H2 + 1)])
        x = b
    for _ in range(holes):
        cx, cy = rng.uniform(4, W2 - 4), H2 - rng.uniform(.15, 1.05) * first
        size, tall = rng.uniform(1.6, 5.5), rng.uniform(5, 13)
        cut([(cx + size * math.sin(a) * rng.uniform(.6, 1.2), cy + tall * math.cos(a)) for a in np.linspace(0, math.tau, 9)[:-1]])
    solid = np.asarray(sheet.resize((W2, H2), Image.BOX), np.float32) / 255 > .5
    solid[:4] = True
    return solid


def cloth_sheet():
    """Em cima, o manto; embaixo, a saia. As dobras são riscas em pé, em blocos."""
    rng = np.random.default_rng(77)
    bands, holes, light = [], [], []
    for ramp, first, count, own in ((((11, 6, 8), (28, 11, 14), (47, 16, 21), (70, 21, 26), (96, 27, 33)), 80, 30, LINING),
                                    (((4, 3, 4), (10, 8, 10), (17, 14, 17), (26, 23, 26), (37, 33, 36)), 58, 6, CLOTH)):
        columns = np.repeat(rng.random(W2 // 3 + 2), 3)[:W2] * .6 + np.repeat(rng.random(W2 // 9 + 2), 9)[:W2] * .4
        rows, across = np.mgrid[0:H2, 0:W2]
        wander = (across + (3 * np.sin(rows * .06 + across * .05)).astype(int)) % W2
        noise = rng.random((H2 // 4 + 2, W2 // 2 + 2))[(rows + rng.integers(0, 3, rows.shape)) // 4, (across + rng.integers(0, 2, rows.shape)) // 2]
        down = rows / H2
        value = columns[wander] * .50 + noise * .44 + .16 - .30 * down ** 1.5
        ramp = np.array(ramp, np.float32) / 255
        k = np.clip(value, 0, .999) * (len(ramp) - 1)
        low = k.astype(int)
        bands.append(ramp[low] + (ramp[low + 1] - ramp[low]) * (k - low)[..., None])
        holes.append(rags(rng, first, count))
        light.append(np.full((H2, W2, 1), own, np.float32))
    both_ = few_colours(np.concatenate(bands), 48)
    alpha = np.concatenate(holes).astype(np.float32)[..., None]
    return painted('manto', picture('manto', np.concatenate([both_, alpha], -1)),
                   picture('manto_luz', np.concatenate([encoded(linear(both_) * np.concatenate(light) / GLOW), np.ones_like(alpha)], -1)), cut=True)


fabric = cloth_sheet()
SPOTS = {'manto_costas': V((0, BACK - .50, .02))}
for s, sign in SIDES:
    SPOTS[f'manto_pulso_{s}'] = REST[f'lowerarm_{s}'].lerp(REST[f'hand_{s}'], HELD_AT)
    SPOTS[f'manto_frente_{s}'] = V((sign * .86, BACK - .02, .02))
    SPOTS[f'manto_lado_{s}'] = V((sign * .55, BACK - .40, .02))
HUNG = {f'manto_frente_{s}': SPOTS[f'manto_pulso_{s}'] for s, _ in SIDES}
HUNG |= {f'manto_lado_{s}': V((sign * .180, BACK - .05, HIP + .02)) for s, sign in SIDES}
HUNG['manto_costas'] = V((0, BACK - .185, HIP + .02))
HEMS = list(HUNG)
for name in HEMS:
    SPOTS[half_way(name)] = HUNG[name].lerp(SPOTS[name], .5)
bpy.context.view_layer.objects.active = arm
bpy.ops.object.mode_set(mode='EDIT')
for name, spot in SPOTS.items():
    bone = arm.data.edit_bones.new(name)
    bone.head, bone.tail = spot, spot + V((0, 0, .12))
bpy.ops.object.mode_set(mode='OBJECT')
for name in SPOTS:
    body.vertex_groups.new(name=name)
WAIST = .52


def strand(u, s, sign):
    """Uma linha do manto, do alto à barra; `u` vai de 0, no antebraço, a 1, no meio das costas. Entre o braço e a cintura
    o pano faz uma barriga funda, como no desenho."""
    wrist, front, side, back = (f'manto_{n}' for n in (f'pulso_{s}', f'frente_{s}', f'lado_{s}', 'costas'))
    if u < WAIST:
        t = u / WAIST
        top = SPOTS[wrist].lerp(HUNG[side], t) - V((0, 0, .36 * math.sin(math.pi * t) ** .8))
        return top, {wrist: 1 - t, 'pelvis': t}, SPOTS[front].lerp(SPOTS[side], t), {front: 1 - t, side: t}
    t = (u - WAIST) / (1 - WAIST)
    a = t * math.pi / 2
    top = V((sign * .180 * math.cos(a), BACK - .05 - .135 * math.sin(a), HIP + .02))
    return top, {'pelvis': 1}, SPOTS[side].lerp(SPOTS[back], t), {side: 1 - t, back: t}


cape = cape_of(body, strand, BACK, two_faced=False)

# As tiras da saia: ângulo a partir da frente (para a direita dele), meia largura, comprimento, e o que as leva.
STRIPS = [(24, 32, 1.66, 'perna'), (66, 24, 1.52, 'perna'), (-2, 14, .95, 'perna'), (-20, 13, .52, 'perna'), (-42, 17, .30, 'perna'), (-66, 15, .74, 'perna'),
          (-90, 17, 1.38, 'perna'), (150, 19, 1.16, 'pano'), (-152, 19, 1.24, 'pano'),
          (172, 17, 1.34, 'pano'), (-172, 17, 1.18, 'pano')]
TALL = 5
verts, strips_, uvs, weights = [], [], [], []
for k, (angle, half, long, by) in enumerate(STRIPS):
    start = len(verts)
    left_edge = (k * 19 + 4) % 236 / W2
    for row in range(TALL + 1):
        v = row / TALL
        for side in (-1, 0, 1):
            a = math.radians(angle + side * half * (1 - .12 * v))
            # por cima do pano de trás, e à frente das pernas
            flare = 1 + (.62 if by == 'perna' else .72) * v * long + .03 * (k % 2) + (.02 if side == 0 else 0)
            # justa na cintura, e larga embaixo
            x, y = .180 * math.sin(a) * flare, (.182 if math.cos(a) > 0 else .198) * math.cos(a) * flare
            verts.append(V((x, BACK + .006 + y, HIP + .030 + .045 * abs(math.sin(a)) - long * v)))
            uvs.append((left_edge + (side + 1) * 8.5 / W2, 1 - (.502 + .494 * v)))
            down = long * v
            if by == 'perna':
                thigh, calf = min(1, down / .55), min(1, max(0, (down - .62) / .5))
                r = min(1, max(0, .5 + x / .16))
                w = {'pelvis': 1 - thigh}
                for s, share in (('r', r), ('l', 1 - r)):
                    w |= {f'thigh_{s}': thigh * (1 - calf) * share, f'calf_{s}': thigh * calf * share}
            else:
                share = min(1, down / (SKIRT * .5))
                aside = min(1, abs(math.sin(a)) * 1.2)
                s = 'r' if x > 0 else 'l'
                w = {'pelvis': 1 - share, 'manto_meio_costas': share * (1 - aside), f'manto_meio_lado_{s}': share * aside}
            weights.append({n: w_ for n, w_ in w.items() if w_ > .001})
    for row in range(TALL):
        for c in range(2):
            a = start + row * 3 + c
            strips_.append((a, a + 1, a + 4, a + 3))
# De fora e de dentro: o avesso é outra folha de pontos.
strips_ += [tuple(i + len(verts) for i in ring[::-1]) for ring in strips_]
verts, uvs, weights = verts * 2, uvs * 2, weights * 2
strips = piece('tiras', verts, strips_, uvs, weights, fabric)
# O trapo que ficou no cotovelo esquerdo.
elbow = REST['lowerarm_l']
scrap = [elbow + V(d) for d in ((-.02, .05, .05), (.10, .03, .035), (.13, .02, -.13), (.03, .05, -.07))]
scrap = piece('trapo', scrap * 2, [(0, 1, 2, 3), (7, 6, 5, 4)], [(.10, .98), (.16, .98), (.16, .90), (.10, .90)] * 2, [{'lowerarm_l': 1}] * 8, fabric)

# ---------------------------------------------------------------- a fenda acesa

ember = ember()
edge = []
for y, open_ in SLIT_ROWS[1:-1]:
    edge += [on_the_face(x * open_, y, 1.2) for x in (-3.4, 0, 3.4)]
edge = [on_the_face(0, SLIT_ROWS[0][0] + 5, 1.2)] + edge + [on_the_face(0, SLIT_ROWS[-1][0] - 5, 1.2)]
lit_faces = [(0, 2, 1), (0, 3, 2)]
for i in range(len(SLIT_ROWS) - 3):
    a = 1 + i * 3
    lit_faces += [(a, a + 1, a + 4, a + 3), (a + 1, a + 2, a + 5, a + 4)]
a, last = 1 + (len(SLIT_ROWS) - 3) * 3, len(edge) - 1
lit_faces += [(a, a + 1, last), (a + 1, a + 2, last)]
lit_faces = [f if (edge[f[1]] - edge[f[0]]).cross(edge[f[2]] - edge[f[0]]).y > 0 else f[::-1] for f in lit_faces]
slit = piece('fenda', edge, lit_faces, [(0, 0)] * len(edge), [{'head': 1}] * len(edge), ember)

for part_ in (cape.data, ):
    for stuff in (flesh, fabric, ember):
        part_.materials.append(stuff)
mesh.materials.append(fabric)
mesh.materials.append(ember)
bpy.ops.object.select_all(action='DESELECT')
for part_ in (cape, strips, scrap, slit, shroud(), body):
    part_.select_set(True)
bpy.context.view_layer.objects.active = body
bpy.ops.object.join()

# ---------------------------------------------------------------- os passos da forma 1, nestas pernas


def turned(now, was, share=1.0):
    q = now.to_quaternion() @ was.to_quaternion().inverted()
    return Quaternion().slerp(q, share)


def step(frame):
    """Uma pose da forma 1 neste corpo: os mesmos giros, e o pé no mesmo ponto do chão."""
    for n in HUMAN:
        pose[n].matrix_basis.identity()
    update()
    away = frame['pelvis'].translation - OLD['pelvis'].translation
    hips = pose['pelvis']
    hips.matrix = Matrix.Translation(V((away.x, away.y, away.z * LEG - .07))) @ hips.matrix
    update()
    for n in HUMAN:
        if n.startswith(('pelvis', 'spine', 'neck', 'head', 'clavicle', 'upperarm', 'lowerarm', 'hand')):
            wanted = turned(frame[n], OLD[n]) @ arm.data.bones[n].matrix_local.to_quaternion()
            spin(n, wanted @ pose[n].matrix.to_quaternion().inverted())
    for s, sign in SIDES:
        foot = turned(frame[f'foot_{s}'], OLD[f'foot_{s}'], .55)
        ball = frame[f'ball_{s}'].translation + V((sign * .05, 0, NEW_BALL_HIGH))
        bend(f'thigh_{s}', f'calf_{s}', f'foot_{s}', ball - foot @ NEW_BALL[s], V((sign * .12, 1, 0)))
        for n, q in ((f'foot_{s}', foot), (f'ball_{s}', turned(frame[f'ball_{s}'], OLD[f'ball_{s}']))):
            spin(n, q @ arm.data.bones[n].matrix_local.to_quaternion() @ pose[n].matrix.to_quaternion().inverted())
    return {n: pose[n].matrix_basis.copy() for n in HUMAN}


NEW_BALL_HIGH = REST['ball_l'].z - OLD['ball_l'].translation.z
walk, run = ([step(frame) for frame in old_steps[name]] for name in ('andando', 'correndo'))
for n in HUMAN:
    pose[n].matrix_basis.identity()
update()
still = [{n: pose[n].matrix_basis.copy() for n in HUMAN}]
