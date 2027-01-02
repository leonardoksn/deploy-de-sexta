#!/usr/bin/env python3
"""Gera os sons que só a versão em Rust tem, com a biblioteca padrão: a caneca que quebra, o
grampeador que cai, os do confronto com a pistola, os da rede e da energia que voltam, os golpes, o grunhido com defeito e o guincho do monstro e os resmungos de quem fala. Uso: python3 sounds/generate.py (grava ao lado deste arquivo)."""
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


# As vogais, pelos três primeiros picos da voz, em hertz.
VOWELS = {"a": (730, 1250, 2500), "e": (480, 1900, 2550), "i": (300, 2250, 3000), "o": (480, 880, 2450), "u": (320, 760, 2300)}
# De quem joga: altura da voz, tamanho da boca, sílabas por segundo, quanto a altura sobe e desce e quanto sopra.
PLAYER = (128, 1.0, 6.4, 0.16, 0.05)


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


def grains(out: list[float], rng: random.Random, start: float, long: float, loud: float, pace: tuple, low: float, high: float) -> None:
    """Papel ou fita que cede aos pedacinhos: estalos secos e desiguais, `pace` por segundo no começo e no fim."""
    at = 0.0
    while at < long:
        part = at / long
        hit, fall, last = loud * rng.uniform(0.15, 1.0) ** 2, rng.uniform(260, 900), 0.0
        cut = min(1.0, math.tau * rng.uniform(low, high) / RATE)
        first = int(RATE * (start + at))
        for i in range(min(int(RATE * 0.018), len(out) - first)):
            last += cut * (rng.uniform(-1, 1) - last)
            out[first + i] += hit * last * math.exp(-i / RATE * fall)
        at += rng.expovariate(pace[0] + (pace[1] - pace[0]) * part)


def gauze() -> list[float]:
    """O curativo, de perto e seco, no tempo do gesto de 3 s: o papel que se rasga em dois puxões, a fita que descola, a gaze
    que dá três voltas e se aperta, e um sopro curto pelos dentes de quem se segura."""
    rng, out = random.Random(81), [0.0] * int(RATE * 3.3)
    grains(out, rng, 0.04, 0.13, 1.5, (260, 420), 1500, 5200)
    grains(out, rng, 0.21, 0.24, 1.9, (380, 900), 1300, 5600)
    # A fita: presa, solta, presa, cada vez mais depressa.
    grains(out, rng, 0.58, 0.12, 0.9, (90, 150), 900, 2600)
    grains(out, rng, 0.74, 0.22, 1.1, (150, 520), 900, 3000)
    for k, start in enumerate((1.08, 1.58, 2.06)):
        cloth(out, rng, start, 0.38, 1.5 + 0.2 * k, 320, 1150, 0)
        grains(out, rng, start + 0.08, 0.22, 0.28, (120, 200), 500, 1500)
        # A palma que assenta a volta.
        thud(out, rng, start + 0.33, 0.12 + 0.03 * k, (74, 118), 48, 0.12)
    cloth(out, rng, 2.46, 0.26, 2.3, 260, 900, 0)
    thud(out, rng, 2.52, 0.2, (66, 104), 40, 0.1)
    air(out, rng, 2.76, 0.42, 0.34, (1450, 2300), 0.16)
    return out


def aid_open() -> list[float]:
    """A caixa de primeiros socorros: o trinco de lata que salta, a dobradiça seca e a tampa que bate na parede."""
    rng, out = random.Random(82), [0.0] * int(RATE * 0.8)
    thud(out, rng, 0.0, 0.8, (820, 1930, 3100), 60, 0.8)
    rasp(out, rng, 0.05, 0.26, 0.35, 1500, 2300, 38)
    thud(out, rng, 0.34, 1.0, (240, 610, 1450), 24, 0.7)
    return out


def throat(pitches: list[float], formants: tuple, rng: random.Random, breath: float, rattle: float = 0.2) -> list[float]:
    """Uma garganta grande: pulsos irregulares que passam por três cavidades. Um tom por amostra."""
    phase, jitter, loud, pulses = 0.0, 1.0, 1.0, []
    for pitch in pitches:
        phase += pitch * jitter / RATE
        if phase >= 1.0:
            phase -= 1.0
            jitter, loud = rng.uniform(0.82, 1.18), rng.uniform(1.0 - rattle, 1.0)
        pulses.append(loud * ((phase / 0.7 if phase < 0.7 else (1 - phase) / 0.3) - 0.5) + breath * rng.uniform(-1, 1))
    out = [0.0] * len(pitches)
    for tone, width, part in formants:
        fall, one, two, heard = math.exp(-math.pi * width / RATE), 0.0, 0.0, []
        for pulse in pulses:
            one, two = pulse + 2 * fall * math.cos(math.tau * tone / RATE) * one - fall * fall * two, one
            heard.append(one)
        # Cada cavidade no mesmo nível: sem isto a mais grave engole as outras.
        level = math.sqrt(sum(value * value for value in heard) / len(heard))
        out = [now + part * value / level for now, value in zip(out, heard)]
    peak = max(map(abs, out))
    return [value / peak for value in out]


