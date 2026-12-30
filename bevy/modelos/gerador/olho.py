"""O olho dos corpos de raízes, o grande e o pequeno: o anel, a lente escura e a seta. Só dentro do Blender."""

import math

import numpy as np
from mathutils import Vector as V

from digital import screen_stuff, shards

SIDES = 12
S = 64
SIZES = {'tela': (S, S), 'tela_apagada': (S, S)}
ARROW = (44, 0, 60, 20)
ART = ['X...............', 'XX..............', 'XXX.............', 'XXXX............', 'XXXXX...........', 'XXXXXX..........', 'XXXXXXX.........', 'XXXXXXXX........', 'XXXXXXXXX.......', 'XXXXXXXXXX......',
       'XXXXXXXXXXX.....', 'XXXXXXXXXXXX....', 'XXXXXXX.........', 'XXX.XXXX........', 'XX..XXXX........', 'X....XXXX.......', '.....XXXX.......', '......XXXX......', '......XXX.......', '................']
# o perfil do anel: beira de dentro, frente, quina de fora, costas
PROFILE = [(.150, .0), (.162, .052), (.196, .046), (.216, .0), (.205, -.075), (.12, -.115)]


def ring(body, eye, look, size=1.0, light='claro', inner='meio', back='escuro'):
    """O anel em volta de `eye`, virado por `look`. `size` é o tamanho dele diante do grande."""
    m = look.to_matrix()

    def around(r, y, k):
        a = math.tau * (k + .5) / SIDES
        return eye + m @ V((math.cos(a) * r, y, math.sin(a) * r * 1.06))
    wheel = [[body.point(around(size * r * (1 + body.rng.normal(0, .012)), size * y, k), 'cabeca') for k in range(SIDES)] for r, y in PROFILE]
    for i, (near, far) in enumerate(zip(wheel, wheel[1:])):
        for k in range(SIDES):
            n = (k + 1) % SIDES
            ids = [near[k], near[n], far[n], far[k]]
            a, b, c = (body.points[i] for i in ids[:3])
            normal = (b - a).cross(c - a).normalized()
            body.face(ids, light if i in (1, 2) or i == 3 and normal.z > -.3 else inner if i == 0 else back)
    body.face(wheel[-1], back)


def lens(body, eye, look, size=1.0, arrow=1.0, behind=False):
    """A lente e a seta, acesas e apagadas. A seta gira em volta do meio do olho: é do osso `cursor`. `arrow` é o tamanho
    dela diante do de sempre; com `behind`, ela tem verso, para quando sai do anel."""
    m = look.to_matrix()
    angles = [math.tau * (k + .5) / SIDES for k in range(SIDES)]
    for push, stuff in ((.006, 'tela'), (.0, 'tela_apagada')):
        ids = [body.point(eye + m @ V((math.cos(a) * .158 * size, 0, math.sin(a) * .158 * size * 1.06)) + m @ V((0, push, 0)), 'cabeca') for a in angles]
        # de frente, +X está à esquerda
        spots = [(20 - math.cos(a) * 19.5, 20 - math.sin(a) * 19.5) for a in angles]
        body.face(ids[::-1], stuff=stuff, spots=spots[::-1])
    high = .205 * size * arrow
    x0, y0, x1, y1 = ARROW
    for push, stuff in ((.030, 'tela'), (.024, 'tela_apagada')):
        body.plate(eye + m @ V((-.012 * size, push, -.012 * size)), high * .8, high, 'cursor', look, ARROW, back='escuro' if behind else None, stuff=stuff, back_stuff=stuff, back_region=(x1, y0, x0, y1))


def stuffs():
    yy, xx = np.mgrid[0:40, 0:40].astype(np.float32)
    round_ = np.hypot(xx - 19.5, yy - 19.5) / 20
    deep_ = shards(np.random.default_rng(2), 40, 40, [(.02, .015, .05), (.035, .03, .10), (.06, .05, .17), (.015, .01, .03)], [.35, .3, .15, .2], 6, long=.6)
    for y, x0, x1, c in ((8, 10, 30, .9), (20, 4, 22, 1.4), (21, 24, 35, .8), (27, 8, 28, 1.0), (33, 14, 26, .7)):
        deep_[y, x0:x1] = np.array([.055, .05, .20]) * c
    deep_ *= np.clip(1.25 - round_ ** 2 * .9, .15, 1.2)[..., None]
    colour, light, cold = (np.zeros((S, S, 3), np.float32) for _ in range(3))
    colour[0:40, 0:40], light[0:40, 0:40], cold[0:40, 0:40] = deep_, deep_ * .75, deep_ * .5 + .008
    cover = np.ones((S, S), np.float32)
    for row, line in enumerate(ART):
        for col, mark in enumerate(line):
            y, x = row, 44 + col
            cover[y, x] = mark == 'X'
            t = min(1, (row * .6 + col) / 16)
            blue = np.array([.42, .82, 1.0]) * (1 - t) + np.array([.10, .36, .95]) * t
            edge = col == 0 or line[col - 1] != 'X'
            colour[y, x] = light[y, x] = (np.array([.80, .95, 1.0]) if edge and row < 12 else blue)
            cold[y, x] = np.array([.10, .12, .17])
    return {'tela': screen_stuff('tela', colour * .5, light, cover), 'tela_apagada': screen_stuff('tela_apagada', cold, cold * .06, cover)}
