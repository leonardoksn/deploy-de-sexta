"""Passa os movimentos da Universal Animation Library para o esqueleto de quem não carrega nada (o jogador e Brian).

Cada osso recebe o giro que o osso de mesmo nome faz no original. Braços e pernas, que repousam em ângulos
diferentes nos dois esqueletos, são antes alinhados com a direção do original.
"""

import os

import numpy as np

from scipy import ndimage

from andar import FRONT, LEFT, arc, quaternion, unit

SOURCE = np.load(os.path.join(os.path.dirname(os.path.abspath(__file__)), "movimentos_ual.npz"))
NAMES = [str(n) for n in SOURCE["ossos"]]
CLIPS = {
    "parado": "Idle_Loop",
    "andando": "Walk_Loop",
    "correndo": "Jog_Fwd_Loop",
    "agachado": "Crouch_Idle_Loop",
    "agachado_andando": "Crouch_Fwd_Loop",
}
MOVING = ["andando", "correndo", "agachado_andando"]
# Osso -> o filho que dá a direção dele.
ALIGNED = {
    "thigh": "calf", "calf": "foot", "upperarm": "lowerarm", "lowerarm": "hand", "hand": "middle_01",
}


def matrix(q):
    x, y, z, w = q / np.linalg.norm(q)
    return np.array([
        [1 - 2 * (y * y + z * z), 2 * (x * y - z * w), 2 * (x * z + y * w)],
        [2 * (x * y + z * w), 1 - 2 * (x * x + z * z), 2 * (y * z - x * w)],
        [2 * (x * z - y * w), 2 * (y * z + x * w), 1 - 2 * (x * x + y * y)],
    ])


def alignment(d):
    """Para cada osso do nosso esqueleto, o giro que põe o repouso dele na direção do repouso do original."""
    rest = SOURCE["repouso_at"]
    found = {}
    for side in "lr":
        for bone, child in ALIGNED.items():
            mine = d.head[d.i(f"{child}_{side}")] - d.head[d.i(f"{bone}_{side}")]
            theirs = rest[NAMES.index(f"{child}_{side}")] - rest[NAMES.index(f"{bone}_{side}")]
            found[f"{bone}_{side}"] = arc(unit(mine), unit(theirs))
    out = []
    for name in d.names:
        key = name.lower()
        if key not in found and key.split("_")[0] in ("index", "middle", "ring", "pinky", "thumb"):
            key = f"hand_{key[-1]}"
        out.append(found.get(key, np.eye(3)))
    return out


def retarget(d, source):
    """(segundos, quadros) no formato de `andar.cycle`."""
    at, turns = SOURCE[f"{source}.at"], SOURCE[f"{source}.turn"]
    fix = alignment(d)
    rest_at = SOURCE["repouso_at"]
    back = [matrix(q).T for q in SOURCE["repouso_turn"]]
    which = [NAMES.index(n.lower()) if n.lower() in NAMES else None for n in d.names]
    pelvis, mine = NAMES.index("pelvis"), d.i("pelvis")
    scale = d.head[mine][2] / rest_at[pelvis][2]
    frames = []
    for f in range(len(at)):
        d.rest()
        whole = [np.eye(3) for _ in d.names]
        # Os pais vêm antes dos filhos na lista.
        for i, name in enumerate(d.names):
            above = whole[d.parent[i]] if d.parent[i] >= 0 else np.eye(3)
            j = which[i]
            whole[i] = above if j is None else matrix(turns[f, j]) @ back[j] @ fix[i]
            d.own[i] = above.T @ whole[i]
        d.root[:] = (at[f, pelvis] - rest_at[pelvis]) * scale
        # O quadril gira em volta de si: o deslocamento é só o do original.
        d.root[:] += d.head[mine] - d.at("pelvis") + d.root
        frames.append((d.root.copy(), np.array([quaternion(m) for m in d.own])))
    return float(SOURCE[f"{source}.segundos"]), frames


def pose(d, frame):
    d.rest()
    d.root[:] = frame[0]
    d.own = [matrix(q) for q in frame[1]]


def positions(d, frames, bones):
    out = []
    for frame in frames:
        pose(d, frame)
        out.append([d.at(b) for b in bones])
    return np.array(out)


def measure(d, seconds, frames):
    """Metros por volta: a velocidade com que o pé apoiado vai para trás, vezes a duração."""
    balls = positions(d, frames, ("ball_l", "ball_r"))
    low = balls[..., 2].min()
    speed = (np.roll(balls[..., 1], -1, 0) - np.roll(balls[..., 1], 1, 0)) / (2 * seconds / len(frames))
    planted = balls[..., 2] < low + 0.025
    return float(np.median(speed[planted]) * seconds)


