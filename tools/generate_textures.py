#!/usr/bin/env python3
"""Gera as texturas do jogo (PNG, no máximo 64x64). Só usa a biblioteca padrão.

Uso: python3 tools/generate_textures.py
A saída é determinística: rodar de novo não muda os arquivos.
"""
import math
import random
import struct
import zlib
from pathlib import Path

OUT = Path(__file__).resolve().parent.parent / "assets" / "textures"


def clamp(v):
    return max(0, min(255, int(v)))


class Img:
    def __init__(self, w, h, color, seed=0):
        self.w, self.h = w, h
        self.px = [[tuple(color) for _ in range(w)] for _ in range(h)]
        self.rng = random.Random(seed)

    def set(self, x, y, c):
        if 0 <= x < self.w and 0 <= y < self.h:
            self.px[y][x] = tuple(c)

    def rect(self, x, y, w, h, c):
        for j in range(y, y + h):
            for i in range(x, x + w):
                self.set(i, j, c)

    def noise(self, amount, step=6):
        """Ruído quantizado em degraus, para parecer paleta curta."""
        for y in range(self.h):
            for x in range(self.w):
                d = round(self.rng.uniform(-amount, amount) / step) * step
                self.px[y][x] = tuple(clamp(v + d) for v in self.px[y][x])

    def save(self, name):
        assert self.w <= 64 and self.h <= 64, name
        raw = b"".join(b"\0" + bytes(v for p in row for v in p) for row in self.px)

        def chunk(tag, data):
            return (struct.pack(">I", len(data)) + tag + data
                    + struct.pack(">I", zlib.crc32(tag + data)))

        (OUT / name).write_bytes(
            b"\x89PNG\r\n\x1a\n"
            + chunk(b"IHDR", struct.pack(">IIBBBBB", self.w, self.h, 8, 2, 0, 0, 0))
            + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))


def plaid():
    """Xadrez azul, branco e preto do moletom."""
    i = Img(32, 32, (52, 92, 168), 35)
    for y in range(32):
        for x in range(32):
            a, b = x % 16 < 6, y % 16 < 6
            if a and b:
                i.set(x, y, (18, 20, 28))
            elif a or b:
                i.set(x, y, (32, 52, 98))
            if x % 16 == 11 or y % 16 == 11:
                i.set(x, y, (226, 228, 230))
    i.noise(6)
    i.save("plaid.png")


def vest():
    """Frente do colete de couro: camiseta preta no meio e retângulos brancos sem texto."""
    i = Img(32, 32, (34, 30, 30), 36)
    i.noise(8)
    i.rect(13, 0, 6, 32, (14, 14, 16))
    i.rect(12, 0, 1, 32, (74, 68, 66))
    i.rect(19, 0, 1, 32, (74, 68, 66))
    for x, y, w, h in ((3, 5, 7, 4), (22, 5, 7, 3), (22, 10, 7, 3), (3, 12, 6, 3)):
        i.rect(x, y, w, h, (226, 224, 216))
    i.save("vest.png")


def night_window():
    """Janela à noite: quase preta, com luzes distantes e um reflexo fraco do teto."""
    i = Img(64, 64, (5, 7, 13), 39)
    for y in range(64):
        for x in range(64):
            if 10 < (x + y) % 40 < 15:
                i.set(x, y, (10, 13, 21))
    for _ in range(26):
        x, y = i.rng.randrange(3, 61), i.rng.randrange(34, 56)
        i.set(x, y, i.rng.choice(((120, 100, 52), (70, 78, 96), (110, 60, 40))))
    i.rect(12, 9, 16, 1, (24, 30, 38))
    i.rect(40, 13, 12, 1, (20, 26, 34))
    for k in range(64):
        i.rect(k, 0, 1, 2, (48, 50, 54))
        i.rect(0, k, 2, 1, (48, 50, 54))
    i.save("night_window.png")


def poster():
    """Cartaz: um gráfico que cai em cima e espaço para o texto embaixo."""
    i = Img(32, 32, (206, 200, 180), 14)
    i.noise(6)
    i.rect(2, 2, 28, 13, (44, 66, 98))
    y = 4
    for x in range(4, 28):
        y = min(12, max(4, y + i.rng.choice((0, 0, 1, 1, -1))))
        i.rect(x, y, 1, 2, (222, 70, 52))
    i.save("poster.png")


def vending():
    i = Img(32, 64, (150, 34, 34), 16)
    i.noise(8)
    i.rect(3, 5, 20, 44, (16, 18, 24))
    for y in range(8, 46, 8):
        for x in range(5, 21, 4):
            i.rect(x, y, 3, 5, i.rng.choice(
                ((226, 186, 60), (70, 170, 200), (220, 90, 60), (120, 190, 90))))
        i.rect(3, y + 5, 20, 1, (110, 112, 116))
    i.rect(25, 18, 5, 8, (30, 200, 110))
    i.rect(5, 53, 16, 6, (10, 10, 12))
    i.save("vending.png")


def exit_sign():
    i = Img(23, 9, (120, 14, 12), 17)
    glyphs = {
        "S": ("111", "100", "111", "001", "111"), "A": ("111", "101", "111", "101", "101"),
        "I": ("111", "010", "010", "010", "111"), "D": ("110", "101", "101", "101", "110"),
    }
    for k, ch in enumerate("SAIDA"):
        for y, row in enumerate(glyphs[ch]):
            for x, on in enumerate(row):
                if on == "1":
                    i.rect(2 + k * 4 + x, 2 + y, 1, 1, (255, 226, 214))
    i.save("exit_sign.png")


def badge():
    i = Img(16, 16, (226, 224, 212), 18)
    i.rect(0, 0, 16, 4, (34, 74, 170))
    i.rect(2, 6, 5, 6, (120, 96, 80))
    i.rect(9, 7, 5, 1, (60, 60, 66))
    i.rect(9, 10, 4, 1, (60, 60, 66))
    i.save("badge.png")


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    for fn in (plaid, vest, night_window, poster, vending, exit_sign, badge):
        fn()
    print(f"{len(list(OUT.glob('*.png')))} texturas em {OUT}")
