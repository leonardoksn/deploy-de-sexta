# As poses do vilão, para as duas formas do corpo dele. Lê ../vilao.glb, que o personagem.py acabou de montar:
#   blender -b --factory-startup --python-exit-code 1 -P personagem.py -- demonio
#   blender -b --factory-startup --python-exit-code 1 -P demonio.py -- 2     # grava ../vilao_2.glb
#   blender -b --factory-startup --python-exit-code 1 -P demonio.py -- 1     # regrava ../vilao.glb; por isso vem por último
# O corpo de cada forma está em corpo_1.py e corpo_2.py. As duas têm os mesmos ossos e os mesmos nomes de animação: é o jogo,
# em etapas.rs, que troca um arquivo pelo outro. Os nomes dos clips são os que `clip_of`, no personagens.rs, pede; os
# tempos são os quadros de cada `make`.
import math
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import bpy
import numpy as np
from mathutils import Matrix, Quaternion, Vector as V
from mathutils.bvhtree import BVHTree

from vilao_base import *

FORM = int(sys.argv[sys.argv.index('--') + 1]) if '--' in sys.argv else 1
if FORM == 1:
    from corpo_1 import HELD_AT, HEMS, HUNG, LEG, LONG, REST, SKIRT, SPOTS, body, run, still, walk
else:
    from corpo_2 import NEW_BALL, OLD_BALL, TIPS, HELD_AT, HEMS, HUNG, LEG, LONG, REST, SKIRT, SPOTS, body, run, still, walk
target = os.path.join(os.path.dirname(source), 'vilao.glb' if FORM == 1 else 'vilao_2.glb')
body.data.calc_loop_triangles()
print('TRIANGULOS', *('%s %d' % (m.name, sum(t.material_index == i for t in body.data.loop_triangles)) for i, m in enumerate(body.data.materials)))

# ---------------------------------------------------------------- poses

X, Y, Z = V((1, 0, 0)), V((0, 1, 0)), V((0, 0, 1))
FLESH = [v.index for v in body.data.vertices]
CLOTHS = {i for i, m in enumerate(body.data.materials) if m.name.startswith('manto')}
cloth_verts = {i for p in body.data.polygons if p.material_index in CLOTHS for i in p.vertices}
FLESH = np.array([i for i in FLESH if i not in cloth_verts])
part = {g.index: g.name for g in body.vertex_groups}
heaviest = [part[max(v.groups, key=lambda g: g.weight).group] if v.groups else '' for v in body.data.vertices]
LEGS = np.array([i for i in FLESH if heaviest[i].startswith(('calf', 'foot', 'ball', 'thigh'))])
# Na forma 2 as garras não contam: compridas, elas segurariam o corpo no ar.
LIGHT = ('head', 'neck') if FORM == 1 else ('head', 'neck', 'hand', 'index', 'middle', 'ring', 'thumb', 'lowerarm')
TRUNK = np.array([i for i in FLESH if not heaviest[i].startswith(LIGHT)])
CAPE = [tuple(p.vertices) for p in body.data.polygons if p.material_index == 1][:2 * COLUMNS * ROWS]
low_legs = set(LEGS.tolist())
SHINS = [tuple(p.vertices) for p in body.data.polygons
         if p.material_index == 0 and all(i in low_legs and not heaviest[i].startswith('thigh') for i in p.vertices)]


def shown():
    data = body.evaluated_get(bpy.context.evaluated_depsgraph_get()).data
    at = np.empty(len(data.vertices) * 3, np.float32)
    data.vertices.foreach_get('co', at)
    return at.reshape(-1, 3)


def arms(left, right, follow=0.0):
    for s, (upper, fore) in (('l', left), ('r', right)):
        aim(f'upperarm_{s}', f'lowerarm_{s}', upper, follow)
        aim(f'lowerarm_{s}', f'hand_{s}', fore, follow)


def both_arms(upper, fore):
    return [((sign * upper[0], *upper[1:]), (sign * fore[0], *fore[1:])) for _, sign in SIDES]


for n in HUMAN:
    pose[n].matrix_basis = still[0][n]
update()
FLAT = {s: pose[f'foot_{s}'].matrix.to_quaternion() for s, _ in SIDES}
AHEAD = {n: arm.data.bones[n].matrix_local.to_quaternion() for n in ('neck_01', 'head')}
OPEN = both_arms((.50, -.04, -.86), (.40, .26, -.88)) if FORM == 1 else both_arms((.53, -.15, -.83), (.39, .49, -.78))
HANG = both_arms((.24, -.02, -.97), (.16, .22, -.96))

# Uma pose chave. `hip` é quanto a cintura sai do lugar; `lean`, `twist` e `roll` inclinam o tronco para a frente, para a
# esquerda e de lado; `tip` inclina a cabeça para um ombro; `arch` curva só as costas; `yaw` vira o corpo todo menos o rosto, que olha para `nod` (baixo) e
# `look` (esquerda) medidos no mundo. `lf` e `rf` são os tornozelos: lado, frente, altura e quanto o bico desce.
# Os braços são duas direções ou, com três, onde a mão está e para onde vai o cotovelo. O resto é do manto: `flare`, quanto
# abre; `trail`, quanto o ar o leva para trás; `sweep`, para onde vai o que sobra no chão; `lay`, a que altura. `dig` é quanto as garras entram no chão;
# `lg` e `rg`, quanto cada mão se fecha ou, abaixo de zero, se abre.
BASE = dict(hip=(0, 0, 0), lean=0, twist=0, roll=0, arch=0, yaw=0, nod=7, look=0, tip=0, la=OPEN[0], ra=OPEN[1],
            lf=(-.20, 0, .13, 0), rf=(.20, 0, .13, 0), lk=(-.12, 1, 0), rk=(.12, 1, 0), ground=0, dig=0, lg=0, rg=0,
            flare=.20, trail=0, sweep=(.25, -.97), lay=.02)


def at_hand(name, spot, pole):
    return ('mao', name, V(spot), V(pole))


def hock_of(s, ankle, tilt):
    """O jarrete da forma 2 para a pata pisar onde pisaria o pé da forma 1, e quanto a canela de baixo inclina com ele."""
    sign = -1 if s == 'l' else 1
    ball = ankle + Quaternion(X, -math.radians(tilt)) @ OLD_BALL[s] + V((sign * .05, 0, REST[f'ball_{s}'].z - .057))
    leans = tilt * (.55 + .45 * min(1, max(0, (abs(tilt) - 45) / 45)))
    return ball - Quaternion(X, -math.radians(leans)) @ NEW_BALL[s], leans


def fingers(s, grip):
    """Fecha a mão, com `grip` até 1, ou abre os dedos em leque, até -1."""
    hand = pose[f'hand_{s}'].head.copy()
    for i, finger in enumerate(('index', 'middle', 'ring', 'thumb') if grip else ()):
        a, b, c = (pose[f'{finger}_0{n}_{s}'].head.copy() for n in (1, 2, 3))
        axis = (b - a).cross(c - b)
        if axis.length < 1e-6:
            continue
        axis.normalize()
        for n, share in ((1, 26), (2, 34), (3, 30)):
            turn(f'{finger}_0{n}_{s}', axis, share * (grip if grip > 0 else grip * .55))
        if grip < 0 and finger != 'thumb':
            turn(f'{finger}_01_{s}', axis.cross((a - hand).normalized()).normalized(), (i - 1) * 15 * grip * (1 if s == 'r' else -1))


def palms_up(dig=0):
    """Na forma 2, a mão que entraria no chão dobra o punho até as garras ficarem em cima dele, ou `dig` metros dentro."""
    for s, _ in SIDES if FORM == 2 else ():
        bone = pose[f'hand_{s}']
        for _ in range(40):
            at = bone.matrix @ arm.data.bones[bone.name].matrix_local.inverted()
            tips = [at @ tip for tip in TIPS[s]]
            low = min(tips, key=lambda t: t.z)
            if low.z >= .015 - dig:
                break
            way = low - bone.head
            axis = V((way.y, -way.x, 0))
            if axis.length < 1e-4 or way.z > -.02:
                break
            turn(bone.name, axis.normalized(), 3)


