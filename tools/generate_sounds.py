#!/usr/bin/env python3
"""Sintetiza todos os sons do jogo (WAV mono 16 bits). Só usa a biblioteca padrão.

Uso: python3 tools/generate_sounds.py
A saída é determinística. Nenhum som vem de terceiros.
Os loops levam um bloco "smpl", com os pontos do loop.
"""
import math
import random
import struct
from pathlib import Path

OUT = Path(__file__).resolve().parent.parent / "assets" / "sounds"
RATE = 22050
TAU = math.tau


def silence(seconds):
    return [0.0] * int(seconds * RATE)


def noise(seconds, rng):
    return [rng.uniform(-1, 1) for _ in range(int(seconds * RATE))]


def lowpass(s, freq):
    a = 1 - math.exp(-TAU * freq / RATE)
    y, out = 0.0, []
    for v in s:
        y += a * (v - y)
        out.append(y)
    return out


def highpass(s, freq):
    return [v - l for v, l in zip(s, lowpass(s, freq))]


def resonator(s, freq, bandwidth):
    r = math.exp(-math.pi * bandwidth / RATE)
    b, c = 2 * r * math.cos(TAU * freq / RATE), -r * r
    a = 1 - b - c
    y1 = y2 = 0.0
    out = []
    for v in s:
        y = a * v + b * y1 + c * y2
        y1, y2 = y, y1
        out.append(y)
    return out


def tone(seconds, f0, f1=None, decay=0.0, shape=math.sin):
    n, phase, out = int(seconds * RATE), 0.0, []
    f1 = f0 if f1 is None else f1
    for i in range(n):
        t = i / RATE
        phase += TAU * (f0 + (f1 - f0) * i / n) / RATE
        out.append(shape(phase) * math.exp(-decay * t))
    return out


def decay(s, rate):
    return [v * math.exp(-rate * i / RATE) for i, v in enumerate(s)]


