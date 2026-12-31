# O homem dos monitores: blocos escuros, braços até o joelho e uma tela acesa no lugar da cabeça. Grava ../glitch.glb:
#   blender -b --factory-startup --python-exit-code 1 -P glitch.py
# Materiais: `corpo`, `tela` (acesa) e `tela_apagada`, que fica atrás dela: escondendo `tela`, os vidros escurecem.
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import numpy as np
from mathutils import Quaternion, Vector as V

from digital import (ASH, ASH_SHARE, COAL, COAL_SHARE, PALE, PALE_SHARE, RIM, X, Y, Z, Body, Rig, body_stuff, encoded, fresh, hide, key,
                     lamp, linear, screen_stuff, shards, turned)

fresh()


def at(x, y, deep=0.0):
    """Um ponto medido na vista de frente da imagem, em pixels dela, com a fundura em metros."""
    return V(((195 - x) / 198, deep, (502 - y) / 198))


HEAD = V((.235, .17, 2.135))
LEAN = Quaternion(Y, math.radians(6)) @ Quaternion(Z, math.radians(-13)) @ Quaternion(X, math.radians(-11))
WIDE, DEEP, HIGH = .42, .36, .345

body = Body(11)
tone = lamp()
dark = lamp(light=1.45)
HIPS, WAIST, CHEST, NECK = at(192, 262), at(190, 205, -.02), at(188, 150, -.01), at(172, 113, .04)

# ---------------------------------------------------------------- o tronco

for z0, z1, (w0, d0), (w1, d1), x0, x1, y0, y1, bone in (
        (1.16, 1.36, (.21, .17), (.27, .20), .015, .01, .0, .0, 'quadril'),
        (1.33, 1.47, (.27, .19), (.23, .17), .01, .02, -.01, -.01, 'quadril'),
        (1.45, 1.57, (.18, .14), (.18, .14), .02, .02, -.02, -.02, 'cintura'),
        (1.55, 1.68, (.21, .16), (.30, .19), .03, .04, -.02, -.015, 'cintura'),
        (1.66, 1.80, (.29, .20), (.40, .23), .03, .035, -.015, .0, 'peito'),
        (1.78, 1.92, (.41, .24), (.46, .20), .03, .03, .0, .01, 'peito')):
    body.beam((x0, y0, z0), (x1, y1, z1), (w0, d0), (w1, d1), bone, dark)
# as duas placas claras do peito
for side, x in ((1, .145), (-1, -.065)):
    body.beam((x - side * .055, .128, 1.70), (x, .118, 1.905), (.10, .035), (.195, .045), 'peito', 'claro')
body.box((.035, .02, 1.965), (.17, .15, .10), 'peito', dark)
body.beam((.06, .05, 1.92), (.17, .10, 2.03), (.12, .12), (.11, .11), 'pescoco', dark)
# pano de blocos pendurado atrás do quadril
body.box((.0, -.10, 1.12), (.15, .03, .22), 'quadril', 'escuro')
body.box((-.05, -.10, .97), (.06, .025, .13), 'quadril', 'escuro')

# ---------------------------------------------------------------- as pernas: calça larga embaixo, em degraus

LEGS = {'d': (at(170, 262, .02), at(157, 330, .10), at(110, 474, .10)), 'e': (at(212, 262, -.02), at(243, 335, .0), at(236, 474, -.16))}
for side, (hip, knee, ankle) in LEGS.items():
    thigh, shin, foot = (f'{n}_{side}' for n in ('coxa', 'canela', 'pe'))
    middle = hip.lerp(knee, .52)
    body.beam(hip + V((0, 0, .05)), middle, (.145, .17), (.125, .15), thigh, dark)
    body.beam(middle + V((.008, 0, .02)), knee, (.145, .16), (.135, .15), thigh, dark)
    for low, high, start, end in ((.0, .36, (.125, .14), (.15, .16)), (.34, .70, (.165, .17), (.175, .19)), (.68, .97, (.195, .20), (.215, .23))):
        body.beam(knee.lerp(ankle, low), knee.lerp(ankle, high), start, end, shin, dark)
    out = 1 if side == 'd' else -1
    body.box(ankle + V((.01 * out, -.01, -.075)), (.17, .19, .13), foot, dark, taper=(.9, .8))
    body.box(ankle + V((.02 * out, .13, -.095)), (.17, .15, .09), foot, tone, taper=(.75, .45), turn=Quaternion(Z, -.15 * out))
