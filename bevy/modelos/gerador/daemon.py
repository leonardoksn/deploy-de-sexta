# O corpo de raízes: tiras pretas que se espalham no chão, garras compridas e um anel com um olho escuro e um cursor dentro.
# Grava ../daemon.glb:
#   blender -b --factory-startup --python-exit-code 1 -P daemon.py
# Materiais: `corpo`, `tela` (o olho e o cursor acesos) e `tela_apagada`, que fica atrás. O osso `cursor` só gira a seta: o giro
# dele em volta de +Y a aponta para qualquer lado.
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import numpy as np
from mathutils import Quaternion, Vector as V

from digital import ASH, X, Y, Z, Body, Rig, body_stuff, fresh, hide, key, lamp, screen_stuff, shards

fresh()
body = Body(53)
rng = body.rng
tone = lamp(light=.70)
dark = lamp(light=1.15)


def at(x, y, deep=0.0):
    """Um ponto medido na vista de frente da imagem ampliada três vezes, com a fundura em metros."""
    return V(((690 - x) / 585, deep, (1435 - y) / 585))


BONES = {'raiz': (V((0, 0, .02)), None), 'baixo': (at(705, 1130), 'raiz'), 'meio': (at(702, 840, -.04), 'baixo'), 'peito': (at(662, 590, .0), 'meio'),
         'pescoco': (at(640, 420, .02), 'peito'), 'cabeca': (at(622, 345, .05), 'pescoco')}

# ---------------------------------------------------------------- o tronco: uma tira torcida, fina na cintura

TRUNK = [((712, 1428), .56, .02, 'raiz'), ((712, 1375), .40, .0, 'raiz'), ((710, 1280), .245, .0, 'raiz'), ((704, 1150), .175, .0, {'raiz': .5, 'baixo': .5}), ((702, 1000), .125, -.02, 'baixo'),
         ((716, 860), .105, -.04, {'baixo': .5, 'meio': .5}), ((708, 740), .122, -.04, 'meio'), ((672, 620), .160, -.02, {'meio': .5, 'peito': .5}), ((642, 500), .195, .0, 'peito'),
         ((640, 430), .165, .01, 'peito'), ((632, 385), .085, .03, 'pescoco'), ((624, 330), .060, .05, 'cabeca')]
body.tube([(at(x, y, d), r, b) for (x, y), r, d, b in TRUNK], 7, lambda n, p: 'escuro' if p.z < 1.45 else tone(n, p), rough=.13, flat=.78)
for p in body.points:
    p.z = max(p.z, .004)
# placas claras do peito e dos ombros, soltas umas sobre as outras
for (x0, y0), (x1, y1), w, d, colour in (((560, 470), (575, 560), .085, .15, 'claro'), ((610, 460), (615, 575), .09, .17, 'meio'), ((655, 465), (650, 560), .075, .175, 'claro'), ((705, 440), (700, 540), .10, .16, 'claro'),
                                         ((745, 380), (720, 470), .10, .12, 'claro'), ((790, 375), (735, 425), .08, .10, 'claro'), ((530, 420), (545, 510), .075, .10, 'meio'), ((585, 400), (600, 465), .08, .13, 'escuro'),
                                         ((770, 470), (745, 590), .06, .11, 'meio'), ((560, 570), (590, 640), .05, .14, 'escuro'), ((690, 550), (680, 640), .05, .15, 'meio')):
    body.beam(at(x0, y0, d - .02), at(x1, y1, d + .005), (w, .03), (w * .55, .02), 'peito', colour, caps=False)

# tiras que descem da cintura e abrem no chão, como raízes
for i in range(17):
    a = math.tau * i / 17 + rng.normal(0, .10)
    out, side = V((math.sin(a), math.cos(a), 0)), V((math.cos(a), -math.sin(a), 0))
    far = rng.uniform(.62, .92) * (1 if abs(math.sin(a)) > .5 else .82)
    bend = side * rng.normal(0, .08)
    high = rng.uniform(.18, .34) if i % 3 else rng.uniform(.42, .60)
    body.tube([(out * .125 + at(705, 1435) + V((0, 0, high)), .034, 'baixo' if high > .45 else 'raiz'), (out * .28 + at(705, 1435) + V((0, 0, high * .48)), .075, 'raiz'), (out * .52 + bend + V((0, 0, .050)), .060, 'raiz'),
               (out * far + bend * 1.6 + V((0, 0, .008)), .010, 'raiz')], 3, 'partido' if i % 6 == 0 else 'escuro' if i % 2 else dark, rough=.30, caps=False, flat=.6)
