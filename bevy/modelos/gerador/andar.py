"""Os movimentos: giro de cada osso em volta da própria articulação, nos eixos do corpo em repouso.

Eixos do Blender: a pessoa olha para -Y, a esquerda dela é +X e Z é para cima.
"""

import numpy as np

FRONT, LEFT, UP = np.array([0.0, -1.0, 0.0]), np.array([1.0, 0.0, 0.0]), np.array([0.0, 0.0, 1.0])
TAU = 2.0 * np.pi


def unit(v):
    v = np.asarray(v, float)
    return v / max(np.linalg.norm(v), 1e-9)


def turn(axis, degrees):
    """Matriz de giro; positivo pela mão direita."""
    x, y, z = unit(axis)
    a = np.radians(degrees)
    c, s = np.cos(a), np.sin(a)
    k = np.array([[0, -z, y], [z, 0, -x], [-y, x, 0]])
    return np.eye(3) * c + s * k + (1 - c) * np.outer([x, y, z], [x, y, z])


def arc(a, b):
    """O giro mais curto que leva uma direção à outra."""
    a, b = unit(a), unit(b)
    axis = np.cross(a, b)
    if np.linalg.norm(axis) < 1e-8:
        return np.eye(3)
    return turn(axis, np.degrees(np.arctan2(np.linalg.norm(axis), a @ b)))


def quaternion(m):
    w = np.sqrt(max(0.0, 1.0 + m[0, 0] + m[1, 1] + m[2, 2])) / 2
    x = np.copysign(np.sqrt(max(0.0, 1.0 + m[0, 0] - m[1, 1] - m[2, 2])) / 2, m[2, 1] - m[1, 2])
    y = np.copysign(np.sqrt(max(0.0, 1.0 - m[0, 0] + m[1, 1] - m[2, 2])) / 2, m[0, 2] - m[2, 0])
    z = np.copysign(np.sqrt(max(0.0, 1.0 - m[0, 0] - m[1, 1] + m[2, 2])) / 2, m[1, 0] - m[0, 1])
    return np.array([x, y, z, w])


