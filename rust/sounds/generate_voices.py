#!/usr/bin/env python3
"""Falas em inglês do vilão e do jogador, com o som do PS1. A legenda continua a de docs/roteiro.json, em
português; o names.cfg não muda o áudio (as falas
que dizem um nome estão em docs/audios.md).

O vilão: Kokoro-82M (Apache 2.0) na imagem do speaches, com o arranjo "possuído".
O jogador: Maya1 (Apache 2.0) no llama.cpp com Vulkan, que atua (sussurra, grita, treme), e o decodificador
SNAC (MIT). De cada fala saem várias tomadas; fica a que o transcritor entende e que tem a altura e a
duração do momento. Baixa 3,5 GB em ~/.cache/maya1 na primeira vez.

Precisa de docker e ffmpeg; o jogador, também de numpy e onnxruntime:
  uv run -p 3.12 --with numpy --with onnxruntime sounds/generate_voices.py [alvos]
Sem alvos grava todas; um alvo é um personagem (player, villain) ou uma fala (player_hidden_0).
Grava em sounds/voices/<personagem>_<momento>_<número>.wav."""
import array
import difflib
import json
import os
import re
import subprocess
import sys
import tempfile
import time
import urllib.request
import wave

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "voices")
IMAGE = "ghcr.io/speaches-ai/speaches:latest-cpu"
CONTAINER = "kokoro-voz-rust"
API = "http://127.0.0.1:8798"
MODEL = "speaches-ai/Kokoro-82M-v1.0-ONNX"

VILLAIN, VILLAIN_SPEED = "am_fenrir", 0.72

# Na ordem do roteiro. Onde o português cita o sistema (SGL), o inglês diz só "the system".
# Uma tupla traz a velocidade, para as falas que ficariam longas ou que são gritos.
LINES = {
    "villain_arrives": [
        "Good evening, everyone. Anyone got a minute?",
        "I saw there was a deploy. On a Friday. Let's talk.",
        "{jogador}? I know you're online.",
    ],
    "villain_roams": [
        "Systematically speaking, Friday is still a business day.",
        ("The board wants agents. Now we are all agents. No A.I.", 0.8),
        "An agent with no A.I. would have delivered this already.",
        "This could have been an e-mail. But it's going to be a meeting.",
        "Who authorized leaving before me?",
        "Where is my agent, {jogador}?",
    ],
    "villain_spots": [
        "{jogador}! Got a minute?",
        ("Found you. Let's sync up.", 0.8),
        ("Don't you turn your camera off on me!", 0.85),
    ],
    "villain_chases": [
        ("Let's have a meeting!", 0.85),
        ("It will be real quick! Just one hour!", 0.85),
        ("That rollback is not on the roadmap!", 0.85),
        ("If you roll it back, what do I show on Monday?", 0.85),
    ],
    "villain_searches": [
        "Status: away... for now.",
        "Under the desk does not count as working from home.",
        "I can see your little green dot.",
    ],
    "villain_knocks": [
        "This is an open door meeting.",
        "Open up. Systematically speaking, open up.",
    ],
    "villain_catches": [
        "I wrote it down. Let's align on this... forever.",
        "You've been promoted. To permanent.",
        "You can keep the badge. You're never leaving.",
    ],
    "villain_fights": [
        ("This is going on your performance review!", 0.85),
        ("I promised an agent! I PROMISED!", 0.85),
        "You... don't... have... approval...",
    ],
    "villain_falls": [
        "Just... one... more... minute...",
        "Monday... we'll... talk...",
    ],
    "villain_notes": [
        ("I take notes on everything, {jogador}. Including where you like to hide.", 0.82),
    ],
    "villain_rework": [
        "Systematically speaking, the same trick twice is rework.",
    ],
}

# Como o jogador atua em cada momento: a voz pedida ao modelo e a altura que ela deve ter, em hertz
# (None é sussurro, que não tem altura).
BASE = "Realistic male voice in their 20s with an american accent. Warm timbre, "
DELIVERIES = {
    "start": (BASE + "normal pitch, conversational pacing, tired and dry tone.", 96),
    "explores": (BASE + "normal pitch, conversational pacing, dry and sarcastic, muttering to himself.", 100),
    "dark": (BASE + "low pitch, conversational pacing, nervous and uneasy.", 100),
    "afraid": (BASE + "high pitch, fast pacing, terrified, trembling and breathless voice.", 135),
    # Com mais adjetivos o modelo volta a usar a voz em vez de sussurrar.
    "hidden": ("Male, 20s, american accent, whispering.", None),
    "escaped": (BASE + "normal pitch, conversational pacing, out of breath and relieved.", 110),
    "items": (BASE + "normal pitch, conversational pacing, casual, curious and ironic.", 105),
    "fight": (BASE + "high pitch, very fast pacing, excited, euphoric, high intensity, shouting.", 220),
}

