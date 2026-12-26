"""Contas de textura: leva a malha para o espaço da textura e pinta nela por posição no corpo."""

import numpy as np
from scipy import ndimage
from scipy.spatial import cKDTree


def norm(v):
    return v / np.maximum(np.linalg.norm(v, axis=-1, keepdims=True), 1e-12)


def smooth(a, b, x):
    t = np.clip((x - a) / (b - a), 0.0, 1.0)
    return t * t * (3.0 - 2.0 * t)


def bump(x, wide):
    return np.exp(-((x / wide) ** 2))


def raster(uv, values, size):
    """Cada texel com o valor interpolado do triângulo que o cobre. `uv` já com o zero no alto."""
    out = np.zeros((size, size, values.shape[-1]), np.float32)
    mask = np.zeros((size, size), bool)
    points = uv * size - 0.5
    low = np.maximum(np.floor(points.min(1) - 0.5).astype(int), 0)
    high = np.minimum(np.ceil(points.max(1) + 0.5).astype(int), size - 1)
    a, b, c = points[:, 0], points[:, 1], points[:, 2]
    area = (b[:, 0] - a[:, 0]) * (c[:, 1] - a[:, 1]) - (b[:, 1] - a[:, 1]) * (c[:, 0] - a[:, 0])
    for i in np.nonzero(np.abs(area) > 1e-9)[0]:
        x = np.arange(low[i, 0], high[i, 0] + 1)
        y = np.arange(low[i, 1], high[i, 1] + 1)[:, None]
        if not x.size or not y.size:
            continue
        (ax, ay), (bx, by), (cx, cy), s = a[i], b[i], c[i], area[i]
        v = ((x - ax) * (cy - ay) - (y - ay) * (cx - ax)) / s
        w = ((bx - ax) * (y - ay) - (by - ay) * (x - ax)) / s
        u = 1.0 - v - w
        inside = (u >= -0.02) & (v >= -0.02) & (w >= -0.02)
        if inside.any():
            part = u[..., None] * values[i, 0] + v[..., None] * values[i, 1] + w[..., None] * values[i, 2]
            box = (slice(y[0, 0], y[-1, 0] + 1), slice(x[0], x[-1] + 1))
            out[box][inside] = part[inside]
            mask[box] |= inside
    return out, mask


def spread(image, mask):
    """O que fica fora das ilhas repete a borda mais próxima, para não vazar nas emendas."""
    near = ndimage.distance_transform_edt(~mask, return_distances=False, return_indices=True)
    return image[tuple(near)]


def noise(p, scale, seed, octaves=1):
    """Ruído suave de -1 a 1 no espaço do corpo; `scale` em metros."""
    table = np.random.default_rng(seed).random(4096).astype(np.float32) * 2.0 - 1.0
    total, weight = np.zeros(len(p), np.float32), 0.0
    for octave in range(octaves):
        q = p / (scale / 2**octave) + 37.7 * (octave + 1)
        cell = np.floor(q).astype(np.int64)
        f = q - cell
        f = (f * f * (3.0 - 2.0 * f)).astype(np.float32)
        value = np.zeros(len(p), np.float32)
        for corner in range(8):
            d = np.array([corner & 1, corner >> 1 & 1, corner >> 2 & 1])
            c = cell + d
            h = (c[:, 0] * 73856093 ^ c[:, 1] * 19349663 ^ c[:, 2] * 83492791 ^ seed * 7919) & 0x7FFFFFFF
            h = (h ^ h >> 13) * 1274126177 & 0x7FFFFFFF
            value += table[(h ^ h >> 11) & 4095] * np.prod(np.where(d, f, 1.0 - f), axis=1)
        total += value * 0.5**octave
        weight += 0.5**octave
    return total / weight


