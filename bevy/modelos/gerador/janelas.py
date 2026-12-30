# O vulto de janelas: um cone preto coberto de janelas de programa, com uma torta no lugar da cabeça. Grava ../janelas.glb:
#   blender -b --factory-startup --python-exit-code 1 -P janelas.py
# Materiais: `corpo`, `tela` (as janelas acesas) e `tela_apagada`, que fica atrás. Nas janelas só há barras e riscos: nenhuma
# letra, marca ou interface de verdade.
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import numpy as np
from mathutils import Quaternion, Vector as V

from digital import (ASH, ASH_SHARE, BROKEN, BROKEN_SHARE, PALE, PALE_SHARE, X, Y, Z, Body, Rig, body_stuff, fresh, hide, key, lamp,
                     screen_stuff, shards)

fresh()
body = Body(37)
rng = body.rng
dark = lamp(light=1.3)

# ---------------------------------------------------------------- o cone

ZS = [0, .10, .32, .70, 1.10, 1.45, 1.75, 1.90, 2.0]
RS = [.50, .37, .31, .30, .275, .25, .215, .150, .085]


def radius(z):
    return float(np.interp(z, ZS, RS))


def bone_of(z):
    """O pano: preso embaixo ao chão e em cima ao peito."""
    if z < .7:
        t = max(0, z / .7)
        return {'barra': 1 - t, 'baixo': t}
    if z < 1.4:
        t = (z - .7) / .7
        return {'baixo': 1 - t, 'alto': t}
    return 'alto'


SIDES = 9
rings = []
for z, r in zip(ZS, RS):
    ring = []
    for k in range(SIDES):
        a = math.tau * k / SIDES
        # o meio da frente é um sulco fundo, entre dois panos
        front = max(0, math.cos(a)) ** 6 if z < 1.7 else 0
        here = r * (1 - .32 * front + .05 * (k % 2)) * (1 + rng.normal(0, .05))
        ring.append(body.point((math.sin(a) * here * 1.05, math.cos(a) * here * .85, z), bone_of(z)))
    rings.append(ring)
body.solid(rings, 'escuro')
# tiras de pano por cima, em degraus: o vulto é feito de camadas
for i in range(26):
    a = math.tau * i / 26 + rng.normal(0, .05)
    if abs(math.sin(a)) < .22 and math.cos(a) > 0:
        continue
    low = rng.choice([.05, .22, .45, .75, 1.05])
    high = min(1.85, low + rng.uniform(.45, .95))
    top_, base_ = radius(high) + .012, radius(low) + rng.uniform(.03, .07)
    wide = rng.uniform(.05, .085)
    side = V((math.cos(a), -math.sin(a), 0))
    spots = [(V((math.sin(a) * base_ * 1.05, math.cos(a) * base_ * .85, low)), wide * 1.25, low), (V((math.sin(a) * top_ * 1.05, math.cos(a) * top_ * .85, high)), wide * .8, high)]
    (p, w, z), (q, v, t) = spots
    ids = [body.point(p + side * w, bone_of(z)), body.point(p - side * w, bone_of(z)), body.point(q - side * v, bone_of(t)), body.point(q + side * v, bone_of(t))]
    body.face(ids, 'meio' if i % 3 else 'escuro')
    body.face([ids[1], ids[0], ids[3], ids[2]], 'escuro')

# o que se espalha no chão
for i in range(17):
    a = math.tau * i / 17 + rng.normal(0, .1)
    out, side = V((math.sin(a), math.cos(a), 0)), V((math.cos(a), -math.sin(a), 0))
    near, far = rng.uniform(.30, .40), rng.uniform(.56, .80)
    w = rng.uniform(.04, .08)
    ids = [body.point(out * near + side * w + V((0, 0, .07)), 'barra'), body.point(out * near - side * w + V((0, 0, .07)), 'barra'),
           body.point(out * far - side * w * .5 + V((0, 0, .008)), 'barra'), body.point(out * far + side * w * .5 + V((0, 0, .008)), 'barra')]
    body.outward(ids, V((0, 0, -1)), 'partido' if i % 2 else 'escuro')

