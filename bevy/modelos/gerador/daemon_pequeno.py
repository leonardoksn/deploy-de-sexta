# O corpo de raízes pequeno, do joelho à cintura de quem joga: o anel grande demais para o corpo, braços curtos e poucas tiras.
# Grava ../daemon_pequeno.glb:
#   blender -b --factory-startup --python-exit-code 1 -P daemon_pequeno.py
# Os ossos têm os nomes dos do grande. Para se ler no escuro, o material é `borda`, fora da névoa: o corpo é
# cheio, de `pele`, e cada peça leva uma faixa de borda clara, contínua, do lado
# de fora. O clarão azul da
# seta é uma luz, `clarao`, presa à cabeça.
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import numpy as np
from mathutils import Quaternion, Vector as V

import olho
from digital import RIM, TILE, TONES, X, Y, Z, Body, Rig, body_stuff, encoded, fresh, hide, seen

fresh()
body = Body(71)
rng = body.rng
SMALL = .72
EYE = V((.012, .085, .640))
# olha para cima: quem joga é mais alto que ele
LOOK = Quaternion(Z, math.radians(8)) @ Quaternion(Y, math.radians(-7)) @ Quaternion(X, math.radians(16))
m = LOOK.to_matrix()

BONES = {'raiz': (V((0, 0, .02)), None), 'baixo': (V((0, 0, .15)), 'raiz'), 'meio': (V((.0, -.015, .26)), 'baixo'), 'peito': (V((.0, -.02, .36)), 'meio'),
         'pescoco': (V((.005, -.01, .45)), 'peito'), 'cabeca': (V((.01, .0, .50)), 'pescoco'), 'cursor': (EYE + m @ V((0, .027, 0)), 'cabeca')}


# ---------------------------------------------------------------- o tronco, as tiras que sobem por ele e as do chão

body.tube([(V((0, 0, .012)), .23, 'raiz'), (V((0, 0, .07)), .150, 'raiz'), (V((.004, -.005, .16)), .098, {'raiz': .5, 'baixo': .5}), (V((-.006, -.015, .26)), .076, 'meio'),
           (V((.0, -.022, .35)), .104, 'peito'), (V((.004, -.018, .43)), .108, 'peito'), (V((.01, .0, .51)), .060, 'cabeca')], 7, 'pele', rough=.08, flat=.85)
# tiras torcidas em volta da cintura e do peito: o corpo é um feixe delas
for start in (18, 92, 165, 222, 272, 322):
    path = []
    for t, (z, r, bone) in enumerate(((.05, .150, 'raiz'), (.16, .098, 'baixo'), (.27, .078, 'meio'), (.37, .104, 'peito'), (.45, .092, 'peito'))):
        a = math.radians(start + 14 * t * (1 if start < 200 else -1))
        path.append((V((math.sin(a) * r, math.cos(a) * r * .85 - .015, z)), (.024, .028, .024, .028, .012)[t], bone))
    # as dos lados levam a borda: são elas o contorno, de frente
    a = math.radians(start)
    body.edged(path, (math.sin(a), math.cos(a), 0), wide=40, edge='borda' if abs(math.sin(a)) > .6 or start == 165 else 'pele')
for i in range(9):
    a = math.tau * i / 9 + rng.normal(0, .12)
    out, side = V((math.sin(a), math.cos(a), 0)), V((math.cos(a), -math.sin(a), 0))
    far, high, bend = rng.uniform(.34, .47), rng.uniform(.11, .16) if i % 3 else rng.uniform(.19, .25), side * rng.normal(0, .06)
    body.edged([(out * .07 + V((0, 0, high)), .034, 'baixo' if high > .18 else 'raiz'), (out * .18 + V((0, 0, high * .52)), .058, 'raiz'), (out * .29 + bend + V((0, 0, .036)), .046, 'raiz'),
               (out * far + bend * 1.7 + V((0, 0, .010)), .010, 'raiz')], Z, wide=36, fill='partido' if i % 4 == 0 else 'pele')

# ---------------------------------------------------------------- os braços curtos e as garras, grandes demais para eles