def torn(voice: list[float], rng: random.Random, plan: tuple) -> list[float]:
    """Estraga uma gravação como arquivo corrompido. Cada passo de `plan`: o que fazer, e de que pedaço (segundos) até qual.

    `ok` toca; `gagueja` repete o pedaço n vezes; `cala` corta seco; `tom` toca no tom errado; `crua` perde quase todos os
    degraus; `trava` repete um pedaço de milésimos, que vira zumbido."""
    out: list[float] = []

    def cut(start: float, long: float) -> list[float]:
        first = int(RATE * start)
        return voice[first:first + int(RATE * long)]

    for what, start, long, *more in plan:
        piece = cut(start, long)
        if what == "gagueja":
            piece = [value for k in range(more[0]) for value in cut(start, long * (1 - 0.09 * k))]
        elif what == "cala":
            piece = [0.0] * int(RATE * long)
        elif what == "tom":
            ratio, whole = more[0], piece
            piece = [whole[int(i * ratio)] for i in range(int(len(whole) / ratio))]
        elif what == "crua":
            hold = more[0]
            piece = [round(piece[i - i % hold] * 4) / 4 for i in range(len(piece))]
        elif what == "trava":
            tiny = piece[:int(RATE * more[0])]
            piece = [tiny[i % len(tiny)] * (1 - 0.5 * i / len(piece)) for i in range(len(piece))]
        if what not in ("ok", "cala") and out:
            # A emenda não casa: é o estalo do dado que falta.
            for i in range(5):
                piece[i] = rng.choice((-0.8, 0.8)) * (1 - i / 5)
        out += piece
    tail = int(RATE * 0.012)
    return [value * min(1.0, (len(out) - i) / tail) for i, value in enumerate(out)] + [0.0] * int(RATE * 0.05)


def snarl(seed: int, long: float, low: float, high: float) -> list[float]:
    """O grunhido inteiro, antes do defeito: garganta grande, muito grave, que sobe e cai uma vez."""
    rng, count = random.Random(seed), int(RATE * long)
    pitches = [low + (high - low) * math.sin(math.pi * min(1.0, i / count * 1.15)) + 2.5 * math.sin(math.tau * 5.3 * i / RATE) for i in range(count)]
    voice = throat(pitches, ((190, 110, 1.0), (350, 140, 1.0), (760, 240, 0.8), (1650, 420, 0.45)), rng, 0.28, 0.85)
    # Sem o fundo que caixa pequena nenhuma toca: era o que deixava o ronco antigo fraco.
    turn, lows, out = math.tau * 120 / RATE, [0.0, 0.0], []
    for i, value in enumerate(voice):
        for k in (0, 1):
            lows[k] += turn * (value - lows[k])
            value -= lows[k]
        part = i / count
        swell = min(1.0, part * 7) * (0.45 + 0.55 * math.sin(math.pi * part) ** 1.5) * min(1.0, (1 - part) * 5)
        out.append(math.tanh(4.0 * value * swell))
    return out


