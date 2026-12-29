#!/usr/bin/env python3
"""Gera os sons que só a versão em Rust tem, com a biblioteca padrão: a caneca que quebra, o
grampeador que cai, os do confronto com a pistola, os da rede e da energia que voltam, a garra do monstro e os resmungos de quem fala. Uso: python3 sounds/generate.py (grava ao lado deste arquivo)."""
import math
import os
import random
import struct
import wave

RATE = 22050


def save(name: str, samples: list[float], loops: bool = False) -> None:
    peak = max(map(abs, samples))
    path = os.path.join(os.path.dirname(os.path.abspath(__file__)), name + ".wav")
    with wave.open(path, "wb") as file:
        file.setparams((1, 2, RATE, 0, "NONE", ""))
        file.writeframes(b"".join(struct.pack("<h", int(s / peak * 0.85 * 32767)) for s in samples))
    if loops:
        mark_as_loop(path, len(samples))


def mark_as_loop(path: str, count: int) -> None:
    """O bloco smpl diz que o som se repete inteiro."""
    chunk = struct.pack("<9I6I", 0, 0, 0, 60, 0, 0, 0, 1, 0, 0, 0, 0, count - 1, 0, 0)
    with open(path, "r+b") as file:
        data = file.read() + b"smpl" + struct.pack("<I", len(chunk)) + chunk
        file.seek(0)
        file.write(data[:4] + struct.pack("<I", len(data) - 8) + data[8:])


def mug() -> list[float]:
    """Um estalo seco e os cacos de louça que tilintam depois."""
    rng = random.Random(7)
    out = [0.0] * int(RATE * 0.8)
    for i in range(int(RATE * 0.05)):
        out[i] += rng.uniform(-1, 1) * math.exp(-i / RATE * 90)
    for _ in range(22):
        start = int(RATE * rng.uniform(0.0, 0.05) if rng.random() < 0.4 else RATE * abs(rng.gauss(0.0, 0.16)))
        tone, fall, loud = rng.uniform(1900, 6200), rng.uniform(25, 70), rng.uniform(0.1, 0.45)
        for i in range(min(int(RATE * 0.2), len(out) - start)):
            t = i / RATE
            out[start + i] += loud * math.exp(-t * fall) * (math.sin(math.tau * tone * t) + 0.4 * math.sin(math.tau * tone * 1.52 * t))
    return out


def stapler() -> list[float]:
    """Plástico e metal: três quiques, cada um mais fraco e mais perto do outro."""
    rng = random.Random(11)
    out = [0.0] * int(RATE * 0.6)
    for at, loud in ((0.0, 1.0), (0.16, 0.5), (0.25, 0.28), (0.31, 0.15)):
        start = int(RATE * at)
        for i in range(int(RATE * 0.12)):
            t = i / RATE
            body = math.sin(math.tau * 210 * t) * math.exp(-t * 45) + 0.5 * math.sin(math.tau * 1730 * t) * math.exp(-t * 70)
            out[start + i] += loud * (body + 0.6 * rng.uniform(-1, 1) * math.exp(-t * 120))
    return out


def shot() -> list[float]:
    """Um tiro de pistola: o estouro, o soco grave e o resto que volta das paredes."""
    rng = random.Random(21)
    out = [0.0] * int(RATE * 0.75)
    low = 0.0
    for i in range(len(out)):
        t = i / RATE
        noise = rng.uniform(-1, 1)
        low += (noise - low) * (0.05 + 0.6 * math.exp(-t * 14))
        out[i] = 1.3 * noise * math.exp(-t * 85) + 1.5 * low * math.exp(-t * 7.5)
        out[i] += 1.1 * math.sin(math.tau * (95 - 70 * t) * t) * math.exp(-t * 20)
    return [math.tanh(1.6 * s) for s in out]


def hit() -> list[float]:
    """Baque surdo e respingos."""
    rng = random.Random(22)
    out = [0.0] * int(RATE * 0.45)
    low = 0.0
    for i in range(len(out)):
        t = i / RATE
        low += (rng.uniform(-1, 1) - low) * 0.18
        out[i] = 0.9 * math.sin(math.tau * 95 * t) * math.exp(-t * 28) + 2.2 * low * math.exp(-t * 17) * (0.6 + 0.4 * math.sin(math.tau * 23 * t))
    return out