# O que se muda em cada movimento do original. `stride` encurta a passada, `width` aproxima (ou fixa) os pés,
# `hips` sobe o quadril, `bounce` reduz o sobe e desce dele, `tuck` é quanto
# sobra da abertura dos braços para os lados, `down` quanto sobra deles para a frente; `mix` junta ossos (pelo começo do nome) a uma referência: 1 é o original, 0 a referência.
ARMS = ("clavicle", "upperarm", "lowerarm", "hand", "index", "middle", "ring", "pinky", "thumb")
SPINE = ("spine", "neck", "head")
FINGERS = ARMS[4:]
ADJUST = {
    # O parado do original é uma guarda: ficam a respiração e o balanço; pernas e braços passam a neutros.
    "parado": {"mix": [(ARMS, "walk", 0.12), (SPINE, "upright", 0.5), (FINGERS, "upright", 0.35)], "tuck": 0.7, "down": 0.25, "stand": (0.125, 0.035), "hips": 0.06},
    # A passada do original é curta para os 2,3 m/s do jogo: alongada, as pernas não disparam.
    "andando": {"stride": 1.27},
    # O trote do original cobre 6 m por volta, saltando e de braços abertos.
    "correndo": {"stride": 0.64, "hips": 0.055, "bounce": 0.45, "mix": [(ARMS, "mean", 0.75)], "tuck": 0.35},
    # O agachado do original é de cócoras, com as mãos no chão: fica a meia altura.
    "agachado": {"hips": 0.15, "width": 0.65, "mix": [(SPINE, "upright", 0.55), (ARMS, "walk", 0.45)], "tuck": 0.6},
    "agachado_andando": {"hips": 0.14, "width": 0.65, "mix": [(SPINE, "upright", 0.55), (ARMS, "walk", 0.4)], "tuck": 0.6},
}


def average(quaternions):
    q = quaternions * np.sign(quaternions @ quaternions[0] + 1e-12)[:, None]
    q = q.sum(0)
    return q / np.linalg.norm(q)


def mix(d, frames, rules, walk):
    """Puxa alguns ossos para a média do próprio clip, para a da caminhada ou para o repouso."""
    for names, towards, keep in rules:
        for i, bone in enumerate(d.names):
            if not bone.lower().startswith(names):
                continue
            if towards == "upright":
                ref = np.array([0.0, 0.0, 0.0, 1.0])
            else:
                ref = average(np.array([q[i] for _, q in (walk if towards == "walk" else frames)]))
            for _, q in frames:
                mine = q[i] * (1.0 if q[i] @ ref >= 0 else -1.0)
                mixed = ref + (mine - ref) * keep
                q[i] = mixed / np.linalg.norm(mixed)


def tucked(d, frames, keep, down=1.0):
    """Braços mais junto do corpo; `down` abaixo de 1 também os deixa cair, tirando-os da frente."""
    out = []
    for frame in frames:
        pose(d, frame)
        for side, sign in (("l", 1.0), ("r", -1.0)):
            for bone, child in (("upperarm", "lowerarm"), ("lowerarm", "hand")):
                way = unit(d.at(f"{child}_{side}") - d.at(f"{bone}_{side}"))
                way[1] *= down
                # Nunca para dentro do tronco.
                way[0] = sign * max(sign * way[0] * keep, 0.12 if bone == "upperarm" else 0.02)
                d.aim(f"{bone}_{side}", way, f"{child}_{side}")
        out.append((frame[0], np.array([quaternion(m) for m in d.own])))
    return out


def replant(d, frames, source, stride=1.0, width=1.0, hips=0.0, bounce=1.0, stand=None):
    """Refaz as pernas até os tornozelos do original, mudados, com os joelhos para a frente."""
    feet = ("foot_l", "foot_r")
    ankles, turns = [], []
    for frame in source:
        pose(d, frame)
        ankles.append([d.at(f) for f in feet])
        turns.append([d.whole(d.i(f))[0] for f in feet])
    ankles = np.array(ankles)
    if stand:
        half, apart = stand
        rest = np.array([d.head[d.i(f)] for f in feet])
        rest[:, 0] = [half, -half]
        rest[:, 1] += [-apart, apart]
        ankles = np.broadcast_to(rest, ankles.shape).copy()
        turns = [[np.eye(3), np.eye(3)]] * len(source)
    else:
        middle = ankles[..., 1].mean()
        ankles[..., 1] = middle + (ankles[..., 1] - middle) * stride
        ankles[..., 0] *= width
    leg = sum(np.linalg.norm(d.head[d.i(a)] - d.head[d.i(b)]) for a, b in (("calf_l", "thigh_l"), ("foot_l", "calf_l")))
    middle_z = np.mean([root[2] for root, _ in frames])
    heights = [middle_z + (root[2] - middle_z) * bounce + hips for root, _ in frames]
    wanted, limit = [], []
    for f, frame in enumerate(frames):
        pose(d, frame)
        top = heights[f]
        for k, side in enumerate("lr"):
            hip = d.at(f"thigh_{side}")
            flat = np.linalg.norm((ankles[f, k] - hip)[:2])
            top = min(top, ankles[f, k, 2] + np.sqrt(max((0.99 * leg) ** 2 - flat**2, 0.0)) - (hip[2] - frame[0][2]))
        wanted.append(heights[f])
        limit.append(top)
    # Onde a perna não alcança, o quadril desce, sem tranco.
    drop = np.array(wanted) - np.array(limit)
    drop = ndimage.gaussian_filter1d(ndimage.maximum_filter1d(drop, 5, mode="wrap"), 1.0, mode="wrap", truncate=2.0)
    out = []
    for f, (root, q) in enumerate(frames):
        pose(d, (np.array([root[0], root[1], heights[f] - drop[f]]), q))
        for k, (side, sign) in enumerate((("l", 1.0), ("r", -1.0))):
            d.reach(f"thigh_{side}", f"calf_{side}", f"foot_{side}", ankles[f, k], FRONT + LEFT * sign * 0.1)
            i = d.i(f"foot_{side}")
            above, _ = d.whole(d.parent[i])
            d.own[i] = above.T @ turns[f][k]
        out.append((d.root.copy(), np.array([quaternion(m) for m in d.own])))
    return out