def spots(p, count, small, large, seed, where=None):
    """Manchas redondas espalhadas pela pele: quanto cada ponto é mancha."""
    rng = np.random.default_rng(seed)
    pick = rng.choice(len(p), count, p=None if where is None else where / where.sum())
    size = small + (large - small) * rng.random(count) ** 3
    strong = 0.35 + 0.65 * rng.random(count)
    gap, which = cKDTree(p[pick]).query(p, distance_upper_bound=large * 2.0)
    found = np.isfinite(gap)
    out = np.zeros(len(p), np.float32)
    out[found] = bump(gap[found], size[which[found]]) * strong[which[found]]
    return out


def height_normals(height, place, mask):
    """O relevo pintado, em metros, como inclinação nos eixos da textura."""
    across, down = np.gradient(place, axis=1), np.gradient(place, axis=0)
    wide = np.maximum(np.linalg.norm(across, axis=-1), 1e-5)
    tall = np.maximum(np.linalg.norm(down, axis=-1), 1e-5)
    # Nas emendas a posição salta: ali não há relevo.
    inner = ndimage.binary_erosion(mask, iterations=2)
    x = np.where(inner, -np.gradient(height, axis=1) / wide, 0.0)
    y = np.where(inner, -np.gradient(height, axis=0) / tall, 0.0)
    return norm(np.stack([np.clip(x, -1.2, 1.2), np.clip(y, -1.2, 1.2), np.ones_like(x)], -1))


def screen(base, color, amount):
    """Mistura uma cor por cima, com a força de cada ponto."""
    return base + (np.asarray(color, np.float32) - base) * np.clip(amount, 0.0, 1.0)[..., None]


def strands(size=1024, columns=8, seed=3, curl=0.5, fray=1.0, sparse=()):
    """Mechas de fios da raiz (em cima) até a ponta, uma por coluna: claridade e transparência.
    As colunas de `sparse` têm poucos fios soltos, para barba e bigode."""
    rng = np.random.default_rng(seed)
    scale = 2
    big = size * scale
    wide = big // columns
    light, alpha = np.zeros((big, big), np.float32), np.zeros((big, big), np.float32)
    y = np.arange(big)
    t = y / big
    for column in range(columns):
        loose = column in sparse
        for _ in range(20 if loose else int(110 * fray)):
            root = rng.uniform(0.08, 0.92) if loose else rng.normal(0.5, 0.17)
            tip = 0.5 + (root - 0.5) * rng.uniform(0.6 if loose else 0.1, 0.9) + rng.normal(0.0, 0.10)
            long = rng.uniform(0.55, 0.99)
            bend = rng.normal(0.0, 0.07) * curl * np.sin(t * np.pi * rng.uniform(0.8, 2.2) + rng.uniform(0, 6))
            x = (column + np.clip(root + (tip - root) * t**1.3 + bend * t, 0.03, 0.97)) * wide
            shade = rng.uniform(0.45, 1.0)
            thick = rng.uniform(1.5, 3.8) * (1.25 if loose else 1.0) * np.clip((long - t) / (long * 0.55), 0.0, 1.0) ** 0.6
            live = np.nonzero(t < long)[0]
            for k in range(-4, 5):
                at = np.clip(np.round(x[live]).astype(int) + k, column * wide + 4, (column + 1) * wide - 5)
                cover = np.clip(thick[live] - np.abs(at - x[live]) + 0.5, 0.0, 1.0)
                rows = y[live]
                round_ = 1.0 - 0.45 * np.abs(at - x[live]) / np.maximum(thick[live], 0.5)
                stronger = cover > 0.02
                light[rows[stronger], at[stronger]] = (
                    light[rows[stronger], at[stronger]] * (1 - cover[stronger]) + (shade * round_)[stronger] * cover[stronger]
                )
                alpha[rows, at] = np.maximum(alpha[rows, at], cover)
    small = lambda a: a.reshape(size, scale, size, scale).mean((1, 3))
    alpha_small, light_small = small(alpha), small(light * (alpha > 0))
    light_small = np.where(alpha_small > 0.01, light_small / np.maximum(alpha_small, 0.01), 0.6)
    return np.clip(light_small, 0, 1), alpha_small