class Doll:
    """O esqueleto numa pose. `bones` é uma lista de (nome, pai, articulação, ponta)."""

    def __init__(self, bones):
        self.names = [b[0] for b in bones]
        self.parent = [b[1] for b in bones]
        self.head = np.array([b[2] for b in bones])
        self.tail = np.array([b[3] for b in bones])
        self.rest()

    def rest(self):
        self.own = [np.eye(3) for _ in self.names]
        self.root = np.zeros(3)

    def i(self, name):
        return self.names.index(name)

    def whole(self, i):
        """Giro e deslocamento acumulados de um osso."""
        if i < 0:
            return np.eye(3), self.root.copy()
        turned, moved = self.whole(self.parent[i])
        return turned @ self.own[i], turned @ (self.head[i] - self.own[i] @ self.head[i]) + moved

    def at(self, name, tail=False):
        i = self.i(name)
        turned, moved = self.whole(i)
        return turned @ (self.tail if tail else self.head)[i] + moved

    def spin(self, name, axis, degrees):
        """Gira mais um pouco, em volta de um eixo do corpo em repouso."""
        i = self.i(name)
        self.own[i] = turn(axis, degrees) @ self.own[i]

    def aim(self, name, way, end=None):
        """Aponta o osso para uma direção do corpo inteiro."""
        i = self.i(name)
        stop = self.head[self.i(end)] if end else self.tail[i]
        above, _ = self.whole(self.parent[i])
        now = above @ self.own[i] @ (stop - self.head[i])
        self.own[i] = above.T @ arc(now, way) @ above @ self.own[i]

    def twist(self, name, degrees, end=None):
        """Torce o osso em volta de si mesmo."""
        i = self.i(name)
        stop = self.head[self.i(end)] if end else self.tail[i]
        self.own[i] = self.own[i] @ turn(stop - self.head[i], degrees)

    def reach(self, first, second, last, goal, pole):
        """Dobra dois ossos para a articulação seguinte chegar a um lugar."""
        a = self.at(first)
        one = np.linalg.norm(self.head[self.i(second)] - self.head[self.i(first)])
        two = np.linalg.norm(self.head[self.i(last)] - self.head[self.i(second)])
        way = np.asarray(goal, float) - a
        far = np.clip(np.linalg.norm(way), 0.05, (one + two) * 0.998)
        way = unit(way)
        along = (one**2 - two**2 + far**2) / (2 * far)
        out = np.asarray(pole, float)
        out = unit(out - way * (out @ way))
        middle = a + way * along + out * np.sqrt(max(one**2 - along**2, 0.0))
        self.aim(first, middle - a, second)
        self.aim(second, a + way * far - self.at(second), last)

    def face(self, name, axis_at_rest, way):
        """Torce a mão ou o pé: leva um eixo dele, em repouso, para uma direção do corpo inteiro."""
        i = self.i(name)
        above, _ = self.whole(self.parent[i])
        now = above @ self.own[i] @ np.asarray(axis_at_rest, float)
        self.own[i] = above.T @ arc(now, way) @ above @ self.own[i]

    def curl(self, side, amounts, thumb=None):
        """Fecha os dedos: graus por junta, do indicador ao mindinho."""
        hand = self.head[self.i(f"hand_{side}")]
        across = unit(self.head[self.i(f"index_01_{side}")] - self.head[self.i(f"pinky_01_{side}")])
        along = unit(self.head[self.i(f"middle_01_{side}")] - hand)
        # Para o lado da palma, nas duas mãos.
        sign = 1.0 if side == "l" else -1.0
        for finger, amount in zip(["index", "middle", "ring", "pinky"], amounts):
            for k in (1, 2, 3):
                self.spin(f"{finger}_0{k}_{side}", across, -sign * amount * (0.8 if k == 1 else 1.0))
        for k in (1, 2, 3):
            self.spin(f"thumb_0{k}_{side}", along, sign * (thumb if thumb is not None else 8.0))


def legs(d, feet, pitch, toes, pole=0.12):
    """As duas pernas até os tornozelos; `pitch` baixa a ponta do pé, `toes` dobra os dedos."""
    for side, sign in (("l", 1.0), ("r", -1.0)):
        k = 0 if side == "l" else 1
        d.reach(f"thigh_{side}", f"calf_{side}", f"foot_{side}", feet[k], FRONT + LEFT * sign * pole)
        i = d.i(f"foot_{side}")
        above, _ = d.whole(d.parent[i])
        # O pé guarda o ângulo com o chão, e não com a canela.
        d.own[i] = above.T @ turn(LEFT, pitch[k]) @ turn(UP, sign * 7.0)
        d.spin(f"ball_{side}", LEFT, -toes[k])


def ankle_path(phase, step, lift, stance, back_lift):
    """Onde está um tornozelo na passada: parado no chão, e depois no ar. Frente positiva."""
    p = phase % 1.0
    if p < stance:
        t = p / stance
        roll = max(0.0, (t - 0.62) / 0.38)
        heel = max(0.0, 1.0 - t / 0.16)
        return step * (0.5 - t), back_lift * roll**1.6, 42.0 * roll**1.5 - 17.0 * heel, 30.0 * roll**1.5
    t = (p - stance) / (1.0 - stance)
    ease = t * t * (3.0 - 2.0 * t)
    high = back_lift * (1.0 - t) ** 2 + lift * np.sin(np.pi * t) ** 1.3
    return step * (ease - 0.5), high, 42.0 * (1.0 - t) ** 2 - 17.0 * t**3, 30.0 * (1.0 - min(t * 3.0, 1.0))