def fall() -> list[float]:
    """Joelhos, corpo e o celular que quica no chão."""
    rng = random.Random(23)
    out = [0.0] * int(RATE * 1.5)
    for at, loud, tone in ((0.3, 0.5, 80), (0.66, 1.0, 55), (0.78, 0.35, 70)):
        start, low = int(RATE * at), 0.0
        for i in range(int(RATE * 0.35)):
            t = i / RATE
            low += (rng.uniform(-1, 1) - low) * 0.12
            out[start + i] += loud * (math.sin(math.tau * tone * t) * math.exp(-t * 13) + 1.6 * low * math.exp(-t * 20))
    for at, loud in ((0.95, 0.2), (1.1, 0.12), (1.19, 0.07)):
        start = int(RATE * at)
        for i in range(int(RATE * 0.08)):
            t = i / RATE
            out[start + i] += loud * math.sin(math.tau * 1250 * t) * math.exp(-t * 60)
    return out


def victory() -> list[float]:
    """Quatro notas de console antigo e um acorde que fica."""
    out = [0.0] * int(RATE * 2.6)
    notes = [(0.0, 0.16, 392.0), (0.16, 0.16, 523.25), (0.32, 0.16, 659.25)]
    notes += [(0.5, 2.0, tone) for tone in (392.0, 523.25, 659.25, 783.99)]
    for at, long, tone in notes:
        start = int(RATE * at)
        for i in range(int(RATE * long)):
            t = i / RATE
            wave_ = sum(math.sin(math.tau * tone * k * t) / k for k in (1, 3, 5))
            out[start + i] += 0.3 * wave_ * min(1.0, t * 200, (long - t) * 40) * math.exp(-t * (1.6 if long > 1 else 3))
    return out


def murmur(speaker: tuple, seconds: float, seed: int) -> list[float]:
    """Um resmungo com a melodia de uma fala, sem palavras: a legenda diz quais são."""
    pitch, mouth, rate, swing, breath = speaker
    rng = random.Random(seed)
    out = [0.0] * int(RATE * seconds)
    at, phase = 0.04, 0.0
    while at < seconds - 0.16:
        long = rng.uniform(0.75, 1.25) / rate
        formants = [f * mouth for f in VOWELS[rng.choice("aaeeioou")]]
        tone = pitch * (1 + rng.uniform(-swing, swing)) * (1.06 - 0.16 * at / seconds)
        loud, start, count = rng.uniform(0.6, 1.0), int(RATE * at), int(RATE * long * 0.92)
        states = [[0.0, 0.0] for _ in formants]
        hiss = rng.random() < 0.45
        for i in range(min(count, len(out) - start)):
            t = i / count
            phase = (phase + tone * (1 + 0.04 * math.sin(math.pi * t)) / RATE) % 1.0
            # A garganta abre devagar e fecha de uma vez.
            throat = (phase / 0.6 if phase < 0.6 else (1 - phase) / 0.4) - 0.5 + breath * rng.uniform(-1, 1)
            sound = 0.0
            for state, f, width, part in zip(states, formants, (90, 120, 170), (1.0, 0.55, 0.22)):
                fall = math.exp(-math.pi * width / RATE)
                value = throat * (1 - fall) * 6 + 2 * fall * math.cos(math.tau * f / RATE) * state[0] - fall * fall * state[1]
                state[1], state[0] = state[0], value
                sound += part * value
            shape = min(1.0, t * 7, (1 - t) * 4)
            if hiss and t < 0.16:
                sound = sound * t / 0.16 + 0.5 * rng.uniform(-1, 1) * (1 - t / 0.16)
            out[start + i] += loud * shape * sound
        at += long + (rng.uniform(0.12, 0.25) if rng.random() < 0.13 else 0.0)
    return out


def key() -> list[float]:
    """Uma tecla: o clique de cima e a batida no fundo."""
    rng, out = random.Random(43), [0.0] * int(RATE * 0.09)
    for start, loud, fall, tone in ((0.0, 0.7, 260, 2900), (0.018, 1.0, 120, 420)):
        for i in range(int(RATE * 0.06)):
            t = i / RATE
            out[int(RATE * start) + i] += loud * math.exp(-t * fall) * (0.6 * math.sin(math.tau * tone * t) + 0.5 * rng.uniform(-1, 1))
    return out