def body_of(k):
    """O tronco, a cabeça e as pernas de uma pose; os braços vêm depois."""
    for n in HUMAN:
        pose[n].matrix_basis = still[0][n]
    update()
    hips = pose['pelvis']
    hips.matrix = Matrix.Translation(V((k['hip'][0], k['hip'][1], k['hip'][2] * LEG))) @ hips.matrix
    update()
    heading = Quaternion(Z, math.radians(k['yaw']))
    turn('pelvis', X, -k['lean'] * .5)
    turn('pelvis', Y, k['roll'] * .5)
    turn('pelvis', Z, k['yaw'])
    across = heading @ X
    for bone in ('spine_01', 'spine_02', 'spine_03'):
        turn(bone, across, -(k['lean'] * .5 + k['arch']) / 3)
        turn(bone, Z, k['twist'] / 3)
        turn(bone, Y, k['roll'] / 6)
    gaze = Quaternion(Z, math.radians(k['look'])) @ Quaternion(Y, math.radians(k['tip'])) @ Quaternion(X, -math.radians(k['nod']))
    for bone, share in (('neck_01', .5), ('head', 1)):
        now = pose[bone].matrix.to_quaternion()
        spin(bone, now.slerp(gaze @ AHEAD[bone], share) @ now.inverted())
    for s, foot, knee in (('l', k['lf'], k['lk']), ('r', k['rf'], k['rk'])):
        goal, tilt = V(foot[:3]), foot[3]
        if FORM == 2:
            goal, tilt = hock_of(s, goal, tilt)
        bend(f'thigh_{s}', f'calf_{s}', f'foot_{s}', heading @ goal, heading @ V(knee))
        now = pose[f'foot_{s}'].matrix.to_quaternion()
        spin(f'foot_{s}', heading @ Quaternion(X, -math.radians(tilt)) @ FLAT[s] @ now.inverted())
        if FORM == 2:
            turn(f'ball_{s}', heading @ X, tilt - foot[3])


def key(like=None, **changes):
    """Uma pose, a partir de outra. A mão num ponto vira as direções que a levam até lá."""
    k = {**(like or BASE), **changes}
    if any(k[a][0] == 'mao' for a in ('la', 'ra')):
        body_of(k)
        if k['ground']:
            sink(k)
            body_of(k)
        for a, s in (('la', 'l'), ('ra', 'r')):
            if k[a][0] != 'mao':
                continue
            bend(f'upperarm_{s}', f'lowerarm_{s}', f'hand_{s}', k[a][2], k[a][3])
            joints = [pose[f'{n}_{s}'].head.copy() for n in ('upperarm', 'lowerarm', 'hand')]
            k[a] = tuple(tuple((q - p).normalized()) for p, q in zip(joints, joints[1:]))
    return k


def sink(k):
    """Encosta o corpo no chão."""
    low = shown()[TRUNK, 2].min()
    k['hip'] = (k['hip'][0], k['hip'][1], k['hip'][2] - low * k['ground'] / LEG)


def mix(a, b, t):
    t = t * t * (3 - 2 * t)
    k = {}
    for name, p in a.items():
        q = b[name]
        if name in ('la', 'ra'):
            k[name] = tuple(tuple(V(u).normalized().lerp(V(w).normalized(), t)) for u, w in zip(p, q))
        elif isinstance(p, tuple):
            k[name] = tuple(u + (w - u) * t for u, w in zip(p, q))
        else:
            k[name] = p + (q - p) * t
    return k


def wrist(s):
    return pose[f'lowerarm_{s}'].head.lerp(pose[f'hand_{s}'].head, HELD_AT)


SHIN_VERTS = np.array([i for i in LEGS if heaviest[i].startswith('calf')])
HOOF_VERTS = {s: np.array([i for i in LEGS if heaviest[i] in (f'foot_{s}', f'ball_{s}')]) for s, _ in SIDES}


def knees_up(k):
    """Na forma 2, de joelhos, a canela é que encosta no chão, e não some nele."""
    low = shown()[SHIN_VERTS, 2].min()
    if FORM == 2 and low < 0:
        k['hip'] = (k['hip'][0], k['hip'][1], k['hip'][2] - low / LEG)
        body_of(k)


def hooves_up():
    """Na forma 2, a pata que entraria no chão sobe até pisar nele, com o mesmo giro."""
    for s, _ in SIDES if FORM == 2 else ():
        low = shown()[HOOF_VERTS[s], 2].min()
        if low > -.005:
            continue
        ends = [pose[f'{n}_{s}'] for n in ('foot', 'ball')]
        was = [bone.matrix.to_quaternion() for bone in ends]
        hip, knee, foot = (pose[f'{n}_{s}'].head.copy() for n in ('thigh', 'calf', 'foot'))
        bend(f'thigh_{s}', f'calf_{s}', f'foot_{s}', foot - V((0, 0, low)), knee - (hip + foot) / 2)
        for bone, q in zip(ends, was):
            spin(bone.name, q @ bone.matrix.to_quaternion().inverted())


def taken(cloth):
    """A pose de agora e o que o manto precisa saber dela."""
    hooves_up()
    for s, _ in SIDES:
        fingers(s, cloth[f'{s}g'])
    palms_up(cloth['dig'])
    hips = pose['pelvis'].matrix @ arm.data.bones['pelvis'].matrix_local.inverted()
    tops = {name: hips @ top for name, top in HUNG.items()}
    for s, _ in SIDES:
        tops[f'manto_frente_{s}'] = wrist(s)
    return {n: pose[n].matrix_basis.copy() for n in HUMAN}, tops, cloth, shown()[LEGS]


def keyed(timeline):
    """Os quadros de uma lista de (quadro, pose)."""
    frames = []
    for i in range(timeline[-1][0] + 1):
        for (start, a), (end, b) in zip(timeline, timeline[1:]):
            if i <= end:
                break
        k = mix(a, b, min(1, max(0, (i - start) / max(end - start, 1))))
        for _ in range(2 if k['ground'] > .01 else 1):
            body_of(k)
            if k['ground'] <= .01:
                knees_up(k)
            arms(k['la'], k['ra'])
            if k['ground'] > .01:
                sink(k)
        frames.append(taken(k))
    return frames


def gait(frames, shape, **cloth):
    """Os quadros de um andar que já existe, com o que `shape` muda."""
    done = []
    for frame in frames:
        for n in HUMAN:
            pose[n].matrix_basis = frame[n]
        update()
        shape()
        done.append(taken({**BASE, **cloth}))
    return done


def drape(frames, loops, clear):
    """Onde o pano está em cada quadro. A barra segue a ponta de cima com atraso, e o meio com menos; o que passa do
    comprimento dele fica no chão. Com `clear`, ele não entra nas pernas."""
    count = len(frames)
    laps = count - 1 if loops else count

    def earlier(i, lag):
        return frames[(i - lag) % laps if loops else max(0, i - lag)]

    hems = []
    for i, (_, tops, k, _) in enumerate(frames):
        spots = {f'manto_pulso_{s}': tops[f'manto_frente_{s}'] for s, _ in SIDES}
        for name in HEMS:
            top, sign = tops[name], {'l': -1, 'r': 1}.get(name[-1], 0) if name != 'manto_costas' else 0
            if name.startswith('manto_frente'):
                long, out = LONG, V((sign * k['flare'], -.10 - k['trail'] * .5, 0))
            elif sign:
                long, out = SKIRT, V((sign * (.22 + k['flare']), -.24 - k['trail'] * .85, 0))
            else:
                long, out = SKIRT, V((0, -.30 - k['trail'], 0))
            out *= LEG
            # erguida pelo ar, a barra não estica
            out *= min(1, .96 * long / out.length)
            drop = min(math.sqrt(long * long - out.length_squared), max(.01, top.z - k['lay']))
            slack = max(0, long - math.hypot(out.length, drop))
            sweep = V((k['sweep'][0] * sign, k['sweep'][1], 0))
            first = long - slack
            for spot, share, lag in ((half_way(name), .5, 1), (name, 1, 3)):
                late = earlier(i, lag)[1][name]
                from_top = V((late.x, late.y, top.z))
                far = long * share
                p = from_top + (out - Z * drop) * min(1, far / first) + sweep * max(0, far - first)
                p.z = max(p.z, k['lay'])
                spots[spot] = p
        hems.append(spots)
    if clear:
        # O calcanhar de trás empurra o pano, um pouco antes e um pouco depois de chegar lá.
        for name in HEMS:
            if name.startswith('manto_frente'):
                continue
            for spot in (half_way(name), name):
                side = {'l': -1, 'r': 1}.get(name[-1], 0) if name != 'manto_costas' else 0
                limits = []
                for i, (_, _, _, legs) in enumerate(frames):
                    near = np.abs(legs[:, 2] - hems[i][spot].z) < .24
                    if side:
                        near &= legs[:, 0] * side > -.02
                    limits.append(legs[near, 1].min() - .09 if near.any() else 9)
                for i in range(count):
                    around = [(i + d) % laps if loops else min(count - 1, max(0, i + d)) for d in range(-3, 4)]
                    limit = min(limits[a] + .035 * abs(d) for a, d in zip(around, range(-3, 4)))
                    hems[i][spot].y = min(hems[i][spot].y, limit)
    return hems


