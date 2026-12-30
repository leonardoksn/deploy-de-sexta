# O gabinete com boca: uma caixa cinza rasgada na frente, sobre patas compridas de garras. Grava ../processo.glb:
#   blender -b --factory-startup --python-exit-code 1 -P processo.py
# Materiais: `corpo` e `boca` (o rasgo e o que escorre dele, com luz própria fraca e parada).
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import numpy as np
from mathutils import Quaternion, Vector as V

from digital import (ASH, ASH_SHARE, BLOOD, BLOOD_SHARE, COAL, COAL_SHARE, X, Y, Z, Body, Rig, body_stuff, fresh, hide, key, lamp,
                     screen_stuff, shards)
from materia import few_colours

fresh()
body = Body(23)
rng = body.rng
tone = lamp(light=.50, up=.75, front=.30)
dark = lamp(light=1.1)
# Na imagem há uma quinta pata, menor, do lado direito dela. Falso deixa só as quatro grandes.
FIFTH = False

# ---------------------------------------------------------------- a folha: a frente, o lado e o alto do gabinete

sheet = hide(23)
FRONT, SIDE, TOP = (0, 128, 48, 192), (48, 128, 100, 192), (100, 128, 148, 180)
CLEAN = [s * k for s, k in zip(ASH_SHARE, (1.5, 1.3, 1.0, .5, .2, .5, .5, .1))]


def part(region):
    x0, y0, x1, y1 = region
    return sheet[y0:y1, x0:x1]


for region, bright in ((FRONT, .92), (SIDE, .58), (TOP, .86)):
    x0, y0, x1, y1 = region
    part(region)[:] = shards(rng, x1 - x0, y1 - y0, ASH, CLEAN, 5.5, long=1.5) * bright
GAP = np.array([.03, .025, .035], np.float32)
front = part(FRONT)
# a borda clara, as duas gavetas de disco e os frisos
front[:2] = front[:2] * 1.25 + .06
front[:, :2] = front[:, :2] * 1.2 + .04
front[:, -3:] = front[:, -3:] * 1.25 + .05
for y0, y1, x0, x1 in ((6, 11, 4, 18), (7, 12, 30, 43), (16, 18, 3, 25), (17, 19, 27, 44), (22, 23, 3, 45), (3, 4, 3, 45)):
    front[y0:y1, x0:x1] = GAP
front[8, 7:15] = [.20, .34, .30]
front[9, 33:40] = [.25, .22, .32]
for y in (30, 36, 42, 48, 54, 59):
    front[y, 3:9] = front[y, 40:45] = GAP * 1.6
side = part(SIDE)
side[:, :2] = side[:, :2] * 1.5
for y0, y1, x0, x1 in ((8, 9, 5, 34), (8, 24, 5, 6), (24, 25, 5, 34), (8, 25, 33, 34), (30, 31, 9, 28), (30, 42, 9, 10), (42, 43, 9, 28), (30, 43, 27, 28),
                       (0, 64, 39, 41), (48, 49, 5, 36), (52, 53, 5, 36), (56, 57, 5, 36)):
    side[y0:y1, x0:x1] = GAP * 1.4
side[12:21, 9:30] *= 1.35
side[:, 41:] *= .55
top = part(TOP)
for y in range(6, 48, 7):
    top[y:y + 2, 4 + rng.integers(0, 6):44 - rng.integers(0, 10)] = GAP * 1.5
# a ferrugem de sangue em volta do rasgo
y, x = np.mgrid[0:64, 0:48].astype(np.float32)
near = np.clip(1.25 - np.hypot((x - 23) / 20, (y - 40) / 24), 0, 1)
stain = shards(rng, 48, 64, BLOOD, BLOOD_SHARE, 4.0)
patchy = (rng.random((64, 48)) * .5 + .5 * np.sin(x * .9 + 2 * np.sin(y * .5)) ** 2) < near * 1.5
keep = front.mean(-1) > .06
front[patchy & keep] = (stain * .75 + front * .25)[patchy & keep]

# ---------------------------------------------------------------- o gabinete