# ---------------------------------------------------------------- as folhas das janelas

SHEET = 128
paper, off = np.zeros((SHEET, SHEET, 3), np.float32), np.zeros((SHEET, SHEET, 3), np.float32)
glow = np.zeros((SHEET, SHEET, 3), np.float32)
r = np.random.default_rng(12)
LILAC = [(.80, .74, .80), (.86, .80, .85), (.74, .68, .76), (.83, .80, .88), (.78, .70, .72)]
KINDS = {}


def window(name, x0, y0, wide, high, power=.30, shade=1.0, red=False):
    """Uma janela: barra azul com um ponto vermelho, corpo lilás claro, riscos no lugar das linhas e quadrinhos de cor."""
    tile = shards(r, wide, high, LILAC, [.3, .3, .15, .15, .1], 6)
    tile[:4] = np.array([.16, .22, .46]) * (1 + r.normal(0, .10, (4, wide, 1)))
    tile[0] = tile[0] * 1.35
    tile[1:3, wide - 4:wide - 2] = [.80, .16, .20]
    tile[1:3, 2:4] = [.62, .22, .28] if r.random() < .5 else [.55, .50, .62]
    row = 6
    while row < high - 3:
        x = 3
        if r.random() < .55:
            tile[row:row + 2, 3:5] = [(.55, .22, .20), (.18, .16, .22), (.30, .40, .42), (.62, .52, .28)][r.integers(4)]
            x = 7
        end = x + int(r.uniform(.35, .95) * (wide - x - 3))
        ink = np.array([(.42, .36, .46), (.34, .30, .42), (.62, .34, .38), (.40, .46, .56)][r.choice(4, p=[.5, .25, .12, .13])])
        tile[row, x:end] = ink
        # o risco falha no meio: não é palavra
        tile[row, x + r.integers(1, 6):x + r.integers(6, 9)] = tile[row, 1]
        row += int(r.integers(3, 5))
    if r.random() < .6:
        a, b = int(wide * .5), high - 7
        tile[b:b + 4, a:a + int(wide * .3)] = [.93, .90, .92]
        tile[b:b + 4, a] = [.55, .50, .60]
    tile[-1] *= .72
    tile[:, 0] *= .85
    tile[:, -1] *= .80
    if red:
        tile[4:] = tile[4:] * np.array([1.0, .45, .48]) + np.array([.06, .0, .0])
    tile = np.clip(tile * shade * np.array([.92, .88, .93]), 0, 1)
    # a beirada fora de fase
    tile[:, 0, 2] = min(1, tile[:, 0, 2].mean() * 1.25)
    y1, x1 = y0 + high, x0 + wide
    paper[y0:y1, x0:x1] = tile
    glow[y0:y1, x0:x1] = tile * power
    off[y0:y1, x0:x1] = tile * .30
    KINDS[name] = (x0, y0, x1, y1)


for i in range(3):
    window(f'larga_{i}', i * 32, 0, 32, 22)
    window(f'alta_{i}', i * 24, 24, 24, 36)
window('quadrada', 72, 24, 28, 24)
window('fina_0', 100, 24, 14, 40)
window('fina_1', 114, 24, 14, 40)
window('gasta_0', 0, 64, 28, 24, power=.14, shade=.62)
window('gasta_1', 28, 64, 24, 30, power=.14, shade=.55)
window('gasta_2', 52, 64, 16, 40, power=.12, shade=.55)
window('vermelha', 68, 64, 20, 48, power=.26, red=True)
# a da cabeça: quase branca, sem linhas que se leiam
x0, y0, x1, y1 = KINDS.setdefault('rosto', (90, 66, 114, 98))
face = shards(r, 24, 32, PALE, PALE_SHARE, 4.5)
face[:3] = [.55, .55, .85]
for yy, xx, w in ((8, 4, 7), (9, 13, 6), (12, 3, 3), (17, 6, 11), (18, 5, 4), (22, 12, 7), (26, 4, 5)):
    face[yy:yy + 2, xx:xx + w] = [(.22, .30, .36), (.42, .34, .46), (.20, .18, .28)][yy % 3]