def swell(i, start, top, end, last):
    """De 0 a 1 entre `start` e `top`, e de volta a 0 entre `end` e `last`."""
    up = min(1, max(0, (i - start) / max(top - start, 1)))
    down = min(1, max(0, (last - i) / max(last - end, 1)))
    t = min(up, down)
    return t * t * (3 - 2 * t)


# De que quadro a que quadro do corte o casulo tem de esconder tudo: a troca é no 36, e o jogo mostra uma pose a cada 2,5.
SEALED = (33, 39)
# O casulo tem as medidas da forma 1; o `etapas.rs` começa a forma 2 do tamanho dela.
BIG = 1 if FORM == 1 else 3.10 / 2.38
# A fileira em que o rasgo começa.
TEAR_AT = 4
COCOON = {i for i, m in enumerate(body.data.materials) if m.name == 'manto_casulo'}
COVERED = np.array(sorted({i for p in body.data.polygons if p.material_index not in COCOON for i in p.vertices}))


def around(i):
    """Onde está cada fileira do casulo. Sai das costas, fecha na frente e se mexe por dentro. O rasgo é um só: começa no
    peito, cresce para cima e para baixo sem voltar, e é por ele que o corpo sai. O que sobra cai, fica no chão e some atrás."""
    spots = {}
    behind = swell(i, 46, 66, 999, 1000)
    for row in range(FOLDS):
        # arredondado, para as costas não fazerem quina na fileira em que ele começa
        far = math.hypot(row - TEAR_AT, 1.3) - 1.3
        there = swell(i, 3, 15, 999, 1000) * (1 - .99 * swell(i, 80, 90, 999, 1000))
        shut = swell(i, 7 + row * .4, 26 + row * .5, 999, 1000)
        high = row / (FOLDS - 1)
        pushed = swell(i, 24, 30, 42, 50) * high
        back = hinge(row)
        # os dois lados se mexem juntos: assim a costura não abre antes da hora
        back.x += .08 * math.sin(i * .62 + row * .5) * pushed
        back.y += .04 * math.sin(i * .83 + row * .8) * pushed - .30 * behind * high
        shoves = swell(i, 24, 28, 42, 48)
        ahead = 1 + .16 * shoves * math.exp(-(row - 4 - 2 * math.sin(i * .7)) ** 2 / 3)
        for s, sign in SIDES:
            # os empurrões de dentro correm pelo pano, cada lado no seu tempo; para o lado, para a costura não abrir
            wide = 1 + .46 * shoves * math.exp(-(row - 4 - 3.4 * math.sin(i * .62 + 2.2 * (s == 'l'))) ** 2 / 2.5)
            # a metade esquerda cai para o lado, onde se vê de frente: o topo desaba primeiro, e mais para fora
            aside = swell(i, 50, 70, 999, 1000) * (s == 'l')
            begins = 56 + (FOLDS - row) * 1.6 if s == 'l' else 56 + (FOLDS - row) * .5
            fallen = swell(i, begins, begins + 18, 999, 1000)
            spot = back + V((sign * (.30 + .32 * high) * aside, .65 * aside + .10 * math.sin(row * 2.3) * aside, 0))
            spot.z = back.z * (1 - .94 * fallen) + .30 * behind * high * (1 - fallen)
            # um lado cede antes do outro, e as fileiras não cedem por igual
            late = 39 + far * 2 + 1.6 * (s == 'l') + .8 * ((row * 5 + (s == 'l')) % 3)
            torn = swell(i, late, late + 16, 999, 1000)
            size = max(there / SMALL, .01) * BIG
            spots[fold_name(s, row)] = spot * BIG, -sign * math.radians(100 * (1 - shut) + 112 * torn), V((size * wide, size, size * ahead))
    return spots


def tuck(hems):
    """No corte, a barra do manto se recolhe para dentro do casulo."""
    for i, spots in enumerate(hems):
        share = swell(i, 14, 28, 40, 54)
        for spot in spots.values():
            middle = V((0, .02 * BIG, spot.z))
            out = spot - middle
            if out.length > .27 * BIG:
                spot.xy = spot.lerp(middle + out.normalized() * .27 * BIG, share).xy


def sealed(name, i, at):
    """Confere que nada dele sai do casulo. Com DEMONIO_CORPO, só grava onde o corpo está, para o casulo.py."""
    if 'DEMONIO_CORPO' in os.environ:
        if i == 36:
            np.save(os.environ['DEMONIO_CORPO'], at[COVERED] / BIG)
        return
    solid = BVHTree.FromPolygons([V(p) for p in at], [tuple(p.vertices) for p in body.data.polygons if p.material_index in COCOON])
    middle = V((0, .12, 1.1)) * BIG
    worst, bad, count = 0, 0, 0
    for v in COVERED:
        way = V(at[v]) - middle
        spot = solid.ray_cast(middle, way.normalized())[0]
        # pela barra de baixo não há pano
        if spot and way.length - (spot - middle).length > .005:
            count += 1
            if way.length - (spot - middle).length > worst:
                worst, bad = way.length - (spot - middle).length, v
    print('CASULO %s %d: %d pontos fora, o pior %.3f m (%s)' % (name, i, count, worst, heaviest[bad]))
    assert worst < .03 * BIG, 'o corpo sai do casulo'


def make(name, frames, loops=False, clear=True, step=1.0, grown=None, wrap=None):
    """Grava a animação. `grown` é o tamanho das partes que brotam, por osso e por quadro; `wrap`, onde está o casulo."""
    hems = drape(frames, loops, clear)
    if wrap:
        tuck(hems)
    if name in bpy.data.actions:
        bpy.data.actions.remove(bpy.data.actions[name])
    action = bpy.data.actions.new(name)
    animation.action = action
    before = {}
    boxes, soles, pierced = [], [], []
    wrists = []
    for i, ((bones, _, _, _), spots) in enumerate(zip(frames, hems)):
        frame = 1 + i * step
        for n in HUMAN:
            pose[n].matrix_basis = bones[n]
        for n, spot in spots.items():
            pose[n].matrix_basis = Matrix.Translation(arm.data.bones[n].matrix_local.to_quaternion().inverted() @ (spot - SPOTS[n]))
        for bone in pose:
            bone.rotation_mode = 'QUATERNION'
            q = bone.rotation_quaternion
            if bone.name in before and before[bone.name].dot(q) < 0:
                bone.rotation_quaternion = -q
            before[bone.name] = bone.rotation_quaternion.copy()
            bone.keyframe_insert('rotation_quaternion', frame=frame)
            if bone.name in SPOTS or bone.name == 'pelvis':
                bone.keyframe_insert('location', frame=frame)
        for n, sizes in (grown or {}).items():
            pose[n].scale = sizes[i]
            pose[n].keyframe_insert('scale', frame=frame)
        for n, (spot, yaw, size) in (wrap(i) if wrap else {}).items():
            rest = arm.data.bones[n].matrix_local.to_quaternion()
            pose[n].matrix = Matrix.LocRotScale(spot, Quaternion(Z, yaw) @ rest, size)
            for channel in ('location', 'rotation_quaternion', 'scale'):
                pose[n].keyframe_insert(channel, frame=frame)
        update()
        at = shown()
        if wrap and SEALED[0] <= i <= SEALED[1]:
            sealed(name, i, at)
        boxes.append((np.ptp(at[FLESH, 0]), at[FLESH, 1].max(), at[FLESH, 2].max()))
        wrists.append(max((pose[f'hand_{s}'].head for s, _ in SIDES), key=lambda p: p.y).copy())
        soles.append(at[FLESH, 2].min())
        if name == 'arrancando_lampada' and 30 <= i <= 42:
            print('GARRA quadro %d: %.2f m' % (i, at[FLESH, 2].max()))
        points = [V(p) for p in at]
        crossed = BVHTree.FromPolygons(points, CAPE).overlap(BVHTree.FromPolygons(points, SHINS))
        pierced.append(len({b for _, b in crossed}))
    for n in [*(grown or {}), *(wrap(0) if wrap else {})]:
        pose[n].matrix_basis = Matrix.Identity(4)
    animation.action = None
    track = animation.nla_tracks.new()
    track.name = name
    track.strips.new(name, 1, action)
    track.mute = True
    wide, far, tall = zip(*boxes)
    hand = max(wrists, key=lambda p: p.y)
    print('CLIP %-22s %3d quadros  LARGO %.2f a %.2f  ALTO %.2f a %.2f  FRENTE %.2f  CHAO %.2f a %.2f  FURA %d em %d quadros  PUNHO %.2f %.2f %.2f' % (
        name, len(frames), min(wide), max(wide), min(tall), max(tall), max(far), min(soles), max(soles), max(pierced), sum(p > 0 for p in pierced), *hand))


