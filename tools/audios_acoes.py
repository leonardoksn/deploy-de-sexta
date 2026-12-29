#!/usr/bin/env python3
"""Gera em assets/sounds_novos os sons das ações demoradas (`rust/src/world/acts.rs`): o que toca enquanto
as mãos trabalham, com a duração da ação ou mais, e o do fim. Mistura trechos da pasta de áudios (fora do
repositório) com som calculado aqui.
Precisa de ffmpeg e numpy. Uso: python3 tools/audios_acoes.py <pasta audios>"""
import sys
from pathlib import Path

import numpy as np

import audios_novos as base
from audios_novos import METAL, OBJETOS, PASSOS, PORTAS, RATE

ARMAS = "sfx/armas/"
KEY = PORTAS + "Key Unlock 119918__ftpalad__keys-unlocking-door.wav"
JIGGLE = OBJETOS + "Lock jiggle 421641__julius-galla__pick-a-lock-actions.wav"
LATCH = PORTAS + "Unlocked 397314__designdean__double-door-lock.wav"
HIT = ARMAS + "Crowbar Open 345675__vitawrap__crowbar-hit.wav"
PRY = ARMAS + "Crowbar pry 438345__craigsmith__g26-26-crowbar-prying-squeaky-wood (1).wav"
DRAWER = PORTAS + "drawer open 260218__laura222__drawer.wav"
SHUT = PORTAS + "drawer close 260218__laura222__drawer.wav"
LOCKER = PORTAS + "Metal Locker Distant 359135__theminkman__metal-object-movement.wav"
GATE = PORTAS + "Gate Locked 516009__wesleyextreme-gamer__gate-locked.wav"
SQUEAK = PORTAS + "Faucet Turn 165107__abolla__squeaky-iron-door.wav"
BREAKER = METAL + "Switch Statium Lights 131599__modulationstation__kill-switch-large-breaker-switch.wav"
BUTTON = METAL + "Button Metal Press 254713__greekirish__projector-button-push.wav"
ZIP = PASSOS + "Change Clothes 263039__tee-hee-tummy-tums__zipper.wav"
TAPE = OBJETOS + "Vhs insert 320845__mrauralization__vhs-cassette-insert.wav"
MOTOR = OBJETOS + "Projector 60453__nemodaedalus__8mmprojector-start-run-stop-18fps.wav"
PAGE = OBJETOS + "Turn page 63318__flag2__page-turn-please-turn-over-pto-paper-turn-over.wav"

rng = np.random.default_rng(7)
source = Path()