def psst() -> list[float]:
    """Um "psiu" baixinho: o estalo dos lábios e o ar que passa entre os dentes, duas vezes."""
    rng, out = random.Random(47), [0.0] * int(RATE * 0.5)
    for start, seconds, loud in ((0.0, 0.09, 0.6), (0.14, 0.3, 1.0)):
        before = low = 0.0
        for i in range(int(RATE * seconds)):
            t = i / (RATE * seconds)
            air = rng.uniform(-1, 1)
            # Só o agudo, um pouco abafado.
            low += 0.55 * (air - low)
            out[int(RATE * start) + i] += loud * (low - before) * min(1.0, t * 12) * (1 - t) ** 1.3
            before = low
    return out


def thud(out: list[float], rng: random.Random, start: float, loud: float, tones: tuple, fall: float, hiss: float) -> None:
    """Uma batida: alguns tons que morrem depressa e um chiado mais curto ainda."""
    first = int(RATE * start)
    for i in range(min(int(RATE * 0.25), len(out) - first)):
        t = i / RATE
        body = sum(math.sin(math.tau * tone * t) / (k + 1) for k, tone in enumerate(tones))
        out[first + i] += loud * (body * math.exp(-t * fall) + hiss * rng.uniform(-1, 1) * math.exp(-t * fall * 3))


def panel_key() -> list[float]:
    """Tecla de borracha: o fundo surdo, o apito rouco do aparelho e a borracha que volta."""
    rng, out = random.Random(51), [0.0] * int(RATE * 0.2)
    thud(out, rng, 0.0, 1.0, (170, 410), 85, 0.5)
    for i in range(int(RATE * 0.07)):
        t = i / RATE
        out[int(RATE * 0.012) + i] += 0.3 * math.copysign(1.0, math.sin(math.tau * 1860 * t)) * min(1.0, (0.07 - t) * 120)
    thud(out, rng, 0.12, 0.25, (300,), 120, 0.7)
    return out


def panel_lever() -> list[float]:
    """Alavanca de quadro: a mola que range, a pancada no batente e a lata da caixa que ressoa."""
    rng, out = random.Random(52), [0.0] * int(RATE * 0.55)
    phase = 0.0
    for i in range(int(RATE * 0.08)):
        t = i / RATE
        phase += (240 + 2600 * t) / RATE
        out[i] += 0.22 * (phase % 1.0 - 0.5) * math.sin(math.pi * t / 0.08) + 0.08 * rng.uniform(-1, 1)
    thud(out, rng, 0.08, 1.0, (92, 236, 1130), 34, 1.1)
    thud(out, rng, 0.1, 0.35, (517, 1387, 2210), 13, 0.0)
    return out


def panel_plug() -> list[float]:
    """O conector que entra: raspa, e a trava estala duas vezes."""
    rng, out = random.Random(53), [0.0] * int(RATE * 0.22)
    for i in range(int(RATE * 0.05)):
        out[i] += 0.25 * rng.uniform(-1, 1) * i / (RATE * 0.05)
    thud(out, rng, 0.05, 1.0, (1750, 640), 130, 1.0)
    thud(out, rng, 0.085, 0.6, (2450, 880), 160, 0.8)
    return out


def panel_unplug() -> list[float]:
    """O conector que sai: a trava cede e o cabo raspa na chapa."""
    rng, out = random.Random(54), [0.0] * int(RATE * 0.22)
    thud(out, rng, 0.0, 0.9, (1320, 510), 120, 0.9)
    low = 0.0
    for i in range(int(RATE * 0.12)):
        t = i / (RATE * 0.12)
        low += 0.4 * (rng.uniform(-1, 1) - low)
        out[int(RATE * 0.03) + i] += 0.4 * low * math.sin(math.pi * t) * (0.6 + 0.4 * math.sin(math.tau * 9 * t))
    return out


def panel_right() -> list[float]:
    """O acerto: o relé arma, e dois apitos de aparelho velho sobem."""
    rng, out = random.Random(55), [0.0] * int(RATE * 0.8)
    thud(out, rng, 0.0, 1.0, (130, 720), 50, 0.9)
    for start, long, tone in ((0.12, 0.11, 988.0), (0.26, 0.34, 1318.5)):
        for i in range(int(RATE * long)):
            t = i / RATE
            shape = min(1.0, t * 300, (long - t) * 60) * math.exp(-t * 3)
            out[int(RATE * start) + i] += 0.4 * shape * (math.sin(math.tau * tone * t) + 0.35 * math.sin(math.tau * tone * 3 * t))
    return out