# ---------------------------------------------------------------- os passos


def stooped(frames, hip, lean, nod, hands, yaw=lambda i: 0, roll=lambda i: 0, toes=lambda i: 0, **cloth):
    """Um andar que já existe com o corpo dobrado para a frente. Os pés ficam onde estavam; `hands(i)` dá o que cada braço
    faz: duas direções, ou `at_hand`. `toes` são os graus em que ele se ergue na ponta das patas."""
    done = []
    for i, frame in enumerate(frames):
        for n in HUMAN:
            pose[n].matrix_basis = frame[n]
        update()
        feet = {}
        for s, _ in SIDES:
            ball = Matrix.Translation(pose[f'ball_{s}'].head)
            feet[s] = ball @ Matrix.Rotation(-math.radians(toes(i)), 4, X) @ ball.inverted() @ pose[f'foot_{s}'].matrix
        spot = hip(i) if callable(hip) else hip
        bow = lean(i) if callable(lean) else lean
        low = nod(i) if callable(nod) else nod
        hips = pose['pelvis']
        hips.matrix = Matrix.Translation(V((spot[0], spot[1], spot[2] * LEG))) @ hips.matrix
        update()
        turn('pelvis', X, -bow * .5)
        for bone in ('spine_01', 'spine_02', 'spine_03'):
            turn(bone, X, -bow * .5 / 3)
            turn(bone, Z, yaw(i) / 3)
            turn(bone, Y, roll(i) / 3)
        for bone, share in (('neck_01', .5), ('head', 1)):
            now = pose[bone].matrix.to_quaternion()
            spin(bone, now.slerp(Quaternion(X, -math.radians(low)) @ AHEAD[bone], share) @ now.inverted())
        for s, sign in SIDES:
            bend(f'thigh_{s}', f'calf_{s}', f'foot_{s}', feet[s].translation, V((sign * .25, 1, 0)))
            now = pose[f'foot_{s}'].matrix.to_quaternion()
            spin(f'foot_{s}', feet[s].to_quaternion() @ now.inverted())
            if toes(i):
                turn(f'ball_{s}', X, toes(i))
        if toes(i):
            # esticado além do que as pernas dão, ele não sai do chão
            low = min(shown()[HOOF_VERTS[s], 2].min() for s, _ in SIDES)
            hips.matrix = Matrix.Translation(V((0, 0, -max(0, low)))) @ hips.matrix
            update()
        for s, way in zip('lr', hands(i)):
            if way[0] == 'mao':
                bend(f'upperarm_{s}', f'lowerarm_{s}', f'hand_{s}', way[2], way[3])
            else:
                aim(f'upperarm_{s}', f'lowerarm_{s}', way[0])
                aim(f'lowerarm_{s}', f'hand_{s}', way[1])
        done.append(taken({**BASE, **{name: v(i) if callable(v) else v for name, v in cloth.items()}}))
    return done


def walking():
    arms(*both_arms((.42, -.06, -.90), (.34, .22, -.91)), .30)


def running():
    arms(*both_arms((.62, -.42, -.66), (.52, .10, -.85)), .30)


def closed():
    arms(*both_arms((.13, .02, -.99), (-.05, .34, -.94)), .15)
    # de cabeça baixa: os chifres também passam por baixo da verga
    turn('neck_01', X, -8)


# Na forma 2, uma perna fica mais para fora e a outra um passo atrás, como no desenho.
stand = key() if FORM == 1 else key(lf=(-.34, .02, .13, 0), rf=(.20, -.06, .13, 0), hip=(-.03, 0, -.02), nod=3)
# Parado, ele respira fundo e devagar, e o peso vai de uma perna à outra.
full = key(stand, arch=-8, lean=-1.5, nod=stand['nod'] - 5, roll=1.8, hip=tuple(V(stand['hip']) + V((.020, 0, .010))), flare=stand['flare'] + .06,
           **dict(zip(('la', 'ra'), both_arms((.62, -.10, -.77), (.52, .20, -.83)) if FORM == 1 else both_arms((.64, -.18, -.75), (.52, .44, -.73)))))
empty = key(stand, arch=5, lean=2, nod=stand['nod'] + 4, roll=-1.8, hip=tuple(V(stand['hip']) + V((-.020, 0, -.022))))
make('parado', keyed([(0, stand), (17, full), (22, full), (40, empty), (48, stand)]), True, step=2)
make('andando', gait(walk, walking, flare=.16, trail=.12), True)
make('correndo', gait(run, running, flare=.20, trail=.62), True)


def charging():
    # o corpo todo para a frente, a cabeça de chifres abaixada e os dois braços abertos para agarrar
    turn('spine_01', X, -16)
    turn('spine_02', X, -8)
    turn('neck_01', X, 6)
    arms(*both_arms((.52, .72, -.30), (.10, .96, .06)), .12)


make('investindo', gait(run, charging, flare=.24, trail=.85), True)
if FORM == 1:
    make('estreito', gait(walk, closed, flare=.10, trail=.16), True)
    make('estreito_correndo', gait(run, closed, flare=.10, trail=.50), True)
else:
    # Com 3,10 m, só passa dobrado, com o rosto na frente e os braços juntos ao corpo.
    SHUT = both_arms((.04, .30, -.95), (.02, .62, -.78))
    make('estreito', stooped(walk, (0, -.10, -.22), 50, 16, lambda i: SHUT, flare=.02, trail=.12), True)
    make('estreito_correndo', stooped(run, (0, -.12, -.26), 58, 8, lambda i: SHUT, flare=.02, trail=.45), True)

# ---------------------------------------------------------------- o golpe

WIDE = ((-.80, .10, -.55), (-.72, .42, -.50))
# Já na primeira pose a mão passa da cabeça: a segunda, um nono de segundo depois, é o aviso inteiro.
rising = key(hip=(0, -.05, -.05), lean=-5, twist=-14, la=WIDE, ra=((.80, -.25, .35), (.30, .05, .95)), flare=.30,
             lf=(-.21, .10, .13, 0), rf=(.22, -.16, .15, 10))
raised = key(rising, hip=(0, -.10, -.07), lean=-10, twist=-18, ra=((.56, -.30, .78), (.10, .06, .99)), rf=(.23, -.28, .19, 18), flare=.34)
cocked = key(raised, hip=(0, -.15, -.11), lean=-14, twist=-23, nod=12, ra=((.50, -.42, .76), (.02, -.22, .97)))
make('erguendo', keyed([(0, rising), (3, raised), (13, cocked), (24, cocked)]))
# A regra fere no instante em que o golpe começa: a primeira pose já está a meio caminho, e a segunda acerta.
# O corpo avança com o golpe: os pés vão junto, e a mão chega ao alcance que a regra usa.
going = key(cocked, hip=(0, .34, -.14), lean=6, twist=-6, ra=((.34, .40, .85), (.08, .40, .91)), trail=.25,
            lf=(-.20, .72, .24, -15), rf=(.23, -.10, .20, 35))
hits = key(hip=(0, .88, -.27), lean=30, twist=26, nod=8, la=((-.72, -.50, -.45), (-.75, -.15, -.62)),
           ra=((.10, .97, -.12), (-.08, .97, -.20)), lf=(-.20, 1.30, .13, 0), rf=(.22, .36, .29, 48), flare=.26, trail=.35)
if FORM == 2:
    # O braço é maior que o da regra: dobrado, a garra chega aonde a da forma 1 chega.
    hits = key(hits, ra=at_hand('r', (.08, 1.79, 1.42), (1, .1, .5)))
stuck = key(hits, hip=(0, .92, -.46), lean=58, twist=20, nod=24, flare=.10, trail=.05,
            la=((-.22, -.55, -.80), (-.10, .10, -.98)), ra=at_hand('r', (.06, 1.78, .20), (1, 0, .6)))
through = mix(hits, stuck, .55)
make('golpeando', keyed([(0, mix(going, hits, .55)), (2, hits), (6, through), (10, stuck), (28, stuck)]))
tug = key(stuck, hip=(0, .84, -.40), lean=50, twist=6, nod=10, ra=at_hand('r', (.06, 1.78, .20), (1, 0, .6)))
free = key(hip=(0, .62, -.22), lean=22, twist=-12, nod=8, ra=((.45, .55, -.10), (.25, .75, .55)), la=stuck['la'],
           lf=(-.20, 1.02, .13, 0), rf=(.21, .10, .16, 20), flare=.12)