def cut(file: str, start: float, seconds: float, gain: float = 1.0, filters: str = "highpass=f=30", fade: float = 0.06):
    """Um trecho com o pico em `gain`, sem estalo nas pontas."""
    x = base.load(source / file, filters)[int(start * RATE):][:int(seconds * RATE)].copy()
    a, b = min(RATE // 300, len(x)), min(int(fade * RATE), len(x))
    x[:a] *= np.linspace(0, 1, a)
    x[-b:] *= np.linspace(1, 0, b) ** 2
    return x * gain / np.abs(x).max()


def hiss(seconds: float, low: float, high: float, gain: float = 1.0) -> np.ndarray:
    """Chiado entre duas frequências."""
    n = int(seconds * RATE)
    wave = np.fft.rfft(rng.standard_normal(n))
    f = np.fft.rfftfreq(n, 1 / RATE)
    wave *= 1 / (1 + (low / np.maximum(f, 1)) ** 4) / (1 + (f / high) ** 4)
    x = np.fft.irfft(wave, n)
    return x * gain / np.abs(x).max()


def shape(x: np.ndarray, *points: tuple[float, float]) -> np.ndarray:
    """O volume passa por estes pontos (segundo, ganho)."""
    at, gain = zip(*points)
    return x * np.interp(np.arange(len(x)) / RATE, at, gain)


def bubbles(seconds: float, per_second: float, low: float, high: float, gain: float) -> np.ndarray:
    """Borbulhar: cada bolha é um tom curto que sobe."""
    out = np.zeros(int(seconds * RATE) + RATE // 4)
    for at in np.sort(rng.uniform(0, seconds, int(seconds * per_second))):
        n = int(rng.uniform(0.02, 0.07) * RATE)
        t = np.arange(n) / RATE
        pitch = rng.uniform(low, high)
        tone = np.sin(2 * np.pi * (pitch * t + pitch * 4 * t ** 2)) * np.exp(-t * 60) * np.minimum(t * 700, 1)
        out[int(at * RATE):][:n] += tone * rng.uniform(0.3, 1.0)
    return out[:int(seconds * RATE)] * gain


def beep(hertz: float, seconds: float, gain: float) -> np.ndarray:
    """Bipe de aparelho barato: quase uma onda quadrada."""
    t = np.arange(int(seconds * RATE)) / RATE
    x = np.sin(2 * np.pi * hertz * t) + 0.25 * np.sin(6 * np.pi * hertz * t)
    return x * np.minimum(1, np.minimum(t, t[::-1]) * 300) * gain


def mix(seconds: float, *layers: tuple[float, np.ndarray]) -> np.ndarray:
    out = np.zeros(int(seconds * RATE))
    for at, x in layers:
        a = int(at * RATE)
        x = x[:max(len(out) - a, 0)]
        out[a:a + len(x)] += x
    n = RATE // 100
    out[-n:] *= np.linspace(1, 0, n)
    return out


def card_work() -> np.ndarray:
    # O plástico no leitor e ele pensando: tique-taques fracos.
    ticks = [(0.3 + 0.14 * i, beep(1250, 0.018, 0.16)) for i in range(16)]
    return mix(2.7, (0.08, shape(hiss(0.28, 1200, 6000, 0.6), (0, 0), (0.1, 1), (0.28, 0))),
               (0.3, hiss(2.4, 90, 260, 0.12)), *ticks)


def card_done() -> np.ndarray:
    return mix(0.75, (0, beep(1568, 0.09, 0.3)), (0.1, beep(2093, 0.14, 0.3)), (0.24, cut(LATCH, 0, 0.33, 0.95)))


def key_work() -> np.ndarray:
    return mix(1.75, (0.15, cut(KEY, 0, 0.7, 0.7)), (0.75, cut(JIGGLE, 1.55, 0.9, 0.8)))


def lock_done() -> np.ndarray:
    return mix(0.5, (0, cut(LATCH, 0, 0.33, 1.0)), (0.04, cut(BREAKER, 0.1, 0.3, 0.35, "highpass=f=400")))


def bar_work() -> np.ndarray:
    return mix(1.65, (0.12, cut(LOCKER, 0.1, 1.4, 0.8)), (0.45, cut(SQUEAK, 3.7, 0.8, 0.35)))


def bar_done() -> np.ndarray:
    return mix(1.0, (0, cut(GATE, 0, 0.74, 1.0)), (0.12, cut(HIT, 0.05, 0.5, 0.4)))


def lever_work() -> np.ndarray:
    return mix(1.0, (0.12, cut(SQUEAK, 0.1, 0.7, 0.8, "highpass=f=200")), (0.3, cut(LOCKER, 0.2, 0.5, 0.3)))


def lever_done() -> np.ndarray:
    return mix(1.1, (0, cut(BREAKER, 0.05, 0.9, 1.0, fade=0.3)), (0.03, shape(hiss(0.5, 60, 240, 0.35), (0, 1), (0.5, 0))))


def fuse_work() -> np.ndarray:
    return mix(1.55, (0.15, cut(TAPE, 1.1, 0.8, 0.8)), (0.9, cut(TAPE, 0.4, 0.5, 0.5)))


def fuse_done() -> np.ndarray:
    # Encaixou, a faísca e a corrente voltando.
    t = np.arange(int(0.9 * RATE)) / RATE
    hum = shape(np.sign(np.sin(2 * np.pi * 120 * t)) * 0.12 + np.sin(2 * np.pi * 60 * t) * 0.25, (0, 0), (0.1, 1), (0.9, 0))
    return mix(1.15, (0, cut(BUTTON, 0, 0.17, 1.0)), (0.08, shape(hiss(0.2, 2500, 9000, 0.6), (0, 1), (0.05, 0.2), (0.09, 0.8), (0.2, 0))),
               (0.15, hum))


def drawer_work() -> np.ndarray:
    return mix(1.0, (0.3, cut(DRAWER, 0, 0.7, 0.9)))


def drawer_done() -> np.ndarray:
    return mix(0.45, (0, cut(DRAWER, 0.6, 0.4, 1.0)))


def pry_work() -> np.ndarray:
    # Três trancos, como na folha do armário.
    heave = [(0.8 * i + 0.22, cut(PRY, 0.9 + 0.85 * i, 0.5, 0.7 + 0.12 * i, fade=0.15)) for i in range(3)]
    return mix(2.6, *heave, *[(at, cut(LOCKER, 0.1, 0.4, 0.35)) for at, _ in heave])


def pry_done() -> np.ndarray:
    return mix(1.5, (0, cut(HIT, 0.05, 1.3, 1.0, fade=0.4)), (0.1, cut(LOCKER, 0.05, 1.3, 0.55, fade=0.5)))


def search_work() -> np.ndarray:
    cloth = [(at, shape(hiss(0.3, 500, 3500, 0.5), (0, 0), (0.1, 1), (0.3, 0))) for at in (0.2, 0.55, 1.05, 1.4)]
    return mix(1.95, *cloth, (0.75, cut(ZIP, 0, 0.5, 0.3)))


def print_work() -> np.ndarray:
    whirr = [(0.42 + 0.3 * i, cut(MOTOR, 0.6 + 0.3 * i, 0.22, 0.6, "highpass=f=250")) for i in range(4)]
    return mix(1.75, (0.32, cut(BUTTON, 0, 0.17, 0.8)), *whirr, (0.42, hiss(1.25, 200, 900, 0.12)))


def print_done() -> np.ndarray:
    return mix(0.95, (0, cut(PAGE, 0, 0.6, 0.9)), (0.55, beep(1318, 0.12, 0.2)), (0.7, beep(1760, 0.16, 0.2)))


def spray_loop() -> np.ndarray:
    # Sete segundos: mais do que um extintor cheio dura.
    return mix(7.0, (0, shape(hiss(7, 500, 5500, 1.0), (0, 0), (0.05, 1), (0.4, 0.8), (7, 0.7))), (0, hiss(7, 60, 300, 0.25)))


def alarm_beat() -> np.ndarray:
    # As duas notas do alarme de antes, juntas numa batida só: curta, para caber quando ele dispara.
    t = np.arange(int(0.11 * RATE)) / RATE
    note = lambda f: np.tanh(3 * np.sin(2 * np.pi * f * t)) * np.minimum(1, np.minimum(t, t[::-1]) * 250) * 0.4
    return mix(0.24, (0, note(880)), (0.11, note(660)))


def cough(blows: tuple[tuple[float, float], ...], pitch: float) -> np.ndarray:
    """Tosse de homem: em cada golpe a glote estoura, o ar passa pela garganta e a voz raspa atrás."""
    seconds = blows[-1][0] + 0.42
    out = np.zeros(int(seconds * RATE))
    for at, force in blows:
        n = int(0.34 * RATE)
        t = np.arange(n) / RATE
        air = hiss(0.34, 350, 5200)[:n] * (np.exp(-t * 60) + 0.42 * np.exp(-t * 11)) * np.minimum(t * 900, 1)
        # A voz: pulsos irregulares que caem de tom.
        rate = pitch * (1.25 - 1.1 * t) * (1 + 0.09 * np.interp(t, np.linspace(0, 0.34, 24), rng.standard_normal(24)))
        pulse = (np.diff(np.floor(np.cumsum(rate) / RATE), prepend=0) > 0) * rng.uniform(0.6, 1.2, n)
        pulse = np.convolve(pulse, np.exp(-np.arange(90) / 14), "full")[:n] * np.exp(-t * 13) * np.clip((t - 0.018) * 60, 0, 1)
        raw = air + 0.75 * pulse
        # A garganta aberta, "ah".
        wave = np.fft.rfft(raw)
        f = np.fft.rfftfreq(n, 1 / RATE)
        body = sum(g / (1 + ((f - c) / w) ** 2) for c, w, g in ((640, 130, 1), (1180, 170, 0.75), (2500, 320, 0.38), (3500, 500, 0.16)))
        x = np.fft.irfft(wave * (body + 0.05), n)
        a = int(at * RATE)
        out[a:a + n] += (x * force / np.abs(x).max())[:len(out) - a]
    out[-RATE // 50:] *= np.linspace(1, 0, RATE // 50)
    return out


def cough_1() -> np.ndarray:
    return cough(((0, 1.0), (0.24, 0.7)), 118)


def cough_2() -> np.ndarray:
    return cough(((0, 0.8), (0.2, 1.0), (0.43, 0.55)), 110)


def cough_3() -> np.ndarray:
    return cough(((0, 1.0),), 126)


# O som antigo que dá o nível a cada um, e quantos dB a mais ou a menos.
MADE = {
    card_work: ("lamp_hum", 5), card_done: ("key", 1),
    key_work: ("key", -2), lock_done: ("key", 3), bar_work: ("locker", -4), bar_done: ("locker", 2),
    lever_work: ("locker", -6), lever_done: ("switch_off", 3), fuse_work: ("locker", -6), fuse_done: ("switch_off", 1),
    drawer_work: ("locker", -4), drawer_done: ("locker", 0), pry_work: ("locker", -1), pry_done: ("locker", 3),
    search_work: ("pickup", -3), print_work: ("pickup", -1), print_done: ("pickup", 1), spray_loop: ("spray", -2),
    alarm_beat: ("reader_alarm", 0),
    cough_1: ("body_fall", 0), cough_2: ("body_fall", 0), cough_3: ("body_fall", 0),
}


def main() -> None:
    global source
    source = Path(sys.argv[1])
    for make, (reference, more) in MADE.items():
        x = make()
        old = next(p for p in (base.ROOT / "assets/sounds" / f"{reference}.wav", base.ROOT / "rust/sounds" / f"{reference}.wav") if p.exists())
        goal = base.active_rms(base.load(old, "anull")) * 10 ** (more / 20)
        gain = min(goal / base.active_rms(x), 1.6 * base.PEAK / np.abs(x).max())
        x = base.limit(x * gain)
        base.save(make.__name__, x, False)
        print(f"{make.__name__:12} {len(x) / RATE:4.2f} s  pico {np.abs(x).max():.2f}  nível {20 * np.log10(base.active_rms(x)):6.1f} dB")


if __name__ == "__main__":
    main()
