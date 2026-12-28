"""O rosto pintado a partir de uma foto de frente da própria pessoa, sem guardar a foto: só a textura.

FOTO_JOGADOR=<caminho> liga; os pontos abaixo valem para a foto usada (ver ../FONTES.md), medidos nela ampliada
para um recorte de 900 x 1200.
"""

import numpy as np
from PIL import Image, ImageDraw, ImageOps
from scipy import ndimage
from scipy.interpolate import RBFInterpolator

# O recorte do rosto, em frações da foto.
CROP = (60 / 844, 500 / 1812, 660 / 844, 1300 / 1812)
# Na ordem de `points`: olhos (direita e esquerda da pessoa), ponta do nariz, boca, cantos, queixo, testa, lados.
PHOTO = [(290, 540), (642, 532), (465, 742), (465, 893), (352, 903), (590, 900), (468, 1040), (452, 125), (100, 540), (815, 532)]
# Os óculos, que no modelo são geometria: aros, ponte e hastes.
RIMS = [
    [(140, 490), (230, 474), (335, 478), (432, 500), (428, 560), (402, 640), (340, 674), (232, 678), (170, 650), (140, 560), (140, 490)],
    [(515, 500), (600, 478), (722, 476), (798, 490), (796, 572), (762, 646), (692, 670), (600, 668), (545, 632), (515, 540), (515, 500)],
    [(420, 505), (525, 505)],
    [(45, 478), (145, 502)],
    [(790, 498), (850, 470)],
]


def filled(image, hole):
    """Tapa o buraco com a média do que há em volta, do mais perto ao mais longe."""
    out, known = image.copy(), (~hole).astype(np.float32)
    for sigma in (6, 14, 30):
        weight = ndimage.gaussian_filter(known, sigma)
        near = np.stack([ndimage.gaussian_filter(image[..., c] * known, sigma) for c in range(3)], -1) / np.maximum(weight, 1e-6)[..., None]
        here = hole & (weight > 0.04)
        out[here] = near[here]
        hole = hole & ~here
    return out


class Face:
    def __init__(self, path):
        photo = ImageOps.exif_transpose(Image.open(path)).convert("RGB")
        w, h = photo.size
        box = (CROP[0] * w, CROP[1] * h, CROP[2] * w, CROP[3] * h)
        image = np.asarray(photo.resize((900, 1200), Image.LANCZOS, box), np.float32) / 255
        mask = Image.new("L", (900, 1200), 0)
        draw = ImageDraw.Draw(mask)
        for line in RIMS:
            draw.line(line, fill=255, width=38 if len(line) > 2 else 62, joint="curve")
        image = filled(image, np.asarray(mask) > 0)
        # A luz do quarto vira quase chapada: some o que varia devagar na pele.
        light = image @ np.array([0.3, 0.59, 0.11], np.float32)
        skin = ((light > 0.33) & (image[..., 0] > image[..., 2])).astype(np.float32)
        slow = ndimage.gaussian_filter(light * skin, 90) / np.maximum(ndimage.gaussian_filter(skin, 90), 1e-6)
        flat = image * np.clip(np.median(light[skin > 0]) / np.maximum(slow, 0.2), 0.75, 1.35)[..., None] ** 0.7
        self.image = np.clip(flat * 0.93, 0, 1)
        self.skin = np.median(self.image[skin > 0], axis=0)

    def patch(self, box, size, mean):
        """Um pedaço da foto, com o tom médio pedido."""
        x0, y0, x1, y1 = box
        part = Image.fromarray((self.image[y0:y1, x0:x1] * 255).astype(np.uint8)).resize(size, Image.LANCZOS)
        part = np.asarray(part, np.float32) / 255
        return np.clip(part * (np.asarray(mean) / np.maximum(part.reshape(-1, 3).mean(0), 0.02)), 0, 1).astype(np.float32)

    def project(self, color, p, n, points):
        """Troca a cor da pele pela da foto na frente da cabeça; no resto, só iguala o tom."""
        points = np.asarray(points, float)
        warp = RBFInterpolator(points[:, [0, 2]], np.array(PHOTO, float), kernel="thin_plate_spline", smoothing=1e-7)
        at = warp(p[:, [0, 2]])
        seen = np.stack([ndimage.map_coordinates(self.image[..., c], [at[:, 1], at[:, 0]], order=1, mode="nearest") for c in range(3)], 1)
        top, chin = points[7, 2], points[6, 2]
        middle, tall = (top + chin) / 2, (top - chin) / 2
        wide = np.abs(points[9, 0] - points[8, 0]) / 2
        oval = np.hypot(p[:, 0] / (wide * 0.97), (p[:, 2] - middle) / (tall * 1.10))
        weight = np.clip((1.08 - oval) / 0.22, 0, 1) * np.clip((-n[:, 1] - 0.05) / 0.35, 0, 1) * (p[:, 1] < points[0, 1] + 0.045)
        near = (weight > 0.05) & (weight < 0.6)
        tone = self.skin / np.maximum(np.median(color[near], axis=0), 0.05)
        head = np.clip((p[:, 2] - points[6, 2] + 0.09) / 0.05, 0, 1)
        color = np.clip(color * (1.0 + (tone * head[:, None] + 0.82 * (1 - head[:, None]) - 1.0)), 0, 1)
        return color + (seen - color) * weight[:, None]