back = key(hip=(0, .26, -.10), lean=10, ra=((.40, .25, -.70), (.30, .60, -.50)), lf=(-.20, .52, .24, -10), rf=(.20, -.02, .13, 0), flare=.14)
PULLS = [(0, stuck), (4, tug), (8, stuck), (12, tug), (15, stuck), (18, free), (23, back), (27, stand), (30, stand)]
if FORM == 2:
    # O braço comprido não sobe: a garra se solta e vem arrastada enquanto ele se ergue. A cintura volta no passo que `advance_of` desconta.
    loose = key(stuck, hip=(0, .90, -.42), lean=50, twist=12, nod=14, ra=at_hand('r', (.12, 1.62, .26), (1, 0, .6)))
    drags = key(loose, hip=(0, .74, -.32), lean=40, twist=8, nod=10, ra=at_hand('r', (.34, 1.30, .40), (1, -.3, .5)), la=((-.34, -.36, -.87), (-.22, .20, -.95)),
                lf=(-.23, 1.02, .16, 5), rf=(.21, .24, .22, 30), flare=.12, trail=.12)
    rises = key(drags, hip=(0, .42, -.18), lean=24, twist=3, nod=7, ra=((.46, .06, -.88), (.36, .50, -.78)), la=((-.46, -.24, -.85), (-.32, .34, -.88)),
                lf=(-.28, .62, .20, -4), rf=(.20, .00, .15, 6), flare=.16)
    PULLS = [(0, stuck), (4, tug), (8, stuck), (12, tug), (15, loose), (19, drags), (24, rises), (30, stand)]
make('presa', keyed(PULLS))

# --- a estocada, para o vão de uma porta: nada passa dos ombros nem da verga
LINE = dict(lf=(-.13, .24, .13, 0), rf=(.14, -.30, .18, 20), flare=.05)
ready = key(hip=(0, -.06, -.30), lean=12, twist=-20, nod=10, la=((-.06, -.30, -.95), (.04, .40, -.90)),
            ra=((.42, -.10, .42), (-.12, .10, .98)), **LINE)
drawn = key(ready, hip=(0, -.12, -.36), lean=15, twist=-28, nod=14, ra=((.40, -.22, .44), (-.14, -.04, .98)))
if FORM == 2:
    ready = key(ready, lean=50, nod=8, hip=(0, -.10, -.24), ra=((.16, -.86, -.30), (-.10, .62, -.40)))
    drawn = key(ready, lean=54, hip=(0, -.18, -.28), twist=-30, ra=((.16, -.96, -.10), (-.10, .50, -.55)))
make('erguendo_porta', keyed([(0, ready), (3, drawn), (24, drawn)]))
thrust = key(hits, twist=30, lean=28, la=((-.10, -.62, -.75), (-.02, -.10, -.99)), ra=((-.06, 1, .02), (-.10, .99, -.04)),
             lf=(-.13, 1.30, .13, 0), rf=(.14, .36, .29, 48), flare=.04, trail=.30)
if FORM == 2:
    thrust = key(thrust, lean=40, ra=at_hand('r', (.02, 1.82, 1.40), (.2, -.2, -1)))
leaves = key(drawn, hip=(0, .34, -.16), lean=16, twist=-8, lf=(-.13, .72, .22, -10), rf=(.14, -.08, .20, 35), trail=.2)
make('golpeando_porta', keyed([(0, mix(leaves, thrust, .55)), (2, thrust), (7, thrust), (11, stuck), (28, stuck)]))

# ---------------------------------------------------------------- os outros golpes

# A investida: desce de uma vez, com os braços para trás e o rosto em quem joga; um pé raspa o chão.
crouched = key(hip=(0, -.20, -.40), lean=50, nod=2, la=((-.62, -.66, -.30), (-.42, -.84, .12)), ra=((.62, -.66, -.30), (.42, -.84, .12)),
               lf=(-.24, .26, .13, 0), rf=(.25, -.34, .22, 36), flare=.36)
coiled = key(crouched, hip=(0, -.30, -.50), lean=58, nod=0, la=((-.60, -.72, -.10), (-.44, -.80, .34)), ra=((.60, -.72, -.10), (.44, -.80, .34)),
             rf=(.25, -.56, .24, 42))
make('preparando', keyed([(0, mix(stand, crouched, .75)), (3, crouched), (10, key(coiled, rf=(.25, -.30, .22, 36))), (16, coiled), (26, coiled)]))
# Contra a parede: a cabeça vai para trás, e ele fica de pé por pouco, de um lado para o outro.
bounced = key(hip=(0, -.20, -.10), lean=-24, roll=-9, nod=-30, look=-24, la=((-.86, .10, .25), (-.60, .45, .60)),
              ra=((.80, .20, -.25), (.55, .60, .10)), lf=(-.21, .06, .13, 0), rf=(.24, -.36, .15, 12), flare=.32)
slumped = key(bounced, hip=(-.10, -.04, -.26), lean=40, roll=12, nod=44, look=16, la=((-.30, .30, -.90), (-.12, .25, -.96)),
              ra=((.52, .55, -.10), (-.55, .30, .78)), rf=(.25, -.22, .14, 6), flare=.18)
swaying = key(slumped, hip=(.12, -.02, -.20), lean=32, roll=-12, nod=36, look=-14, la=((-.50, .30, -.80), (-.35, .45, -.82)))
make('atordoado', keyed([(0, mix(stand, bounced, .8)), (3, bounced), (12, slumped), (22, slumped), (32, swaying), (41, key(swaying, lean=18, roll=-3, nod=14)), (47, stand)]))
# A varredura: o tronco torce, com o braço da garra atravessado no peito; e solta tudo de uma vez para o lado e para trás.
wrapped = key(hip=(0, -.04, -.26), lean=16, twist=48, roll=-6, nod=8, la=((-.62, -.60, -.50), (-.50, -.40, -.77)),
              ra=((-.22, .78, -.34), (-.96, .16, .02)), lf=(-.26, .10, .13, 0), rf=(.27, -.12, .14, 8), flare=.12)
tight = key(wrapped, twist=58, hip=(0, -.06, -.31), lean=20)
make('recolhendo', keyed([(0, mix(stand, wrapped, .7)), (3, wrapped), (8, tight), (14, tight)]))
across = key(wrapped, twist=0, lean=14, ra=((.35, .92, -.05), (.10, .99, .02)), flare=.34)
swept = key(hip=(0, .02, -.22), lean=10, twist=-62, roll=6, nod=8, look=-30, la=((-.70, .62, -.20), (-.40, .88, -.10)),
            ra=((.96, .05, .02), (.99, -.08, .06)), lf=(-.28, .16, .13, 0), rf=(.28, -.10, .15, 12), flare=.46, trail=.10)
if FORM == 2:
    swept = key(swept, ra=((.66, -.50, .02), (.95, .30, .04)))
make('varrendo', keyed([(0, mix(across, swept, .45)), (2, swept), (7, key(swept, twist=-74)), (14, key(swept, twist=-70, lean=18)), (24, stand)]))
# O estilhaço: a mão vai ao peito e arranca a tira; o outro braço aponta, e o da tira recua inteiro.
torn = key(hip=(0, -.02, -.08), lean=14, twist=18, nod=10, la=((-.40, .10, -.90), (-.20, .50, -.84)),
           ra=at_hand('r', (.02, .40, 1.42), (1, -.2, .3)), flare=.22)
ripped = key(torn, lean=2, twist=-16, ra=at_hand('r', (.58, .24, 1.62), (1, -.6, .1)), la=((-.32, .72, -.55), (-.10, .96, -.10)))
drawn_back = key(hip=(0, -.16, -.16), lean=-9, twist=-44, nod=8, la=((-.42, .90, .06), (.10, .98, .12)),
                 ra=((.84, -.50, .20), (.46, -.50, .73)), lf=(-.22, .36, .13, 0), rf=(.26, -.40, .18, 16), flare=.34)
if FORM == 2:
    # A tira sai do mesmo ponto nas duas formas.
    drawn_back = key(drawn_back, ra=at_hand('r', (.46, -.76, 2.00), (1, -.2, -.6)))
make('mirando', keyed([(0, mix(stand, torn, .7)), (3, torn), (7, torn), (12, ripped), (18, drawn_back), (32, key(drawn_back, twist=-49, lean=-12))]))
hand = pose['hand_r'].head
print('A MÃO DE QUEM MIRA (lado, frente, altura): %.2f %.2f %.2f' % tuple(hand))
loosed = key(hip=(0, .26, -.18), lean=24, twist=34, nod=8, la=((-.62, -.55, -.55), (-.50, -.50, -.70)),
             ra=((.02, .99, .04), (-.12, .98, -.10)), lf=(-.21, .56, .13, 0), rf=(.24, -.20, .24, 40), flare=.30, trail=.25)