def panel_wrong() -> list[float]:
    """O erro: a faísca, e a cigarra de aparelho velho que se ouve do outro lado do andar."""
    rng, out = random.Random(56), [0.0] * int(RATE * 0.95)
    for _ in range(26):
        start = int(RATE * abs(rng.gauss(0.0, 0.09)))
        for i in range(int(RATE * 0.012)):
            out[start + i] += rng.uniform(0.3, 0.9) * rng.uniform(-1, 1) * math.exp(-i / RATE * 420)
    for start, long in ((0.05, 0.28), (0.41, 0.46)):
        for i in range(int(RATE * long)):
            t = i / RATE
            buzz = math.tanh(3 * math.sin(math.tau * 118 * t)) + 0.6 * math.tanh(4 * math.sin(math.tau * 177.3 * t + 0.4))
            shape = min(1.0, t * 180, (long - t) * 70)
            out[int(RATE * start) + i] += 0.5 * shape * (buzz * (0.8 + 0.2 * math.sin(math.tau * 31 * t)) + 0.15 * rng.uniform(-1, 1))
    return out


def rasp(out: list[float], rng: random.Random, start: float, long: float, loud: float, low: float, high: float, grit: float) -> None:
    """Uma coisa que corre sobre outra: ruído preso numa faixa que sobe, aos solavancos."""
    first, held, band = int(RATE * start), 0.0, 0.0
    for i in range(min(int(RATE * long), len(out) - first)):
        t = i / RATE
        cut = (low + (high - low) * t / long) / RATE
        held += min(1.0, math.tau * cut) * (rng.uniform(-1, 1) - held)
        band += 0.3 * (held - band)
        jolt = 0.55 + 0.45 * math.copysign(1.0, math.sin(math.tau * grit * t * (1.0 + t * 3.0)))
        out[first + i] += loud * (held - band * 0.5) * jolt * min(1.0, t * 90, (long - t) * 60)


def drawer_open() -> list[float]:
    """Gaveta de aço: o trinco que solta, o trilho seco e a pancada no fim do curso, com a lata que responde."""
    rng, out = random.Random(61), [0.0] * int(RATE * 0.62)
    thud(out, rng, 0.0, 0.45, (640, 1510), 70, 0.9)
    rasp(out, rng, 0.03, 0.2, 0.8, 900, 2600, 46)
    thud(out, rng, 0.23, 1.0, (118, 283, 961), 30, 1.0)
    thud(out, rng, 0.245, 0.3, (431, 1217, 2380), 11, 0.0)
    return out


def drawer_shut() -> list[float]:
    """A mesma, de volta: o trilho mais curto e a frente que bate na caixa."""
    rng, out = random.Random(62), [0.0] * int(RATE * 0.55)
    rasp(out, rng, 0.0, 0.15, 0.7, 2400, 1000, 52)
    thud(out, rng, 0.15, 1.0, (96, 241, 760), 26, 1.2)
    thud(out, rng, 0.165, 0.4, (377, 1090, 1980), 9, 0.0)
    thud(out, rng, 0.21, 0.25, (140, 520), 60, 0.6)
    return out


def cupboard_open() -> list[float]:
    """Porta de madeira: o fecho de ímã que larga e a dobradiça que geme curto."""
    rng, out = random.Random(63), [0.0] * int(RATE * 0.5)
    thud(out, rng, 0.0, 1.0, (210, 470), 75, 0.7)
    phase = 0.0
    for i in range(int(RATE * 0.2)):
        t = i / RATE
        phase += (330 + 520 * t + 40 * math.sin(math.tau * 23 * t)) / RATE
        out[int(RATE * 0.04) + i] += 0.2 * (phase % 1.0 - 0.5) * math.sin(math.pi * t / 0.2) ** 2
    thud(out, rng, 0.26, 0.3, (150, 330), 55, 0.5)
    return out


def cupboard_shut() -> list[float]:
    """As duas folhas batem no móvel oco, uma logo depois da outra."""
    rng, out = random.Random(64), [0.0] * int(RATE * 0.5)
    thud(out, rng, 0.0, 1.0, (132, 298, 505), 36, 0.8)
    thud(out, rng, 0.055, 0.7, (149, 322, 540), 40, 0.7)
    thud(out, rng, 0.07, 0.2, (88,), 16, 0.0)
    return out