# as chapas que saem da perna
body.box(at(171, 313, .12), (.335, .10, .165), 'coxa_d', 'escuro')
body.box(at(151, 370, .12), (.245, .09, .135), 'canela_d', 'escuro')
body.box(at(206, 291, .02), (.10, .05, .035), 'coxa_e', 'escuro')
body.box(at(252, 330, -.05), (.10, .19, .12), 'canela_e', 'escuro')

# ---------------------------------------------------------------- os braços

ARMS = {'d': (at(124, 126, .0), at(92, 212, .06), at(52, 298, .17)), 'e': (at(236, 122, .0), at(258, 212, -.03), at(312, 334, .10))}
for side, (top, elbow, wrist) in ARMS.items():
    out = 1 if side == 'd' else -1
    upper, fore, hand = (f'{n}_{side}' for n in ('braco', 'antebraco', 'mao'))
    body.box(top + V((-.01 * out, 0, -.01)), (.15, .17, .17), upper, tone, turn=Quaternion(Y, .25 * out), taper=(.85, .8))
    half = top.lerp(elbow, .5)
    body.beam(top + V((0, 0, -.03)), half, (.105, .12), (.095, .11), upper, tone)
    body.beam(half + V((.006 * out, .004, .02)), elbow, (.115, .115), (.10, .11), upper, tone)
    for low, high, start, end in ((-.03, .36, (.115, .12), (.12, .125)), (.34, .70, (.105, .11), (.11, .11)), (.68, 1.0, (.12, .10), (.095, .085))):
        body.beam(elbow.lerp(wrist, low), elbow.lerp(wrist, high), start, end, fore, tone)
    # sombra de blocos por dentro do braço
    body.beam(top.lerp(elbow, .35) + V((-.055 * out, -.04, 0)), top.lerp(elbow, .75) + V((-.05 * out, -.05, 0)), (.07, .09), (.09, .08), upper, 'escuro')
    body.beam(elbow.lerp(wrist, .1) + V((-.055 * out, -.04, 0)), elbow.lerp(wrist, .5) + V((-.05 * out, -.05, 0)), (.08, .08), (.07, .07), fore, 'escuro')

# As mãos: a palma e garras de três pedaços. Cada dedo é um caminho na imagem.
FINGERS = {
    'd': [('ponta_d', [(48, 312), (31, 350), (47, 393), (74, 414)], .0, .112), ('ponta_d', [(44, 318), (38, 356), (56, 388), (69, 394)], .07, .100),
          ('polegar_d', [(60, 312), (78, 330), (83, 363)], .06, .095)],
    'e': [('ponta_e', [(322, 350), (345, 385), (340, 425), (321, 460)], -.02, .058), ('ponta_e', [(316, 352), (331, 388), (328, 422), (308, 450)], .05, .058),
          ('ponta_e', [(326, 348), (347, 378), (346, 412), (332, 440)], .10, .050), ('polegar_e', [(302, 350), (283, 378), (281, 416)], .06, .056)]}
for side, fingers in FINGERS.items():
    wrist = ARMS[side][2]
    palm = at(47, 318, .19) if side == 'd' else at(316, 356, .12)
    body.beam(wrist, palm + (palm - wrist) * .1, (.10, .075), (.20, .10) if side == 'd' else (.125, .07), f'mao_{side}', tone)
    for bone, path, deep, thick in fingers:
        spots = [at(x, y, wrist.y + deep - .03) for x, y in path]
        for i, (a, b) in enumerate(zip(spots, spots[1:])):
            who = f'mao_{side}' if i == 0 else bone
            w0, w1 = thick * (1 - .18 * i), thick * (.80 - .22 * i) if i < len(spots) - 2 else .012
            body.beam(a, b, (w0, w0), (w1, w1), who, 'sangue' if i and side == 'e' else tone if i == 0 else 'claro' if side == 'd' else 'meio', caps=i == 0)

# ---------------------------------------------------------------- a cabeça

sheet = hide(11)
rng = np.random.default_rng(4)
# A folha de baixo: a moldura da tela, o lado com fendas, e o verso com friso.
CASE, SIDE, BACK = (0, 128, 48, 168), (48, 128, 90, 168), (90, 128, 138, 168)


def part(region):
    x0, y0, x1, y1 = region
    return sheet[y0:y1, x0:x1]