past = key(loosed, hip=(0, .28, -.26), lean=38, twist=48, ra=((-.20, .72, -.66), (-.55, .40, -.72)), trail=.05)
make('lancando', keyed([(0, mix(drawn_back, loosed, .6)), (2, loosed), (7, past), (12, past), (20, stand)]))

# ---------------------------------------------------------------- ferido e no chão

jerk = key(hip=(0, -.12, -.08), lean=-20, twist=30, roll=8, nod=-24, look=28, la=((-.75, .35, .10), (-.55, .60, .50)),
           ra=((.70, -.45, -.25), (.60, -.10, -.75)), lf=(-.20, .06, .13, 0), rf=(.22, -.30, .16, 15), flare=.26)
hunched = key(jerk, hip=(0, -.08, -.14), lean=20, twist=14, roll=5, nod=16, look=0, la=((-.35, .35, -.85), (.55, .60, -.30)),
              ra=((.50, -.10, -.85), (.40, .30, -.85)), flare=.18)
make('ferido', keyed([(0, mix(stand, jerk, .7)), (3, jerk), (10, hunched), (30, hunched)]))
buckle = key(hunched, hip=(0, -.04, -.30), lean=26, rf=(.20, -.34, .20, 40))
kneeling = key(hip=(0, -.02, -.70), lean=34, twist=-6, nod=30, la=at_hand('l', (-.30, .42, .74), (-1, -.3, .2)),
               ra=at_hand('r', (.42, .52, .17), (1, -.4, .3)), lf=(-.22, .36, .13, 0), rf=(.20, -.50, .25, 74),
               rk=(.10, 1, -.4), flare=.24)
heaving = key(kneeling, hip=(0, -.02, -.66), lean=28, nod=4)
make('ajoelhando', keyed([(0, buckle), (6, kneeling), (24, kneeling), (44, heaving), (60, heaving)]))

DOWN = dict(ground=1, sweep=(.12, .99), lay=.015, flare=.08)
lying = key(hip=(0, -1.00, -1.14), lean=-88, nod=-62, look=14, la=((-.62, .78, -.08), (-.30, .95, -.05)),
            ra=((.66, .72, -.08), (.10, .98, .10)), lf=(-.24, .11, .12, -62), rf=(.20, .08, .12, -70), lk=(-.5, .2, 1), rk=(.4, 0, 1), **DOWN)
reel = key(hip=(0, -.12, -.10), lean=-18, nod=-22, la=((-.80, .30, .20), (-.60, .50, .60)), ra=((.80, .20, -.10), (.60, .40, .40)), flare=.30)
folding = key(reel, hip=(0, -.42, -.48), lean=-32, nod=-12, lf=(-.22, .06, .13, 0), rf=(.21, .04, .13, 0))
dropping = key(folding, hip=(0, -.82, -.98), lean=-58, nod=-34, sweep=(.45, .89), ground=.6,
               lf=(-.23, .10, .13, -20), rf=(.20, .08, .13, -25))
make('caindo', keyed([(0, reel), (8, folding), (15, dropping), (20, lying), (23, key(lying, nod=-54)), (26, lying), (30, lying)]), clear=False)

# De bruços: um braço puxa enquanto o outro vai buscar o chão adiante.
PRONE = dict(hip=(0, -.62, -1.12), lean=84, arch=-34, nod=4, ground=1, sweep=(.30, -.95), lay=.20, flare=.10,
             lk=(-1, .1, -.1), rk=(1, .1, -.1))
OUT, IN = (.30, 1.02, .16), (.50, .42, .14)


def crawling(reaching):
    sign = {'l': -1, 'r': 1}
    hands = {s: at_hand(s, (sign[s] * (OUT if s == reaching else IN)[0], *(OUT if s == reaching else IN)[1:]), (sign[s], 0, .8)) for s in 'lr'}
    legs = {f'{s}f': (sign[s] * (.20 if s == reaching else .30), -1.70 if s == reaching else -1.48, .10, 168) for s in 'lr'}
    lead = sign[reaching]
    return key(**PRONE, la=hands['l'], ra=hands['r'], twist=lead * 12, look=-lead * 6, roll=lead * 4, **legs)


right, left = crawling('r'), crawling('l')
make('arrastando', keyed([(0, right), (6, right), (20, left), (26, left), (40, right)]), True, clear=False)
sitting = key(hip=(0, -.72, -1.08), lean=-28, nod=0, la=at_hand('l', (-.42, -1.02, .16), (-1, -.4, .3)),
              ra=at_hand('r', (.42, -1.02, .16), (1, -.4, .3)), lf=(-.22, .02, .13, 0), rf=(.21, -.12, .13, 0), ground=.9, sweep=(.6, -.6))
gathered = key(hip=(0, -.24, -.76), lean=44, nod=18, la=at_hand('l', (-.36, .50, .30), (-1, -.3, .3)),
               ra=at_hand('r', (.38, .46, .17), (1, -.4, .3)), lf=(-.22, .08, .13, 0), rf=(.21, -.20, .19, 30))
heavy = key(hip=(0, -.06, -.30), lean=34, nod=16, la=HANG[0], ra=HANG[1], rf=(.20, -.10, .14, 6))
make('levantando', keyed([(0, lying), (4, lying), (16, sitting), (28, gathered), (33, gathered), (43, heavy), (54, stand), (58, stand)]), clear=False)

# ---------------------------------------------------------------- procurar, encarar e o fim

touch = key(hip=(0, .02, -.03), lean=6, ra=at_hand('r', (.26, .66, 1.46), (1, -.2, -.6)), la=HANG[0], flare=.14)
pull = key(touch, hip=(0, .0, -.04), twist=-16, ra=at_hand('r', (.70, .38, 1.42), (1, -.6, -.4)))
peer = key(pull, hip=(0, .14, -.10), lean=22, twist=-6, nod=10, look=20, lf=(-.20, .22, .13, 0), rf=(.20, -.12, .14, 6))
make('agarrando', keyed([(0, mix(stand, touch, .6)), (6, touch), (12, touch), (20, pull), (32, peer), (52, peer), (62, key(peer, look=-24, nod=16)),
                         (86, key(peer, look=-24, nod=16)), (96, key(peer, look=4, nod=26)), (120, key(peer, look=4, nod=26))]))
under = key(hip=(0, -.16, -.68), lean=62, nod=20, look=18, la=at_hand('l', (-.40, .62, .25), (-1, -.3, .4)),
            ra=at_hand('r', (.40, .60, .80), (1, -.3, .3)), lf=(-.26, .16, .13, 0), rf=(.25, -.26, .24, 35), flare=.16)
make('abaixando', keyed([(0, mix(stand, under, .35)), (9, under), (34, under), (44, key(under, look=-26)), (70, key(under, look=-26)),
                         (80, key(under, look=0, nod=30)), (120, key(under, look=0, nod=30))]))

# O corpo ainda aponta para outro lado; o rosto chega primeiro, espera, e só então o resto vem.
aside = key(yaw=48, look=44, la=HANG[0], ra=HANG[1], flare=.10)
found = key(aside, look=0, nod=9)
facing = key(found, yaw=0, lean=4)
make('encarando', keyed([(0, mix(aside, found, .35)), (4, found), (16, found), (27, facing), (45, facing)]))

upright = key(hip=(0, .70, -.08), lean=8, nod=44, la=HANG[0], ra=HANG[1], lf=(-.20, .98, .13, 0), rf=(.20, .52, .15, 10), flare=.14)
over = key(upright, hip=(0, .86, -.12), lean=26, nod=54, look=7, rf=(.20, .70, .13, 0))
bowed = key(over, hip=(0, .84, -.48), lean=46, nod=40, look=0, la=at_hand('l', (-.42, 1.45, .62), (-1, -.4, .2)),
            ra=at_hand('r', (.20, 1.62, .78), (1, -.4, .4)), rf=(.21, .48, .20, 32), flare=.22)
make('derrota', keyed([(0, stuck), (12, upright), (24, over), (34, over), (52, bowed), (75, bowed)]))

# ---------------------------------------------------------------- a porta, o monte de pano e a troca de forma


def between(a, b, t):
    return tuple(tuple(V(u).normalized().lerp(V(w).normalized(), t)) for u, w in zip(a, b))