def hang(d, side, forward, out, elbow, curl=(14, 18, 22, 25)):
    """Braço caído, com o balanço para a frente em graus."""
    sign = 1.0 if side == "l" else -1.0
    a = np.radians(forward)
    way = -UP * np.cos(a) + FRONT * np.sin(a) + LEFT * sign * out
    d.aim(f"upperarm_{side}", way, f"lowerarm_{side}")
    b = np.radians(forward + elbow)
    d.aim(f"lowerarm_{side}", -UP * np.cos(b) + FRONT * np.sin(b) + LEFT * sign * out * 0.35, f"hand_{side}")
    d.twist(f"lowerarm_{side}", sign * 12.0, f"hand_{side}")
    d.curl(side, curl)


def hold(d, side, goal, pole, palm, way, curl, thumb=14.0):
    """A mão num lugar, com a palma e os dedos virados para onde se pede."""
    sign = 1.0 if side == "l" else -1.0
    d.reach(f"upperarm_{side}", f"lowerarm_{side}", f"hand_{side}", goal, pole)
    hand = d.i(f"hand_{side}")
    along = unit(d.head[d.i(f"middle_01_{side}")] - d.head[hand])
    across = unit(d.head[d.i(f"index_01_{side}")] - d.head[d.i(f"pinky_01_{side}")])
    out_of_palm = unit(np.cross(along, across)) * sign
    above, _ = d.whole(d.parent[hand])
    rest = np.stack([along, unit(np.cross(out_of_palm, along)), out_of_palm], 1)
    z = unit(palm)
    x = unit(np.asarray(way, float) - z * (np.asarray(way, float) @ z))
    d.own[hand] = above.T @ np.stack([x, np.cross(z, x), z], 1) @ rest.T
    d.curl(side, curl, thumb)


FRAMES = 32


def cycle(d, count, build):
    clip = []
    for f in range(count):
        d.rest()
        build(f / count)
        clip.append((d.root.copy(), np.array([quaternion(m) for m in d.own])))
    return clip


def slide(d, clip, metres, stance):
    """Quanto o tornozelo esquerdo sai do lugar enquanto o pé está inteiro no chão, com a pessoa andando `metres` por volta."""
    places = []
    for f, (root, quaternions) in enumerate(clip):
        phase = f / len(clip)
        if not stance * 0.2 <= phase <= stance * 0.6:
            continue
        d.rest()
        d.root[:] = root
        for i, (x, y, z, w) in enumerate(quaternions):
            d.own[i] = turn([x, y, z], np.degrees(2 * np.arctan2(np.linalg.norm([x, y, z]), w))) if abs(w) < 1 - 1e-12 else np.eye(3)
        places.append(d.at("foot_l") + FRONT * metres * phase)
    return np.ptp(np.array(places), axis=0).max()