WIDE, DEEP, LOW, HIGH = .47, .50, .76, 1.37
MID_Y = .24
F = MID_Y + DEEP / 2
corners = {(x, y, z): body.point((x * WIDE / 2, MID_Y + y * DEEP / 2, HIGH if z > 0 else LOW), 'caixa') for x in (-1, 1) for y in (-1, 1) for z in (-1, 1)}
c = corners
# De fora: a borda esquerda de quem olha para cada lado vem primeiro.
body.face([c[-1, 1, -1], c[-1, -1, -1], c[-1, -1, 1], c[-1, 1, 1]], region=SIDE)
body.face([c[1, -1, -1], c[1, 1, -1], c[1, 1, 1], c[1, -1, 1]], region=(SIDE[2], SIDE[1], SIDE[0], SIDE[3]))
body.face([c[-1, -1, -1], c[1, -1, -1], c[1, -1, 1], c[-1, -1, 1]], region=SIDE)
body.face([c[1, 1, 1], c[-1, 1, 1], c[-1, -1, 1], c[1, -1, 1]], region=TOP)
body.face([c[-1, 1, -1], c[1, 1, -1], c[1, -1, -1], c[-1, -1, -1]], 'escuro')


def on_front(p):
    """Onde um ponto da frente cai na folha."""
    return FRONT[0] + (.5 - p[0] / WIDE) * 48, FRONT[3] - (p[2] - LOW) / (HIGH - LOW) * 64


# A frente é um anel em volta do rasgo, que é um buraco de verdade.
EDGE = [(1, -1), (.35, -1), (-.35, -1), (-1, -1), (-1, .1), (-1, 1), (-.1, 1), (1, 1), (1, .1)]
RIM = [(.125, .84), (.06, .775), (-.045, .77), (-.115, .83), (-.150, .985), (-.105, 1.115), (.01, 1.145), (.115, 1.10), (.155, .98)]
outer = [c[1, 1, -1] if e == (1, -1) else c[-1, 1, -1] if e == (-1, -1) else c[-1, 1, 1] if e == (-1, 1) else c[1, 1, 1] if e == (1, 1)
         else body.point((e[0] * WIDE / 2, F, LOW + (e[1] + 1) / 2 * (HIGH - LOW)), 'caixa') for e in EDGE]
rim = [body.point((x, F + .006, z), 'caixa') for x, z in RIM]
deep = [body.point((x * .72, F - .20, 1.0 + (z - .97) * .66), 'caixa') for x, z in RIM]
for i in range(len(RIM)):
    j = (i + 1) % len(RIM)
    ring = [outer[i], outer[j], rim[j], rim[i]]
    # de frente, +X está à esquerda: o anel anda da esquerda para a direita embaixo
    body.face(ring, spots=[on_front(body.points[k]) for k in ring])
MOUTH, DRIP, THROAT = (0, 0, 32, 16), (32, 0, 64, 64), (0, 16, 32, 48)
for i in range(len(RIM)):
    j = (i + 1) % len(RIM)
    body.face([rim[i], rim[j], deep[j], deep[i]], stuff='boca', region=(i * 3, 0, i * 3 + 4, 16), turn=2)
middle = body.point((0, F - .23, .98), 'caixa')
for i in range(len(RIM)):
    body.face([deep[i], deep[(i + 1) % len(RIM)], middle], stuff='boca', region=THROAT)
# carne solta na beira: farpas para dentro e para fora
for i, (x, z) in enumerate(RIM):
    out = V((x, 0, z - .97)).normalized()
    a = V((x, F, z)) + out * .025
    side_ = V((-out.z, 0, out.x)) * .035
    for sway_ in (-1, 1):
        at = a + side_ * sway_
        ids = [body.point(at + side_ * .55, 'caixa'), body.point(at - side_ * .55, 'caixa'), body.point(at - out * (.075 + .02 * sway_) + V((0, .035, 0)), 'caixa')]
        body.outward(ids, V((x, F - .5, z)), 'escuro', 'boca', (i * 3, 0, i * 3 + 4, 14))

# O que escorre: fios grossos da boca até perto do chão, que grudam na frente do gabinete e descem pelo peito.
STRINGS = [(.115, .92, .56, .022), (.085, .88, .44, .026), (.050, .86, .52, .028), (.018, .87, .36, .030), (-.015, .85, .47, .028), (-.045, .88, .33, .030),
           (-.080, .87, .50, .024), (-.110, .93, .60, .022), (.0, .98, .62, .035), (-.07, 1.0, .70, .026), (.07, 1.0, .68, .026)]