# Na ordem do roteiro. Onde o português cita o sistema (SGL), o inglês diz só "the system".
PLAYER = {
    "start": [
        "<sigh> Friday, six p.m. Of course the system would go down now.",
        "I needed a raise. Or a job that doesn't try to kill me.",
        "Everyone's gone home. Except my common sense, which left first.",
        "Okay. Just sabotage what he uses, and never ship anything again.",
    ],
    "explores": [
        "Who turned off the lights? Oh, right. Budget cuts.",
        "Is that smell coffee, or someone who gave up?",
        "If I survive this, I'm asking to work from home.",
        "Glass room. Zero privacy. Jump scares in four K.",
        "<sigh> The printer is still jammed. Some things are eternal.",
    ],
    "dark": [
        "I can't see a thing. Where's the flashlight?",
        "Battery's dying. Just like my patience.",
        "Just the phone screen. Great. Funeral lighting.",
    ],
    "afraid": [
        "<gasp> No, no, no, no... not a meeting now.",
        "He's... he's coming. Why is he coming?",
        "Okay, okay, okay, I'll work overtime!",
        "<gasp> {vilao}? I... I... <gulp> I was just about to send the report...",
        "Calm down, boss. We can... we can talk on Monday!",
    ],
    "hidden": [
        "<whisper> Breathe, {jogador}. <whisper> Breathe quietly.",
        "<whisper> If he opens that door, <whisper> I quit right here.",
        "<whisper> Don't sneeze. Don't sneeze. <whisper> Don't sneeze.",
    ],
    "escaped": [
        "<exhale> That was close. Way too close.",
        "<exhale> A lifetime of dodging meetings. Finally good for something.",
    ],
    "items": [
        "Fire extinguisher. First time I've ever read the label.",
        "A fuse. Who keeps fuses here? Good thing someone does.",
        "Reheated coffee. A chemical weapon, but it wakes you up.",
        "Found a key. Information security, ten out of ten.",
        "Bag's full. Gotta choose, just like a sprint.",
    ],
    "fight": [
        "<excited> War stapler! HR is not going to like this!",
        "<angry> This is for the year end feedback!",
        "<excited> He's down! Nobody books anything on my calendar ever again!",
        "<excited> Give me that badge! You won't be needing it!",
        "<gasp> Fire? <scream> FIRE? Who turned on the sandwich maker?",
        "<excited> Stairs! Never again an elevator! Never again a Friday!",
    ],
}

MAYA_URL = "https://huggingface.co/mradermacher/maya1-GGUF/resolve/main/maya1.Q8_0.gguf"
SNAC_URL = "https://huggingface.co/onnx-community/snac_24khz-ONNX/resolve/main/onnx/decoder_model.onnx"
MAYA_CACHE = os.path.expanduser("~/.cache/maya1")
MAYA_CONTAINER = "maya1-rust"
MAYA_API = "http://127.0.0.1:8797"
TAKES_PER_LINE = 10

TRIM = "silenceremove=start_periods=1:start_threshold=-50dB,areverse,silenceremove=start_periods=1:start_threshold=-50dB,areverse"
POSSESSED = f"""[0]{TRIM},aresample=24000,asplit=3[a][b][c];
[a]asetrate=19200,aresample=24000,atempo=1.25[m];
[b]asetrate=17040,aresample=24000,atempo=1/0.71,adelay=35,volume=0.6[d];
[c]afftfilt=real='hypot(re,im)*cos(random(0)*6.28)':imag='hypot(re,im)*sin(random(1)*6.28)':win_size=512:overlap=0.75,volume=0.9,adelay=60[w];
[m][d][w]amix=inputs=3:duration=first:normalize=0,aecho=0.8:0.7:55:0.3,apad=pad_dur=0.4,alimiter=limit=0.9"""


def said(text: str) -> str:
    """O texto com os nomes de src/names.cfg no lugar de {jogador} e {vilao}."""
    with open(os.path.join(HERE, "..", "src", "names.cfg"), encoding="utf-8") as file:
        for line in file:
            key, found, value = line.partition("=")
            if found and not line.startswith("#"):
                text = text.replace("{" + key.strip() + "}", value.strip())
    return text


def ffmpeg(*args: str) -> None:
    subprocess.run(["ffmpeg", "-loglevel", "error", "-y", *args], check=True)


def post(path: str, body: dict | None = None, api: str = API) -> bytes:
    data = json.dumps(body).encode() if body else b""
    request = urllib.request.Request(api + path, data, {"content-type": "application/json"})
    with urllib.request.urlopen(request, timeout=900) as answer:
        return answer.read()