# Os de quem ronda: um defeito ou dois. Os de quem está perto, e de quando o corpo falha: quebram o tempo todo.
GLITCHES = (
    (301, 2.0, 30, 44, (("ok", 0.0, 0.7), ("gagueja", 0.62, 0.075, 4), ("ok", 0.7, 0.35), ("cala", 0, 0.12), ("tom", 1.0, 0.5, 0.72))),
    (302, 1.8, 27, 38, (("ok", 0.05, 0.42), ("cala", 0, 0.09), ("ok", 0.4, 0.55), ("crua", 0.95, 0.22, 9), ("ok", 1.17, 0.5))),
    (303, 2.2, 33, 50, (("tom", 0.1, 0.3, 1.5), ("ok", 0.4, 0.9), ("gagueja", 1.22, 0.11, 3), ("cala", 0, 0.2), ("ok", 1.5, 0.3))),
    (304, 1.5, 24, 35, (("ok", 0.05, 0.75), ("trava", 0.78, 0.26, 0.017), ("cala", 0, 0.16), ("tom", 0.8, 0.6, 0.8))),
    (305, 2.1, 36, 47, (("ok", 0.1, 0.25), ("gagueja", 0.3, 0.16, 2), ("ok", 0.5, 0.8), ("tom", 1.3, 0.55, 0.6))),
)
BROKEN = (
    (311, 1.9, 34, 58, (("gagueja", 0.3, 0.05, 6), ("ok", 0.4, 0.3), ("crua", 0.7, 0.3, 14), ("cala", 0, 0.14), ("tom", 0.9, 0.35, 1.7), ("trava", 1.2, 0.3, 0.011))),
    (312, 2.0, 28, 52, (("ok", 0.2, 0.22), ("cala", 0, 0.05), ("ok", 0.45, 0.12), ("cala", 0, 0.07), ("gagueja", 0.6, 0.09, 4), ("tom", 0.9, 0.6, 0.55), ("crua", 1.4, 0.25, 11))),
    (313, 1.8, 40, 62, (("tom", 0.2, 0.3, 1.35), ("trava", 0.5, 0.2, 0.023), ("ok", 0.6, 0.25), ("gagueja", 0.85, 0.034, 8), ("cala", 0, 0.24), ("crua", 1.0, 0.3, 18))),
    (314, 2.1, 26, 45, (("crua", 0.2, 0.18, 7), ("ok", 0.4, 0.35), ("tom", 0.75, 0.25, 0.65), ("cala", 0, 0.1), ("gagueja", 1.1, 0.13, 3), ("trava", 1.3, 0.35, 0.008), ("tom", 1.4, 0.3, 1.9))),
)


def glitch(kind: tuple) -> list[float]:
    """Um grunhido dele que sai estragado, como quem fala por um sistema que falha. Nunca vira voz."""
    seed, long, low, high, plan = kind
    return torn(snarl(seed, long, low, high), random.Random(seed + 50), plan)


def hoof(seed: int) -> list[float]:
    """O casco da segunda forma no piso, em dois tempos: um estalo duro e oco, um respiro, e outro mais agudo. Seco."""
    rng, out = random.Random(seed), [0.0] * int(RATE * 0.36)
    tune = rng.uniform(0.94, 1.06)
    thud(out, rng, 0.0, 1.0, (640 * tune, 1310 * tune, 2250 * tune), 42, 0.8)
    thud(out, rng, rng.uniform(0.135, 0.15), 0.95, (830 * tune, 1720 * tune, 2900 * tune), 46, 0.8)
    thud(out, rng, 0.0, 0.25, (118 * tune,), 40, 0.0)
    return [math.tanh(2.2 * sample) for sample in out]


def screen_rises() -> list[float]:
    """O tubo de um monitor que ganha força: o zumbido e o chiado sobem juntos por nove décimos e param de uma vez."""
    rng, count = random.Random(231), int(RATE * 0.95)
    out, phase, low = [], 0.0, 0.0
    for i in range(count):
        t = i / RATE
        rise = min(1.0, t / 0.85)
        phase += (110 + 210 * rise * rise) / RATE
        buzz = math.tanh(3 * math.sin(math.tau * phase)) * (0.6 + 0.4 * math.sin(math.tau * 60 * t))
        low += (0.15 + 0.5 * rise) * (rng.uniform(-1, 1) - low)
        out.append((0.45 * buzz + 1.1 * low) * (0.15 + 0.85 * rise * rise) * min(1.0, (0.95 - t) * 40))
    return out


def screech_low() -> list[float]:
    """O guincho da segunda forma: o mesmo, com quase uma oitava a menos, mais longo e com o peito embaixo."""
    high, slower = screech(), 0.6
    out = []
    for i in range(int((len(high) - 1) / slower)):
        at = i * slower
        k = int(at)
        out.append(high[k] + (high[k + 1] - high[k]) * (at - k))
    rng = random.Random(96)
    chest = throat([58 + 22 * math.exp(-i / RATE * 1.4) for i in range(len(out))], ((210, 90, 1.0), (520, 140, 0.6)), rng, 0.15, 0.5)
    long = len(out) / RATE
    return [math.tanh(1.3 * (value + 0.7 * low * min(1.0, i / RATE * 12) * min(1.0, (long - i / RATE) / 0.9)))
            for i, (value, low) in enumerate(zip(out, chest))]