def network_back() -> list[float]:
    """A rede volta: os racks tomam fôlego juntos, sobem de giro e passam do ponto; por cima, os relés aos montes."""
    rng, out = random.Random(71), [0.0] * int(RATE * 3.6)
    low = phase = 0.0
    for i in range(len(out)):
        t = i / RATE
        rise = min(t / 2.4, 1.0) ** 1.6
        loud = min(t * 1.2, 1.0) * min((3.6 - t) / 0.9, 1.0)
        low += (rng.uniform(-1, 1) - low) * (0.03 + 0.2 * rise)
        phase += (46 + 210 * rise + 3 * math.sin(math.tau * 5 * t)) / RATE
        whine = math.sin(math.tau * phase) + 0.5 * math.sin(math.tau * phase * 2.02) + 0.25 * math.sin(math.tau * phase * 5.03)
        out[i] = loud * (1.1 * low + 0.3 * whine * (0.4 + 0.6 * rise))
    at = 0.15
    while at < 3.1:
        thud(out, rng, at, rng.uniform(0.1, 0.32), (rng.uniform(700, 1500), rng.uniform(1900, 3100)), 150, 0.5)
        at += rng.uniform(0.02, 0.3) * max(0.12, 1.0 - at / 2.6)
    return out


def power_back() -> list[float]:
    """A energia volta: o contator bate, e as lâmpadas pegam uma a uma, com o zumbido da rede embaixo."""
    rng, out = random.Random(72), [0.0] * int(RATE * 3.0)
    thud(out, rng, 0.0, 1.3, (58, 131, 316), 11, 0.9)
    thud(out, rng, 0.09, 0.5, (84, 402), 26, 0.6)
    for i in range(len(out)):
        t = i / RATE
        loud = min(t * 1.6, 1.0) * min((3.0 - t) / 1.1, 1.0)
        hum = sum(math.sin(math.tau * 60 * k * t) / k for k in (1, 2, 3, 5))
        out[i] += 0.17 * loud * hum
    for at in (0.42, 0.55, 0.61, 0.9, 0.97, 1.32, 1.38, 1.44, 1.9):
        thud(out, rng, at, rng.uniform(0.15, 0.34), (rng.uniform(1100, 1500), 3300), 130, 0.6)
    return out


def racks_fall() -> list[float]:
    """As ventoinhas perdem o giro todas de uma vez, até sobrar quase nada, e uma última estala parada."""
    rng, out = random.Random(73), [0.0] * int(RATE * 4.2)
    low, phases = 0.0, [0.0, 0.0, 0.0]
    for i in range(len(out)):
        t = i / RATE
        spin = math.exp(-t * 0.95)
        low += (rng.uniform(-1, 1) - low) * (0.02 + 0.2 * spin)
        whine = 0.0
        for k, top in enumerate((262, 247, 291)):
            phases[k] += top * spin / RATE
            whine += math.sin(math.tau * phases[k]) + 0.3 * math.sin(math.tau * phases[k] * 3.01)
        loud = min(t * 30, 1.0) * min((4.2 - t) / 1.2, 1.0) * (0.25 + 0.75 * spin)
        out[i] = loud * (1.2 * low + 0.2 * whine)
    thud(out, rng, 3.1, 0.12, (740, 1980), 90, 0.4)
    return out


def cloak_falls() -> list[float]:
    """Um pano grande e pesado que cai vazio: o ar que ele empurra, duas dobras e a barra que assenta."""
    rng, out = random.Random(75), [0.0] * int(RATE * 1.0)
    low = lower = 0.0
    for i in range(len(out)):
        t = i / RATE
        gust = min(t / 0.42, 1.0) ** 2 * math.exp(-max(0.0, t - 0.42) * 9)
        low += (rng.uniform(-1, 1) - low) * (0.05 + 0.11 * gust)
        lower += (low - lower) * 0.02
        out[i] = 2.2 * gust * (low - lower) * (0.75 + 0.25 * math.sin(math.tau * 13 * t))
    for at, loud in ((0.4, 0.5), (0.52, 0.28), (0.68, 0.14)):
        thud(out, rng, at, loud, (62, 97), 34, 0.35)
    return out


RESTORED = (network_back, power_back, racks_fall, cloak_falls)


def cloth(out: list[float], rng: random.Random, start: float, long: float, loud: float, low: float, high: float, flap: float) -> None:
    """Pano pesado que se mexe: sopro abafado que cresce e cai, batendo devagar e sem compasso certo."""
    first, one, two, beat = int(RATE * start), 0.0, 0.0, 0.0
    for i in range(min(int(RATE * long), len(out) - first)):
        part = i / (RATE * long)
        cut = min(1.0, math.tau * (low + (high - low) * math.sin(math.pi * part)) / RATE)
        one += cut * (rng.uniform(-1, 1) - one)
        two += cut * (one - two)
        beat += math.tau * flap * (0.7 + 0.6 * part) / RATE
        out[first + i] += loud * two * math.sin(math.pi * part) ** 0.7 * (0.65 + 0.35 * math.sin(beat))