for i, (x, high, low, wide) in enumerate(STRINGS):
    lean = -.10 * (high - low)
    path = [(V((x, F - .05, high + .03)), wide * .8, 'caixa'), (V((x * 1.05, F + .035, high - .05)), wide, 'caixa'),
            (V((x * 1.1 + lean * .4, F + .045 - .01 * (i % 3), (high + low) / 2)), wide * .85, 'fio'),
            (V((x * 1.15 + lean, F - .02 + .03 * (i % 2), low)), wide * .30, 'fio')]
    rings = []
    for spot, radius, bone in path:
        turn = rng.random() * .5
        rings.append([body.point(spot + V((math.cos(turn + math.tau * k / 3) * radius, math.sin(turn + math.tau * k / 3) * radius * .7, 0)), bone) for k in range(3)])
    u = 32 + (i * 5) % 27
    body.solid(rings, 'escuro', stuff='boca', caps=False, regions={(r, k): (u + k, 42 - r * 21, u + k + 3, 63 - r * 21) for r in range(3) for k in range(3)})

# ---------------------------------------------------------------- o corpo baixo


def pull(spots, bone=None):
    return [(V(p), r, b or bone) for p, r, b in spots]


body.tube(pull([((0, .46, .60), .10, 'peito'), ((0, .33, .62), .21, 'peito'), ((.0, .12, .62), .27, 'peito'), ((.0, -.12, .585), .25, 'peito'), ((-.0, -.36, .55), .20, 'traseiro'),
                ((-.02, -.60, .55), .19, 'traseiro'), ((-.02, -.82, .60), .09, 'traseiro')]), 7, tone, rough=.22)
# o que sobe do corpo e agarra a caixa por baixo
for x, y, z in ((.24, .30, .86), (-.25, .28, .84), (.22, .02, .90), (-.24, .02, .92), (.0, -.05, .95), (.13, .47, .80), (-.14, .47, .79)):
    body.tube([(V((x * .8, y * .8, .62)), .10, 'peito'), (V((x * 1.05, y * 1.04, .74)), .065, 'peito'), (V((x, y * 1.02 + .01, z)), .012, 'caixa')], 4, dark, rough=.2)
# trapos que pendem da barriga
for x, y, low in ((.08, .30, .36), (-.12, .20, .30), (.02, .02, .27), (-.10, -.15, .31), (.12, -.30, .33), (-.06, -.45, .34)):
    base = [body.point((x + math.cos(a) * .075, y + math.sin(a) * .09, .46), 'peito' if y > -.2 else 'traseiro') for a in (.3, 2.4, 4.5)]
    body.spike(base, body.point((x + .02, y - .03, low), 'peito' if y > -.2 else 'traseiro'), 'escuro')

# ---------------------------------------------------------------- as patas

LEGS = {
    'fd': [((.20, .14, .66), .13), ((.46, .24, .74), .095), ((.72, .36, .70), .10), ((.94, .46, .76), .085), ((1.09, .55, .54), .075), ((1.09, .60, .40), .055), ((1.10, .63, .31), .062)],
    'fe': [((-.20, .16, .68), .14), ((-.38, .28, .76), .12), ((-.56, .42, .74), .105), ((-.63, .55, .62), .085), ((-.655, .62, .40), .080), ((-.66, .65, .37), .055), ((-.66, .68, .28), .068)],
    'te': [((-.10, -.48, .58), .17), ((-.27, -.72, .60), .145), ((-.44, -.95, .74), .12), ((-.60, -1.15, 1.0), .085), ((-.72, -1.28, .66), .085), ((-.80, -1.36, .38), .058), ((-.81, -1.38, .29), .070)],
    'td': [((.10, -.48, .56), .15), ((.28, -.62, .60), .11), ((.46, -.78, .70), .095), ((.62, -.92, .80), .075), ((.76, -1.02, .50), .070), ((.86, -1.08, .29), .045), ((.88, -1.09, .22), .052)]}
