#!/usr/bin/env python3
"""Gera assets/sounds_novos a partir da pasta de áudios (fora do repositório), no formato do
mixer: WAV mono, 16 bits, 22050 Hz. Cada som sai no nível do que ele substitui.
Precisa de ffmpeg e numpy. Uso: python3 tools/audios_novos.py <pasta audios>"""
import struct
import subprocess
import sys
import wave
from pathlib import Path

import numpy as np

RATE = 22050
ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "assets" / "sounds_novos"
PEAK = 0.89  # -1 dBFS
# Dois acontecimentos grandes feitos de estalos: aceitam mais limitador para não sumirem.
LOUDER_OVER = {"meeting_off": 4.0, "exit_open": 4.0}

PORTAS = "sfx/portas_e_moveis/"
OBJETOS = "sfx/objetos_e_interface/"
METAL = "sfx/madeira_vidro_metal/"
PASSOS = "sfx/passos_e_movimento/"
SANGUE = "sfx/sangue_e_violencia/"
VOZ = "sfx/gritos_e_vozes_de_efeito/"
RESPIRA = VOZ + "Bunny Breath 369294__georgisound__creepy-breathing.wav"

# Trechos que se repetem. xfade em segundos; 0 quando a gravação já foi feita para repetir.
LOOPS = {
    "ambient": ("ambiente/Ambience Scary 320568__doty21__scary-ambience.wav", 5.0, 30.0, 3.0),
    "chase_loop": ("musica/chase theme 5.wav", 0.0, None, 0.0),
    "server_hum": ("ambiente/Boiler Room Machinery 496221__subtletransmissions__machinery-whine.wav", 5.0, 8.0, 1.0),
    "lamp_hum": ("ambiente/VHS Hum 166178__jacobzeier__vhs-hum.wav", 1.0, 6.0, 1.0),
    # A música das salas seguras: a gravação já foi feita para repetir.
    "save_room": ("musica/Save Room 263479__orangefreesounds__dreamy-melodic-synth-loop.wav", 0.0, None, 0.0),
    "phone_static": ("ambiente/Tv Static 116395__funnyman374__tv-static.wav", 10.0, 6.0, 0.5),
}
# O som que dá o nível a um loop novo, sem versão antiga.
LEVEL_LIKE = {"phone_static": "server_hum", "save_room": "ambient"}

# nome: (arquivo, início, duração máxima, fade final). O silêncio antes do ataque é cortado.
SHOTS = {
    "sting_spotted": ("musica/Jumpscare 380785__sapisvr__fuzzy-jumpscare.wav", 0.0, 1.8, 0.6),
    "sting_caught": ("musica/Death Music 108619__nikolino__goodsound.wav", 0.35, 3.3, 0.6),
    "victory": ("musica/Save Room 263479__orangefreesounds__dreamy-melodic-synth-loop.wav", 0.0, 4.5, 1.8),
    "lamp_flicker": (OBJETOS + "Light Failing 2 143915__scotchio__flickeringlight.wav", None, 0.35, 0.08),
    "step_player_1": (PASSOS + "IndoorMan_B_2.wav", 0.0, 0.3, 0.08),
    "step_player_2": (PASSOS + "IndoorMan_B_3.wav", 0.0, 0.3, 0.08),
    "step_player_3": (PASSOS + "Footstep01.wav", 0.0, 0.3, 0.08),
    "step_manager_1": (PASSOS + "Simple_Slow_B_Indoor_1 low pass.wav", 0.0, 0.35, 0.08),
    "step_manager_2": (PASSOS + "Simple_Slow_B_Indoor_2 low pass.wav", 0.0, 0.35, 0.08),
    "step_manager_3": (PASSOS + "Footstep02.wav", 0.0, 0.35, 0.08),
    "door_open": (PORTAS + "Door Open 431117__inspectorj__door-front-opening-a.wav", 0.0, 0.95, 0.1),
    "door_close": (PORTAS + "Door Close 431118__inspectorj__door-front-closing-a.wav", 0.0, 0.4, 0.05),
    "door_locked": (PORTAS + "Door Locked Jiggle 104531__skyumori__door-locked-03.wav", 0.0, 0.9, 0.15),
    "door_held": (PORTAS + "Door Slam 361167__funwithsound__door-slam (1).wav", 0.0, 1.3, 0.2),
    "locker": (PORTAS + "Stall Close 455956__imagery2__light-metal-door-closing-and-locking.wav", 0.0, 1.1, 0.2),
    "exit_open": (PORTAS + "Unlock Lock 491111__brickhario__door-unlock-brickhario.wav", 0.0, 1.3, 0.15),
    "key": (PORTAS + "Unlock Door (edit) 249935__hintringer__unlock-and-lock-a-door-with-keys.wav", 0.0, 0.45, 0.05),
    "flashlight": (OBJETOS + "Flashlight toggle 366897__marissrar__flashlight-clicking.wav", 0.0, 0.37, 0.03),
    "pickup": (OBJETOS + "Pickup 51160__rutgermuller__picking-something-up-from-a-table.wav", 0.0, 0.4, 0.05),
    "switch_off": (METAL + "Button Metal Press 254713__greekirish__projector-button-push.wav", 0.0, 0.17, 0.02),
    "meeting_off": (METAL + "Switch Statium Lights 131599__modulationstation__kill-switch-large-breaker-switch.wav", 0.0, 1.63, 0.3),
    "mug_break": (METAL + "Glass Break 260434__roganderrick__glass-break-medium-jar.wav", 0.0, 0.84, 0.1),
    "stapler_drop": (METAL + "Metal Drop 322477__fartbiscuit1700__metal-being-dropped-on-concrete-surface.wav", 0.0, 0.72, 0.1),
    "gun_shot": ("sfx/armas/Pistol Shot 9mm.wav", 0.0, 1.0, 0.3),
    "gun_hit": (SANGUE + "Hit Wall 2 346059__martingunchev__punch-a-wall.wav", 0.0, 0.5, 0.15),
    "body_fall": (SANGUE + "Fall 504617__neospica__body-falling.wav", 0.0, 0.82, 0.1),
}