for region, bright in ((CASE, .62), (SIDE, .34), (BACK, .26)):
    x0, y0, x1, y1 = region
    part(region)[:] = shards(rng, x1 - x0, y1 - y0, ASH, ASH_SHARE, 7) * bright
frame = part(CASE)
frame[5:-6, 5:-6] = shards(rng, 37, 29, COAL, COAL_SHARE, 6) * .28
frame[:2] = np.minimum(1, frame[:2] * 1.7 + .08)
frame[-2:] = np.minimum(1, frame[-2:] * 1.3 + .05)
part(SIDE)[8:20, 8:14] = part(SIDE)[8:20, 18:22] = .02
part(SIDE)[:, :2] *= 1.9
part(BACK)[4:-4, 4:-4] = shards(rng, 40, 32, COAL, COAL_SHARE, 7) * .8

m = LEAN.to_matrix()
body.box(HEAD, (WIDE, DEEP, HIGH), 'cabeca', 'meio', turn=LEAN, taper=(1, 1), regions={(0, 0): CASE, (0, 1): SIDE, (0, 2): BACK, (0, 3): SIDE})


def on_head(x, y, z):
    return HEAD + m @ V((x, y, z))


def screen(spot, wide, high, turn, region, bone='cabeca'):
    """O vidro aceso e, um triz atrás, o mesmo vidro apagado."""
    ahead = turn.to_matrix() @ Y
    body.plate(spot + ahead * .004, wide, high, bone, turn, region, back=None, stuff='tela')
    body.plate(spot, wide, high, bone, turn, region, back=None, stuff='tela_apagada')


FACE, SECOND, SLIM, SMALL = (0, 0, 32, 26), (32, 0, 52, 26), (52, 0, 64, 26), (0, 32, 16, 52)
# O vidro é menor que a moldura e fica um pouco para baixo e para fora do meio, como na imagem.
screen(on_head(.012, DEEP / 2 + .003, -.012), .275, .205, LEAN, FACE)
half_turn = LEAN @ Quaternion(Z, math.pi)
screen(on_head(.0, -DEEP / 2 - .003, .0), .11, .20, half_turn, SLIM)
# os monitores menores, colados dos dois lados
left = LEAN @ Quaternion(Z, math.radians(38)) @ Quaternion(Y, math.radians(4))
spot = on_head(-WIDE / 2 - .075, .02, -.005)
LEFT_SPOT = V(spot)
body.box(spot, (.205, .13, .255), 'lado_e', dark, turn=left)
screen(spot + left.to_matrix() @ V((.008, .068, .0)), .155, .20, left, SECOND, 'lado_e')
body.box(spot + left.to_matrix() @ V((-.115, .01, .03)), (.04, .06, .06), 'lado_e', 'escuro', turn=left)
right = LEAN @ Quaternion(Z, math.radians(-52))
spot = on_head(WIDE / 2 + .085, -.10, .01)
RIGHT_SPOT = V(spot)
body.box(spot, (.15, .09, .20), 'lado_d', dark, turn=right)
screen(spot + right.to_matrix() @ V((0, .048, .0)), .10, .145, right, SMALL, 'lado_d')
body.beam(on_head(WIDE / 2, -.02, -.10), on_head(WIDE / 2 + .13, .03, -.09), (.03, .03), (.05, .05), 'cabeca', 'escuro')
# As costas: as fendas do monitor e pedaços de luz curtos, tortos e fracos nos ombros e atrás dos braços. São do material
# `tela`: apagam junto com ela. De frente não aparecem.
RIMS, VENTS = [(18, 34, 22, 62), (24, 34, 28, 62), (30, 34, 33, 62)], (36, 34, 62, 58)
screen(on_head(.08, -DEEP / 2 - .003, .0), .18, .22, half_turn, VENTS)
chips = np.random.default_rng(31)


def rim(a, b, out, thick, bone, count):
    a, b, out = V(a), V(b), V(out)
    along = (b - a).normalized()
    away = (out - along * out.dot(along)).normalized()
    across = along.cross(away)
    lift = away * (thick / 2 + .008)
    for i in range(count):
        low, high = (i + chips.uniform(.0, .28)) / count, (i + chips.uniform(.55, .95)) / count
        wide, slip = chips.uniform(.022, .05), chips.uniform(-.022, .022)
        ends = [a.lerp(b, t) + lift + across * (slip + chips.uniform(-.012, .012)) for t in (low, high)]
        side = across * wide / 2
        body.face([body.point(p, bone) for p in (ends[0] - side, ends[0] + side, ends[1] + side * .7, ends[1] - side * .7)], stuff='tela', region=RIMS[chips.integers(3)])