KNEE, ANKLE = 3, 5
if FIFTH:
    LEGS['md'] = [((.15, -.10, .54), .12), ((.32, -.10, .60), .09), ((.48, -.08, .60), .08), ((.60, -.06, .60), .065), ((.68, .0, .40), .055), ((.76, .06, .25), .040), ((.78, .08, .19), .048)]
CLAWS = {'fd': (4, .33), 'fe': (4, .30), 'te': (3, .36), 'td': (3, .28), 'md': (3, .24)}
BONES = {'traseiro': (V((0, -.25, .56)), 'peito'), 'peito': (V((0, .10, .60)), None), 'caixa': (V((0, .15, .76)), 'peito'), 'fio': (V((0, .50, .86)), 'caixa')}
BONES = {'peito': BONES['peito'], 'traseiro': BONES['traseiro'], 'caixa': BONES['caixa'], 'fio': BONES['fio']}
for leg, path in LEGS.items():
    thigh, shin, foot = (f'{n}_{leg}' for n in ('coxa', 'canela', 'pe'))
    who = [thigh, thigh, thigh, {thigh: .5, shin: .5}, shin, {shin: .5, foot: .5}, foot]
    body.tube([(V(p), r, b) for (p, r), b in zip(path, who)], 5, tone if leg in ('fe', 'te') else lamp(.75, .75, .3), rough=.24)
    up = 'traseiro' if leg[0] == 't' else 'peito'
    BONES |= {thigh: (V(path[0][0]), up), shin: (V(path[KNEE][0]), thigh), foot: (V(path[ANKLE][0]), shin)}
    # calombos nas juntas
    k = V(path[KNEE][0])
    base = [body.point(k + V((math.cos(a) * .075, math.sin(a) * .075, .02)), who[3]) for a in (.2, 2.3, 4.4)]
    body.spike(base, body.point(k + V((0, 0, .15 if leg == 'te' else .10)), who[3]), tone)
    # as garras se abrem em leque e dobram para o chão
    palm = V(path[-1][0])
    away = V((palm.x, palm.y - path[0][0][1], 0)).normalized()
    many, far = CLAWS[leg]
    for i in range(many):
        a = (i - (many - 1) / 2) * (2.1 / many) + (.0 if i else -.1)
        way = Quaternion(Z, a) @ away
        # primeiro para fora e um pouco para cima, depois para baixo: como dedos apoiados nas pontas
        joint = palm + way * far * (.50 + .06 * (i % 2))
        joint.z = palm.z * (.80 - .12 * (i % 2))
        last = palm + way * far * (.70 + .08 * (i % 2))
        last.z = palm.z * .38
        tip = palm + way * far * (.66 + .16 * (i % 2))
        tip.z = .004
        colour = 'sangue' if (i + len(leg) + (leg == 'te')) % 3 == 0 else tone if leg in ('fe', 'fd') else 'meio'
        body.tube([(palm - way * .02 + V((0, 0, -.01)), .038, foot), (joint, .030, foot), (last, .024, foot), (tip, .007, foot)], 3, colour, rough=.12, caps=False)
    if many == 4 or leg == 'te':
        way = -away
        tip = palm + way * .20
        tip.z = .05
        body.tube([(palm, .034, foot), (palm + way * .13 + V((0, 0, -.03)), .026, foot), (tip, .006, foot)], 3, 'meio', rough=.1, caps=False)

# ---------------------------------------------------------------- os cabos: arcos quebrados, do alto da caixa até o corpo

CABLES = {
    'cabo_0': [((.10, .06, 1.35), .055), ((.12, .05, 1.52), .035), ((.20, .06, 1.72), .030), ((.42, .14, 1.79), .026), ((.60, .24, 1.62), .024), ((.52, .27, 1.44), .022), ((.50, .30, 1.22), .022), ((.40, .30, .98), .022), ((.26, .26, .78), .03)],
    'cabo_1': [((-.06, -.0, 1.35), .055), ((-.06, -.06, 1.52), .038), ((-.10, -.24, 1.67), .032), ((-.14, -.44, 1.58), .026), ((-.17, -.58, 1.40), .024), ((-.16, -.62, 1.14), .024), ((-.12, -.58, .92), .028), ((-.08, -.52, .70), .035)],
    'cabo_2': [((-.16, -.0, 1.28), .035), ((-.20, -.16, 1.36), .030), ((-.22, -.36, 1.28), .028), ((-.27, -.50, 1.38), .032), ((-.30, -.58, 1.54), .032), ((-.36, -.76, 1.60), .030), ((-.44, -.98, 1.32), .026), ((-.42, -.98, 1.12), .028), ((-.30, -.86, .92), .028), ((-.22, -.74, .68), .035)],
    'cabo_3': [((-.10, -.56, .74), .034), ((-.14, -.62, .98), .026), ((-.20, -.74, 1.06), .022), ((-.27, -.86, 1.0), .010)],
    'cabo_4': [((.08, -.01, 1.02), .03), ((.10, -.12, 1.05), .024), ((.10, -.22, .90), .024), ((.08, -.26, .66), .03)]}