paper[y0:y1, x0:x1], glow[y0:y1, x0:x1], off[y0:y1, x0:x1] = face, face, face * .30
KINDS['verso'] = (0, 104, 24, 128)
paper[104:128, 0:24] = off[104:128, 0:24] = shards(r, 24, 24, ASH + BROKEN, ASH_SHARE + BROKEN_SHARE, 5) * .55

LOOSE = {}


def hang(kind, at, wide, high, turn, bone, behind=True):
    """A janela acesa, a mesma apagada um triz atrás, e o verso escuro."""
    ahead = turn.to_matrix() @ Y
    body.plate(V(at) + ahead * .005, wide, high, bone, turn, KINDS[kind], back=None, stuff='tela')
    body.plate(at, wide, high, bone, turn, KINDS[kind], back='escuro' if behind else None, stuff='tela_apagada', back_stuff='tela_apagada' if behind else 'corpo', back_region=KINDS['verso'])


def seen(x0, y0, x1, y1, centre, base, scale, flip=1):
    """Um retângulo medido na imagem: onde fica o meio dele e o tamanho, em metros."""
    return flip * (centre - (x0 + x1) / 2) / scale, (base - (y0 + y1) / 2) / scale, (x1 - x0) / scale, (y1 - y0) / scale


def put(kind, box, view, tilt=0.0, out=.05, loose=None, pitch=0.0, away=None):
    """Encosta a janela no cone, virada para fora. As que passam da beirada dele ficam no ar, num osso solto."""
    x, z, wide, high = seen(*box, *view)
    back = view[3] < 0
    r_ = radius(z) + out
    a = math.asin(max(-1, min(1, x / max(r_ * 1.05, abs(x) + .001))))
    a = max(-.95, min(.95, a * .62))
    y = math.sqrt(max(0, r_ ** 2 - min(abs(x), r_) ** 2)) * .85 + (.02 if away is None else away)
    # de lado, a janela parece mais estreita do que é
    turn = Quaternion(Z, -a) @ Quaternion(Y, math.radians(tilt)) @ Quaternion(X, math.radians(pitch))
    if back:
        turn, y = Quaternion(Z, a + math.pi) @ Quaternion(Y, math.radians(tilt)) @ Quaternion(X, math.radians(pitch)), -y
    if loose is None:
        bone = bone_of(z)
        bone = max(bone, key=bone.get) if isinstance(bone, dict) else bone
    else:
        bone = f'solta_{loose}'
        LOOSE.setdefault(bone, V((x, y, z)))
    hang(kind, V((x, y, z)), wide / max(.72, math.cos(a)), high, turn, bone)


FRONT, REAR = (425, 1455, 618, 1), (370, 1160, 490, -1)
for args in (
        ('larga_0', (175, 340, 340, 465), dict(tilt=2, out=.10)), ('quadrada', (420, 335, 580, 510), dict(tilt=-4, out=.09)), ('alta_0', (515, 255, 612, 405), dict(tilt=-16, out=.03)),
        ('larga_1', (585, 450, 745, 565), dict(tilt=1, loose=0)), ('alta_1', (570, 550, 675, 725), dict(tilt=-7, out=.09)), ('alta_2', (30, 710, 152, 890), dict(tilt=-4, loose=1)),
        ('larga_2', (238, 655, 385, 770), dict(tilt=4, out=.12)), ('gasta_1', (290, 580, 405, 700), dict(tilt=-2, out=.05)), ('gasta_1', (292, 420, 392, 585), dict(tilt=2, out=.03)),
        ('gasta_0', (145, 570, 285, 665), dict(tilt=7, loose=2)), ('larga_0', (260, 820, 440, 950), dict(tilt=1, out=.10)), ('alta_0', (645, 785, 770, 990), dict(tilt=-5, loose=3)),
        ('alta_2', (112, 960, 205, 1105), dict(tilt=8, loose=4)), ('alta_1', (508, 920, 610, 1065), dict(tilt=-6, out=.07)), ('quadrada', (540, 985, 690, 1130), dict(tilt=-7, out=.13)),
        ('larga_1', (245, 1105, 410, 1215), dict(tilt=1, out=.09)), ('larga_2', (247, 1262, 436, 1362), dict(tilt=0, out=.09)), ('alta_0', (605, 1190, 750, 1435), dict(tilt=-7, out=.22, pitch=-4)),
        ('larga_0', (517, 1320, 620, 1420), dict(tilt=0, out=.14)), ('gasta_0', (735, 1280, 830, 1405), dict(tilt=0, loose=5)), ('gasta_0', (252, 235, 330, 335), dict(tilt=3, out=.03)),
        ('gasta_2', (290, 960, 350, 1110), dict(tilt=2, out=.03)), ('gasta_2', (555, 1130, 630, 1290), dict(tilt=-3, out=.05))):
    put(args[0], args[1], FRONT, **args[2])