# cacos de cor caídos por cima
for i in range(22):
    a, far, z = rng.random() * math.tau, rng.uniform(.20, .82), 0
    z = float(np.interp(far, [.18, .25, .40, .60, .85], [.36, .20, .085, .05, .01])) + .02
    size = rng.uniform(.06, .13)
    turn = Quaternion(Z, -a) @ Quaternion(X, math.radians(-90 + min(80, 14 / far)) ) @ Quaternion(Y, rng.random() * 3)
    spot = V((math.sin(a) * far, math.cos(a) * far, z)) + V((at(705, 0).x, 0, 0))
    body.plate(spot, size, size * rng.uniform(.6, 1.1), 'raiz', turn, tone='partido' if i % 2 else 'escuro', back=None)
# a ponta comprida e clara que sai do lado
body.tube([(at(655, 1000, .07), .030, 'baixo'), (at(575, 1075, .15), .046, 'baixo'), (at(490, 1160, .21), .036, 'baixo'), (at(425, 1205, .24), .030, 'baixo'), (at(372, 1232, .25), .008, 'baixo')], 4, 'partido', rough=.2, flat=.55)

# ---------------------------------------------------------------- os braços e as garras

ARMS = {'d': [((545, 455), .070, .0), ((480, 515), .052, .02), ((425, 580), .058, .05), ((330, 655), .044, .09), ((255, 765), .036, .13), ((195, 838), .050, .17)],
        'e': [((800, 415), .070, .0), ((880, 470), .058, .01), ((940, 575), .048, .03), ((1000, 650), .044, .05), ((1050, 790), .036, .09), ((1068, 868), .046, .11)]}
for side, path in ARMS.items():
    upper, fore, hand = (f'{n}_{side}' for n in ('braco', 'antebraco', 'mao'))
    who = ['peito', upper, upper, {upper: .5, fore: .5}, {fore: .7, hand: .3}, hand]
    body.tube([(at(*p, d), r, b) for (p, r, d), b in zip(path, who)], 4, tone, rough=.24)
    BONES |= {upper: (at(*path[0][0], .0), 'peito'), fore: (at(*path[3][0], path[3][2]), upper), hand: (at(*path[4][0], path[4][2]), fore)}
    # farpas nas juntas
    for (p, r, d), who_ in ((path[2], upper), (path[3], fore)):
        out = 1 if side == 'd' else -1
        body.beam(at(*p, d) + V((-.02 * out, 0, .01)), at(*p, d - .03) + V((.03 * out, 0, .11)), (.05, .04), (.01, .01), who_, 'claro' if side == 'e' else 'escuro')
CLAWS = {'d': [([(175, 850), (112, 930), (58, 1025), (32, 1150), (130, 1312), (236, 1304)], .17, 'dedo_d'), ([(172, 868), (146, 1000), (152, 1100), (212, 1182), (272, 1212)], .23, 'dedo_d'),
               ([(212, 850), (226, 930), (206, 1012)], .20, 'polegar_d')],
         'e': [([(1082, 885), (1114, 1000), (1108, 1080), (1096, 1145)], .11, 'dedo_e'), ([(1068, 890), (1078, 985), (1098, 1060), (1092, 1100)], .17, 'dedo_e'), ([(1040, 885), (1014, 940), (1018, 1050)], .16, 'polegar_e')]}
for side, claws in CLAWS.items():
    for path, deep, bone in claws:
        BONES.setdefault(bone, (at(*path[1], deep), f'mao_{side}'))
        n = len(path) - 1
        body.tube([(at(*p, deep + .03 * math.sin(math.pi * i / n)), .033 * (1 - .55 * i / n) if i < n else .006, f'mao_{side}' if i == 0 else bone) for i, p in enumerate(path)], 3, 'sangue' if bone == 'dedo_e' else dark, rough=.16, caps=False)