for name, path in CABLES.items():
    n = len(path) - 1
    first = 'traseiro' if name == 'cabo_3' else 'caixa'
    BONES[name] = (V(path[0][0]), first)
    last = 'peito' if name in ('cabo_0', 'cabo_4') else 'traseiro'
    body.tube([(V(p), r, first if i == 0 else (last if i == n and name != 'cabo_3' else name)) for i, (p, r) in enumerate(path)], 4 if name != 'cabo_4' else 3,
              lamp(.70, .8, .2), rough=.18, caps=False)

# ---------------------------------------------------------------- a boca

flesh = np.zeros((64, 64, 3), np.float32)
r = np.random.default_rng(9)
flesh[0:16, 0:32] = shards(r, 32, 16, BLOOD, BLOOD_SHARE, 3.6)
flesh[8:16, 0:32] *= np.linspace(.8, .15, 8)[:, None, None]
flesh[16:48, 0:32] = np.array([.020, .004, .008]) * (.5 + r.random((32, 32, 1)))
# fios que descem: cada coluna tem o tom dela, quase todos escuros, com um brilho aqui e ali
drip = np.array(BLOOD, np.float32)[r.choice(len(BLOOD), 32, p=np.array([.24, .10, .30, .05, .05, .24, .02]))][None] * (.42 + .45 * r.random((64, 32, 1)))
cut = r.random((16, 32)) < .22
drip[np.repeat(cut, 4, 0)] *= .25
flesh[:, 32:] = drip
flesh = few_colours(np.clip(flesh, 0, 1), 32)
red = flesh * np.array([1.0, .35, .35], np.float32)
red[flesh[..., 0] < flesh[..., 1] * 2.2] *= .25

stuffs = {'corpo': body_stuff('corpo', sheet), 'boca': screen_stuff('boca', flesh, red * .62)}
mesh = body.built('processo', stuffs, {'corpo': (256, 256), 'boca': (64, 64)})
print('TRIANGULOS', body.triangles())

# ---------------------------------------------------------------- poses

rig = Rig(mesh, BONES, {leg: (f'coxa_{leg}', f'canela_{leg}', f'pe_{leg}') for leg in LEGS})
FEET = {leg + '!': (0, 0, 0) for leg in LEGS}
ROUND = math.tau / 4


def cables(a, far=6.0):
    return {f'cabo_{i}': (far * .5 * math.sin(a + i * 1.7), far * math.sin(a + i * 2.3), 0) for i in range(5)}


# Parado: respira pelo gabinete, que sobe e pende; os fios balançam atrás dele.
idle = [key(FEET, **{'peito@': (0, 0, -.018 * (i % 2)), 'caixa': (2.5 * math.sin(ROUND * i), 3 * math.cos(ROUND * i) - 3, 5 * math.sin(ROUND * i)),
                     'fio': (3 * math.cos(ROUND * i) - 3, 3 * math.sin(ROUND * i), 0), **cables(ROUND * i, 4)}) for i in range(5)]
rig.make('parado', [(i * 30, k) for i, k in enumerate(idle)])

# Anda como aranha: as patas em cruz, com o corpo rente e quase parado. Dois metros por volta, em duas passadas.
ORDER = {'fe': 0, 'td': .08, 'fd': .5, 'te': .58, 'md': .25}