def screech() -> list[float]:
    """O guincho de quando ele parte para cima: sobe de uma vez, racha em três vozes que não combinam e cai rouco."""
    rng, count = random.Random(95), int(RATE * 1.7)
    out = [0.0] * count
    for voice, (tone, loud) in enumerate(((1.0, 1.0), (1.52, 0.6), (0.49, 0.8))):
        wobble, pitches = rng.uniform(17, 31), []
        for i in range(count):
            t = i / RATE
            rise = 1 - math.exp(-t * 16)
            sag = max(0.0, t - 0.75) * 420
            pitches.append(max(90.0, (260 + 620 * rise - sag) * tone * (1 + 0.07 * math.sin(math.tau * wobble * t))))
        for i, value in enumerate(throat(pitches, ((980, 180, 1.0), (2150, 260, 0.9), (3400, 380, 0.5)), rng, 0.5 + 0.2 * voice)):
            out[i] += loud * value
    for i in range(count):
        t = i / RATE
        out[i] = math.tanh(2.0 * out[i] * min(1.0, t * 45) * min(1.0, (1.7 - t) / 0.8) ** 1.4)
    return out


def layered(out: list[float], pitches: list[float], formants: tuple, rng: random.Random, start: float, loud: float, shape) -> None:
    """Soma a garganta dele ao que já há, com a força de `shape`, de 0 a 1 no tempo."""
    first, voice = int(RATE * start), throat(pitches, formants, rng, 0.35, 0.8)
    for i in range(min(len(voice), len(out) - first)):
        out[first + i] += loud * math.tanh(2.2 * voice[i]) * shape(i / len(voice))


DEEP = ((95, 90, 1.0), (270, 130, 0.8), (560, 220, 0.5), (1250, 400, 0.22))


def charge_up() -> list[float]:
    """O aviso da investida: o corpo que desce, os pés que raspam para firmar e o ar puxado fundo, subindo."""
    rng, long = random.Random(201), 0.82
    out, count = [0.0] * int(RATE * long), int(RATE * 0.78)
    layered(out, [30 + 44 * (i / count) ** 1.6 for i in range(count)], DEEP, rng, 0.0, 1.5, lambda t: 0.25 + 0.75 * t)
    rasp(out, rng, 0.05, 0.2, 0.9, 900, 400, 46)
    rasp(out, rng, 0.38, 0.24, 1.1, 1000, 380, 41)
    thud(out, rng, 0.3, 0.5, (48, 90), 24, 0.4)
    cloth(out, rng, 0.0, 0.7, 2.6, 250, 1200, 9)
    return out


def charge() -> list[float]:
    """A corrida: passadas pesadas cada vez mais juntas, e o manto que bate no ar."""
    rng, out = random.Random(202), [0.0] * int(RATE * 1.5)
    at, gap = 0.0, 0.2
    while at < 1.3:
        thud(out, rng, at, 1.25 - 0.3 * at, (46, 83), 19, 0.6)
        at, gap = at + gap, max(0.13, gap * 0.93)
    cloth(out, rng, 0.0, 1.45, 3.4, 350, 1900, 15)
    return out


def charge_wall() -> list[float]:
    """Ele contra a parede: o baque do corpo inteiro, o reboco que cai e o manto que assenta."""
    rng, out = random.Random(203), [0.0] * int(RATE * 1.3)
    thud(out, rng, 0.0, 1.9, (38, 67, 121), 11, 1.0)
    thud(out, rng, 0.07, 0.8, (55, 140), 18, 0.7)
    for _ in range(16):
        crack(out, rng, 0.12 + abs(rng.gauss(0.0, 0.28)), rng.uniform(0.06, 0.28))
    cloth(out, rng, 0.2, 0.9, 1.9, 260, 1000, 6)
    return out


def sweep_up() -> list[float]:
    """O aviso da varredura: seco e curto. O braço estala inteiro de uma vez e o manto se enrola nele."""
    rng, out = random.Random(204), [0.0] * int(RATE * 0.42)
    for k in range(6):
        crack(out, rng, 0.012 * k + 0.01, 0.9 - 0.09 * k)
    cloth(out, rng, 0.04, 0.34, 5.0, 900, 3000, 24)
    return out


def sweep() -> list[float]:
    """A volta do braço: um rasgo largo de ar, que passa de um lado para o outro."""
    rng, out = random.Random(205), [0.0] * int(RATE * 0.7)
    cloth(out, rng, 0.0, 0.3, 6.0, 500, 2800, 0)
    rasp(out, rng, 0.05, 0.26, 1.0, 700, 2400, 60)
    thud(out, rng, 0.16, 0.7, (60, 110), 24, 0.4)
    cloth(out, rng, 0.26, 0.4, 2.2, 300, 1200, 8)
    return out