# ---------------------------------------------------------------- os galhos: atrás da cabeça, nos ombros e na cintura

BRANCHES = [
    ('galho_d', 'cabeca', [(560, 135), (500, 120), (432, 180), (342, 240), (345, 330), (356, 400)], (-.06, -.14, -.16, -.12, -.08, -.06), .042), ('galho_d', None, [(440, 178), (418, 215), (424, 300)], (-.15, -.12, -.10), .028),
    ('galho_d', None, [(505, 108), (450, 150), (385, 118), (305, 105)], (-.14, -.18, -.20, -.22), .030), ('galho_e', 'cabeca', [(690, 140), (738, 78), (775, 38)], (-.06, -.14, -.18), .034),
    ('galho_e', 'cabeca', [(700, 135), (790, 142), (858, 172)], (-.06, -.12, -.14), .034), ('galho_e', None, [(800, 112), (868, 78), (948, 98)], (-.18, -.20, -.22), .026),
    ('ramo_e', 'peito', [(800, 380), (848, 318), (902, 350), (922, 445), (965, 508), (1050, 520), (1112, 560)], (-.05, -.08, -.10, -.10, -.08, -.06, -.05), .034),
    ('ramo_e', None, [(1055, 492), (1062, 430), (1090, 412), (1140, 440)], (-.12, -.12, -.12, -.10), .020), ('ramo_e', None, [(1165, 490), (1192, 530), (1165, 580), (1130, 625)], (-.02, .0, .0, .0), .020),
    ('ramo_d', 'braco_d', [(372, 590), (292, 572), (264, 515), (305, 480), (335, 440)], (.02, .0, -.03, -.05, -.06), .026), ('ramo_d', 'braco_d', [(352, 580), (385, 535), (430, 605), (490, 612), (512, 545)], (.03, .10, .12, .10, .06), .024),
    ('ramo_c', 'meio', [(602, 700), (572, 740), (590, 795), (630, 818)], (.04, .06, .06, .04), .018), ('ramo_c', 'meio', [(735, 780), (778, 740), (765, 690)], (.0, .0, .0), .018),
    ('ramo_c', 'baixo', [(650, 925), (592, 975), (528, 1032)], (.04, .08, .10), .026), ('ramo_c', 'baixo', [(760, 930), (832, 998), (850, 1105), (822, 1155)], (.0, .02, .02, .03), .026),
    ('ramo_c', 'peito', [(780, 520), (795, 560), (778, 600)], (-.02, -.02, .0), .018)]
BONES |= {'galho_d': (at(540, 130, -.08), 'cabeca'), 'galho_e': (at(690, 138, -.08), 'cabeca'), 'ramo_e': (at(800, 380, -.05), 'peito'), 'ramo_d': (at(365, 585, .02), 'braco_d'),
          'ramo_c': (at(700, 830, .0), 'meio')}
for bone, first, path, deeps, thick in BRANCHES:
    n = len(path) - 1
    body.tube([(at(*p, d), thick * (1 - .72 * i / n), first if i == 0 and first else bone) for i, (p, d) in enumerate(zip(path, deeps))], 3, dark, rough=.28, caps=False)
# os blocos nas pontas dos galhos, e os que já se soltaram
for (x, y), (w, h), d, bone in (((332, 104), (.10, .06), -.22, 'galho_d'), ((762, 36), (.09, .055), -.18, 'galho_e'), ((932, 92), (.07, .05), -.22, 'galho_e'), ((840, 160), (.07, .06), -.14, 'galho_e'),
                                ((235, 195), (.055, .12), -.10, 'solto_0'), ((232, 318), (.055, .10), -.05, 'solto_0'), ((142, 372), (.06, .045), -.05, 'solto_0'),
                                ((1000, 220), (.06, .11), -.12, 'solto_1'), ((1032, 270), (.03, .015), -.12, 'solto_1'),
                                ((492, 1085), (.055, .05), .12, 'solto_2')):
    BONES.setdefault(bone, (at(x, y, d), 'baixo' if bone == 'solto_2' else 'cabeca'))
    body.box(at(x, y, d), (w, .05, h), bone, 'escuro', turn=Quaternion(Y, rng.normal(0, .25)) @ Quaternion(Z, rng.normal(0, .4)))