# Arromba andando: o ombro direito vai na frente, a porta cede no quadro 12, e o passo não para.
laps = len(walk) - 1
many = [walk[i % laps] for i in range(37)]
ram = lambda i: swell(i, 0, 10, 23, 36)
OWN = both_arms((.42, -.06, -.90), (.34, .22, -.91))
make('arrombando', stooped(many, lambda i: (0, .10 * ram(i), -.34 * ram(i)), lambda i: 62 * ram(i), lambda i: 5 + 46 * ram(i), lambda i: [
    between(OWN[0], ((-.45, -.62, -.64), (-.40, -.20, -.89)), ram(i)), between(OWN[1], ((.30, .80, -.52), (-.92, .30, .25)), ram(i))],
    yaw=lambda i: 58 * ram(i), flare=.24, trail=.30))
# Refaz-se andando: sai de um monte de manto no chão já no meio do passo.
rise = lambda i: (1 if FORM == 1 else .86) * (1 - swell(i, 0, 26, 99, 100))
many = [walk[i % laps] for i in range(laps + 1)]
make('refazendo', stooped(many, lambda i: (0, -.10 * rise(i), -.84 * rise(i)), lambda i: 84 * rise(i), lambda i: 5 - 31 * rise(i), lambda i: [
    between(OWN[0], ((-.50, .60, -.55), (-.30, .90, -.22)), rise(i)), between(OWN[1], ((.45, .80, -.40), (.10, .97, -.14)), rise(i))],
    flare=.32, trail=.22))

# O corte de três segundos, igual nas duas formas para o jogo trocar uma pela outra no quadro 36, com ele fechado dentro do
# casulo. Na forma 2 o antebraço e o pescoço começam do tamanho dos da forma 1 e se esticam à vista; o corpo inteiro quem
# aumenta é o `etapas.rs`.
stopped = key(hip=(0, -.02, -.06), lean=14, nod=16, la=HANG[0], ra=HANG[1], flare=.16)
folded = key(hip=(.02, -.10, -.22), lean=40, nod=44, tip=42, look=60, twist=14, la=at_hand('l', (.06, .30, 1.12), (-.5, .1, -.8)), ra=at_hand('r', (-.05, .34, 1.02), (.5, .1, -.8)),
             lf=(-.15, .08, .13, 0), rf=(.15, -.10, .15, 8), flare=0)
if FORM == 2:
    folded = key(folded, la=at_hand('l', (.06, .42, 1.40), (-.5, .1, -.8)), ra=at_hand('r', (-.05, .46, 1.28), (.5, .1, -.8)))
# Sai pelo rasgo: as mãos na frente, depois a cabeça, e só então ele se ergue.
reaching = key(folded, hip=(0, .04, -.26), lean=46, nod=30, tip=8, look=12, twist=0, la=((-.22, .80, -.40), (-.05, .98, .05)), ra=((.22, .80, -.40), (.05, .98, .05)),
               lf=(-.20, .22, .13, 0))
opening = key(reaching, hip=(0, .08, -.16), lean=26, nod=16, tip=0, look=0, la=((-.78, .45, -.30), (-.80, .55, .05)), ra=((.78, .45, -.30), (.80, .55, .05)), flare=.36)
whole = key(lean=-8, arch=-6, nod=-9, la=((-.78, -.12, .40), (-.52, .14, .82)), ra=((.78, -.12, .40), (.52, .14, .82)), flare=.58, trail=.10,
            lf=(-.24, .06, .13, 0), rf=(.25, -.08, .13, 0))
# Os braços descem sempre na mesma marcha: numa curva suave só, o jogo mostrava a descida inteira em duas poses.
lowered = [(66 + 4 * j, mix(whole, stand, .5 - math.sin(math.asin(1 - j / 3) / 3))) for j in range(1, 6)]
stretch = lambda i, a, b, least: (least + (1 - least) * swell(i, a, b, 999, 1000),) * 3
make('crescendo', keyed([(0, stand), (6, stopped), (24, folded), (41, folded), (50, reaching), (58, opening), (66, whole), *lowered, (90, stand)]), wrap=around, grown=None if FORM == 1 else {
    'lowerarm_l': [stretch(i, 40, 60, .62) for i in range(91)], 'lowerarm_r': [stretch(i, 44, 64, .62) for i in range(91)],
    'neck_01': [stretch(i, 50, 70, .74) for i in range(91)]})

# ---------------------------------------------------------------- de joelhos

BOTH = dict(lf=(-.21, -.46, .24, 76), rf=(.21, -.50, .24, 76), lk=(-.14, 1, -.4), rk=(.14, 1, -.4))
giving = key(jerk, hip=(0, -.06, -.34), lean=14, nod=10, lf=(-.20, -.10, .15, 20), rf=(.21, -.26, .20, 40))
on_knees = key(hip=(0, .0, -.74), lean=20, nod=40, la=HANG[0], ra=HANG[1], flare=.30, **BOTH)
sagging = key(on_knees, hip=(0, .02, -.78), lean=44, nod=52, la=at_hand('l', (-.36, .56, .31), (-1, -.3, .3)), ra=at_hand('r', (.36, .60, .31), (1, -.3, .3)))
breathing = key(sagging, lean=38, nod=40)
make('de_joelhos', keyed([(0, mix(stand, giving, .5)), (5, giving), (12, on_knees), (22, sagging), (40, breathing), (56, sagging), (60, sagging)]))
looks_up = key(sagging, lean=30, nod=-4)
one_foot = key(kneeling, nod=2)
make('levantando_dos_joelhos', keyed([(0, sagging), (10, looks_up), (18, looks_up), (32, one_foot), (46, heavy), (58, stand), (62, stand)]))

# ---------------------------------------------------------------- os gestos do mercado, só da forma 2