# A voz do jogador. nome: (arquivo, início, fim, tom, andamento, corte dos agudos, entrada, saída,
# som antigo que dá o nível). O tom abaixo de 1 engrossa a voz; o andamento acima de 1 deixa ofegante.
JOGADOR = {
    "hurt_gasp": (VOZ + "Gasp Male 140585__thecluegeek__pain-gasp.wav", 0.0, 0.68, 0.9, 1.0, 6000, 0.004, 0.12, "body_fall"),
    "hurt_breath_1": (RESPIRA, 9.5, 12.6, 0.92, 1.4, 4500, 0.08, 0.45, "breath"),
    "hurt_breath_2": (RESPIRA, 14.35, 17.3, 0.92, 1.4, 4500, 0.08, 0.45, "breath"),
    "hurt_breath_3": (RESPIRA, 1.3, 3.9, 0.92, 1.3, 4500, 0.08, 0.4, "breath"),
    "fire_gasp": (RESPIRA, 4.7, 6.6, 0.92, 1.15, 5000, 0.03, 0.25, "breath"),
}


def load(path: Path, filters: str = "highpass=f=30", times: int = 1) -> np.ndarray:
    command = ["ffmpeg", "-v", "error", "-stream_loop", str(times - 1), "-i", str(path),
               "-af", filters, "-ac", "1", "-ar", str(RATE), "-f", "f32le", "-"]
    return np.frombuffer(subprocess.run(command, capture_output=True, check=True).stdout, np.float32).astype(np.float64)


def active_rms(x: np.ndarray) -> float:
    """Volume do que se ouve: blocos de 20 ms até 30 dB abaixo do mais forte."""
    blocks = np.pad(x, (0, -len(x) % 441)).reshape(-1, 441)
    energy = (blocks ** 2).mean(1)
    return float(np.sqrt(energy[energy > energy.max() * 0.001].mean()))


def limit(x: np.ndarray) -> np.ndarray:
    """Curva suave só acima de 70% do teto: picos curtos não impedem de chegar ao volume."""
    knee, room = PEAK * 0.7, PEAK * 0.3
    over = np.abs(x) > knee
    return np.where(over, np.sign(x) * (knee + room * np.tanh((np.abs(x) - knee) / room)), x)


def level(x: np.ndarray, reference: str) -> np.ndarray:
    over = LOUDER_OVER.get(reference, 2.0)
    old = next(p for p in (ROOT / "assets/sounds" / f"{reference}.wav", ROOT / "rust/sounds" / f"{reference}.wav") if p.exists())
    goal = active_rms(load(old, "anull"))
    gain = goal / active_rms(x)
    # Três voltas compensam o que o limitador tira. Nenhum pico passa mais de 6 dB do teto antes dele
    # (12 dB nos dois de LOUDER_OVER),
    # para não distorcer: gravação com muito estalo sai um pouco abaixo do nível antigo.
    most = over * PEAK / np.abs(x).max()
    for _ in range(3):
        gain = min(gain, most)
        gain *= goal / active_rms(limit(x * gain))
    return limit(x * min(gain, most))