for args in (
        ('larga_1', (390, 165, 505, 245), dict(tilt=-1, out=.10)), ('quadrada', (495, 293, 578, 390), dict(loose=6)), ('larga_2', (85, 405, 190, 492), dict(tilt=-3, loose=7)),
        ('fina_0', (365, 490, 415, 625), dict(tilt=1, out=.05)), ('gasta_2', (372, 330, 412, 490), dict(out=.04)), ('vermelha', (240, 560, 312, 790), dict(tilt=9, out=.10, pitch=-8)),
        ('gasta_2', (150, 590, 235, 790), dict(tilt=17, out=.12, pitch=-8)), ('fina_1', (208, 470, 258, 600), dict(tilt=14, out=.06)), ('alta_2', (508, 500, 575, 580), dict(tilt=-14, loose=6)),
        ('larga_0', (555, 610, 650, 720), dict(tilt=2, loose=8)), ('quadrada', (490, 650, 570, 790), dict(tilt=-2, out=.10)), ('alta_1', (320, 810, 400, 985), dict(tilt=1, out=.09)),
        ('gasta_2', (362, 700, 415, 830), dict(out=.05)), ('gasta_1', (172, 895, 248, 1030), dict(tilt=6, out=.08)), ('fina_0', (470, 850, 512, 935), dict(tilt=-3, loose=8)),
        ('gasta_1', (180, 235, 240, 350), dict(tilt=4, out=.05)), ('gasta_0', (110, 885, 178, 980), dict(tilt=8, loose=9)), ('quadrada', (210, 65, 262, 122), dict(tilt=-2, loose=10))):
    put(args[0], args[1], REAR, **args[2])
# Os lados não aparecem na imagem: algumas das mesmas, viradas para eles.
for i, (kind, side, y, z, w, h) in enumerate((('alta_1', 1, .02, 1.38, .17, .26), ('larga_0', 1, .06, .92, .27, .19), ('gasta_1', 1, -.08, .60, .20, .27), ('quadrada', 1, .05, .30, .24, .22),
                                              ('larga_2', -1, .0, 1.45, .25, .18), ('alta_2', -1, -.05, 1.02, .18, .28), ('gasta_1', -1, .06, .66, .20, .26), ('larga_1', -1, -.04, .30, .28, .19))):
    at = V((side * (radius(z) * 1.05 + .06), y, z))
    turn = Quaternion(Z, -side * math.pi / 2 + rng.normal(0, .2)) @ Quaternion(Y, rng.normal(0, .06))
    near = bone_of(z)
    hang(kind, at, w, h, turn, max(near, key=near.get) if isinstance(near, dict) else near)

# os retalhos escuros que flutuam, e as linhas que os seguram
for (x0, y0, x1, y1), bone, y, colour in (((150, 250, 212, 345), 1, .05, 'escuro'), ((103, 545, 170, 622), 2, .0, 'escuro'), ((672, 1080, 780, 1178), 5, -.05, 'escuro'), ((722, 712, 780, 780), 3, .0, 'partido'),
                                          ((640, 640, 692, 702), 0, -.05, 'escuro'), ((180, 885, 235, 950), 4, -.05, 'meio'), ((252, 1025, 270, 1070), 4, .15, 'partido'), ((500, 170, 535, 210), 3, .0, 'escuro')):
    x, z, w, h = seen(x0, y0, x1, y1, *FRONT)
    who = f'solta_{bone}' if z < 2.0 else 'cabeca'
    LOOSE.setdefault(who, V((x, y, z)))
    body.box((x, y, z), (w, .03, h), who, colour, turn=Quaternion(Y, rng.normal(0, .15)) @ Quaternion(Z, rng.normal(0, .3)))