def shard_up() -> list[float]:
    """O aviso do estilhaço: pano que se rasga devagar, fio por fio, cada vez mais agudo, sobre um tom que não assenta."""
    rng, out = random.Random(206), [0.0] * int(RATE * 1.02)
    for k in range(5):
        rasp(out, rng, 0.14 * k, 0.26, 0.45 + 0.16 * k, 700 + 420 * k, 1100 + 760 * k, 58 + 13 * k)
    low = high = 0.0
    for i in range(len(out)):
        t = i / len(out)
        low += (150 + 210 * t * t) / RATE
        high += (159 + 236 * t * t) / RATE
        out[i] += 0.5 * t * (math.sin(math.tau * low) + math.sin(math.tau * high)) * min(1.0, (1 - t) * 25)
    return out


def shard() -> list[float]:
    """A tira no ar: um silvo de pano duro que treme."""
    rng, out = random.Random(207), [0.0] * int(RATE * 0.65)
    cloth(out, rng, 0.0, 0.12, 6.0, 900, 3800, 0)
    cloth(out, rng, 0.05, 0.58, 3.4, 1500, 4600, 33)
    return out


def shard_hit() -> list[float]:
    """Ela chega: a ponta que crava e o pano que ainda bate duas vezes."""
    rng, out = random.Random(208), [0.0] * int(RATE * 0.5)
    crack(out, rng, 0.0, 1.0)
    thud(out, rng, 0.0, 1.1, (120, 265), 34, 0.8)
    cloth(out, rng, 0.04, 0.36, 2.6, 500, 2100, 21)
    return out


def reform() -> list[float]:
    """Ele se refaz em outro lugar: três segundos de pano que se junta do chão para cima, ossos que voltam ao lugar cada vez
    mais depressa e, no fim, um passo."""
    rng, long = random.Random(210), 3.1
    out, count = [0.0] * int(RATE * long), int(RATE * 2.8)
    layered(out, [24 + 16 * (i / count) ** 2 for i in range(count)], DEEP, rng, 0.0, 1.3, lambda t: t ** 1.4 * min(1.0, (1 - t) * 14))
    for k in range(6):
        cloth(out, rng, 0.42 * k, 0.6, 1.1 + 0.5 * k, 220 + 60 * k, 900 + 260 * k, 7 + 2 * k)
    at, gap = 0.7, 0.42
    while at < 2.75:
        crack(out, rng, at, 0.25 + 0.2 * at)
        at, gap = at + gap * rng.uniform(0.8, 1.2), max(0.05, gap * 0.8)
    thud(out, rng, 2.82, 1.3, (44, 81), 17, 0.6)
    return out


def air(out: list[float], rng: random.Random, start: float, long: float, loud: float, bands: tuple, peak: float) -> None:
    """Ar que passa pela boca, sem voz: chiado por duas voltas do mesmo filtro, mais forte em `peak` do caminho."""
    first, states = int(RATE * start), [[0.0] * 4 for _ in bands]
    for i in range(min(int(RATE * long), len(out) - first)):
        t, noise = i / (RATE * long), rng.uniform(-1, 1)
        shape = (t / peak if t < peak else (1 - t) / (1 - peak)) ** 1.3
        for band, state in zip(bands, states):
            turn, into = 2 * math.sin(math.pi * band / RATE), noise
            for k in (0, 2):
                state[k] += turn * state[k + 1]
                state[k + 1] += turn * (into - state[k] - 0.6 * state[k + 1])
                into = state[k + 1]
            out[first + i] += loud * into * shape


def out_of_breath() -> list[float]:
    """O fôlego que acaba: uma tomada de ar curta pela boca, e mais nada."""
    out = [0.0] * int(RATE * 0.42)
    air(out, random.Random(211), 0.0, 0.4, 1.0, (620, 1150), 0.62)
    return out


def cloth_drag() -> list[float]:
    """Uma criatura menor que anda: a barra do pano arrastada no chão, baixa, sem passo nenhum."""
    rng, out = random.Random(220), [0.0] * int(RATE * 0.8)
    cloth(out, rng, 0.0, 0.75, 1.5, 260, 760, 3)
    grains(out, rng, 0.08, 0.5, 0.1, (40, 90), 900, 2400)
    return out


def cloth_rise() -> list[float]:
    """Um pano no chão que se enche e fica de pé: dois sopros, o segundo mais alto, e um estalo só."""
    rng, out = random.Random(221), [0.0] * int(RATE * 2.3)
    cloth(out, rng, 0.0, 1.3, 1.5, 150, 520, 4)
    cloth(out, rng, 0.8, 1.4, 2.4, 240, 980, 7)
    crack(out, rng, 1.75, 0.4)
    return out


