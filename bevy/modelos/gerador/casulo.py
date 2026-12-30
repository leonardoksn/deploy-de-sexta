"""O feitio do casulo da troca de forma: um pano caído sobre as duas formas encolhidas, com os chifres, a cabeça e os ombros
marcados. Cada demonio.py grava antes onde o corpo dele está, com DEMONIO_CORPO=arquivo.npy.
Uso: python casulo.py forma1.npy forma2.npy"""

import os
import sys

import numpy as np

COLUMNS, LOW, HIGH = 12, (0, .30, .60, .90, 1.15), (18, 36, 54, 72, 90)
points = np.concatenate([np.load(p) for p in sys.argv[1:3]])
middle = np.array([points[points[:, 2] > 1.2, 0].mean(), points[points[:, 2] > 1.0, 1].mean(), LOW[-1]])
print('MEIO', middle.round(3), 'ALTO', points[:, 2].max().round(2))
turns = np.pi * np.arange(2 * COLUMNS) / COLUMNS  # de trás, pela direita, até atrás outra vez
ways = np.stack([np.sin(turns), -np.cos(turns)], 1)


def reach(way, wide, near):
    """Até onde o corpo vai para um lado, contando só o que está a menos de `wide` graus dele."""
    p = near - middle
    along = p @ way
    inside = along > np.linalg.norm(p, axis=1) * np.cos(np.radians(wide))
    return along[inside].max() if inside.any() else 0


sizes = np.zeros((len(LOW) + len(HIGH), 2 * COLUMNS))
for k, way in enumerate(ways):
    for row, up in enumerate(HIGH):
        a = np.radians(up)
        sizes[len(LOW) + row, k] = reach(np.array([*way * np.cos(a), np.sin(a)]), 14, points)
    for row, z in enumerate(LOW):
        near = points[abs(points[:, 2] - z) < .24] * [1, 1, 0] + [0, 0, middle[2]]
        sizes[row, k] = reach(np.array([*way, 0]), 24, near)
for _ in range(2):  # o pano não faz quina: cede um pouco entre um ponto alto e outro
    around = (np.roll(sizes, 1, 1) + np.roll(sizes, -1, 1)) / 2
    sizes = np.maximum(sizes, around * .92)
    sizes[1:-1] = np.maximum(sizes[1:-1], (sizes[2:] + sizes[:-2]) / 2 * .95)
sizes[-1] = sizes[-1].max()
for row in range(len(LOW) - 1, -1, -1):  # e cai reto do que está mais para fora em cima
    sizes[row] = np.maximum(sizes[row], sizes[row + 1] * (.86, .92, .92, 1.0, 1.0)[4 - row])
for _ in range(3):  # embaixo o corpo é estreito e o braço, um só: sem isto ficava um bolso
    sizes[:len(LOW)] = np.maximum(sizes[:len(LOW)], (np.roll(sizes, 1, 1) + np.roll(sizes, -1, 1))[:len(LOW)] / 2 * .985)
# De frente, um vulto torto: o cume fica à esquerda dele, onde o pano cai rente; à direita ele escorre e se espalha no chão.
slack = np.clip(ways[:, 0], 0, 1)
for row, much in enumerate((.46, .32, .19, .08)):
    sizes[row] += much * slack ** 1.5
rng = np.random.default_rng(5)
pleats = np.where(np.arange(2 * COLUMNS) % 2, 1, 0) * rng.uniform(.5, 1.4, 2 * COLUMNS)
made = np.zeros((2, len(sizes), COLUMNS + 1, 3))
for row in range(len(sizes)):
    low = row < len(LOW)
    deep = .12 - .02 * row if low else .02
    a = 0 if low else np.radians(HIGH[row - len(LOW)])
    for side, sign in enumerate((-1, 1)):
        for c in range(COLUMNS + 1):
            k = c * sign % (2 * COLUMNS)
            r = sizes[row, k] + .06 + deep * pleats[k]
            turn = np.pi * c / COLUMNS * sign
            if c == COLUMNS:  # a costura: uma beira passa por cima da outra, e as duas são rasgadas
                turn += sign * (.06 + .09 * (row % 2))
                r += .015 * (side + 1) - .01
            way = np.array([np.sin(turn) * np.cos(a), -np.cos(turn) * np.cos(a), np.sin(a)])
            spot = middle + way * r
            if low:
                spot[2] = LOW[row] + (.04 * (k % 2) if row == 0 else 0)
            made[side, row, c] = spot
print('LARGO', np.ptp(made[..., 0]).round(2), 'FUNDO', np.ptp(made[..., 1]).round(2), 'ALTO', made[..., 2].max().round(2))
np.save(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'casulo.npy'), made)