for side, (top, elbow, wrist) in ARMS.items():
    s = 1 if side == 'd' else -1
    out = (.55 * s, -.85, 0)
    rim(top + V((0, 0, .06)), elbow, out, .15, f'braco_{side}', 3)
    rim(elbow, wrist, out, .14, f'antebraco_{side}', 3)
    rim(V((.03 + s * .07, -.02, 1.93)), top + V((0, 0, .05)), (0, -.9, .5), .22, 'peito', 2)

# A massa das costas: blocos grandes, um tom acima do preto. E o contorno do monitor, no verso e no alto. São do material
# `borda`, que não apaga com a tela: é por ele que se acha o corpo caído.
MASS, EDGE = [(0, 0, 30, 30), (32, 0, 62, 30)], (0, 32, 62, 38)


def slab(spot, size, bone, turn):
    which = MASS[chips.integers(2)]
    body.box(spot, size, bone, turn=Quaternion(Y, math.radians(turn)), stuff='borda', regions={(0, k): which for k in range(4)} | {'baixo': which, 'alto': which})


for spot, size, bone, turn in (((.13, -.125, 1.80), (.21, .07, .25), 'peito', 5), ((-.075, -.12, 1.77), (.19, .06, .21), 'peito', -7), ((.03, -.105, 1.56), (.22, .06, .17), 'cintura', 4),
                               ((-.01, -.115, 1.37), (.25, .06, .19), 'quadril', -4), ((.06, -.12, 1.20), (.17, .06, .15), 'quadril', 6)):
    slab(spot, size, bone, turn)
for side, (hip, knee, ankle) in LEGS.items():
    slab(hip.lerp(knee, .6) + V((0, -.085, 0)), (.13, .05, .27), f'coxa_{side}', 8 if side == 'd' else -14)
    slab(knee.lerp(ankle, .55) + V((0, -.105, 0)), (.17, .05, .42), f'canela_{side}', 14 if side == 'd' else 3)
half, tall = WIDE / 2, HIGH / 2
for a, b, normal in (((-half, tall), (half, tall), 'verso'), ((-half, -tall), (half, -tall), 'verso'), ((-half, -tall), (-half, tall), 'verso'), ((half, -tall), (half, tall), 'verso'),
                     ((-half, -DEEP / 2), (-half, DEEP / 2), 'alto'), ((half, -DEEP / 2), (half, DEEP / 2), 'alto'), ((-half, DEEP / 2), (half, DEEP / 2), 'alto')):
    a, b = V((*a, 0)), V((*b, 0))
    along = (b - a).normalized()
    inward = V((-along.y, along.x, 0))
    if inward.dot(-(a + b)) < 0:
        inward = -inward
    place = (lambda q: on_head(q.x, -DEEP / 2 - .006, q.y)) if normal == 'verso' else (lambda q: on_head(q.x, q.y, tall + .006))
    # em pedaços desiguais, como o resto da luz dele
    cut = chips.uniform(.35, .65)
    for low, high in ((chips.uniform(.0, .06), cut - chips.uniform(.05, .13)), (cut, chips.uniform(.90, 1.0))):
        c, d, wide = a.lerp(b, low), a.lerp(b, high), chips.uniform(.014, .026)
        body.outward([body.point(place(q), 'cabeca') for q in (c, d, d + inward * wide, c + inward * wide)], HEAD, 'escuro', 'borda', EDGE)
# as placas que saem do alto
for x, y, z, w, d, h, colour in ((.06, -.05, .245, .15, .07, .16, 'escuro'), (.155, -.02, .205, .085, .05, .06, 'partido'),
                                 (-.17, -.12, .23, .09, .06, .20, 'escuro'), (-.125, -.06, .245, .075, .04, .12, 'partido')):
    body.box(on_head(x, y, z), (w, d, h), 'cabeca', colour, turn=LEAN)

# ---------------------------------------------------------------- os pedaços soltos, medidos na imagem