def crawl(phase):
    k = {'linear': True}
    for leg in LEGS:
        p = (phase * 2 + ORDER[leg]) % 1
        if p < .6:
            y, z = .30 - p, 0
        else:
            u = (p - .6) / .4
            y, z = -.30 + .60 * u * u * (3 - 2 * u), .20 * math.sin(math.pi * u)
        k[leg + '!'], k[leg + '~'] = (0, y, z), (-22 * (z / .2), 0, 0)
    a = math.tau * phase * 2
    return k | {'peito@': (.03 * math.sin(a), 0, -.05 + .02 * math.cos(2 * a)), 'peito': (3, 4 * math.sin(a), 4 * math.cos(a)), 'traseiro': (0, -5 * math.sin(a), -6 * math.cos(a)),
                'caixa': (6 + 3 * math.sin(2 * a), -5 * math.sin(a), -4 * math.cos(a)), 'fio': (-6 + 4 * math.cos(2 * a), 5 * math.cos(a), 0), **cables(a, 9)}


rig.make('andando', [(i * 3, crawl(i / 16)) for i in range(17)])

# O ataque: recua, ergue a frente com as duas patas no ar e a boca à mostra, e se joga.
rear = key(FEET, **{'peito@': (0, -.26, .20), 'peito': (-32, 0, 0), 'traseiro': (22, 0, 0), 'caixa': (-6, 5, 0), 'fio': (18, 0, 0),
                    'fd!': (.10, .10, .78), 'fe!': (-.16, .16, .92), 'fd~': (-55, 0, 0), 'fe~': (-60, 0, 0), **cables(1, 14)})
held = key(rear, **{'peito@': (0, -.32, .22), 'peito': (-36, 0, 0), 'fd!': (.14, .06, .86), 'fe!': (-.20, .10, 1.0), **cables(1.5, 16)})
bite = key(FEET, **{'peito@': (0, .48, -.10), 'peito': (10, 0, 0), 'traseiro': (-10, 0, 0), 'caixa': (24, -4, 0), 'fio': (-30, 0, 0),
                    'fd!': (-.30, .62, .0), 'fe!': (.14, .58, .0), 'md!': (0, .30, 0), 'td!': (0, .0, 0), **cables(3, 18)})
low = key(bite, **{'peito@': (0, .50, -.20), 'caixa': (34, 8, 6), 'fio': (-20, 0, 0), **cables(3.6, 8)})
rig.make('golpeando', [(0, idle[0]), (11, rear), (20, held), (24, bite), (31, low), (40, low), (58, idle[0])])

# Atingido: o gabinete gira para o lado, e a frente quase encosta no chão.
hit = key(FEET, **{'peito@': (-.06, -.16, -.10), 'peito': (-6, 12, 10), 'caixa': (-18, 24, 26), 'fio': (20, -16, 0), 'traseiro': (6, 0, -8), **cables(2, 22)})
sunk = key(FEET, **{'peito@': (-.02, -.06, -.26), 'peito': (10, 6, 0), 'caixa': (18, 14, 6), 'fio': (-10, 0, 0), **cables(4, 10)})
rig.make('ferido', [(0, idle[0]), (3, hit), (7, hit), (16, sunk), (28, idle[0])])

# Cai: as patas abrem e não o seguram, o corpo bate no chão e o gabinete tomba para o lado.
wide = {'fd!': (.16, .10, 0), 'fe!': (-.24, .12, 0), 'te!': (-.12, -.16, 0), 'td!': (.16, -.14, 0)} | ({'md!': (.16, .0, 0)} if FIFTH else {})
drop = key(wide, **{'peito@': (0, .02, -.20), 'peito': (6, 0, 0), 'caixa': (10, 16, 8), **cables(2, 14)})
belly = key(wide, **{'peito@': (0, .04, -.32), 'peito': (0, 3, 0), 'traseiro': (-2, 0, 6), 'caixa': (16, 34, 14), 'fio': (-24, 10, 0), **cables(3, 20)})
dead = key(belly, **{'peito@': (0, .04, -.33), 'caixa': (20, 40, 18), **{f'cabo_{i}': ((-14, 20, 0) if i == 0 else (-22, -16 + 6 * i, 0)) for i in range(5)}})
rig.make('caindo', [(0, idle[0]), (5, hit), (14, drop), (22, belly), (26, key(belly, **{'peito@': (0, .04, -.30)})), (34, dead), (46, dead)])

rig.save('processo.glb')