# ---------------------------------------------------------------- a cabeça: uma janela torta, com blocos escuros atrás

HEAD = V((.035, .0, 2.02))
body.box((.02, -.01, 2.045), (.17, .15, .13), 'cabeca', 'escuro')
LEAN = Quaternion(Z, math.radians(-16)) @ Quaternion(Y, math.radians(9)) @ Quaternion(X, math.radians(-10))
body.box((.055, -.03, 2.175), (.29, .22, .20), 'cabeca', lamp(.6), turn=LEAN)
m = LEAN.to_matrix()
hang('rosto', V((.055, -.03, 2.175)) + m @ V((-.022, .135, .008)), .155, .235, LEAN, 'cabeca')
# o alto e o lado claros da mesma janela, que dão a ela espessura de caixa
hang('gasta_0', V((.055, -.03, 2.175)) + m @ V((.0, .0, .108)), .29, .22, LEAN @ Quaternion(X, math.pi / 2), 'cabeca', behind=False)
hang('gasta_1', V((-.135, .03, 2.165)), .085, .115, Quaternion(Z, math.radians(28)) @ Quaternion(Y, .15), 'cabeca')
body.box((-.115, -.02, 2.17), (.12, .05, .035), 'cabeca', 'partido', turn=Quaternion(Y, -.1))
body.box((-.165, .0, 2.055), (.05, .04, .06), 'cabeca', 'escuro', turn=Quaternion(Y, .4))
body.box((.17, .03, 2.12), (.09, .07, .08), 'cabeca', 'escuro', turn=Quaternion(Y, .2))
body.box((.15, .02, 1.88), (.09, .05, .09), 'alto', 'meio', turn=Quaternion(Y, .1))

stuffs = {'corpo': body_stuff('corpo', hide(37)), 'tela': screen_stuff('tela', paper * .80, glow), 'tela_apagada': screen_stuff('tela_apagada', off, off * .03)}
mesh = body.built('janelas', stuffs, {'corpo': (256, 256), 'tela': (SHEET, SHEET), 'tela_apagada': (SHEET, SHEET)})
print('TRIANGULOS', body.triangles())

# ---------------------------------------------------------------- poses

BONES = {'barra': (V((0, 0, .02)), None), 'baixo': (V((0, 0, .60)), 'barra'), 'alto': (V((0, 0, 1.20)), 'baixo'), 'cabeca': (HEAD, 'alto')}
for name, at in LOOSE.items():
    if name != 'cabeca':
        BONES[name] = (at, 'baixo' if at.z < 1.0 else 'alto')
rig = Rig(mesh, BONES)
FREE = [n for n in BONES if n.startswith('solta_')]


def drift(a, far=.03, spread=0.0):
    """As soltas sobem, descem e viram devagar, cada uma no seu tempo; `spread` as afasta do corpo."""
    k = {}
    for i, name in enumerate(FREE):
        out = V((BONES[name][0].x, BONES[name][0].y, 0)).normalized() * spread
        k[name + '@'] = (out.x + far * .4 * math.cos(a + i * 2.1), out.y + far * .5 * math.sin(a + i * 1.1), far * math.sin(a + i * 1.9))
        k[name] = (0, 5 * math.sin(a + i * 1.3), 9 * math.cos(a + i * 1.7))
    return k


ROUND = math.tau / 4
idle = [{'baixo': (1.2 * math.sin(ROUND * i), 1.5 * math.cos(ROUND * i) - 1.5, 0), 'alto': (1.5 * math.sin(ROUND * i), 2 * math.cos(ROUND * i) - 2, 3 * math.sin(ROUND * i)),
         'cabeca': (0, 5 * math.sin(ROUND * i), -5 * math.sin(ROUND * i)), **drift(ROUND * i)} for i in range(5)]