def gestures(d, name, idle):
    """As reações de um colega, por cima da respiração do `parado`: preso, encolhido, assustado, apontando."""
    seconds, _, frames = idle

    def arm(side, goal, pole):
        d.reach(f"upperarm_{side}", f"lowerarm_{side}", f"hand_{side}", d.at("spine_03") + np.array(goal), np.array(pole, float))

    def lean(angle, bow):
        for bone, part in (("spine_01", 0.4), ("spine_02", 0.35), ("spine_03", 0.25)):
            d.spin(bone, LEFT, angle * part)
        d.spin("head", LEFT, bow)

    def stuck():
        lean(6.0 if name == "gabriel" else 0.0, 4.0)
        if name == "gabriel":
            # Parado no meio de digitar.
            arm("l", [0.14, -0.30, -0.22], [1, 0.3, 0])
            arm("r", [-0.14, -0.30, -0.22], [-1, 0.3, 0])
        elif name == "benhur":
            # Braços cruzados.
            arm("l", [-0.13, -0.19, -0.13], [1, -0.2, -0.5])
            arm("r", [0.13, -0.23, -0.10], [-1, -0.2, -0.5])
        else:
            # O gole de café que não termina.
            arm("r", [-0.07, -0.27, 0.06], [-1, 0, -0.6])

    def cower():
        lean(24.0, 16.0)
        arm("l", [0.09, -0.24, 0.02], [1, 0, -1])
        arm("r", [-0.09, -0.24, 0.02], [-1, 0, -1])

    def scared():
        lean(-9.0, -4.0)
        arm("l", [0.19, -0.32, 0.10], [1, 0, -1])
        arm("r", [-0.19, -0.32, 0.10], [-1, 0, -1])

    def point():
        lean(3.0, 0.0)
        arm("r", [-0.14, -0.60, 0.04], [-1, 0, -0.5])

    made = {}
    for clip, gesture in (("preso", stuck), ("encolhido", cower), ("assustado", scared), ("apontando", point)):
        out = []
        for root, q in frames:
            pose(d, (root, q))
            gesture()
            out.append((d.root.copy(), np.array([quaternion(m) for m in d.own])))
        made[clip] = (seconds, 0.0, out)
    return made


def clips(d, chosen=CLIPS):
    """nome -> (segundos da volta, metros da volta, quadros)."""
    ground = min(d.head[d.i("ball_l")][2], d.head[d.i("ball_r")][2])
    made = {}
    walk = retarget(d, CLIPS["andando"])[1]
    for name, source in chosen.items():
        seconds, frames = retarget(d, source)
        how = dict(ADJUST.get(name, {}))
        rules, keep, down = how.pop("mix", []), how.pop("tuck", None), how.pop("down", 1.0)
        if how or rules:
            original = [(root, q.copy()) for root, q in frames]
            mix(d, frames, rules, walk)
            if how:
                frames = replant(d, frames, original, **how)
        if keep is not None:
            frames = tucked(d, frames, keep, down)
        # O ponto mais baixo da bola do pé em toda a volta é o chão.
        lift = ground - positions(d, frames, ("ball_l", "ball_r"))[..., 2].min()
        frames = [(root + [0.0, 0.0, lift], q) for root, q in frames]
        metres = 0.0
        if name in MOVING:
            # A volta começa quando o pé esquerdo toca o chão, como o jogo conta os passos.
            y = positions(d, frames, ("foot_l",))[:, 0, 1]
            start = int(np.argmin(y))
            frames = frames[start:] + frames[:start]
            metres = round(measure(d, seconds, frames), 2)
        print(f"  {name} ({source}): {seconds:.2f} s, {metres:.2f} m por volta")
        made[name] = (seconds, metres, frames)
    return made