def cloth_arm() -> list[float]:
    """O braço dela que sobe: ossos secos, um depois do outro, e a manga."""
    rng, out = random.Random(222), [0.0] * int(RATE * 0.9)
    cloth(out, rng, 0.0, 0.85, 1.6, 300, 1300, 5)
    for k, at in enumerate((0.05, 0.22, 0.36, 0.48, 0.58)):
        crack(out, rng, at, 0.35 + 0.08 * k)
    return out


def cloth_hit() -> list[float]:
    """Uma pancada em pano com pouca coisa dentro."""
    rng, out = random.Random(223), [0.0] * int(RATE * 0.5)
    thud(out, rng, 0.0, 0.9, (74, 128), 26, 0.7)
    cloth(out, rng, 0.02, 0.45, 2.2, 300, 1500, 11)
    return out


def crowbar_swing() -> list[float]:
    """O ferro que corta o ar: um sopro grosso que sobe e passa."""
    rng, out = random.Random(226), [0.0] * int(RATE * 0.32)
    low, lower = 0.0, 0.0
    for i in range(len(out)):
        part = i / len(out)
        swell = math.sin(math.pi * part) ** 3
        low += (rng.uniform(-1, 1) - low) * (0.05 + 0.22 * swell)
        lower += (low - lower) * 0.03
        out[i] = (low - lower) * swell
    return out


def crowbar_hit() -> list[float]:
    """Ferro pesado num corpo: o baque grave, o estalo e a barra que ainda soa um instante."""
    rng, out = random.Random(227), [0.0] * int(RATE * 0.7)
    thud(out, rng, 0.0, 2.2, (48, 82), 16, 0.9)
    thud(out, rng, 0.0, 0.8, (190, 310), 45, 1.4)
    crack(out, rng, 0.004, 0.9)
    for i in range(len(out)):
        t = i / RATE
        ring = sum(math.sin(math.tau * tone * t) * loud for tone, loud in ((523, 1.0), (1407, 0.6), (2689, 0.3)))
        out[i] += 0.28 * ring * math.exp(-t * 9)
    return [math.tanh(1.3 * s) for s in out]


def crowbar_block() -> list[float]:
    """Um golpe aparado: o ferro que bate seco, o raspão e a barra que segue soando nas mãos."""
    rng, out = random.Random(228), [0.0] * int(RATE * 0.9)
    thud(out, rng, 0.0, 0.7, (130, 240), 40, 1.2)
    crack(out, rng, 0.0, 1.0)
    crack(out, rng, 0.035, 0.45)
    tones = ((742, 1.0, 7), (1180, 0.8, 9), (1985, 0.6, 12), (3370, 0.4, 18), (4610, 0.25, 26))
    for i in range(len(out)):
        t = i / RATE
        out[i] += 0.5 * sum(loud * math.sin(math.tau * tone * t) * math.exp(-t * fall) for tone, loud, fall in tones)
    return [math.tanh(1.4 * s) for s in out]


def door_rammed() -> list[float]:
    """Um corpo contra uma porta fechada: a madeira cede e as ferragens batem."""
    rng, out = random.Random(224), [0.0] * int(RATE * 0.7)
    thud(out, rng, 0.0, 1.6, (52, 94), 14, 1.0)
    thud(out, rng, 0.02, 0.8, (130, 210), 30, 0.5)
    crack(out, rng, 0.05, 0.7)
    crack(out, rng, 0.17, 0.4)
    return out


def door_falls() -> list[float]:
    """As dobradiças arrancadas, a folha que tomba e o chão."""
    rng, out = random.Random(225), [0.0] * int(RATE * 1.6)
    for k, at in enumerate((0.0, 0.05, 0.13, 0.22)):
        crack(out, rng, at, 0.8 - 0.1 * k)
    thud(out, rng, 0.0, 1.2, (60, 110), 16, 0.8)
    thud(out, rng, 0.45, 2.2, (41, 76), 8, 1.0)
    thud(out, rng, 0.62, 0.7, (90, 150), 20, 0.5)
    return out


CLOTHS = (cloth_drag, cloth_rise, cloth_arm, cloth_hit, door_rammed, door_falls)


def machine_power() -> list[float]:
    """Deram força: a chave pesada que bate, o corpo de lata que ressoa e a rede que entra nele."""
    rng, out = random.Random(301), [0.0] * int(RATE * 1.6)
    thud(out, rng, 0.0, 1.8, (62, 118), 9, 1.2)
    thud(out, rng, 0.03, 1.0, (310, 740), 24, 0.7)
    for i in range(int(RATE * 0.05), len(out)):
        t = i / RATE - 0.05
        out[i] += 0.3 * math.exp(-t * 2.4) * (math.sin(math.tau * 60 * t) + 0.6 * math.sin(math.tau * 120 * t) + 0.3 * math.sin(math.tau * 180 * t))
    return out