for side, s in (('d', 1), ('e', -1)):
    low = 0 if s > 0 else .035
    upper, fore, hand, claw, thumb = (f'{n}_{side}' for n in ('braco', 'antebraco', 'mao', 'dedo', 'polegar'))
    shoulder, elbow, wrist = V((.075 * s, -.015, .43)), V((.205 * s, .0, .37 + low)), V((.255 * s, .085, .255 + low))
    BONES |= {upper: (shoulder, 'peito'), fore: (elbow, upper), hand: (wrist, fore), claw: (wrist + V((.0, .035, -.03)), hand), thumb: (wrist + V((-.03 * s, .01, -.03)), hand)}
    body.edged([(shoulder, .052, 'peito'), ((shoulder + elbow) / 2 + V((0, 0, .012)), .042, upper), (elbow, .045, {upper: .5, fore: .5}), ((elbow + wrist) / 2, .036, fore), (wrist, .044, hand), (wrist + V((0, .025, -.025)), .030, hand)], (s * .8, .45, .7))
    for start, knee, tip, bone in ((V((.022 * s, .012, -.01)), V((.072 * s, .070, -.050)), V((.060 * s, .105, -.200)), claw), (V((-.004 * s, .018, -.012)), V((.0, .088, -.055)), V((-.012 * s, .115, -.195)), claw),
                                   (V((-.022 * s, .006, -.01)), V((-.066 * s, .050, -.045)), V((-.066 * s, .075, -.150)), thumb)):
        body.edged([(wrist + start, .026, hand), (wrist + knee, .025, bone), (wrist + tip, .003, bone)], (s * .7, .5, .6), wide=50)

# ---------------------------------------------------------------- os galhos e os blocos soltos

BRANCHES = [('galho_d', 'cabeca', [(.09, -.03, .74), (.17, -.06, .79), (.235, -.06, .755), (.245, -.04, .69)], .020), ('galho_d', 'galho_d', [(.165, -.06, .785), (.20, -.09, .845)], .014),
            ('galho_e', 'cabeca', [(-.06, -.03, .76), (-.11, -.07, .835), (-.175, -.08, .845)], .020), ('ramo_e', 'peito', [(-.06, -.05, .42), (-.15, -.10, .45), (-.205, -.09, .52), (-.255, -.08, .50)], .018),
            ('ramo_d', 'peito', [(.05, -.06, .40), (.12, -.12, .42), (.15, -.13, .50)], .016)]
BONES |= {'galho_d': (V((.09, -.03, .74)), 'cabeca'), 'galho_e': (V((-.06, -.03, .76)), 'cabeca'), 'ramo_e': (V((-.06, -.05, .42)), 'peito'), 'ramo_d': (V((.05, -.06, .40)), 'peito')}
for bone, first, path, thick in BRANCHES:
    n = len(path) - 1
    body.tube([(V(p), thick * (1 - .6 * i / n), first if i == 0 else bone) for i, p in enumerate(path)], 3, 'pele', rough=.2, caps=False)
for spot, size, bone in (((.205, -.09, .855), .040, 'galho_d'), ((-.185, -.08, .845), .038, 'galho_e'), ((.285, -.03, .60), .034, 'solto_0'), ((-.255, -.02, .70), .040, 'solto_1'), ((-.29, -.02, .655), .018, 'solto_1')):
    BONES.setdefault(bone, (V(spot), 'cabeca'))
    body.box(V(spot), (size, size * .7, size * 1.35), bone, 'pele', turn=Quaternion(Y, rng.normal(0, .3)) @ Quaternion(Z, rng.normal(0, .4)))

# ---------------------------------------------------------------- a cabeça

olho.ring(body, EYE, LOOK, SMALL, light='claro', inner='claro', back='pele')
body.tube([(EYE + m @ V((0, -.06, .0)), .075, 'cabeca'), (EYE + m @ V((0, -.11, -.03)), .06, 'cabeca'), (V((.01, -.01, .47)), .045, 'pescoco')], 5, 'pele', rough=.1)
olho.lens(body, EYE, LOOK, SMALL, arrow=1.3, behind=True)

sheet = hide(71)
glow = seen(sheet, 72)
# o anel é cinza claro e também se lê sem luz nenhuma
for x, y in TONES['claro']:
    part = np.s_[y * TILE:(y + 1) * TILE, x * TILE:(x + 1) * TILE]
    sheet[part] = np.clip(sheet[part] * .6 + np.array([.34, .31, .34]), 0, 1)
    glow[part] = encoded(RIM * (sheet[part].mean(-1, keepdims=True) / .62))