def fade(s, seconds=0.01):
    n = min(int(seconds * RATE), len(s) // 2)
    out = list(s)
    for i in range(n):
        out[i] *= i / n
        out[-1 - i] *= i / n
    return out


def gain(s, g):
    return [v * g for v in s]


def mix(*tracks):
    """Cada faixa é (amostras, início em segundos)."""
    n = max(int(at * RATE) + len(s) for s, at in tracks)
    out = [0.0] * n
    for s, at in tracks:
        o = int(at * RATE)
        for i, v in enumerate(s):
            out[o + i] += v
    return out


def seamless(s, seconds):
    """Cruza o fim com o começo para o loop não estalar."""
    n = int(seconds * RATE)
    out = s[n:]
    for i in range(n):
        k = i / n
        out[len(out) - n + i] = out[len(out) - n + i] * (1 - k) + s[i] * k
    return out


# Falas antigas do Gerente, que o jogo não usa mais (as de hoje vêm de rust/sounds/generate_voices.py).
# A síntese abaixo ainda roda para gastar o mesmo rng, mas não grava nada.
MANAGER_VOICE = {"voice_" + n for n in (
    "minutinho alinhamento online achei rapidinho cade sistema despesas convocacao "
    "sei quem onde saida").split()}


def save(name, s, peak, loop=False):
    if name in MANAGER_VOICE:
        return
    top = max(1e-9, max(abs(v) for v in s))
    data = b"".join(struct.pack("<h", int(v / top * peak * 32767)) for v in s)
    chunks = b"fmt " + struct.pack("<IHHIIHH", 16, 1, 1, RATE, RATE * 2, 2, 16)
    chunks += b"data" + struct.pack("<I", len(data)) + data
    if loop:
        chunks += b"smpl" + struct.pack("<I9I", 60, 0, 0, int(1e9 / RATE), 60, 0, 0, 0, 1, 0)
        chunks += struct.pack("<6I", 0, 0, 0, len(s) - 1, 0, 0)
    (OUT / f"{name}.wav").write_bytes(
        b"RIFF" + struct.pack("<I", 4 + len(chunks)) + b"WAVE" + chunks)


# --- Voz do Gerente: síntese por formantes, grave e abafada. As falas saem como legenda.
VOWELS = {
    "i": (290, 2200, 2900), "e": (430, 1900, 2550), "a": (760, 1250, 2500),
    "o": (460, 850, 2400), "u": (320, 760, 2250), "E": (480, 1700, 2400), "U": (330, 820, 2200),
}
NASALS = {"m": (250, 1000, 2100), "n": (260, 1450, 2300), "N": (270, 1950, 2700), "l": (360, 1200, 2500)}


def voice(phonemes, f_start, f_end, rng, speed=1.0):
    """phonemes: texto separado por espaço; "_" é pausa; "X" (tch), "S" (ch), "s", "R", "t", "k", "d", "p"."""
    segments = []
    for p in phonemes.split():
        length = 0.13
        if p in VOWELS:
            segments.append(("v", VOWELS[p], length * 1.25, 1.0))
        elif p in NASALS:
            segments.append(("v", NASALS[p], length * 0.75, 0.42))
        elif p == "_":
            segments.append(("p", None, 0.16, 0.0))
        elif p in "tkp":
            segments += [("p", None, 0.05, 0.0), ("n", {"t": 3800, "k": 1900, "p": 900}[p], 0.025, 0.5)]
        elif p == "d":
            segments += [("v", (240, 1500, 2500), 0.045, 0.2), ("n", 3200, 0.012, 0.25)]
        elif p == "v":
            segments.append(("v", (260, 1000, 2100), 0.07, 0.3))
        else:
            segments.append(("n", {"X": 2900, "S": 2600, "s": 4800, "R": 1100}[p],
                             0.12 if p != "R" else 0.09, 0.42))
    total = sum(s[2] for s in segments) / speed
    phase, t = 0.0, 0.0
    current = [400.0, 1300.0, 2400.0]
    amp_v = amp_n = 0.0
    noise_f = 2500.0
    voiced_out, y = [], [[0.0, 0.0] for _ in range(4)]
    for kind, param, length, level in segments:
        for _ in range(int(length / speed * RATE)):
            t += 1 / RATE
            f0 = f_start + (f_end - f_start) * (t / total) + 2.5 * math.sin(TAU * 4.7 * t)
            f0 *= 1 + rng.uniform(-0.02, 0.02)
            phase = (phase + f0 / RATE) % 1.0
            glottal = (1 - phase) ** 2 * 2 - 0.66 + rng.uniform(-0.08, 0.08)
            amp_v += ((level if kind == "v" else 0.0) - amp_v) * 0.006
            amp_n += ((level if kind == "n" else 0.0) - amp_n) * 0.02
            if kind == "v":
                for k in range(3):
                    current[k] += (param[k] - current[k]) * 0.0022
            elif kind == "n":
                noise_f = param
            out = 0.0
            for k, (bw, g) in enumerate(((90, 1.0), (120, 0.6), (190, 0.3))):
                r = math.exp(-math.pi * bw / RATE)
                b, c = 2 * r * math.cos(TAU * current[k] / RATE), -r * r
                v = (1 - b - c) * glottal * amp_v + b * y[k][0] + c * y[k][1]
                y[k][1], y[k][0] = y[k][0], v
                out += v * g
            r = math.exp(-math.pi * 900 / RATE)
            b, c = 2 * r * math.cos(TAU * noise_f / RATE), -r * r
            v = (1 - b - c) * rng.uniform(-1, 1) * amp_n + b * y[3][0] + c * y[3][1]
            y[3][1], y[3][0] = y[3][0], v
            voiced_out.append(out + v * 0.8)
    body = voiced_out + silence(0.35)
    # Um eco curto e uma oitava abaixo, para soar errado.
    low = [math.tanh(v * 2.2) for v in lowpass(body, 420)]
    return fade(mix((body, 0), (gain(low, 0.35), 0.018), (gain(lowpass(body, 1500), 0.3), 0.11)))


def step(rng, heel, body, click):
    return fade(mix(
        (gain(decay(tone(0.16, heel, heel * 0.6), 34), body), 0),
        (gain(decay(lowpass(noise(0.07, rng), 1500), 60), 0.8), 0),
        (gain(decay(highpass(noise(0.02, rng), 1800), 220), click), 0.002),
        (gain(decay(lowpass(noise(0.12, rng), 700), 38), 0.5), 0.055)), 0.002)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    rng = random.Random(1306)
    for n in range(3):
        save(f"step_player_{n + 1}", step(rng, 95 + n * 7, 0.7, 0.12), 0.5)
        save(f"step_manager_{n + 1}", step(rng, 68 + n * 4, 1.6, 1.1), 0.95)

    hum = [0.6 * math.sin(TAU * 120 * i / RATE) + 0.35 * math.sin(TAU * 240 * i / RATE)
           + 0.22 * math.sin(TAU * 360 * i / RATE) + 0.12 * math.sin(TAU * 1080 * i / RATE)
           for i in range(RATE * 2)]
    hiss = seamless(highpass(noise(2.25, rng), 3000), 0.25)
    save("lamp_hum", [h + 0.1 * n for h, n in zip(hum, hiss)], 0.45, True)
    crackle = silence(0.35)
    for _ in range(26):
        at = rng.randrange(len(crackle) - 60)
        for k in range(50):
            crackle[at + k] += rng.uniform(-1, 1) * math.exp(-k / 9)
    save("lamp_flicker", fade(crackle), 0.55)

    base = lowpass(lowpass(noise(9.0, rng), 130), 130)
    air = lowpass(highpass(noise(9.0, rng), 300), 900)
    drone = [math.sin(TAU * 41 * i / RATE) * (0.6 + 0.4 * math.sin(TAU * i / RATE / 9.0))
             + 0.5 * math.sin(TAU * 61.5 * i / RATE + 2 * math.sin(TAU * i / RATE / 4.5))
             for i in range(RATE * 9)]
    save("ambient", seamless([b * 9 + a * 0.25 + d * 0.35 for b, a, d in zip(base, air, drone)], 1.0),
         0.6, True)

    beat = mix((decay(tone(0.18, 62, 38), 20), 0), (gain(decay(tone(0.2, 52, 34), 20), 0.75), 0.2))
    save("heartbeat", fade(lowpass(beat, 160), 0.004), 0.95)

    n = RATE * 4
    tension = []
    for i in range(n):
        t = i / RATE
        pulse = 0.55 + 0.45 * math.sin(TAU * 4 * t)
        tension.append(pulse * (math.sin(TAU * 55 * t) + 0.8 * math.sin(TAU * 58.25 * t)
                                + 0.35 * math.sin(TAU * 311 * t) + 0.35 * math.sin(TAU * 329.5 * t)
                                + 0.2 * math.sin(TAU * 466 * t)))
    save("chase_loop", [math.tanh(v) for v in tension], 0.6, True)

    sting = [0.0] * int(1.6 * RATE)
    for f in (92, 97, 233, 247, 740, 784, 1109, 1175):
        for i in range(len(sting)):
            t = i / RATE
            sting[i] += math.sin(TAU * f * t + 3 * math.sin(TAU * 7 * t)) * math.exp(-2.4 * t)
    save("sting_spotted", fade([math.tanh(v * 0.7) for v in sting], 0.004), 0.8)
    burst = decay(noise(1.5, rng), 3)
    caught = mix((sting, 0), (gain(lowpass(burst, 2600), 3.5), 0), (gain(decay(tone(1.4, 70, 28), 1.5), 5), 0))
    save("sting_caught", fade([math.tanh(v * 0.6) for v in caught], 0.003), 0.98)

    square = lambda p: 1.0 if math.sin(p) > 0 else -1.0
    buzz = lowpass(tone(0.32, 155, shape=square), 700)
    ding = lambda f: decay([a + 0.3 * b for a, b in zip(tone(0.5, f), tone(0.5, f * 2.01))], 9)
    save("phone_notify", fade(mix((gain(buzz, 0.7), 0), (gain(buzz, 0.7), 0.45),
                                  (ding(1318), 0.05), (ding(987), 0.2))), 0.75)
    save("elevator", fade(mix((gain(tone(2.6, 48, 62, shape=lambda p: math.sin(p) + 0.4 * math.sin(3 * p)), 0.5), 0),
                              (gain(lowpass(noise(2.6, rng), 260), 1.2), 0),
                              (ding(784), 2.3), (ding(622), 2.62),
                              (gain(fade(lowpass(noise(1.3, rng), 500), 0.2), 1.6), 3.0))), 0.85)

    creak = []
    phase = 0.0
    for i in range(int(0.75 * RATE)):
        t = i / RATE
        phase += (55 + 60 * math.sin(4.2 * t) ** 2 + rng.uniform(-14, 14)) / RATE
        creak.append((1.0 if phase % 1.0 < 0.12 else 0.0) * math.sin(math.pi * t / 0.75))
    creak = mix((resonator(creak, 780, 90), 0), (gain(resonator(creak, 1650, 140), 0.7), 0))
    latch = decay(resonator(noise(0.06, rng), 2300, 500), 70)
    save("door_open", fade(mix((gain(latch, 0.5), 0), (creak, 0.05))), 0.6)
    slam = mix((decay(lowpass(noise(0.35, rng), 420), 16), 0), (gain(decay(tone(0.3, 84, 46), 18), 0.6), 0),
               (gain(latch, 0.35), 0.03))
    save("door_close", fade(slam, 0.002), 0.8)
    rattle = mix(*[(gain(latch, 0.8 - 0.12 * k), 0.07 * k) for k in range(4)])
    save("door_locked", fade(rattle, 0.002), 0.5)
    save("locker", fade(mix((decay(resonator(noise(0.4, rng), 620, 60), 13), 0),
                            (gain(decay(resonator(noise(0.4, rng), 1430, 70), 16), 0.7), 0),
                            (gain(decay(lowpass(noise(0.2, rng), 300), 20), 1.0), 0)), 0.002), 0.6)
    save("flashlight", fade(mix((decay(highpass(noise(0.02, rng), 1500), 240), 0),
                                (gain(decay(highpass(noise(0.02, rng), 2500), 260), 0.6), 0.045)), 0.001), 0.4)
    save("pickup", fade(mix((gain(ding(660), 0.6), 0), (gain(ding(880), 0.6), 0.09))), 0.4)
    beep = lambda f, d: fade(gain(tone(d, f, shape=square), 0.4), 0.004)
    save("reader_denied", mix((beep(220, 0.16), 0), (beep(196, 0.3), 0.2)), 0.5)
    save("reader_alarm", mix((beep(880, 0.12), 0), (beep(880, 0.12), 0.2), (beep(660, 0.12), 0.4),
                             (silence(0.4), 0.6)), 0.6, True)
    save("exit_open", fade(mix((gain(slam, 1.2), 0), (gain(beep(1175, 0.3), 0.5), 0.12),
                               (gain(creak, 0.5), 0.25))), 0.8)
    breath = []
    for k in range(4):
        air = highpass(lowpass(noise(0.42, rng), 1500 if k % 2 else 2300), 350)
        breath += [v * math.sin(math.pi * i / len(air)) ** 1.5 for i, v in enumerate(air)] + silence(0.1)
    save("breath", breath, 0.4)

    lines = {
        "voice_minutinho": ("t e m _ u m _ m i n u X i N U", 86, 112, 1.0),
        "voice_alinhamento": ("s o _ u m _ a l i N a m e n t U _ R a p i d U", 92, 74, 1.12),
        "voice_online": ("e u _ v i _ v o s e _ o n l a i n i", 84, 96, 1.0),
        "voice_achei": ("X i _ a S E i", 118, 88, 1.0),
        "voice_rapidinho": ("E _ R a p i d i N U", 122, 94, 1.15),
        "voice_cade": ("k a d e _ v o s e", 78, 108, 0.85),
        # Falam de um sistema sem dizer o nome: os nomes ficam só em rust/src/names.cfg.
        "voice_sistema": ("E _ s o p R i _ U _ s i s t e m a", 98, 76, 1.05),
        "voice_despesas": ("v i _ k i _ v o s e _ n a U _ l a n s o", 82, 104, 1.05),
        "voice_convocacao": ("X i _ m a n d e i _ u m a _ k o n v o k a s a U", 90, 72, 1.1),
    }
    for name, (phonemes, f0, f1, speed) in lines.items():
        save(name, voice(phonemes, f0, f1, rng, speed), 0.9)

    # Fase 3. Fica depois de tudo para não mudar os sons anteriores, que gastam o mesmo rng.
    save("voice_sei", voice("e u _ s e i _ k i _ v o s e _ t a _ o n l a i n i", 80, 100, rng, 0.95), 0.9)
    young = {
        "voice_b_que": ("k a R a _ U _ k i _ a k o n t e s e U", 150, 178, 1.2),
        "voice_b_vindo": ("e l i _ t a _ v i n d U", 168, 140, 1.3),
        "voice_b_espera": ("e i _ m i _ s p E R a", 176, 150, 1.25),
        "voice_b_abaixei": ("a b a S e i", 140, 128, 1.3),
        "voice_b_mil": ("e U _ a s e i t e i _ u m a s _ m i U _ v e s i s", 146, 124, 1.2),
        "voice_b_sexta": ("n u N k a _ m a i s _ n a _ s e s t a", 150, 122, 1.2),
    }
    for name, (phonemes, f0, f1, speed) in young.items():
        phonemes = phonemes.replace("b", "d")  # não há "b" na síntese
        save(name, voice(phonemes, f0, f1, rng, speed), 0.6)
    fans = lowpass(highpass(noise(4.4, rng), 180), 1400)
    whine = [0.16 * math.sin(TAU * 100 * i / RATE) + 0.1 * math.sin(TAU * 200 * i / RATE)
             + 0.05 * math.sin(TAU * 1730 * i / RATE) for i in range(len(fans))]
    save("server_hum", seamless([f * 1.3 + w for f, w in zip(fans, whine)], 0.4), 0.7, True)
    motor = lambda d: fade(lowpass(tone(d, 172, shape=square), 520), 0.01)
    save("phone_vibrate", mix((motor(0.28), 0), (motor(0.28), 0.4), (motor(0.5), 0.8)), 0.7)
    keys = mix(*[(gain(decay(highpass(noise(0.03, rng), 1200), 190), rng.uniform(0.5, 1)), 0.09 * k
                  + rng.uniform(0, 0.04)) for k in range(12)])
    save("typing", fade(keys, 0.001), 0.35)
    spin = [math.tanh(2 * v) for v in lowpass(tone(1.8, 70, 260, shape=square), 900)]
    save("rollback_done", fade(mix((gain(spin, 0.6), 0), (beep(988, 0.18), 1.2), (beep(988, 0.18), 1.5),
                                   (beep(1319, 0.7), 1.8), (gain(slam, 1.2), 0))), 0.95)

    # Fase 4, também no fim pelo mesmo motivo.
    angry = {
        "voice_quem": ("k e m _ s o U t o U _ e l i", 104, 128, 1.05),
        "voice_onde": ("o n d i _ s e s _ v a U", 112, 90, 1.1),
        "voice_saida": ("n i N U e m _ s a i _ s e m _ S a l a R", 122, 84, 1.0),
    }
    for name, (phonemes, f0, f1, speed) in angry.items():
        save(name, voice(phonemes, f0, f1, rng, speed), 0.95)
    others = {
        "voice_g_nota": ("e R a _ s o _ u m _ k a S E", 118, 96, 1.05),
        "voice_g_espera": ("t o _ a k i _ v a i _ l a", 112, 98, 1.1),
        "voice_m_acabou": ("a k a d o U _ a _ R e u n i a U", 128, 110, 1.15),
        "voice_m_grito": ("t e m _ u m _ m i n u X i N U", 150, 196, 0.95),
        "voice_m_espera": ("e s s a _ d a v a _ p R a _ s e R _ u m _ i m e i U", 130, 112, 1.25),
        "voice_h_renovado": ("a s i n e i _ s e m _ l e R", 98, 82, 1.0),
        "voice_h_porta": ("d e S a _ k i _ e U _ s e k u R U", 104, 92, 1.15),
        "voice_h_espera": ("k u i d a d U _ k o m _ e l i", 100, 84, 1.05),
    }
    for name, (phonemes, f0, f1, speed) in others.items():
        save(name, voice(phonemes, f0, f1, rng, speed), 0.9 if name == "voice_m_grito" else 0.65)
    relay = mix((gain(decay(highpass(noise(0.03, rng), 1400), 200), 0.9), 0), (gain(slam, 0.7), 0.01))
    save("switch_off", fade(relay, 0.002), 0.7)
    dying = [math.tanh(1.8 * v) for v in lowpass(tone(1.9, 240, 32, shape=square), 800)]
    save("meeting_off", fade(mix((gain(slam, 1.3), 0), (gain(dying, 0.7), 0.05),
                                 (gain(decay(lowpass(noise(1.4, rng), 900), 4), 0.8), 0.05))), 0.95)
    save("totem_step", fade(mix((beep(740, 0.14), 0), (beep(988, 0.26), 0.16)), 0.004), 0.7)
    save("totem_busy", fade(mix((gain(beep(520, 0.05), 0.5), 0), (gain(beep(520, 0.05), 0.5), 0.5),
                                (silence(0.45), 0.55))), 0.3)
    ring = lambda d: [a * (0.6 + 0.4 * math.sin(TAU * 22 * i / RATE))
                      for i, a in enumerate(mix((tone(d, 1240), 0), (gain(tone(d, 1560), 0.8), 0)))]
    save("phone_call", fade(mix((gain(latch, 0.7), 0), (gain(fade(ring(0.35)), 0.5), 0.15),
                                (gain(fade(ring(0.35)), 0.5), 0.65))), 0.5)
    save("door_held", fade(mix((gain(slam, 1.3), 0), (gain(rattle, 0.9), 0.1), (gain(slam, 0.9), 0.55),
                               (gain(rattle, 0.8), 0.7), (gain(slam, 1.0), 1.15)), 0.002), 0.9)
    files = list(OUT.glob("*.wav"))
    print(f"{len(files)} sons, {sum(f.stat().st_size for f in files) / 1024:.0f} KiB em {OUT}")


if __name__ == "__main__":
    main()