def close_seam(x: np.ndarray) -> np.ndarray:
    """Espalha pelos últimos 10 ms o degrau que sobra entre o fim e o começo."""
    n = RATE // 100
    x = x.copy()
    x[-n:] += (x[0] - x[-1]) * np.linspace(0, 1, n) ** 2
    return x


def save(name: str, x: np.ndarray, loops: bool) -> None:
    path = OUT / f"{name}.wav"
    with wave.open(str(path), "wb") as file:
        file.setparams((1, 2, RATE, 0, "NONE", ""))
        file.writeframes(np.round(x * 32767).astype("<i2").tobytes())
    if loops:
        # O bloco smpl diz que o som se repete inteiro.
        chunk = struct.pack("<15I", 0, 0, 0, 60, 0, 0, 0, 1, 0, 0, 0, 0, len(x) - 1, 0, 0)
        data = path.read_bytes() + b"smpl" + struct.pack("<I", len(chunk)) + chunk
        path.write_bytes(data[:4] + struct.pack("<I", len(data) - 8) + data[8:])


def loop(path: Path, start: float, seconds: float | None, xfade: float) -> np.ndarray:
    if seconds is None:
        # Três voltas e fica a do meio: o filtro e a reamostragem não marcam a emenda.
        x = load(path, times=3)
        third = len(x) // 3
        return x[third:2 * third]
    x = load(path)
    a, n, m = int(start * RATE), int(seconds * RATE), int(xfade * RATE)
    spare = RATE // 20
    part = x[a:a + n + m + spare]
    assert len(part) == n + m + spare, f"{path.name} é curto demais"
    # Num zumbido com tom, a emenda cai onde as ondas estão em fase (até 50 ms depois do pedido).
    head = part[:m]
    alike = [float(np.corrcoef(head, part[n + d:n + d + m])[0, 1]) for d in range(spare)]
    best = int(np.argmax(alike))
    n, in_phase = n + best, alike[best] > 0.5
    out = part[:n].copy()
    # O fim passa para o começo: em linha reta se for o mesmo som, em potência constante se for ruído.
    t = np.linspace(0, 1, m)
    into, away = (t, 1 - t) if in_phase else (np.sin(t * np.pi / 2), np.cos(t * np.pi / 2))
    out[:m] = head * into + part[n:n + m] * away
    return out


def shot(path: Path, start: float | None, seconds: float, fade: float) -> np.ndarray:
    n = int(seconds * RATE)
    if start is None:
        # A lâmpada: tira o balanço de baixa frequência e fica com o trecho mais forte.
        x = load(path, "highpass=f=150,highpass=f=150")
        energy = np.convolve(x ** 2, np.ones(n), "valid")
        x = x[int(energy.argmax()):]
    else:
        x = load(path)[int(start * RATE):]
        loud = np.nonzero(np.abs(x) > np.abs(x).max() * 0.03)[0]
        x = x[max(loud[0] - RATE // 200, 0):]
    x = x[:n].copy()
    in_, out_ = RATE // 500, min(int(fade * RATE), len(x))
    x[:in_] *= np.linspace(0, 1, in_)
    x[-out_:] *= np.linspace(1, 0, out_) ** 2
    return x


def voice(path: Path, start: float, end: float, pitch: float, tempo: float, treble: int,
          fade_in: float, fade_out: float) -> np.ndarray:
    filters = (f"atrim=start={start}:end={end},asetpts=PTS-STARTPTS,aresample=44100,asetrate={round(44100 * pitch)},"
               f"aresample={RATE},atempo={tempo / pitch:.4f},highpass=f=80,lowpass=f={treble}")
    x = load(path, filters).copy()
    a, b = int(fade_in * RATE), int(fade_out * RATE)
    x[:a] *= np.linspace(0, 1, a)
    x[-b:] *= np.linspace(1, 0, b) ** 2
    return x


def main() -> None:
    source = Path(sys.argv[1])
    OUT.mkdir(exist_ok=True)
    for name, (file, *how) in LOOPS.items():
        save(name, close_seam(level(loop(source / file, *how), LEVEL_LIKE.get(name, name))), True)
    for name, (file, *how) in SHOTS.items():
        save(name, level(shot(source / file, *how), name), False)
    for name, (file, *how, reference) in JOGADOR.items():
        save(name, level(voice(source / file, *how), reference), False)
    print(f"{len(LOOPS) + len(SHOTS) + len(JOGADOR)} sons em {OUT}")


if __name__ == "__main__":
    main()