def machine_spin() -> list[float]:
    """O disco pega giro: um motor que sobe de tom com esforço e, no fim, firma num tom só."""
    rng, out, phase, low = random.Random(302), [0.0] * int(RATE * 2.8), 0.0, 0.0
    for i in range(len(out)):
        t = i / RATE
        rise = min(1.0, t / 1.6)
        phase += (38 + 172 * rise ** 1.5 + 5 * (1 - rise) * math.sin(math.tau * 6 * t)) / RATE
        low += (rng.uniform(-1, 1) - low) * (0.03 + 0.09 * rise)
        ends = min(1.0, t * 6, (2.8 - t) * 1.6)
        out[i] = ends * (0.5 * math.sin(math.tau * phase) + 0.24 * math.sin(math.tau * phase * 2.02) + 0.12 * math.sin(math.tau * phase * 5.03) + 0.7 * low)
    return out


def machine_call() -> list[float]:
    """Ela chama: o zumbido dos servidores, que cresce, bate contra si mesmo e some."""
    out = [0.0] * int(RATE * 3.4)
    for i in range(len(out)):
        t = i / RATE
        swell = min(1.0, t / 0.9) * min(1.0, (3.4 - t) / 1.2)
        tones = sum(part * math.sin(math.tau * hz * t) for hz, part in ((60, 0.8), (61.2, 0.8), (120, 0.6), (180.6, 0.4), (240.9, 0.3), (361, 0.15)))
        out[i] = swell * math.tanh(1.4 * tones)
    return out


def machine_restart() -> list[float]:
    """Um reinício: relés pequenos, um depois do outro, sem o estalo de quando entra a força."""
    rng, out, low = random.Random(303), [0.0] * int(RATE * 2.6), 0.0
    for k in range(9):
        thud(out, rng, 0.45 + 0.2 * k, 0.4, (640, 1480), 90, 0.5)
    for i in range(len(out)):
        t = i / RATE
        low += (rng.uniform(-1, 1) - low) * 0.05
        out[i] += 0.5 * low * min(1.0, t) * min(1.0, 2.6 - t)
    return out


def machine_throw() -> list[float]:
    """O tranco: o motor engasga, a gaveta bate no fim do curso e a lata toda responde."""
    rng, out = random.Random(304), [0.0] * int(RATE * 1.3)
    for at, loud in ((0.0, 0.5), (0.07, 0.6), (0.14, 0.8), (0.26, 2.0)):
        thud(out, rng, at, loud, (92, 205), 14, 0.9)
        thud(out, rng, at + 0.01, loud * 0.6, (520, 1130), 38, 0.6)
    return out


def machine_copy() -> list[float]:
    """Copiou: um tranco para dentro, a cabeça que escreve em batidas secas e iguais, e um fecho que trava."""
    rng, out = random.Random(306), [0.0] * int(RATE * 1.3)
    thud(out, rng, 0.0, 1.7, (74, 148), 13, 0.8)
    for i in range(6):
        thud(out, rng, 0.26 + 0.09 * i, 0.45, (880, 1760), 60, 0.3)
    thud(out, rng, 0.86, 1.3, (330, 660), 9, 0.25)
    return out


def machine_run() -> list[float]:
    """O disco girando, em laço: o motor firme e o ar que ele empurra."""
    seconds, fade = 3.0, 0.4
    rng, low, long = random.Random(305), 0.0, []
    for i in range(int(RATE * (seconds + fade))):
        t = i / RATE
        low += (rng.uniform(-1, 1) - low) * 0.08
        long.append(0.3 * math.sin(math.tau * 210 * t) + 0.16 * math.sin(math.tau * 420 * t) + 0.08 * math.sin(math.tau * 1050 * t) + 0.9 * low)
    # O fim se desfaz sobre o começo: o laço não estala.
    count, over = int(RATE * seconds), int(RATE * fade)
    return [long[i] * (i / over) + long[count + i] * (1 - i / over) if i < over else long[i] for i in range(count)]


def buzz(out: list[float], start: float, long: float, loud: float, hz: float) -> None:
    """A bobina de uma trava elétrica: um zumbido áspero, que entra e sai de uma vez."""
    first = int(RATE * start)
    for i in range(min(int(RATE * long), len(out) - first)):
        t = i / RATE
        out[first + i] += loud * min(1.0, t * 250, (long - t) * 90) * math.tanh(2.5 * math.sin(math.tau * hz * t) + 1.2 * math.sin(math.tau * hz * 2 * t + 0.5))