BITS = [((92, 66), (.085, .03, .10), 'partido', 0, .10, .3), ((90, 83), (.11, .05, .06), 'escuro', 0, .04, .1),
        ((80, 113), (.115, .05, .13), 'escuro', 1, .05, .1), ((94, 119), (.03, .05, .09), 'partido', 1, .06, .1),
        ((67, 139), (.13, .05, .14), 'escuro', 1, -.03, 0), ((77, 143), (.07, .045, .07), 'partido', 1, .02, 0),
        ((102, 136), (.05, .03, .07), 'escuro', 1, .0, .5), ((88, 161), (.05, .04, .06), 'escuro', 2, .02, .2),
        ((80, 196), (.125, .06, .13), 'escuro', 2, .0, 0), ((126, 194), (.08, .05, .14), 'escuro', 2, -.10, .1),
        ((290, 179), (.145, .06, .17), 'escuro', 3, .0, 0), ((275, 177), (.03, .04, .035), 'partido', 3, .03, 0),
        ((263, 114), (.035, .03, .14), 'escuro', 4, -.04, -.2), ((252, 107), (.10, .03, .03), 'escuro', 4, -.03, 0),
        ((205, 168), (.15, .05, .12), 'escuro', 4, -.17, 0), ((250, 226), (.06, .05, .11), 'escuro', 3, -.09, 0),
        ((93, 262), (.12, .06, .10), 'escuro', 2, -.03, -.3), ((230, 141), (.10, .11, .13), 'escuro', 4, -.24, 0)]
for (x, y), size, colour, bone, deep, tilt in BITS:
    body.box(at(x, y, deep), size, f'solto_{bone}', colour, turn=Quaternion(Y, tilt) @ Quaternion(Z, .2 * math.sin(x)))
# os fios que seguram dois deles
body.beam(at(255, 186, .0), at(282, 180, .0), (.028, .028), (.022, .022), 'solto_3', 'escuro')
body.beam(at(90, 165, .02), at(93, 192, .01), (.018, .018), (.018, .018), 'solto_2', 'escuro')

# ---------------------------------------------------------------- as telas: estática e um rosto que se quebrou

lit = np.zeros((64, 64, 3), np.float32)
rng = np.random.default_rng(21)
hot = shards(rng, 32, 26, PALE, PALE_SHARE, 5)
void = np.array([.015, .012, .03], np.float32)


def blot(tile, x, y, w, h, colour=void):
    """Uma mancha de blocos, de borda quebrada."""
    for row in range(int(h)):
        jut = rng.integers(-1, 2, 2)
        low, high = max(0, int(x + jut[0])), max(0, int(x + w + jut[1]))
        if 0 <= y + row < tile.shape[0]:
            tile[int(y + row), low:high] = colour


# O olho que falta engole o canto; o outro é um risco; a boca é um rasgo que escorre para um lado.
blot(hot, 17, 3, 9, 7)
blot(hot, 20, 9, 6, 3)
blot(hot, 13, 7, 6, 3)
blot(hot, 4, 8, 5, 2)
blot(hot, 6, 10, 2, 2)
blot(hot, 5, 16, 9, 2)
blot(hot, 12, 17, 9, 2)
blot(hot, 19, 15, 4, 2)
blot(hot, 8, 19, 5, 2)
blot(hot, 24, 13, 3, 3)
blot(hot, 0, 22, 7, 2)
for x, y, w, h, c in ((25, 0, 3, 3, (.5, .95, .3)), (28, 5, 3, 4, (.2, .3, 1)), (30, 14, 2, 6, (1, .22, .16)), (27, 17, 3, 3, (.25, .45, 1)),
                      (2, 24, 5, 2, (1, .75, .15)), (0, 12, 2, 4, (.25, .8, .8)), (10, 23, 5, 2, (.3, .5, .95)), (15, 12, 2, 2, (.8, .3, .7))):
    blot(hot, x, y, w, h, np.array(c, np.float32))
hot[:, 0] *= .7
lit[0:26, 0:32] = hot
for (x0, y0, x1, y1), seed in ((SECOND, 5), (SLIM, 6), (SMALL, 7)):
    rng = np.random.default_rng(seed)
    tile = shards(rng, x1 - x0, y1 - y0, PALE + [(.08, .07, .14), (.35, .55, .60), (.75, .35, .45)], [s * .7 for s in PALE_SHARE] + [.16, .10, .06], 4.5) * .82
    lit[y0:y1, x0:x1] = tile
for (x0, y0, x1, y1), force in zip(RIMS, (.52, .66, .80)):
    lit[y0:y1, x0:x1] = encoded(RIM * force)