# o jogo a chama de `borda`; as peças, de `corpo`, como nas outras
stuffs = {'corpo': body_stuff('borda', sheet, glow=glow), **olho.stuffs()}
mesh = body.built('daemon_pequeno', stuffs, {'corpo': (256, 256), **olho.SIZES})
print('TRIANGULOS', body.triangles())

# ---------------------------------------------------------------- poses

# O osso da seta está deitado na lente: um giro em volta do Y dele a leva para qualquer lado do olho, sem sair do plano.
rig = Rig(mesh, BONES, looks={'cursor': LOOK})
# Em repouso a ponta está 24 graus para a direita dele. Com este giro, aponta para baixo na lente: para quem está à frente.
DOWN = -204
rig.lamp('clarao', EYE + m @ V((0, .13, -.05)), 'cabeca', (.25, .55, 1.0), float(os.environ.get('CLARAO', '.03')), 1.6)


def sway(a, far=6.0):
    """Os galhos e os blocos soltos se mexem devagar."""
    return {'galho_d': (0, far * math.sin(a), far * .6 * math.cos(a)), 'galho_e': (0, far * math.sin(a + 1.8), far * .6 * math.cos(a + 1.2)), 'ramo_e': (0, far * math.sin(a + .9), far * math.cos(a)),
            'ramo_d': (far * math.cos(a), far * math.sin(a + 2.4), 0), 'solto_0@': (.008 * math.cos(a), 0, .014 * math.sin(a)), 'solto_1@': (.008 * math.sin(a), 0, .014 * math.cos(a + 1))}


ROUND = math.tau / 4
# Parado: a cabeça pesa. Ela tomba devagar para um lado e para o outro, e o corpo vai atrás.
idle = [{'baixo': (0, 3 * math.sin(ROUND * i), 0), 'meio': (2 * math.sin(ROUND * i), -4 * math.sin(ROUND * i), 0), 'peito': (2 * math.cos(ROUND * i) - 2, 2 * math.sin(ROUND * i), 0),
         'cabeca': (2 * math.cos(ROUND * i), 9 * math.sin(ROUND * i + .3) - 3, 5 * math.sin(ROUND * i)), 'braco_d': (3 * math.sin(ROUND * i), 0, 0), 'braco_e': (-3 * math.sin(ROUND * i), 0, 0),
         'dedo_d': (8 * (i % 2), 0, 0), 'dedo_e': (10 * (i % 2), 0, 0), **sway(ROUND * i)} for i in range(5)]
rig.make('parado', [(i * 30, k) for i, k in enumerate(idle)])


def glide(phase):
    """Desliza aos puxões curtos: o corpo ondula, as garras puxam o chão uma de cada vez. Dois metros por volta, em quatro puxões."""
    a = math.tau * phase
    b = a * 2
    return {'linear': True, 'raiz': (0, 0, 7 * math.sin(b)), 'baixo': (12, 8 * math.sin(b), 0), 'meio': (8, -11 * math.sin(b - .6), 0), 'peito': (6, 6 * math.sin(b - 1.2), 10 * math.cos(b)),
            'cabeca': (-20, -7 * math.sin(b - 1.6), -8 * math.cos(b)), 'braco_d': (-14 + 24 * math.cos(b), 0, 0), 'antebraco_d': (-8 + 12 * math.sin(b), 0, 0),
            'braco_e': (-14 - 24 * math.cos(b), 0, 0), 'antebraco_e': (-8 - 12 * math.sin(b), 0, 0), **sway(a, 10)}


rig.make('andando', [(i * 3, glide(i / 20)) for i in range(21)])

# O ataque: encolhe-se no chão, com as garras abertas; a seta vira para a frente; então ele se estica inteiro e agarra.
coiled = {'baixo@': (0, -.03, -.03), 'baixo': (-16, 0, 0), 'meio@': (0, 0, -.03), 'meio': (-14, 0, 0), 'peito': (-8, 0, 0), 'cabeca': (30, 0, 0), 'cursor': (0, -150, 0), 'braco_d': (-40, -34, 0), 'antebraco_d': (-44, 0, 0),
          'braco_e': (-40, 34, 0), 'antebraco_e': (-44, 0, 0), 'dedo_d': (-24, 0, 0), 'dedo_e': (-24, 0, 0), **sway(1, 16)}