def clips(name, d):
    """Os movimentos de cada personagem. Uma volta tem dois passos, começando no pé esquerdo."""
    stand = [d.head[d.i("foot_l")].copy(), d.head[d.i("foot_r")].copy()]
    chest = d.head[d.i("spine_03")]
    is_monster = name == "monstro"
    is_heavy = name in ("daniel", "monstro")

    def trunk(lean, sway=0.0, twist=0.0, bow=0.0):
        for bone, part in (("spine_01", 0.4), ("spine_02", 0.35), ("spine_03", 0.25)):
            d.spin(bone, LEFT, lean * part)
            d.spin(bone, FRONT, sway * part)
            d.spin(bone, UP, twist * part)
        d.spin("neck_01", LEFT, bow * 0.5)
        d.spin("head", LEFT, bow * 0.5)

    def phone_or_mug(t, bounce=0.0):
        """A mão direita: o celular do Daniel ou a caneca do Michel."""
        shift = np.array([0.0, 0.0, 0.006 * np.sin(TAU * t) + bounce])
        if is_monster:
            goal = chest + shift + [-0.24, -0.40, 0.02]
            hold(d, "r", goal, -UP * 0.6 - LEFT, [0.35, 0.75, 0.35], [0.15, -0.35, 1.0], (17, 20, 24, 28), 20.0)
        elif is_heavy:
            goal = chest + shift + [-0.17, -0.42, -0.06]
            hold(d, "r", goal, -UP - LEFT * 0.7, [0.30, 0.75, 0.50], [0.30, -0.55, 0.80], (16, 19, 22, 25), 16.0)
        else:
            goal = chest + shift + [-0.13, -0.33, -0.06]
            hold(d, "r", goal, -UP - LEFT * 0.6, [0.95, 0.1, 0.0], [0.15, -1.0, 0.12], (27, 36, 42, 46), -10.0)

    def idle(t):
        breath = np.sin(TAU * t)
        slow = np.sin(TAU * t + 1.0)
        d.root[:] = [0.012 * slow, 0.0, -0.012 - 0.003 * breath]
        if is_monster:
            d.root[2] -= 0.05
            jerk = 6.0 * bump(t - 0.62, 0.03) - 5.0 * bump(t - 0.67, 0.02)
            trunk(17.0 + 1.6 * breath, 4.0 * slow, 5.0, -10.0)
            d.spin("head", FRONT, 17.0 + 4.0 * slow + jerk)
            d.spin("head", UP, 6.0 * np.sin(TAU * t + 2.0) - jerk)
            hang(d, "l", 6.0 + 2.0 * slow, 0.14, 14.0, (22, 12, 26, 18))
        else:
            trunk(-3.0 if is_heavy else 1.0 + 0.8 * breath, 1.0 * slow, 2.0 * slow, 9.0 if is_heavy else 3.0)
            d.spin("head", UP, 4.0 * np.sin(TAU * t + 0.4))
            hang(d, "l", 3.0 + slow, 0.26 if is_heavy else 0.13, 14.0)
        for side, sign in (("l", 1), ("r", -1)):
            d.spin(f"clavicle_{side}", FRONT, sign * -(1.2 * breath + 1.0))
        phone_or_mug(t)
        wide = 0.02 if is_heavy else 0.0
        feet = [stand[0] + [wide, -0.03, 0.0], stand[1] + [-wide, 0.05, 0.0]]
        legs(d, feet, (0, 0), (0, 0))

    def bump(x, wide):
        return np.exp(-((x / wide) ** 2))

    def walk(t):
        step = 0.62
        swing = np.cos(TAU * t)
        # O corpo sobe quando a perna passa, e cai para o lado do pé que apoia.
        side = np.sin(TAU * t)
        weight = 1.6 if is_heavy else 1.0
        d.root[:] = [
            0.022 * weight * side,
            0.0,
            -0.034 - 0.017 * np.cos(2 * TAU * t) - (0.05 if is_monster else 0.0),
        ]
        d.spin("pelvis", UP, -5.0 * swing)
        d.spin("pelvis", FRONT, 2.6 * weight * side)
        if is_monster:
            trunk(18.0 + 3.0 * np.cos(2 * TAU * t), 9.0 * side, 9.0 * swing, -11.0)
            d.spin("head", FRONT, 15.0 - 7.0 * side)
            hang(d, "l", 8.0 - 13.0 * swing, 0.15, 12.0 + 8.0 * side, (20, 12, 26, 16))
        else:
            trunk(2.0 if is_heavy else 4.0, -2.2 * weight * side, 8.0 * swing, 4.0 if is_heavy else 1.0)
            hang(d, "l", 2.0 - 22.0 * swing, 0.24 if is_heavy else 0.13, 18.0 - 8.0 * swing)
        phone_or_mug(t, 0.008 * np.cos(2 * TAU * t))
        feet, pitch, toes = [], [], []
        for k, phase in enumerate((t, t + 0.5)):
            drags = is_monster and k == 1
            y, z, p, b = ankle_path(phase, step * 2 * 0.62, 0.035 if drags else 0.075, 0.62, 0.055)
            narrow = 0.55 if not is_heavy else 0.85
            feet.append(np.array([stand[k][0] * narrow, stand[k][1] - y - 0.02, stand[k][2] + z]))
            pitch.append(p)
            toes.append(b)
        legs(d, feet, pitch, toes)

    def run(t):
        swing = np.cos(TAU * t + 0.35)
        side = np.sin(TAU * t + 0.35)
        air = np.cos(2 * TAU * t - 1.0)
        d.root[:] = [0.015 * side, 0.0, -0.075 + (0.028 if is_heavy else 0.036) * -air]
        d.spin("pelvis", UP, -9.0 * swing)
        d.spin("pelvis", LEFT, 5.0)
        if is_monster:
            trunk(24.0 + 3.0 * air, 6.0 * side, 9.0 * swing, -26.0)
            d.spin("head", FRONT, 12.0 - 8.0 * side)
            goal = chest + [0.25 + 0.02 * side, -0.66, 0.16 + 0.04 * air]
            hold(d, "l", goal, LEFT - UP * 0.4, [-0.1, -0.35, -1.0], [-0.12, -1.0, 0.30], (20, 12, 16, 22), -6.0)
            goal = chest + [-0.30, -0.44, -0.08 - 0.03 * air]
            hold(d, "r", goal, -UP * 0.6 - LEFT, [0.35, 0.75, 0.35], [0.15, -0.35, 1.0], (17, 20, 24, 28), 20.0)
        else:
            trunk(9.0 if is_heavy else 12.0, -2.5 * side, 14.0 * swing, -7.0)
            hang(d, "l", -8.0 - 38.0 * swing, 0.26 if is_heavy else 0.16, 82.0 - 14.0 * swing, (42, 46, 50, 52))
            hang(d, "r", -8.0 + 38.0 * swing, 0.26 if is_heavy else 0.16, 82.0 + 14.0 * swing, (38, 42, 46, 48))
        feet, pitch, toes = [], [], []
        for k, phase in enumerate((t, t + 0.5)):
            y, z, p, b = ankle_path(phase, 0.72, 0.21 if is_heavy else 0.27, 0.36, 0.13)
            feet.append(np.array([stand[k][0] * 0.6, stand[k][1] - y - 0.03, stand[k][2] + z]))
            pitch.append(p * 1.15)
            toes.append(b)
        legs(d, feet, pitch, toes)

    def grab(t):
        """Só o monstro: chegou, com a mão livre no rosto de quem olha."""
        shake = np.sin(TAU * t * 3.0)
        d.root[:] = [0.0, 0.0, -0.05]
        trunk(19.0 + 2.0 * np.sin(TAU * t), 3.0 * shake, 6.0, -12.0)
        d.spin("head", FRONT, 20.0 + 5.0 * np.sin(TAU * t) + 1.5 * shake)
        goal = chest + [0.20, -0.62, 0.17 + 0.01 * shake]
        hold(d, "l", goal, LEFT - UP * 0.4, [-0.1, -0.7, -0.7], [-0.10, -0.75, 0.75], (24, 14, 18, 26), -8.0)
        phone_or_mug(t)
        legs(d, [stand[0] + [0.02, -0.12, 0.0], stand[1] + [-0.02, 0.12, 0.0]], (0, 0), (0, 0))

    made = {"parado": cycle(d, 64, idle), "andando": cycle(d, FRAMES, walk), "correndo": cycle(d, FRAMES, run)}
    for clip, (metres, stance) in {"andando": (1.24, 0.62), "correndo": (2.0, 0.36)}.items():
        slides = slide(d, made[clip], metres, stance)
        print(f"  {clip}: o pé no chão escorrega até {slides * 1000:.0f} mm")
        assert slides < 0.03, clip
    if is_monster:
        made["agarrando"] = cycle(d, FRAMES, grab)
    return made