def door_strike() -> list[float]:
    """O leitor aceitou: a trava elétrica bate, zumbe um instante e solta."""
    rng, out = random.Random(401), [0.0] * int(RATE * 0.6)
    thud(out, rng, 0.0, 1.5, (260, 1480, 2350), 75, 1.3)
    buzz(out, 0.03, 0.27, 0.34, 118)
    thud(out, rng, 0.31, 0.7, (420, 1720), 95, 0.8)
    return out


def steel(out: list[float], start: float, loud: float, fall: float) -> None:
    """A chapa que ressoa: tons que não combinam entre si, os mais agudos morrendo antes."""
    first = int(RATE * start)
    for i in range(len(out) - first):
        t = i / RATE
        out[first + i] += loud * min(1.0, t * 400) * sum(math.sin(math.tau * hz * t) * math.exp(-t * fall * (1 + k * 0.5)) / (k + 1) for k, hz in enumerate((87, 143, 231, 389, 612)))


def steel_open() -> list[float]:
    """A folha de aço que abre: descola do batente, o peso range nas dobradiças e a chapa fica soando."""
    rng, out = random.Random(402), [0.0] * int(RATE * 1.1)
    thud(out, rng, 0.0, 0.7, (150, 340), 40, 0.7)
    steel(out, 0.0, 0.35, 5.0)
    rasp(out, rng, 0.05, 0.5, 1.6, 260, 620, 17)
    thud(out, rng, 0.52, 0.5, (95, 210), 26, 0.4)
    return out


def steel_shut() -> list[float]:
    """A folha de aço que fecha: o ar, a pancada no batente quando ela chega e a trava que prende de novo."""
    rng, out = random.Random(403), [0.0] * int(RATE * 1.5)
    rasp(out, rng, 0.0, 0.44, 0.9, 520, 240, 13)
    thud(out, rng, 0.45, 1.6, (68, 134, 290), 17, 0.9)
    steel(out, 0.45, 0.7, 4.5)
    thud(out, rng, 0.66, 0.9, (380, 1480, 2350), 80, 1.0)
    return out


def intercom_ring() -> list[float]:
    """O interfone da recepção: depois do clique do cabo, um toque só, de campainha pequena e abafada."""
    out = [0.0] * int(RATE * 1.9)
    first, long = int(RATE * 0.35), 0.95
    for i in range(len(out) - first):
        t = i / RATE
        # O martelo bate depressa enquanto há corrente; depois o sino morre sozinho.
        beat = 0.55 + 0.45 * math.sin(math.tau * 21 * t) if t < long else math.exp(-(t - long) * 9)
        bell = sum(math.sin(math.tau * hz * t) / (k + 1) for k, hz in enumerate((742, 1118, 2215)))
        out[first + i] = 0.5 * min(1.0, t * 120) * beat * math.tanh(1.3 * bell)
    return out


INTERCOM = (intercom_ring,)
BADGE_DOORS = (door_strike, steel_open, steel_shut)
MACHINE = (machine_power, machine_spin, machine_call, machine_restart, machine_throw, machine_copy)
PANELS = (panel_key, panel_lever, panel_plug, panel_unplug, panel_right, panel_wrong)
CUPBOARDS = (drawer_open, drawer_shut, cupboard_open, cupboard_shut)
CLAW = (claw_up, claw_down, claw_back)
BLOWS = (charge_up, charge, charge_wall, sweep_up, sweep, shard_up, shard, shard_hit, reform, out_of_breath)
AID = (gauze, aid_open)


if __name__ == "__main__":
    for make in PANELS + CUPBOARDS + RESTORED + CLAW + BLOWS + AID + CLOTHS + MACHINE + BADGE_DOORS + INTERCOM:
        save(make.__name__, make())
    save("machine_run", machine_run(), loops=True)
    for i, kind in enumerate(GLITCHES + BROKEN):
        save(f"glitch_{i + 1}", glitch(kind))
    save("screech", screech())
    for i in range(3):
        save(f"hoof_{i + 1}", hoof(201 + i))
    save("screech_low", screech_low())
    save("screen_rises", screen_rises())
    save("key", key())
    for name, seconds in (("a", 1.2), ("b", 2.0), ("c", 3.1)):
        save(f"murmur_1{name}", murmur(PLAYER, seconds, 110 + ord(name)))
    save("mug_break", mug())
    save("stapler_drop", stapler())
    save("gun_shot", shot())
    save("gun_hit", hit())
    save("crowbar_swing", crowbar_swing())
    save("crowbar_hit", crowbar_hit())
    save("crowbar_block", crowbar_block())
    save("body_fall", fall())
    save("victory", victory())