body.beam(at(218, 330, -.05), at(158, 366, -.05), (.022, .022), (.018, .018), 'solto_0', 'partido')

# ---------------------------------------------------------------- a cabeça: o anel, o olho e a seta

EYE = at(606, 224, .13)
LOOK = Quaternion(Z, math.radians(10)) @ Quaternion(X, math.radians(-3))
m = LOOK.to_matrix()
SIDES = 12


def around(r, y, k, tall=1.06):
    a = math.tau * (k + .5) / SIDES
    return EYE + m @ V((math.cos(a) * r, y, math.sin(a) * r * tall))


# o perfil do anel: beira de dentro, frente, quina de fora, costas
PROFILE = [(.150, .0), (.162, .052), (.196, .046), (.216, .0), (.205, -.075), (.12, -.115)]
wheel = [[body.point(around(r * (1 + rng.normal(0, .012)), y, k), 'cabeca') for k in range(SIDES)] for r, y in PROFILE]
for ring, (inner, outer) in enumerate(zip(wheel, wheel[1:])):
    for k in range(SIDES):
        n = (k + 1) % SIDES
        ids = [inner[k], inner[n], outer[n], outer[k]]
        a, b, c = (body.points[i] for i in ids[:3])
        normal = (b - a).cross(c - a).normalized()
        colour = 'claro' if ring in (1, 2) or ring == 3 and normal.z > -.3 else 'meio' if ring == 0 else 'escuro'
        body.face(ids, colour)
body.face(wheel[-1], 'escuro')
# a nuca, de onde saem os galhos e o pescoço
body.tube([(EYE + m @ V((0, -.08, .02)), .10, 'cabeca'), (EYE + m @ V((.0, -.17, -.02)), .11, 'cabeca'), (at(628, 330, -.02), .06, 'cabeca')], 5, 'escuro', rough=.2)

S = 64
LENS, ARROW = (0, 0, 40, 40), (44, 0, 60, 20)
yy, xx = np.mgrid[0:40, 0:40].astype(np.float32)
round_ = np.hypot(xx - 19.5, yy - 19.5) / 20
deep_ = shards(np.random.default_rng(2), 40, 40, [(.02, .015, .05), (.035, .03, .10), (.06, .05, .17), (.015, .01, .03)], [.35, .3, .15, .2], 6, long=.6)
for y, x0, x1, c in ((8, 10, 30, .9), (20, 4, 22, 1.4), (21, 24, 35, .8), (27, 8, 28, 1.0), (33, 14, 26, .7)):
    deep_[y, x0:x1] = np.array([.055, .05, .20]) * c
deep_ *= np.clip(1.25 - round_ ** 2 * .9, .15, 1.2)[..., None]
colour, light, cold = (np.zeros((S, S, 3), np.float32) for _ in range(3))
colour[0:40, 0:40], light[0:40, 0:40], cold[0:40, 0:40] = deep_, deep_ * .75, deep_ * .5 + .008
cover = np.ones((S, S), np.float32)
ART = ['X...............', 'XX..............', 'XXX.............', 'XXXX............', 'XXXXX...........', 'XXXXXX..........', 'XXXXXXX.........', 'XXXXXXXX........', 'XXXXXXXXX.......', 'XXXXXXXXXX......',
       'XXXXXXXXXXX.....', 'XXXXXXXXXXXX....', 'XXXXXXX.........', 'XXX.XXXX........', 'XX..XXXX........', 'X....XXXX.......', '.....XXXX.......', '......XXXX......', '......XXX.......', '................']
for row, line in enumerate(ART):
    for col, mark in enumerate(line):
        y, x = row, 44 + col
        cover[y, x] = mark == 'X'
        t = min(1, (row * .6 + col) / 16)
        blue = np.array([.42, .82, 1.0]) * (1 - t) + np.array([.10, .36, .95]) * t
        edge = col == 0 or line[col - 1] != 'X'
        colour[y, x] = light[y, x] = (np.array([.80, .95, 1.0]) if edge and row < 12 else blue)
        cold[y, x] = np.array([.10, .12, .17])