def normalize(path: str, peak: float) -> None:
    with wave.open(path, "rb") as file:
        samples = array.array("h", file.readframes(file.getnframes()))
    gain = peak * 32767 / max(map(abs, samples))
    with wave.open(path, "wb") as file:
        file.setparams((1, 2, 22050, 0, "NONE", ""))
        file.writeframes(array.array("h", (int(s * gain) for s in samples)).tobytes())


def ps1(source: str, path: str, filters: str, tmp: str) -> float:
    """Os filtros, a ida e volta pelo ADPCM do PS1 e o WAV que o jogo lê. Devolve os segundos."""
    mix, adpcm = os.path.join(tmp, "mix.wav"), os.path.join(tmp, "ps1.wav")
    ffmpeg("-i", source, "-filter_complex", filters, mix)
    ffmpeg("-i", mix, "-ac", "1", "-ar", "11025", "-c:a", "adpcm_ima_wav", adpcm)
    ffmpeg("-i", adpcm, "-ar", "22050", "-c:a", "pcm_s16le", "-bitexact", path)
    with wave.open(path, "rb") as file:
        return file.getnframes() / file.getframerate()


def wait_for(url: str) -> None:
    for _ in range(150):
        try:
            urllib.request.urlopen(url, timeout=5)
            return
        except OSError:
            time.sleep(2)
    sys.exit(f"{url} não respondeu")


def container(name: str, *args: str) -> None:
    subprocess.run(["docker", "rm", "-f", name], capture_output=True)
    subprocess.run(["docker", "run", "-d", "--name", name, *args], check=True, capture_output=True)


def start_speaches() -> None:
    container(CONTAINER, "-p", "127.0.0.1:8798:8000", "-v", "kokoro-hf:/home/ubuntu/.cache/huggingface/hub", IMAGE)
    wait_for(API + "/health")


def villain(name: str, line, tmp: str) -> str:
    text, speed = line if isinstance(line, tuple) else (line, VILLAIN_SPEED)
    raw = os.path.join(tmp, "raw.wav")
    with open(raw, "wb") as file:
        file.write(post("/v1/audio/speech",
                        {"model": MODEL, "voice": VILLAIN, "input": text, "response_format": "wav", "speed": speed}))
    seconds = ps1(raw, os.path.join(OUT, name + ".wav"), POSSESSED, tmp)
    return f"{seconds:.2f}s  {text}"


def start_maya() -> None:
    os.makedirs(MAYA_CACHE, exist_ok=True)
    for url, file in ((MAYA_URL, "maya1.Q8_0.gguf"), (SNAC_URL, "snac_decoder.onnx")):
        path = os.path.join(MAYA_CACHE, file)
        if not os.path.exists(path):
            urllib.request.urlretrieve(url, path + ".part")
            os.rename(path + ".part", path)
    container(MAYA_CONTAINER, "--device", "/dev/dri", "-p", "127.0.0.1:8797:8080", "-v", f"{MAYA_CACHE}:/m:ro",
              "ghcr.io/ggml-org/llama.cpp:server-vulkan", "-m", "/m/maya1.Q8_0.gguf", "-ngl", "99", "-c", "4096",
              "--host", "0.0.0.0", "--port", "8080")
    wait_for(MAYA_API + "/health")


def act(snac, voice: str, text: str, seed: int):
    """Uma tomada do Maya1, em 24 kHz."""
    import numpy as np

    content = {"content": f'<description="{voice}"> {text}', "parse_special": True, "add_special": False}
    words = json.loads(post("/tokenize", content, MAYA_API))["tokens"]
    body = {"prompt": [128259, 128000, *words, 128009, 128260, 128261, 128257], "n_predict": 1500, "seed": seed,
            "temperature": 0.4, "top_p": 0.9, "repeat_penalty": 1.1, "return_tokens": True, "cache_prompt": False}
    tokens = json.loads(post("/completion", body, MAYA_API))["tokens"]
    if 128258 in tokens:
        tokens = tokens[:tokens.index(128258)]
    codes = [(t - 128266) % 4096 for t in tokens if 128266 <= t <= 156937]
    layers = [], [], []
    for k in range(0, len(codes) - 6, 7):
        frame = codes[k:k + 7]
        layers[0].append(frame[0])
        layers[1].extend((frame[1], frame[4]))
        layers[2].extend((frame[2], frame[3], frame[5], frame[6]))
    feed = {f"audio_codes.{i}": np.array([layer], np.int64) for i, layer in enumerate(layers)}
    return snac.run(None, feed)[0].reshape(-1)[2048:]