def crack(out: list[float], rng: random.Random, start: float, loud: float) -> None:
    """Um dedo comprido que estala: osso seco, sem nada que fique soando."""
    thud(out, rng, start, loud, (rng.uniform(380, 620), rng.uniform(900, 1300)), 190, 1.1)


def claw_up() -> list[float]:
    """O aviso do golpe: o manto que sobe com o braço, e os dedos que se abrem estalando um a um."""
    rng, out = random.Random(71), [0.0] * int(RATE * 0.62)
    cloth(out, rng, 0.0, 0.56, 5.5, 500, 2300, 11)
    for k, start in enumerate((0.02, 0.1, 0.16, 0.25, 0.31)):
        crack(out, rng, start, 0.75 - 0.08 * k)
    return out


def claw_down() -> list[float]:
    """O golpe: o ar que passa entre os dedos, quatro rasgos quase juntos e o peso do corpo no passo."""
    rng, out = random.Random(72), [0.0] * int(RATE * 0.75)
    cloth(out, rng, 0.0, 0.16, 5.0, 900, 3400, 0)
    for k in range(4):
        rasp(out, rng, 0.07 + 0.013 * k, 0.12, 1.1, 2600, 800, 95 + 17 * k)
    thud(out, rng, 0.09, 1.2, (52, 97), 21, 0.5)
    cloth(out, rng, 0.16, 0.5, 2.6, 300, 1100, 7)
    return out


def claw_back() -> list[float]:
    """A garra recolhida depois do erro: o manto que se arrasta e assenta, e dois dedos que estalam."""
    rng, out = random.Random(73), [0.0] * int(RATE * 0.55)
    cloth(out, rng, 0.0, 0.5, 4.0, 300, 1300, 6)
    crack(out, rng, 0.12, 0.3)
    crack(out, rng, 0.21, 0.22)
    return out


def gauze() -> list[float]:
    """O curativo: o pacote que se rasga, a faixa que dá voltas no braço e a ponta que se aperta."""
    rng, out = random.Random(81), [0.0] * int(RATE * 3.05)
    rasp(out, rng, 0.05, 0.34, 1.0, 1800, 5200, 120)
    for k, start in enumerate((0.62, 1.04, 1.44, 1.86, 2.24)):
        cloth(out, rng, start, 0.4, 2.6 + 0.3 * (k % 2), 700, 2600, 5)
    rasp(out, rng, 2.62, 0.14, 0.7, 2600, 1500, 90)
    cloth(out, rng, 2.7, 0.3, 3.2, 500, 1800, 0)
    return out


def aid_open() -> list[float]:
    """A caixa de primeiros socorros: o trinco de lata que salta, a dobradiça seca e a tampa que bate na parede."""
    rng, out = random.Random(82), [0.0] * int(RATE * 0.8)
    thud(out, rng, 0.0, 0.8, (820, 1930, 3100), 60, 0.8)
    rasp(out, rng, 0.05, 0.26, 0.35, 1500, 2300, 38)
    thud(out, rng, 0.34, 1.0, (240, 610, 1450), 24, 0.7)
    return out


PANELS = (panel_key, panel_lever, panel_plug, panel_unplug, panel_right, panel_wrong)
CUPBOARDS = (drawer_open, drawer_shut, cupboard_open, cupboard_shut)
CLAW = (claw_up, claw_down, claw_back)
AID = (gauze, aid_open)


if __name__ == "__main__":
    for make in PANELS + CUPBOARDS + RESTORED + CLAW + AID:
        save(make.__name__, make())
    save("psst", psst())
    save("key", key())
    # O 0 era a voz do monstro, que hoje é mudo.
    for k, speaker in list(enumerate(SPEAKERS))[1:]:
        for name, seconds in (("a", 1.2), ("b", 2.0), ("c", 3.1)):
            save(f"murmur_{k}{name}", murmur(speaker, seconds, 100 + 10 * k + ord(name)))
    save("mug_break", mug())
    save("stapler_drop", stapler())
    save("gun_shot", shot())
    save("gun_hit", hit())
    save("body_fall", fall())
    save("victory", victory())