body_lens = [EYE + m @ V((math.cos(math.tau * (k + .5) / SIDES) * .158, .0, math.sin(math.tau * (k + .5) / SIDES) * .158 * 1.06)) for k in range(SIDES)]
for push, stuff in ((.006, 'tela'), (.0, 'tela_apagada')):
    ids = [body.point(p + m @ V((0, push, 0)), 'cabeca') for p in body_lens]
    # de frente, +X está à esquerda
    spots = [(20 - math.cos(math.tau * (k + .5) / SIDES) * 19.5, 20 - math.sin(math.tau * (k + .5) / SIDES) * 19.5) for k in range(SIDES)]
    body.face(ids[::-1], stuff=stuff, spots=spots[::-1])
# a seta gira em volta do meio do olho; o osso dela fica ali
HIGH = .205
for push, stuff in ((.030, 'tela'), (.024, 'tela_apagada')):
    body.plate(EYE + m @ V((-.012, push, -.012)), HIGH * .8, HIGH, 'cursor', LOOK, ARROW, back=None, stuff=stuff)
BONES['cursor'] = (EYE + m @ V((0, .027, 0)), 'cabeca')

stuffs = {'corpo': body_stuff('corpo', hide(53)), 'tela': screen_stuff('tela', colour * .5, light, cover), 'tela_apagada': screen_stuff('tela_apagada', cold, cold * .06, cover)}
mesh = body.built('daemon', stuffs, {'corpo': (256, 256), 'tela': (S, S), 'tela_apagada': (S, S)})
print('TRIANGULOS', body.triangles())

# ---------------------------------------------------------------- poses

rig = Rig(mesh, BONES)


def sway(a, far=5.0):
    """Os galhos e os pedaços soltos se mexem devagar, como dentro d'água."""
    return {'galho_d': (0, far * math.sin(a), far * .6 * math.cos(a)), 'galho_e': (0, far * math.sin(a + 1.8), far * .6 * math.cos(a + 1.2)), 'ramo_e': (0, far * math.sin(a + .9), far * math.cos(a)),
            'ramo_d': (far * math.cos(a), far * math.sin(a + 2.4), 0), 'ramo_c': (0, far * .5 * math.sin(a + .4), far * .6 * math.cos(a + 2)),
            'solto_0@': (.02 * math.cos(a), 0, .03 * math.sin(a)), 'solto_1@': (.02 * math.sin(a), 0, .03 * math.cos(a + 1)), 'solto_2@': (0, .02 * math.sin(a), .03 * math.sin(a + 2))}


ROUND = math.tau / 4
idle = [{'baixo': (0, 1.5 * math.sin(ROUND * i), 2 * math.sin(ROUND * i)), 'meio': (1.5 * math.sin(ROUND * i), -2 * math.sin(ROUND * i), 0), 'peito': (1.5 * math.cos(ROUND * i) - 1.5, 1.5 * math.sin(ROUND * i), 0),
         'cabeca': (0, 4 * math.sin(ROUND * i + .5) - 2, 4 * math.sin(ROUND * i)), 'braco_d': (2 * math.sin(ROUND * i), 0, 0), 'braco_e': (-2 * math.sin(ROUND * i), 0, 0),
         'dedo_d': (0, 7 * (i % 2), 0), 'dedo_e': (0, -8 * (i % 2), 0), **sway(ROUND * i)} for i in range(5)]
rig.make('parado', [(i * 30, k) for i, k in enumerate(idle)])


def glide(phase):
    """Desliza: o tronco ondula de lado e as garras vão à frente, uma de cada vez. Dois metros por volta."""
    a = math.tau * phase
    return {'linear': True, 'raiz': (0, 0, 6 * math.sin(a)), 'baixo': (9, 6 * math.sin(a), 0), 'meio': (7, -9 * math.sin(a - .6), 0), 'peito': (6, 6 * math.sin(a - 1.2), 8 * math.cos(a)),
            'cabeca': (-18, -4 * math.sin(a - 1.6), -6 * math.cos(a)), 'braco_d': (-22 + 16 * math.cos(a), 0, 0), 'antebraco_d': (-14 + 8 * math.sin(a), 0, 0),
            'braco_e': (-22 - 16 * math.cos(a), 0, 0), 'antebraco_e': (-14 - 8 * math.sin(a), 0, 0), **sway(a, 9)}