def measure(path: str) -> tuple[float, float]:
    """A parte vozeada (o resto é sopro) e a altura mediana em hertz."""
    import numpy as np

    with wave.open(path, "rb") as file:
        x = np.frombuffer(file.readframes(file.getnframes()), "<i2") / 32768.0
    size, rate = 960, 22050
    frames = [x[i:i + size] for i in range(0, len(x) - size, size // 2)]
    loud = max(np.sqrt(np.mean(f * f)) for f in frames)
    live, pitches = 0, []
    for f in frames:
        if np.sqrt(np.mean(f * f)) < loud * 0.08:
            continue
        live += 1
        f = f - f.mean()
        same = np.correlate(f, f, "full")[size - 1:]
        low, high = rate // 450, rate // 65
        k = low + int(np.argmax(same[low:high]))
        if same[k] / same[0] * size / (size - k) > 0.55:
            pitches.append(rate / k)
    return len(pitches) / max(live, 1), float(np.median(pitches)) if pitches else 0.0


def words_of(text: str) -> list[str]:
    text = re.sub(r"<[^>]*>", " ", text.lower())
    for said, written in (("six", "6"), ("ten", "10"), ("four k", "4k"), ("p.m", "pm"), ("-", " ")):
        text = text.replace(said, written)
    return re.findall(r"[a-z0-9']+", text)


def understood(path: str, text: str) -> float:
    """De 0 a 1: quanto do que se pediu o transcritor ouve."""
    heard = subprocess.run(["curl", "-sf", API + "/v1/audio/transcriptions", "-F", f"file=@{path}",
                            "-F", "model=Systran/faster-whisper-small", "-F", "language=en"],
                           capture_output=True, text=True, check=True).stdout
    return difflib.SequenceMatcher(None, words_of(text), words_of(json.loads(heard)["text"])).ratio()


def player(snac, name: str, moment: str, text: str, tmp: str) -> str:
    """Grava a melhor das tomadas."""
    voice, pitch = DELIVERIES[moment]
    raw, take = os.path.join(tmp, "raw.wav"), os.path.join(tmp, "take.wav")
    best = None
    for seed in range(1, TAKES_PER_LINE + 1):
        samples = act(snac, voice, text, seed)
        if len(samples) < 12000:
            continue
        with wave.open(raw, "wb") as file:
            file.setparams((1, 2, 24000, 0, "NONE", ""))
            file.writeframes((samples / max(abs(samples).max(), 1e-6) * 32000).astype("<i2").tobytes())
        seconds = ps1(raw, take, TRIM, tmp)
        # Um sussurro fica baixo, e um grito, no alto.
        normalize(take, 0.45 if pitch is None else 0.95 if moment == "fight" else 0.8)
        voiced, high = measure(take)
        missed = 1 - understood(take, text)
        off = voiced * 3 if pitch is None else abs(high - pitch) / pitch
        cost = missed * 10 + off + max(seconds - 3.5, 0) * 0.15
        if best is None or cost < best[0]:
            with open(take, "rb") as file:
                best = cost, file.read(), seed, seconds, missed, voiced, high
        if seed >= 4 and missed < 0.05 and off < 0.25 and seconds < 6:
            break
    _, data, seed, seconds, missed, voiced, high = best
    with open(os.path.join(OUT, name + ".wav"), "wb") as file:
        file.write(data)
    return f"{seconds:.2f}s  semente {seed}, entendido {1 - missed:.0%}, vozeado {voiced:.0%}, {high:.0f} Hz  {text}"


def chosen(lines: dict, character: str, wanted: list[str]):
    for moment, texts in lines.items():
        for i, line in enumerate(texts):
            name = f"{moment}_{i}" if moment.startswith(character) else f"{character}_{moment}_{i}"
            if not wanted or name in wanted or character in wanted:
                yield name, moment, tuple([said(line[0]), line[1]]) if isinstance(line, tuple) else said(line)


if __name__ == "__main__":
    wanted = sys.argv[1:]
    his, mine = list(chosen(LINES, "villain", wanted)), list(chosen(PLAYER, "player", wanted))
    if not his and not mine:
        sys.exit("nenhuma fala com esses nomes")
    os.makedirs(OUT, exist_ok=True)
    try:
        start_speaches()
        with tempfile.TemporaryDirectory() as tmp:
            if his:
                post(f"/v1/models/{MODEL}")
                for name, _, line in his:
                    print(name, villain(name, line, tmp), flush=True)
            if mine:
                import onnxruntime

                start_maya()
                snac = onnxruntime.InferenceSession(os.path.join(MAYA_CACHE, "snac_decoder.onnx"),
                                                    providers=["CPUExecutionProvider"])
                for name, moment, line in mine:
                    print(name, player(snac, name, moment, line, tmp), flush=True)
    finally:
        for name in (CONTAINER, MAYA_CONTAINER):
            subprocess.run(["docker", "rm", "-f", name], capture_output=True)