held = {**coiled, 'baixo@': (0, -.04, -.035), 'cursor': (0, DOWN, 0), 'meio': (-18, 0, 0), **sway(1.6, 18)}
shut = {'raiz@': (0, .12, 0), 'baixo@': (0, .06, .05), 'baixo': (30, 0, 0), 'meio@': (0, .0, .04), 'meio': (20, 0, 0), 'peito@': (0, 0, .03), 'peito': (12, 0, 0), 'cabeca': (-46, 0, 0), 'cursor': (0, DOWN, 0), 'braco_d': (-66, 6, 24), 'antebraco_d': (-6, 0, 12),
        'braco_e': (-66, -6, -24), 'antebraco_e': (-6, 0, -12), 'dedo_d': (34, 0, 0), 'dedo_e': (34, 0, 0), 'polegar_d': (-20, 0, 0), 'polegar_e': (-20, 0, 0), **sway(3, 20)}
spent = {**shut, 'baixo': (34, 0, 0), 'baixo@': (0, .05, .02), 'braco_d': (-50, 4, 18), 'braco_e': (-50, -4, -18), **sway(3.6, 8)}
rig.make('golpeando', [(0, idle[0]), (12, coiled), (21, held), (25, shut), (33, spent), (40, spent), (60, idle[0])])

# Aponta: ergue o rosto, a seta sai do anel, cresce e trava para baixo e para a frente, em quem joga; a garra vai junto.
search = {**idle[0], 'cabeca': (-6, 8, 0), 'cursor': (0, 40, 0), **sway(1, 8)}
locked = {'baixo': (8, 0, 0), 'meio': (6, 0, 0), 'peito': (4, 0, -8), 'cabeca': (-46, 0, 6), 'cursor': (0, DOWN, 0), 'cursor@': (0, .085, 0), 'cursor*': 1.9, 'braco_d': (-34, -4, 14), 'antebraco_d': (-24, 0, 0), 'mao_d': (6, 0, 0),
          'dedo_d': (-22, 0, 0), 'polegar_d': (20, 0, 0), 'braco_e': (14, 8, 0), **sway(2, 10)}
rig.make('apontando', [(0, idle[0]), (8, search), (15, locked), (45, {**locked, 'cabeca': (-44, 2, 6), **sway(3, 10)}), (75, locked)])

hit = {'baixo': (-16, 10, 0), 'meio': (-20, 14, 0), 'peito': (-14, 10, 16), 'cabeca': (-20, 34, 22), 'cursor': (0, 40, 0), 'braco_d': (-44, -24, 0), 'braco_e': (-50, 26, 0), **sway(2, 24)}
bowed = {'baixo': (10, 0, 0), 'meio': (16, -4, 0), 'peito': (12, 0, 0), 'cabeca': (8, -18, 0), **sway(3, 10)}
rig.make('ferido', [(0, idle[0]), (3, hit), (7, hit), (16, bowed), (28, idle[0])])

# Cai: a cabeça pesa demais, puxa o corpo para a frente e fica no chão, de lado.
bent = {'baixo': (30, 6, 0), 'baixo@': (0, 0, -.03), 'meio': (28, 4, 0), 'peito': (14, 6, 0), 'cabeca': (-6, 20, 0), 'cursor': (0, -90, 0), 'braco_d': (-60, 0, 0), 'braco_e': (-56, 0, 0), **sway(2, 12)}
flat = {'raiz*': 1.08, 'baixo@': (0, .04, -.075), 'baixo': (62, 6, 0), 'meio': (20, 0, 8), 'peito@': (0, 0, .0), 'peito': (4, 6, 6), 'cabeca': (-58, 26, 10), 'cursor': (0, -135, 0), 'braco_d': (-120, -20, 0), 'antebraco_d': (20, 0, 0), 'mao_d': (30, 0, 0),
        'braco_e': (-118, 20, 0), 'antebraco_e': (20, 0, 0), 'mao_e': (30, 0, 0), **sway(4, 6)}
rig.make('caindo', [(0, idle[0]), (4, hit), (15, bent), (24, flat), (28, {**flat, 'cabeca@': (0, 0, .02)}), (33, flat), (48, flat)])

rig.save('daemon_pequeno.glb')