rig.make('andando', [(i * 5, glide(i / 12)) for i in range(13)])

# O ataque: encolhe o tronco e abre os braços; a seta gira e aponta para baixo, para quem está na frente; então fecha as garras.
coiled = {'baixo': (-10, 0, 0), 'meio': (-14, 0, 0), 'peito': (-8, 0, 0), 'cabeca': (22, 0, 0), 'cursor': (0, -100, 0), 'braco_d': (-34, 46, 0), 'antebraco_d': (-46, 26, 0), 'mao_d': (-10, 0, 0),
          'braco_e': (-34, -48, 0), 'antebraco_e': (-46, -26, 0), 'mao_e': (-10, 0, 0), 'dedo_d': (0, 22, 0), 'dedo_e': (0, -22, 0), **sway(1, 14)}
held = {**coiled, 'meio': (-17, 0, 0), 'cursor': (0, -128, 0), 'braco_d': (-38, 52, 0), 'braco_e': (-38, -54, 0), **sway(1.6, 16)}
shut = {'baixo': (20, 0, 0), 'meio': (18, 0, 0), 'peito': (14, 0, 0), 'cabeca': (-34, 0, 0), 'cursor': (0, -128, 0), 'braco_d': (-74, -14, 0), 'antebraco_d': (-22, -20, 0), 'mao_d': (10, -8, 0),
        'braco_e': (-74, 14, 0), 'antebraco_e': (-22, 20, 0), 'mao_e': (10, 8, 0), 'dedo_d': (0, -26, 0), 'dedo_e': (0, 26, 0), **sway(3, 18)}
spent = {**shut, 'baixo': (23, 0, 0), 'braco_d': (-60, -8, 0), 'braco_e': (-60, 8, 0), **sway(3.6, 8)}
rig.make('golpeando', [(0, idle[0]), (12, coiled), (21, held), (25, shut), (33, spent), (40, spent), (60, idle[0])])

hit = {'baixo': (-8, 6, 0), 'meio': (-16, 10, 0), 'peito': (-14, 8, 14), 'cabeca': (-22, 24, 18), 'cursor': (0, 40, 0), 'braco_d': (-30, 24, 0), 'braco_e': (-36, -26, 0), 'antebraco_d': (-30, 0, 0), 'antebraco_e': (-34, 0, 0), **sway(2, 22)}
bowed = {'baixo': (8, 0, 0), 'meio': (14, -4, 0), 'peito': (14, 0, 0), 'cabeca': (12, -14, 0), **sway(3, 10)}
rig.make('ferido', [(0, idle[0]), (3, hit), (7, hit), (16, bowed), (28, idle[0])])

# Cai: a cintura cede, ele se dobra para a frente e escorre para dentro das raízes; o anel fica no chão, com a seta para baixo.
bent = {'baixo@': (0, .03, -.20), 'baixo': (26, 4, 0), 'meio': (26, 0, 0), 'peito': (16, 6, 0), 'cabeca': (10, 14, 0), 'cursor': (0, -90, 0), 'braco_d': (-112, 14, 0), 'braco_e': (-108, -14, 0), **sway(2, 12)}
flat = {'raiz*': 1.12, 'baixo@': (0, .10, -.42), 'baixo': (74, 4, 0), 'meio@': (0, 0, -.12), 'meio': (14, 0, 10), 'peito@': (0, 0, -.08), 'peito': (0, 6, 6), 'pescoco': (-20, 0, 0), 'cabeca': (-44, 12, 10), 'cursor': (0, -135, 0),
        'braco_d': (-176, 34, 0), 'antebraco_d': (12, 10, 0), 'mao_d': (8, 0, 0), 'braco_e': (-176, -36, 0), 'antebraco_e': (12, -10, 0), 'mao_e': (8, 0, 0), **sway(4, 6)}
rig.make('caindo', [(0, idle[0]), (4, hit), (16, bent), (30, flat), (34, {**flat, 'baixo@': (0, .10, -.39)}), (40, flat), (54, flat)])

rig.save('daemon.glb')