rig.make('parado', [(i * 30, k) for i, k in enumerate(idle)])


def glide(phase):
    """Desliza: a barra vai adiante aos poucos e o alto fica para trás e alcança. Dois metros por volta."""
    a = math.tau * phase
    back = drift(a, .05)
    for name in FREE:
        back[name + '@'] = tuple(V(back[name + '@']) + V((0, -.10 - .04 * math.sin(a), 0)))
    return {'linear': True, 'barra@': (.02 * math.sin(a), 0, 0), 'barra': (0, 0, 5 * math.sin(a)), 'baixo': (7 + 2 * math.sin(2 * a), 2 * math.sin(a), 0),
            'alto': (6 - 3 * math.sin(2 * a), -3 * math.sin(a), -4 * math.sin(a)), 'cabeca': (-12 + 3 * math.sin(2 * a), 6 * math.cos(a) - 2, 4 * math.sin(a)), **back}


rig.make('andando', [(i * 5, glide(i / 12)) for i in range(13)])

# O ataque: as janelas soltas se abrem em volta dele, param no ar, e avançam todas de uma vez sobre quem está na frente.
opened = {'baixo': (-5, 0, 0), 'alto': (-10, 0, 0), 'cabeca': (10, -16, 0), **drift(1, .04, .22)}
wide = {**opened, 'alto': (-13, 0, 0), **drift(1.5, .05, .28)}
thrown = {'barra@': (0, .12, 0), 'baixo': (16, 0, 0), 'alto': (26, 0, 0), 'cabeca': (-24, 14, 0)}
for i, name in enumerate(FREE):
    at = BONES[name][0]
    goal = V((.42 * math.sin(i * 2.4), 1.05 + .16 * math.cos(i * 1.7), 1.25 + .32 * math.cos(i * 2.4)))
    # o osso de cima já se inclinou: o alvo é no corpo ereto, só um pouco mais baixo do que se vê
    thrown[name + '@'] = tuple(goal - at)
    thrown[name] = (-30, 0, math.degrees(math.atan2(at.x, max(at.y, .05))) if at.y > 0 else 180 - math.degrees(math.atan2(at.x, -at.y)))
spent = {**thrown, 'alto': (30, 0, 0)}
rig.make('golpeando', [(0, idle[0]), (12, opened), (21, wide), (26, thrown), (34, spent), (56, idle[0])])

hit = {'baixo': (-10, 4, 0), 'alto': (-20, 12, 16), 'cabeca': (-24, 30, 20), **drift(2, .05, .20)}
bowed = {'baixo': (10, 0, 0), 'alto': (18, -6, 0), 'cabeca': (20, -14, 0), **drift(3, .05, .05)}
rig.make('ferido', [(0, idle[0]), (3, hit), (7, hit), (16, bowed), (28, idle[0])])

# Cai: o cone desaba sobre si como pano, e as janelas soltas assentam em volta, no chão.
sag = {'baixo@': (0, 0, -.22), 'alto@': (0, 0, -.20), 'baixo': (6, 4, 0), 'alto': (12, 10, 8), 'cabeca': (24, 20, 0), **drift(1, .04, .12)}
flat = {'baixo@': (0, .02, -.34), 'alto@': (.05, .08, -.56), 'baixo': (4, 3, 0), 'alto': (30, 12, 10), 'cabeca@': (0, .06, -.42), 'cabeca': (24, 26, 14), 'barra*': 1.18}
for i, name in enumerate(FREE):
    at = BONES[name][0]
    out = V((at.x, at.y, 0)).normalized() * .16
    flat[name + '@'] = (out.x, out.y, .10 + .05 * (i % 4) - at.z + (.34 if at.z < 1.0 else .90))
    flat[name] = (-50 if at.y > 0 else 50, 14 * math.sin(i * 2.0), 0)
rig.make('caindo', [(0, idle[0]), (4, hit), (16, sag), (30, flat), (34, {**flat, 'alto@': (.05, .08, -.52)}), (40, flat), (52, flat)])

rig.save('janelas.glb')