x0, y0, x1, y1 = VENTS
lit[y0:y1, x0:x1] = (.02, .02, .035)
for row in range(y0 + 2, y1 - 2, 5):
    lit[row:row + 2, x0 + 2:x1 - rng.integers(2, 9)] = encoded(RIM * .95)
glass = np.zeros_like(lit) + (.030, .034, .046)
glass += shards(np.random.default_rng(3), 64, 64, [(0, 0, 0), (.03, .03, .05), (.05, .055, .06)], [.5, .3, .2], 7)
# um reflexo parado no canto do vidro morto
for (x0, y0, x1, y1) in (FACE, SECOND, SLIM, SMALL):
    glass[y0 + 1:y0 + 3, x0 + 2:x0 + 2 + (x1 - x0) // 3] = (.17, .18, .21)

mass = np.zeros((64, 64, 3), np.float32)
mass[:32] = shards(np.random.default_rng(8), 64, 32, [(.17, .14, .19), (.13, .11, .15), (.21, .17, .22), (.08, .07, .10)], [.32, .3, .18, .2], 8)
faint = encoded(linear(mass) * .6)
mass[32:] = (.42, .38, .46)
faint[32:] = encoded(RIM * .78)
stuffs = {'corpo': body_stuff('corpo', sheet), 'tela': screen_stuff('tela', lit * .5, lit), 'tela_apagada': screen_stuff('tela_apagada', glass, glass * .10),
          'borda': screen_stuff('borda', mass, faint)}
mesh = body.built('glitch', stuffs, {'corpo': (256, 256), 'tela': (64, 64), 'tela_apagada': (64, 64), 'borda': (64, 64)})
print('TRIANGULOS', body.triangles())

# ---------------------------------------------------------------- ossos e poses

BONES = {'quadril': (HIPS, None), 'cintura': (WAIST, 'quadril'), 'peito': (CHEST, 'cintura'), 'pescoco': (V((.06, .05, 1.92)), 'peito'),
         'cabeca': (V((.17, .10, 2.0)), 'pescoco'), 'lado_e': (LEFT_SPOT, 'cabeca'), 'lado_d': (RIGHT_SPOT, 'cabeca')}
for side in 'de':
    BONES |= {f'braco_{side}': (ARMS[side][0], 'peito'), f'antebraco_{side}': (ARMS[side][1], f'braco_{side}'), f'mao_{side}': (ARMS[side][2], f'antebraco_{side}'),
              f'ponta_{side}': (at(33, 350, .17) if side == 'd' else at(340, 385, .10), f'mao_{side}'),
              f'polegar_{side}': (at(78, 330, .20) if side == 'd' else at(283, 378, .13), f'mao_{side}'),
              f'coxa_{side}': (LEGS[side][0], 'quadril'), f'canela_{side}': (LEGS[side][1], f'coxa_{side}'), f'pe_{side}': (LEGS[side][2], f'canela_{side}')}
for i, (x, y) in enumerate(((91, 75), (80, 125), (85, 190), (280, 180), (240, 120))):
    BONES[f'solto_{i}'] = (at(x, y), 'cabeca' if i == 0 else 'peito')
rig = Rig(mesh, BONES, {side: (f'coxa_{side}', f'canela_{side}', f'pe_{side}') for side in 'de'})
FEET = {'d!': (0, 0, 0), 'e!': (0, 0, 0)}


def drift(step, far=.03):
    """Os pedaços soltos sobem e descem devagar, cada um no seu tempo."""
    return {f'solto_{i}@': (far * .4 * math.sin(step + i * 2.1), far * .5 * math.cos(step + i * 1.3), far * math.sin(step + i * 1.7)) for i in range(5)}


ROUND = math.tau / 4
# Parado: o peso muda devagar, a cabeça tomba e volta, os dedos se fecham um pouco.
sway = [key(FEET, **{'quadril@': (.012 * math.sin(ROUND * i), 0, -.008 * (i % 2)), 'peito': (1.5 * math.sin(ROUND * i), 1.2 * math.cos(ROUND * i) - 1.2, 0),
                     'cabeca': (2 * math.sin(ROUND * i + .6) - 1.1, 5 * math.sin(ROUND * i), 4 * math.sin(ROUND * i)),
                     'ponta_d': (0, 9 * (i % 2), 0), 'ponta_e': (0, -9 * (i % 2), 0), **drift(ROUND * i), **{f'antebraco_{s}': (-3 * (i % 2), 0, 0) for s in 'de'}}) for i in range(5)]
rig.make('parado', [(i * 30, k) for i, k in enumerate(sway)], loops=True)

# Anda duro e devagar, com o tronco adiante e os braços caídos que quase não balançam. Dois metros por volta.
LEFT_BACK = (0, .16, 0)
RIGHT_BACK = (-.02, -.10, 0)


def stride(phase):
    k = {'linear': True}
    for side, off, back in (('d', 0, RIGHT_BACK), ('e', .5, LEFT_BACK)):
        p = (phase + off) % 1
        # metade no chão, indo para trás com ele; metade no ar
        if p < .55:
            y, z, tilt = .5 - p * 2, 0, 0
        else:
            u = (p - .55) / .45
            s = u * u * (3 - 2 * u)
            y, z, tilt = -.6 + 1.1 * s, .13 * math.sin(math.pi * u), 24 * math.sin(math.pi * u) * (1 - u)
        k[side + '!'] = (back[0], y * .92 + back[1] * 1.0, z)
        k[side + '~'] = (tilt, 0, 0)
    a = math.tau * phase
    k |= {'quadril@': (.03 * math.sin(a), .02, -.11 - .025 * math.cos(2 * a)), 'quadril': (3, 3 * math.sin(a), -7 * math.cos(a)), 'cintura': (5, 0, 0),
          'peito': (7, -4 * math.sin(a), 9 * math.cos(a)), 'cabeca': (-7, -5 + 4 * math.sin(a), -3 * math.cos(a)),
          'braco_d': (10 * math.cos(a) - 4, 0, 0), 'braco_e': (-10 * math.cos(a) - 4, 0, 0),
          'antebraco_d': (-10 + 6 * math.cos(a), 0, 0), 'antebraco_e': (-10 - 6 * math.cos(a), 0, 0), **drift(a, .04)}
    return k


rig.make('andando', [(i * 4, stride(i / 12)) for i in range(13)], loops=True)



def armed(pose, side, upper, fore, hand):
    """A pose com o braço `side` apontando para onde se pede: para onde vão o braço, o antebraço e a mão, nos eixos do corpo."""
    over = Quaternion()
    for bone in ('quadril', 'cintura', 'peito'):
        over = over @ turned(pose.get(bone, (0, 0, 0)))
    top, elbow, wrist = ARMS[side]
    tip = at(47, 393, .19) if side == 'd' else at(330, 440, .10)
    angles = {}
    for bone, rest, wish in ((f'braco_{side}', elbow - top, upper), (f'antebraco_{side}', wrist - elbow, fore), (f'mao_{side}', tip - wrist, hand)):
        there = rest.rotation_difference(V(wish))
        turn = (over.inverted() @ there).to_euler('XYZ')
        angles[bone] = (-math.degrees(turn.x), math.degrees(turn.y), math.degrees(turn.z))
        over = there
    return {**pose, **angles}


# O aviso: a garra sobe e fica aberta na frente do monitor aceso, preta contra a luz, e os monitores dos lados viram para quem
# está à frente. No fim ela se afasta do vidro: vai descer.
LOOK = {'lado_e': (0, 0, -36), 'lado_d': (0, 0, 50)}
stood = key(FEET, **{'quadril@': (0, -.05, -.03), 'quadril': (-2, 0, -4), 'cintura': (-3, 0, -4), 'peito': (-4, -3, -8), 'cabeca': (6, 0, 20), **LOOK,
                     'ponta_d': (0, -10, 0), 'polegar_d': (0, 24, 0), 'braco_e': (12, 14, 0), 'antebraco_e': (-26, 0, 0), **drift(1, .07)})
raised = armed(key(stood, **{'mao_d*': 1.15}), 'd', (.62, .75, .12), (-.42, .50, .62), (-.66, -.05, -.62))
lifted = armed(key(stood, **{'mao_d*': 1.15, 'peito': (-9, -4, -12), 'quadril@': (0, -.09, -.04), **drift(1.6, .08)}), 'd', (.62, .62, .42), (-.34, .52, .74), (-.60, .15, -.42))
rig.make('erguendo', [(0, sway[0]), (9, raised), (20, raised), (27, lifted)])

# O golpe começa na última pose do aviso. A cabeça fica no alto, de frente para ele; quem desce é o braço.
swung = key(FEET, **{'quadril@': (.02, .20, -.10), 'quadril': (5, 0, 8), 'cintura': (5, 0, 8), 'peito': (7, 3, 14), 'cabeca': (-8, 0, -18), **LOOK,
                     'mao_d*': 1.3, 'ponta_d': (0, 12, 0), 'braco_e': (24, 14, 0), 'antebraco_e': (-20, 0, 0), 'd!': (0, .30, 0), **drift(3, .09)})
landed = armed(swung, 'd', (.10, .90, -.25), (-.12, .92, -.30), (-.20, .75, -.65))
spent = armed(key(swung, **{'quadril@': (.02, .22, -.13), 'peito': (10, 4, 20), 'cabeca': (-10, 0, -26), **drift(3.6, .05)}), 'd', (-.10, .72, -.65), (-.30, .70, -.62), (-.35, .45, -.80))
rig.make('golpeando', [(0, lifted), (3, landed), (9, spent), (20, spent), (38, sway[0])])

# Atingido: a cabeça vai para trás, e os pedaços se afastam do corpo antes de voltar.
thrown = {f'solto_{i}@': tuple(V(p)) for i, p in enumerate(((.12, -.10, .08), (.16, -.12, .04), (.16, -.10, -.05), (-.17, -.10, .03), (-.12, -.16, .08)))}
hit = key(FEET, **{'quadril@': (.02, -.12, -.05), 'quadril': (-6, 0, 6), 'cintura': (-12, 4, 6), 'peito': (-18, 8, 14), 'cabeca': (-26, 22, 18),
                   'braco_d': (-26, -16, 0), 'braco_e': (-34, 18, 0), 'antebraco_d': (-34, 0, 0), 'antebraco_e': (-40, 0, 0), 'e!': (0, -.14, 0), **thrown})
bowed = key(FEET, **{'quadril@': (0, -.04, -.14), 'cintura': (14, 0, 0), 'peito': (16, -4, 0), 'cabeca': (18, -14, 0), 'e!': (0, -.14, 0), **drift(2, .05)})
rig.make('ferido', [(0, sway[0]), (3, hit), (7, hit), (16, bowed), (28, sway[0])])

# Cai no lugar: os joelhos cedem, ele se dobra sobre eles e fica um monte, com o monitor no chão e as garras para trás. Nada
# passa de um metro à frente, onde está quem bateu.
knees = key(**{'quadril@': (0, -.04, -.66), 'quadril': (4, 0, 0), 'cintura': (10, 0, 0), 'peito': (14, 6, 0), 'cabeca': (24, 16, 0),
               'coxa_d': (-62, 0, 0), 'canela_d': (138, 0, 0), 'pe_d': (30, 0, 0), 'coxa_e': (-50, 0, 0), 'canela_e': (134, 0, 0), 'pe_e': (30, 0, 0),
               'braco_d': (20, 0, 0), 'braco_e': (24, 0, 0), 'antebraco_d': (-10, 0, 0), 'antebraco_e': (-10, 0, 0), **drift(1, .05)})
heap = key(**{'quadril@': (0, -.34, -1.04), 'quadril': (62, 0, 0), 'cintura': (20, 0, 6), 'peito': (14, 0, 8), 'cabeca': (-12, 24, 16),
              'coxa_d': (-140, -8, 0), 'canela_d': (160, 0, 0), 'pe_d': (30, 0, 0), 'coxa_e': (-136, 8, 0), 'canela_e': (156, 0, 0), 'pe_e': (30, 0, 0),
              'solto_0@': (0, -.10, .0), 'solto_1@': (.16, -.10, .0), 'solto_2@': (.10, -.05, .0), 'solto_3@': (-.14, -.03, .0), 'solto_4@': (0, .06, 0)})
heap = armed(armed(heap, 'd', (.55, -.80, -.12), (.10, -.98, -.08), (-.15, -.95, -.06)), 'e', (-.60, -.75, -.12), (-.25, -.95, -.10), (.10, -.95, -.05))
hung = key(heap, **{'quadril@': (0, -.30, -.96), 'quadril': (54, 0, 0), **{f'solto_{i}@': (.0, -.20, .12) for i in range(5)}})
rig.make('caindo', [(0, sway[0]), (5, hit), (18, knees), (24, knees), (36, hung), (40, heap), (54, heap)])

rig.save('glitch.glb')