if FORM == 2:
    # Arranca a lâmpada andando: primeiro olha para ela; o braço direito abre para o lado e sobe em arco, com ele na ponta das
    # patas; agarra no quadro 38 e puxa no 40. Depois traz a mão ao rosto, olha o que pegou e a abre, sem parar de andar.
    many = [walk[i % laps] for i in range(3 * laps + 1)]
    looks, opens = lambda i: swell(i, 2, 12, 40, 46), lambda i: swell(i, 8, 21, 999, 1000)
    up, down = lambda i: swell(i, 19, 34, 40, 45), lambda i: swell(i, 40, 45, 999, 1000)
    keeps, frees = lambda i: swell(i, 46, 56, 68, 84), lambda i: swell(i, 70, 90, 999, 1000)
    ASIDE, REACHES = ((.93, .20, .02), (.72, .35, .60)), ((.05, .04, 1), (-.03, .03, 1))
    YANKS, KEEPS = ((.52, .50, -.69), (.10, .92, -.38)), ((.42, .42, -.80), (-.42, .66, .62))

    def lamp_arm(i):
        arm_now = between(between(OWN[1], ASIDE, opens(i)), REACHES, swell(i, 19, 34, 999, 1000))
        arm_now = between(between(arm_now, YANKS, down(i)), KEEPS, swell(i, 46, 56, 999, 1000))
        return between(arm_now, OWN[1], frees(i))

    lamp = stooped(many, lambda i: (.04 * up(i), .04 * up(i), .34 * up(i) - .10 * swell(i, 6, 14, 16, 26) - .14 * swell(i, 40, 45, 48, 62)),
        lambda i: -9 * up(i) + 10 * swell(i, 5, 14, 16, 26) + 26 * swell(i, 40, 45, 48, 62) + 8 * keeps(i), lambda i: 5 - 40 * looks(i) + 26 * keeps(i), lambda i: [
        between(OWN[0], ((-.62, -.30, -.72), (-.50, .30, -.81)), swell(i, 8, 30, 45, 60)), lamp_arm(i)],
        yaw=lambda i: 14 * up(i) - 24 * swell(i, 40, 45, 48, 62), roll=lambda i: -16 * up(i), toes=lambda i: 34 * up(i),
        rg=lambda i: -swell(i, 12, 24, 36, 39) + .8 * swell(i, 37, 40, 66, 74) - .7 * swell(i, 68, 76, 80, 92), flare=.24, trail=.16)
    make('arrancando_lampada', lamp, True)

    # A corrida com as mãos no chão: as patas empurram juntas, as mãos recebem, e as costas abrem e fecham.
    LAP = 16

    def footfall(p, start, front, back, low, lift):
        """Onde está uma pata ou mão: no chão ela recua com ele; no ar volta para a frente."""
        q = (p - start) % 1
        if q < .28:
            return front + (back - front) * q / .28, low, q / .28
        t = (q - .28) / .72
        return back + (front - back) * t * t * (3 - 2 * t), low + lift * math.sin(math.pi * t), 1 - t

    def bounding(p):
        wave = math.sin(2 * math.pi * (p - .16))
        spots = {}
        for s, sign, foot, hand in (('l', -1, 0, .46), ('r', 1, .09, .56)):
            y, z, toe = footfall(p, foot, .42, -.68, .13, .26)
            spots[f'{s}f'] = (sign * .22, y, z, 8 + 46 * toe)
            y, z, _ = footfall(p, hand, 1.72, .62, .20, .34)
            spots[f'{s}a'] = at_hand(s, (sign * .24, y, z), (sign * .25, -.8, .5))
        return key(hip=(0, -.10, -.42 + .05 * wave), lean=80 - 9 * wave, arch=-10 * wave, nod=6, flare=.0, trail=.95, **spots)

    make('correndo_no_chao', keyed([(i, bounding(i / LAP)) for i in range(LAP + 1)]), True)

    # Crava as garras e ergue-se: elas entram no piso no quadro 23, forçam, e só saem no 80. Fica de braços erguidos, à espera
    # do que mandou levantar.
    ROOTS = dict(la=at_hand('l', (-.44, .84, .27), (-1, -.5, .5)), ra=at_hand('r', (.44, .80, .27), (1, -.5, .5)), dig=.12, lg=-.5, rg=-.5)
    lifted = key(hip=(0, -.10, -.20), lean=-8, nod=2, la=((-.62, .10, .78), (-.10, .32, .94)), ra=((.62, .10, .78), (.10, .32, .94)),
                 lf=(-.22, .06, .13, 0), rf=(.22, -.24, .18, 30), flare=.40, lg=-1, rg=-1)
    tipping = key(lifted, hip=(0, .02, -.40), lean=18, nod=20, la=((-.52, .62, .58), (-.08, .80, .60)), ra=((.52, .62, .58), (.08, .80, .60)),
                  lf=(-.21, -.18, .18, 36), rf=(.21, -.38, .22, 58), flare=.46)
    dropping_down = key(tipping, hip=(0, .04, -.62), lean=40, nod=36, la=((-.42, .88, -.20), (-.06, .96, -.28)), ra=((.42, .88, -.20), (.06, .96, -.28)),
                        lf=(-.21, -.44, .23, 72), rf=(.21, -.48, .23, 74), flare=.50)

    def hauled(t, heave=0):
        """Com as garras presas, primeiro sobem as ancas, uma pata de cada vez; as costas vêm por último. `heave` é a força."""
        feet = {}
        for name, sign, back, a in (('lf', -1, -.46, .30), ('rf', 1, -.50, .52)):
            step = swell(t, a, a + .32, 9, 10)
            feet[name] = (sign * (.21 + .05 * step), back + (.40 + .10 * (sign < 0)) * step, .24 - .11 * step + .10 * math.sin(math.pi * step), 76 * (1 - step))
        return key(hip=(.03 * heave, .02 - .06 * t - .05 * abs(heave), -.78 + .50 * swell(t, .22, 1, 9, 10) + .05 * abs(heave)), lean=56 + 22 * swell(t, .2, .7, 9, 10) - 10 * abs(heave),
                   arch=-14 * abs(heave), nod=56 - 52 * swell(t, 0, .75, 9, 10), twist=13 * heave, roll=9 * heave, flare=.30, **feet, **ROOTS)

    strains = [(27 + 4 * j, hauled(j / 13, math.sin(j * 1.9) * (1 - j / 16))) for j in range(14)]
    torn_out = key(hauled(1), dig=0, hip=(0, -.05, -.18), lean=34, nod=4, la=((-.62, .30, -.72), (-.40, .70, -.55)), ra=((.62, .30, -.72), (.40, .70, -.55)), flare=.40, lg=.6, rg=.6)
    summons = key(stand, lean=-9, arch=-8, nod=-12, la=((-.66, .50, .10), (-.34, .52, .78)), ra=((.66, .50, .10), (.34, .52, .78)), flare=.50, lg=-1, rg=-1)
    make('cravando', keyed([(0, stand), (10, lifted), (14, lifted), (18, tipping), (21, dropping_down), (23, hauled(0)), *strains, (87, torn_out), (110, summons), (126, key(summons, nod=-18, arch=-10))]))

    # Rasga uma criatura: apanha do chão, ergue diante do rosto e abre os braços de uma vez no quadro 34. Joga fora a metade da
    # direita e fica a olhar a que ficou na outra mão.
    stoops = key(hip=(0, -.12, -.46), lean=62, nod=40, la=at_hand('l', (-.32, .98, .38), (-1, -.2, .3)), ra=at_hand('r', (.32, .98, .38), (1, -.2, .3)), flare=.26, lg=-1, rg=-1)
    grabs = key(stoops, lg=.3, rg=.3)
    holds = key(hip=(0, -.04, -.06), lean=2, nod=10, la=at_hand('l', (-.36, .78, 2.20), (-1, -.1, -.5)), ra=at_hand('r', (.36, .74, 1.80), (1, -.1, -.5)), flare=.24, lg=-.6, rg=-.6)
    pulls = key(holds, lean=9, nod=16, twist=8, la=at_hand('l', (-.42, .70, 2.24), (-1, -.1, -.3)), ra=at_hand('r', (.42, .66, 1.70), (1, -.1, -.3)), lg=.1, rg=.1)
    rends = key(holds, hip=(0, .06, -.12), lean=-10, arch=-8, nod=-4, la=((-.88, .10, .42), (-.90, .22, .36)), ra=((.90, .10, -.20), (.92, .22, -.20)), flare=.50, lg=.5, rg=.5)
    tosses = key(hip=(.04, -.02, -.20), lean=22, twist=-34, nod=18, look=-26, la=((-.52, .40, -.75), (-.20, .85, -.20)), ra=((.72, -.40, -.55), (.80, -.30, -.50)), flare=.34, lg=.5, rg=-1,
                 lf=(-.30, .12, .13, 0), rf=(.24, -.14, .15, 10))
    gazes = key(hip=(-.03, 0, -.10), lean=16, nod=26, look=14, tip=-14, twist=6, la=((-.44, .46, -.77), (.10, .72, .68)), ra=HANG[1], flare=.20, lg=.2,
                lf=(-.30, .10, .13, 0), rf=(.22, -.08, .13, 0))
    make('rasgando', keyed([(0, mix(stand, stoops, .4)), (7, stoops), (11, grabs), (21, holds), (32, pulls), (36, rends), (42, rends), (51, tosses), (56, tosses), (72, gazes), (84, key(gazes, tip=-20, lean=20))]))

    # Dobra o portão: enfia as mãos por baixo da folha, a 0,9 m do corpo, e a leva de 0,3 m até 2,2 m em três trancos, com uma
    # parada em que ela cede um pouco entre um e outro. No fim passa por baixo, dobrado.
    def bends(z, hip, lean, nod, twist=0):
        return key(hip=(0, -.06, hip), lean=lean, nod=nod, twist=twist, la=at_hand('l', (-.52, .90, z), (-1, -.4, -.2)), ra=at_hand('r', (.52, .90, z), (1, -.4, -.2)),
                   lf=(-.30, .22, .13, 0), rf=(.28, -.26, .16, 14), flare=.30, lg=.4, rg=.4)

    grips = bends(.30, -.44, 62, 30)
    ducks = key(hip=(0, .16, -.34), lean=64, nod=12, la=((-.34, -.52, -.78), (-.20, -.20, -.96)), ra=((.34, -.52, -.78), (.20, -.20, -.96)), lf=(-.24, .52, .13, 0), rf=(.24, -.34, .20, 34), flare=.08, trail=.20)
    make('dobrando_portao', keyed([(0, mix(stand, grips, .4)), (8, grips), (16, bends(.30, -.50, 68, 42)), (19, bends(.96, -.26, 38, 14)), (25, bends(.82, -.34, 48, 26, 7)), (34, bends(.84, -.36, 50, 32, -7)),
                                   (37, bends(1.56, -.10, 16, 6)), (43, bends(1.40, -.20, 28, 22, 8)), (53, bends(1.42, -.22, 30, 28, -6)), (56, bends(2.24, -.02, -2, 4)), (62, bends(2.16, -.08, 6, 16)),
                                   (72, bends(2.16, -.08, 6, 16)), (88, ducks), (96, ducks)]))

for bone in pose:
    bone.matrix_basis = Matrix.Identity(4)
for track in animation.nla_tracks:
    track.mute = False
bpy.ops.export_scene.gltf(filepath=target, export_format='GLB', export_extras=True, export_animation_mode='ACTIONS')
