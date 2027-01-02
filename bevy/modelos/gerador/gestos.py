# Os gestos do jogador, feitos por código sobre o esqueleto dele: tirar o celular para iluminar e para ler, beber o
# café, mancar ferido e entrar embaixo de uma mesa. Lê ../jogador.glb.
#   blender -b --factory-startup --python-exit-code 1 -P gestos.py -- --dados            (grava movimentos_gestos.npz)
#   blender -b --factory-startup --python-exit-code 1 -P gestos.py -- pasta [clip...]    (prévias de frente e de lado)
# Depois do --dados, rodar personagem.py para `jogador`.
import math
import os
import sys

import bpy
import numpy as np
from mathutils import Matrix, Quaternion, Vector as V
from mathutils.bvhtree import BVHTree

args = sys.argv[sys.argv.index('--') + 1:]
here = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, here)
import objetos  # noqa: E402

out = None if args[0] == '--dados' else os.path.abspath(args[0])
wanted = args[1:]
FPS = 12
UP = V((0, 0, 1))
SIDES = (('l', -1), ('r', 1))

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.render.fps = 30
bpy.ops.import_scene.gltf(filepath=os.path.join(here, '../jogador.glb'))
arm = next(o for o in bpy.data.objects if o.type == 'ARMATURE')
body = next(o for o in bpy.data.objects if o.type == 'MESH' and o.name.startswith('corpo'))
animation = arm.animation_data
for track in animation.nla_tracks:
    track.mute = True
arm.rotation_mode = 'XYZ'


def use(name, frame):
    action = bpy.data.actions[name]
    animation.action = action
    animation.action_slot = action.slots[0]
    scene.frame_set(int(frame), subframe=frame % 1)
    bpy.context.view_layer.update()


# A base de cada pose é o primeiro quadro de `parado`.
use('parado', bpy.data.actions['parado'].frame_range[0])
BASE = {b.name: b.matrix_basis.copy() for b in arm.pose.bones}
animation.action = None


def update():
    bpy.context.view_layer.update()


def at(bone):
    return arm.matrix_world @ arm.pose.bones[bone].head


forward, right, origin = V((0, 1, 0)), V((1, 0, 0)), V((0, 0, 0))


def reset(heading=0.0, x=0.0, y=0.0):
    """De volta a `parado`, virado `heading` graus para a esquerda dele e deslocado."""
    global forward, right, origin
    angle = math.radians(heading)
    forward = V((-math.sin(angle), math.cos(angle), 0))
    right = forward.cross(UP)
    origin = V((x, y, 0))
    arm.location = origin
    arm.rotation_euler = (0, 0, angle)
    for b in arm.pose.bones:
        b.matrix_basis = BASE[b.name].copy()
    update()


def place(side, fwd, height):
    return origin + right * side + forward * fwd + UP * height


reset()
REST = {n: at(n).copy() for n in ('pelvis', 'foot_l', 'foot_r', 'ball_l', 'ball_r')}


def turn(bone, quaternion):
    """Gira o osso (e o que vem depois dele) em torno da cabeça dele, em eixos do mundo."""
    pb, world = arm.pose.bones[bone], arm.matrix_world
    head = at(bone)
    m = Matrix.Translation(head) @ quaternion.to_matrix().to_4x4() @ Matrix.Translation(-head) @ world @ pb.matrix
    pb.matrix = world.inverted() @ m
    update()


def aim(bone, child, target):
    turn(bone, (at(child) - at(bone)).rotation_difference(target - at(bone)))


def limb(upper, lower, end, target, pole):
    """Cinemática inversa de dois ossos; `pole` é para onde o cotovelo ou o joelho aponta."""
    root = at(upper)
    a = (at(lower) - root).length
    b = (at(end) - at(lower)).length
    line = target - root
    d = max(abs(a - b) + .01, min(line.length, (a + b) * .998))
    axis = line.normalized()
    bend = (pole - axis * pole.dot(axis)).normalized()
    along = (a * a - b * b + d * d) / (2 * d)
    joint = root + axis * along + bend * math.sqrt(max(a * a - along * along, 0))
    aim(upper, lower, joint)
    aim(lower, end, root + axis * d)


def pitch(degrees):
    """Positivo inclina para a frente."""
    return Quaternion(right, math.radians(-degrees))


def torso(pelvis, lean=0.0, roll=0.0, twist=0.0, nod=0.0):
    """`pelvis` é o lugar do quadril (lado, frente, altura); `roll` positivo cai para a direita dele."""
    pb, world = arm.pose.bones['pelvis'], arm.matrix_world
    m = (world @ pb.matrix).copy()
    m.translation = place(*pelvis)
    pb.matrix = world.inverted() @ m
    update()
    for bone in ('spine_01', 'spine_02', 'spine_03'):
        turn(bone, Quaternion(UP, math.radians(twist / 3)) @ Quaternion(forward, math.radians(roll / 3)) @ pitch(lean / 3))
    for bone in ('neck_01', 'head'):
        turn(bone, pitch(nod / 2))


def nod(degrees):
    """A cabeça para baixo (positivo) ou para cima, sem mexer no resto."""
    for bone in ('neck_01', 'head'):
        turn(bone, pitch(degrees / 2))


def keep_foot(side, target, pole, heel=0.0):
    """Leva o tornozelo até `target`, com o pé virado como em `parado` e o calcanhar `heel` graus no ar."""
    foot, ball = f'foot_{side}', f'ball_{side}'
    keep = Quaternion(UP, arm.rotation_euler.z) @ FOOT_TURN[side]
    ball_keep = Quaternion(UP, arm.rotation_euler.z) @ BALL_TURN[side]
    limb(f'thigh_{side}', f'calf_{side}', foot, target, pole)
    now = (arm.matrix_world @ arm.pose.bones[foot].matrix).to_quaternion()
    turn(foot, pitch(heel) @ keep @ now.inverted())
    now = (arm.matrix_world @ arm.pose.bones[ball].matrix).to_quaternion()
    turn(ball, ball_keep @ now.inverted())


reset()
FOOT_TURN = {s: (arm.matrix_world @ arm.pose.bones[f'foot_{s}'].matrix).to_quaternion() for s, _ in SIDES}
BALL_TURN = {s: (arm.matrix_world @ arm.pose.bones[f'ball_{s}'].matrix).to_quaternion() for s, _ in SIDES}


def planted(side_x, fwd, heel, side, lift=0.0):
    """O tornozelo de um pé com a planta em `fwd` e o calcanhar levantado `heel` graus, girando na ponta."""
    along = REST[f'ball_{side}'] - REST[f'foot_{side}']
    ankle_z = REST[f'foot_{side}'].z
    ball = place(side_x, fwd + along.y, ankle_z + along.z + lift)
    arm_axis = pitch(heel)
    return ball - arm_axis @ (forward * along.y + right * along.x + UP * along.z)


def hand(side, wrist, pole, fingers=None, thumb=None):
    """Leva o punho até `wrist`; com `fingers` e `thumb`, vira a mão para eles."""
    limb(f'upperarm_{side}', f'lowerarm_{side}', f'hand_{side}', wrist, pole)
    if fingers is None:
        return
    _, f0, p0, t0 = objetos.grip(at, side)
    f1 = fingers.normalized()
    t1 = (thumb - f1 * thumb.dot(f1)).normalized()

    def frame(f, t):
        return Matrix((f, t, f.cross(t))).transposed()

    turn(f'hand_{side}', (frame(f1, t1) @ frame(f0, t0).transposed()).to_quaternion())
    # metade do giro da mão fica no antebraço seria o certo; com esta malha de poucos pontos não se nota


def smooth(t):
    t = min(max(t, 0.0), 1.0)
    return t * t * (3 - 2 * t)


def curve(keys, t):
    """Interpola [(quando, valores...)] com entrada e saída suaves."""
    if t <= keys[0][0]:
        return keys[0][1:]
    for a, b in zip(keys, keys[1:]):
        if t <= b[0]:
            k = smooth((t - a[0]) / (b[0] - a[0]))
            return tuple(x + (y - x) * k for x, y in zip(a[1:], b[1:]))
    return keys[-1][1:]


def lerp_hand(side, keys, t, pole):
    """`keys` são (quando, punho, dedos, polegar) no lugar do corpo; `punho` None é onde a mão já está."""
    reset_at = at(f'hand_{side}').copy()
    _, f0, _, t0 = objetos.grip(at, side)

    def resolve(key):
        when, wrist, fingers, thumb = key
        if wrist is None:
            return (when, *reset_at, *f0, *t0)
        world = lambda v: right * v[0] + forward * v[1] + UP * v[2]
        return (when, *place(*wrist), *world(fingers), *world(thumb))

    values = curve([resolve(k) for k in keys], t)
    hand(side, V(values[0:3]), pole, V(values[3:6]), V(values[6:9]))


# ---------------------------------------------------------------- o celular (mão direita)

# Onde a mão pega o aparelho no bolso da frente.
POCKET = ((.215, .045, .90), (-.1, .15, -1), (-.2, 1, .15))
# De lanterna: à frente e um pouco para fora, para aparecer por trás; a tela para ele, a lâmpada para a frente.
TORCH = ((.285, .37, 1.20), (-1, .15, 0), (0, .2, 1))
# De leitura: diante do peito, a tela para os olhos.
READ = ((.17, .25, 1.24), (-1, .1, .12), (0, .55, .83))


def draw_out(goal, t):
    pole = right * .9 - forward * .7 - UP * .5
    lerp_hand('r', [(0, None, None, None), (.35, *POCKET), (1, *goal)], t, pole)


def light(t):
    reset()
    draw_out(TORCH, t)


def read(t):
    reset()
    draw_out(READ, t)
    nod(30 * smooth((t - .3) / .7))


# ---------------------------------------------------------------- o café (mão esquerda)

DRINK_SECONDS = 1.4  # o de rust/src/world/pack.rs
AT_CHEST = ((-.14, .24, 1.20), (1, .25, 0), (0, 0, 1))


def drink(t):
    """`t` de 0 a 1: da cintura ao peito, à boca, vira, e desce."""
    reset()
    # a boca, do osso da cabeça
    mouth = at('head') + forward * .10 + UP * .015
    tip = curve([(0, 0.0), (.28, 0.0), (.45, 35.0), (.70, 62.0), (.82, 20.0), (1, 0.0)], t)[0]
    near = curve([(0, 0.0), (.14, 0.0), (.40, 1.0), (.74, 1.0), (.92, 0.0), (1, 0.0)], t)[0]
    nod(-14 * tip / 62)
    mouth = at('head') + forward * .10 + UP * (.015 + .02 * tip / 62)
    up = UP * math.cos(math.radians(tip)) - forward * math.sin(math.radians(tip))
    fingers = right * 1.0 + forward * .12
    # o punho que deixa a borda da caneca na boca
    palm = fingers.normalized().cross(up).normalized()
    if palm.dot(-forward) < 0:
        palm = -palm
    drinking = mouth + forward * .042 - up * .055 - fingers.normalized() * objetos.MUG_AT[0] \
        - palm * objetos.MUG_AT[1] - up * objetos.MUG_AT[2]
    chest = place(*AT_CHEST[0])
    low = place(-.24, .16, 1.02)
    base = chest.lerp(low, smooth(1 - t / .14) if t < .14 else smooth((t - .86) / .14))
    wrist = base.lerp(drinking, near)
    pole = -right * .8 - UP * .8 - forward * .1
    hand('l', wrist, pole, fingers, up)


# ---------------------------------------------------------------- mancar (perna direita)

# Metros por volta: os mesmos do jogo em passos.rs. O pé são recua a volta inteira de apoio; o ferido, pouco.
LIMP_WALK, LIMP_RUN = 1.75, 3.0


def lead_of(clip):
    """Em que ponto da volta o pé esquerdo está mais à frente, para as misturas com o passo não brigarem."""
    first, last = bpy.data.actions[clip].frame_range
    gaps = []
    for i in range(40):
        reset()
        use(clip, first + (last - first) * i / 40)
        gaps.append(at('foot_l').y - at('foot_r').y)
    animation.action = None
    return gaps.index(max(gaps)) / 40


LEAD = {'mancando': lead_of('andando'), 'mancando_correndo': lead_of('correndo')}
GAITS = {
    # metros, apoio (são, ferido), quando o ferido pisa, altura do quadril, tronco, arrasto
    'mancando': dict(metres=LIMP_WALK, stance=(.60, .46), hurt_at=.54, hips=.905, lean=15, roll=9, lift=(.11, .035)),
    'mancando_correndo': dict(metres=LIMP_RUN, stance=(.32, .22), hurt_at=.54, hips=.87, lean=24, roll=11,
                              lift=(.20, .09)),
}


def foot_at(g, phase, side):
    """(avanço da planta, calcanhar, altura do pé, apoiado) de um pé na fase da volta."""
    stance = g['stance'][0 if side == 'l' else 1]
    offset = 0 if side == 'l' else g['hurt_at']
    p = (phase - offset) % 1
    travel = g['metres'] * stance
    middle = .0 if side == 'l' else .03
    if p < stance:
        u = p / stance
        heel = 34 * max(0, (u - .65) / .35) ** 2 if side == 'l' else 8 * max(0, (u - .7) / .3)
        return middle + travel * (.5 - u), heel, 0.0, True
    u = (p - stance) / (1 - stance)
    y0, y1 = -travel / 2, travel / 2
    speed = -g['metres'] * (1 - stance)
    y = ((2 * u ** 3 - 3 * u ** 2 + 1) * y0 + (u ** 3 - 2 * u ** 2 + u) * speed
         + (-2 * u ** 3 + 3 * u ** 2) * y1 + (u ** 3 - u ** 2) * speed)
    lift = g['lift'][0 if side == 'l' else 1] * math.sin(math.pi * u) ** 2
    end = 34 if side == 'l' else 8
    return middle + y, end * (1 - smooth(u * 1.6)), lift, False


def clutch():
    """A mão direita aperta o lado do corpo."""
    side = at('spine_01') + right * .175 + forward * .085 + UP * .03
    hand('r', side, right - forward * .5 + UP * .1, -right * .7 + forward * .2 - UP * .6, forward * .6 + UP)


def limp(name, phase):
    g = GAITS[name]
    reset()
    # A fase 0 é a do passo do jogo: o pé esquerdo está mais à frente quando o de `andando` também está.
    p = (phase - LEAD[name]) % 1
    # O corpo despenca em cima da perna ferida e passa o resto do tempo na sã.
    on_hurt = math.sin(math.pi * min(max((p - g['hurt_at']) / g['stance'][1], 0), 1))
    on_good = math.sin(math.pi * min(p / g['stance'][0], 1))
    hips = g['hips'] + .028 * on_good - .065 * on_hurt
    feet = {s: foot_at(g, p, s) for s, _ in SIDES}
    # Onde a perna não alcança, o quadril desce.
    for s, sign in SIDES:
        y, _, lift, _ = feet[s]
        leg = (at(f'calf_{s}') - at(f'thigh_{s}')).length + (at(f'foot_{s}') - at(f'calf_{s}')).length
        flat = abs(y - .04)
        hips = min(hips, REST[f'foot_{s}'].z + lift + math.sqrt(max((.995 * leg) ** 2 - flat ** 2, .04))
                   + (REST['pelvis'].z - at(f'thigh_{s}').z))
    sway = -.045 * on_good + .02 * on_hurt
    torso((sway, -.04, hips), lean=g['lean'] + 6 * on_hurt, roll=g['roll'] * on_hurt - 3 * on_good,
          twist=7 * math.cos(math.tau * p), nod=2 - 4 * on_hurt)
    for s, sign in SIDES:
        y, heel, lift, _ = feet[s]
        keep_foot(s, planted(sign * .13, y - .04, heel, s, lift), forward + right * sign * .12, heel)
    clutch()
    swing = math.cos(math.tau * p)
    shoulder = at('upperarm_l')
    wide = .20 + .10 * on_hurt
    hand('l', shoulder - right * wide - UP * (.52 - .14 * on_hurt) + forward * (.04 - .2 * swing),
         -forward - right * .5)


def limp_still():
    reset()
    torso((-.05, -.04, .945), lean=17, roll=-4, nod=8)
    keep_foot('l', planted(-.14, .03, 0, 'l'), forward - right * .1)
    keep_foot('r', planted(.19, -.02, 20, 'r'), forward - right * .15, 20)
    clutch()


# ---------------------------------------------------------------- embaixo da mesa

# O vão de uma mesa tem 0,71 m. Sentado no chão, dobrado sobre os joelhos, o jogador vira-se de lado: o comprido
# do corpo corre pela largura da mesa, com o quadril para o lado do gaveteiro.
HIDDEN_TOP = .66


def basis_of(clip):
    """A pose do primeiro quadro de um clip que o jogador.glb já tem, osso a osso."""
    reset()
    use(clip, bpy.data.actions[clip].frame_range[0])
    found = {b.name: b.matrix_basis.copy() for b in arm.pose.bones}
    animation.action = None
    return found


def curled():
    """Sentado no chão, os joelhos para cima, dobrado sobre eles e com os braços em volta das canelas."""
    reset()
    torso((.0, -.13, .155), lean=62, nod=34)
    for side, sign in SIDES:
        keep_foot(side, place(sign * .15, .26 if side == 'l' else .21, REST[f'foot_{side}'].z),
                  forward + right * sign * .2 + UP * .7)
    for side, sign in SIDES:
        knee = at(f'calf_{side}')
        shin = knee.lerp(at(f'foot_{side}'), .35) + forward * .07 - right * sign * .02
        hand(side, shin, right * sign * .5 + UP * .2 - forward * .6)
    return {b.name: b.matrix_basis.copy() for b in arm.pose.bones}


CROUCHED, CURLED = basis_of('agachado'), curled()


def under_desk(k):
    """O caminho todo: até 0,6 ele passa de agachado a encolhido, de frente para fora; de 0,6 a 1 vira-se de lado
    lá dentro."""
    turned = smooth((k - .6) / .4)
    s = smooth(k / .6)
    # virado para a direita dele, que na mesa é o lado oposto ao gaveteiro
    reset(-90 * turned, 0, .09 * turned)
    for b in arm.pose.bones:
        (l0, q0, _), (l1, q1, _) = CROUCHED[b.name].decompose(), CURLED[b.name].decompose()
        b.matrix_basis = Matrix.LocRotScale(l0.lerp(l1, s), q0.slerp(q1, s), None)
    update()
    # No meio do caminho a mistura dos ossos afundaria um joelho no chão: o corpo sobe o que faltar.
    arm.location.z -= min(posed_mesh()[:, 2].min(), 0.0)
    update()


def curled_up():
    under_desk(1.0)


BREATH = 36  # poses de uma respiração: três segundos


def breathing(i):
    """Encolhido e parado, as costas sobem e descem um pouco."""
    curled_up()
    full = .5 - .5 * math.cos(math.tau * i / BREATH)
    for bone, degrees in (('spine_01', -2.5), ('spine_03', -2.0), ('neck_01', 3.0)):
        b = arm.pose.bones[bone]
        b.matrix_basis = b.matrix_basis @ Matrix.Rotation(math.radians(degrees * full), 4, 'X')
    update()


# ---------------------------------------------------------------- as ações demoradas

# O que as mãos fazem em rust/src/world/acts.rs: cada animação vai de 0 a 1 junto com a ação, com os segundos
# de lá. O corpo está parado diante da coisa, à distância de `act_stand`: aqui ela fica em (lado, frente,
# altura) a partir dos pés. Só a de duas mãos mexe no braço da lanterna.
ACT_SECONDS = {'cafe': 8.0, 'cracha': 1.2, 'chave': 1.6, 'barra': 1.5, 'alavanca': .9, 'fusivel': 1.4,
               'gaveta': .9, 'pe_de_cabra': 2.4, 'revistar': 1.8, 'imprimir': 1.6}
FORWARD, UPWARD, LEFT, RIGHT, DOWN = (0, 1, 0), (0, 0, 1), (-1, 0, 0), (1, 0, 0), (0, 0, -1)


def stand(lean=0.0, drop=0.0, back=0.0, twist=0.0, looks=0.0, shift=0.0, turn_head=0.0):
    """De pé com os pés no lugar; o quadril desce `drop`, vai `back` para trás e `shift` para a direita."""
    reset()
    hips = REST['pelvis']
    torso((hips.x + shift, hips.y - back, hips.z - drop), lean=lean, twist=twist, nod=looks)
    for s, sign in SIDES:
        keep_foot(s, place(REST[f'foot_{s}'].x, REST[f'foot_{s}'].y, REST[f'foot_{s}'].z), forward + right * sign * .15)
    if turn_head:
        for bone in ('neck_01', 'head'):
            turn(bone, Quaternion(UP, math.radians(turn_head / 2)))


def palm_of(side, fingers, thumb):
    f = V(fingers).normalized()
    t = (V(thumb) - f * V(thumb).dot(f)).normalized()
    return f, f.cross(t) * (-1 if side == 'r' else 1), t


def grab(side, target, fingers, thumb, offset=(.095, .025, .0)):
    """O punho que deixa em `target` o ponto da mão que está a `offset` dele: (punho, dedos, polegar)."""
    f, p, t = palm_of(side, fingers, thumb)
    wrist = V(target) - f * offset[0] - p * offset[1] - t * offset[2]
    return tuple(wrist), tuple(f), tuple(t)


FREE = (None, None, None)


def reach(side, keys, t, pole=None):
    pole = pole or (right * (-.7 if side == 'l' else .7) - UP * .9 - forward * .25)
    lerp_hand(side, [(when, *key) for when, key in keys], t, pole)


def act_coffee(t):
    """Põe a caneca, aperta o botão, espera com a mão no balcão, olha para trás e pega."""
    lean, looks, back, turned, shift = curve([
        (0, 6, 8, .0, 0, 0), (.07, 27, 8, .08, 0, 0), (.11, 27, 8, .08, 0, 0), (.16, 20, 2, .05, 0, 0),
        (.20, 20, 2, .05, 0, 0), (.27, 9, 16, .0, 0, .02), (.42, 9, 16, .0, 0, .035), (.46, 7, 2, .0, 62, .03),
        (.55, 7, 2, .0, 66, .03), (.60, 9, 16, .0, 0, .0), (.74, 11, 18, .0, 0, -.03), (.78, 7, 2, .0, -48, -.03),
        (.83, 7, 2, .0, -48, -.03), (.88, 12, 16, .02, 0, 0), (1, 25, 10, .07, 0, 0)], t)
    stand(lean, back=back, looks=looks, shift=shift, turn_head=turned)
    cup = objetos.MUG_AT
    mug = grab('l', (-.10, .64, 1.027), (.75, .66, 0), UPWARD, cup)
    over = grab('l', (-.13, .50, 1.13), (.8, .6, 0), UPWARD, cup)
    chest = grab('l', (-.12, .28, 1.12), (1, .25, 0), UPWARD, cup)
    button = grab('l', (-.01, .715, 1.31), (.12, 1, .05), (1, -.1, .2), (.20, .0, .0))
    before = grab('l', (-.04, .62, 1.30), (.12, 1, .05), (1, -.1, .2), (.20, .0, .0))
    counter = grab('l', (-.33, .40, .975), (-.15, 1, -.05), (1, .15, 0), (.09, .02, 0))
    reach('l', [(0, chest), (.05, over), (.085, mug), (.105, mug), (.125, over), (.155, before), (.17, button),
                (.185, button), (.20, before), (.27, counter), (.86, counter), (.93, over), (.975, mug), (1, mug)], t)


def act_card(t):
    """Leva o crachá ao leitor, encosta e segura até ele aceitar."""
    lean, looks = curve([(0, 0, 0), (.3, 7, 4), (.9, 7, 4), (1, 4, 2)], t)
    stand(lean, looks=looks)
    flat = ((.25, 1, .1), (.1, -.1, 1))
    low = grab('l', (-.18, .30, 1.10), *flat, objetos.CARD_AT)
    near = grab('l', (-.15, .42, 1.33), *flat, objetos.CARD_AT)
    on = grab('l', (-.15, .475, 1.35), *flat, objetos.CARD_AT)
    slid = grab('l', (-.15, .475, 1.32), *flat, objetos.CARD_AT)
    reach('l', [(0, FREE), (.12, low), (.26, near), (.34, on), (.6, slid), (.9, on), (1, near)], t)


def act_key(t):
    """Enfia a chave, gira, puxa e baixa a maçaneta."""
    lean, looks = curve([(0, 0, 0), (.25, 13, 12), (.7, 13, 12), (.85, 9, 6), (1, 9, 4)], t)
    stand(lean, back=.02, looks=looks)
    level, turned = ((0, 1, 0), (0, 0, 1)), ((0, 1, 0), (.95, 0, .25))
    tip = (objetos.KEY_AT[0] + .05, objetos.KEY_AT[1], objetos.KEY_AT[2])
    low = grab('l', (-.18, .36, 1.05), *level, tip)
    before = grab('l', (-.15, .52, 1.19), *level, tip)
    inside = grab('l', (-.15, .59, 1.19), *level, tip)
    twisted = grab('l', (-.15, .59, 1.19), *turned, tip)
    out_again = grab('l', (-.15, .50, 1.19), *level, tip)
    grip_at = (.105, .025, .0)
    # a maçaneta vai do eixo para o lado das dobradiças
    handle = grab('l', (-.21, .555, 1.30), (.25, .95, -.05), (1, -.2, 0), grip_at)
    pressed = grab('l', (-.20, .555, 1.23), (.25, .9, -.35), (1, -.2, .1), grip_at)
    reach('l', [(0, FREE), (.12, low), (.24, before), (.33, inside), (.42, inside), (.50, twisted), (.56, inside),
                (.63, twisted), (.67, twisted), (.73, out_again), (.81, handle), (.95, pressed), (1, pressed)], t)


def act_bar(t):
    """As duas mãos por baixo da barra: solta, levanta e puxa para si."""
    up, near = smooth((t - .35) / .4), smooth((t - .6) / .4)
    effort = math.sin(math.pi * min(max((t - .25) / .4, 0), 1))
    lean, drop, back = curve([(0, 0, 0, 0), (.25, 17, .07, .05), (.35, 17, .08, .05), (.75, 5, .02, .05), (1, -3, .01, .05)], t)
    stand(lean, drop, back, looks=8 - 3 * up)
    y, z = .55 - .16 * near, 1.05 + .20 * up - .035
    for side, sign in SIDES:
        outward = LEFT if side == 'l' else RIGHT
        held = grab(side, (sign * .25, y, z), (0, 1, .15), outward, (.085, .012, .0))
        ready = grab(side, (sign * .25, .42, .97), (0, 1, .1), outward, (.085, .012, .0))
        reach(side, [(0, FREE), (.16, ready), (.26, held), (1, held)], t,
              right * sign * (.55 + .2 * effort) - UP * .8 - forward * .5)


def lever_tip(degrees):
    """A ponta da alavanca a `degrees` de estar em pé: ver `breaker_lever`."""
    a = math.radians(degrees)
    return -.15, .70 - .095 - .165 * math.sin(a), 1.4 + .165 * math.cos(a)


def act_lever(t):
    """Segura a alavanca no alto e a puxa para baixo com o peso do corpo."""
    pulled = smooth((t - .45) / .5)
    lean, drop, back = curve([(0, 0, 0, 0), (.38, 6, 0, -.01), (.45, 4, 0, 0), (.95, 13, .06, .03), (1, 12, .05, .03)], t)
    stand(lean, drop, back, looks=-4 + 12 * pulled)
    keys = [(0, FREE), (.18, grab('l', (-.17, .38, 1.45), (0, 1, .5), RIGHT, (.09, .035, 0)))]
    # a ponta anda em arco: um ponto a cada passo
    for i in range(11):
        k = smooth(i / 10)
        tilt = (0, 1, .35 - .75 * k)
        keys.append((.38 if i == 0 else .45 + .05 * i, grab('l', lever_tip(30 + 120 * k), tilt, RIGHT, (.09, .035, 0))))
    reach('l', keys, t)


def act_fuse(t):
    """Encaixa o fusível com um empurrão e gira."""
    lean, looks = curve([(0, 0, 0), (.3, 8, 4), (.55, 6, 4), (.68, 14, 6), (1, 8, 4)], t)
    stand(lean, looks=looks)
    a, b = ((.05, 1, 0), (0, 0, 1)), ((.05, 1, 0), (1, 0, .2))
    low = grab('l', (-.18, .34, 1.15), *a, objetos.FUSE_AT)
    before = grab('l', (-.15, .47, 1.33), *a, objetos.FUSE_AT)
    pushed = grab('l', (-.15, .57, 1.33), *a, objetos.FUSE_AT)
    twisted = grab('l', (-.15, .57, 1.33), *b, objetos.FUSE_AT)
    reach('l', [(0, FREE), (.15, low), (.34, before), (.50, before), (.62, pushed), (.70, pushed), (.88, twisted),
                (1, twisted)], t)


def act_drawer(t):
    """Curva-se, pega o puxador e puxa a gaveta."""
    out = smooth((t - .4) / .6)
    lean, drop, back = curve([(0, 0, 0, 0), (.36, 38, .13, .10), (1, 24, .10, .10)], t)
    stand(lean, drop, back, looks=2)
    pull = grab('l', (-.15, .645 - .30 * out, .855), (0, 1, -.2), RIGHT, (.10, .02, 0))
    near = grab('l', (-.16, .46, .95), (0, 1, -.3), RIGHT, (.10, .02, 0))
    reach('l', [(0, FREE), (.22, near), (.36, pull), (1, pull)], t)


def act_pry(t):
    """Enfia a unha na fresta e dá três trancos."""
    heave = t * 3 % 1 if t < 1 else 1.0
    pulled = smooth((heave - .35) / .25) * (1 - smooth((heave - .7) / .2)) if t < 1 else 1.0
    enter = smooth(t / .1)
    stand(16 - 13 * pulled, .07 + .02 * pulled, .03 + .07 * pulled, twist=16 * pulled, looks=6, shift=-.03 * pulled)
    tip = V((.30, .64, 1.08))
    # da mão à unha: quase de través diante do peito, e puxado para si no tranco
    way = V((.88, .42, -.10)).lerp(V((.72, .66, -.04)), pulled).normalized()
    middle = tip - way * .40 - V((0, .12, 0)) * (1 - enter)
    fingers = V((-1, 0, .1)) - way * V((-1, 0, .1)).dot(way)
    wrist, f, th = grab('r', middle, fingers, way, objetos.BAR_AT)
    hand('r', place(*wrist), right * .8 - UP * .7 - forward * .5, V(f), V(th))
    other = middle - way * .17
    wrist, f, th = grab('l', other, V((1, 0, .15)) - way * V((1, 0, .15)).dot(way), way, (.09, .03, 0))
    hand('l', place(*wrist), -right * .8 - UP * .7 - forward * .3, V(f), V(th))


def act_search(t):
    """Um joelho no chão, a mão no bolso dele, e volta com o crachá."""
    down = smooth(t / .32)
    up = smooth((t - .82) / .18) * .35
    k = down - up
    reset()
    torso((REST['pelvis'].x, -.10 * k, REST['pelvis'].z - .47 * k), lean=34 * k, nod=22 * k)
    keep_foot('l', V(REST['foot_l']) + forward * .16 * k, forward - right * .25)
    keep_foot('r', planted(.13, -.24 * k, 62 * k, 'r'), forward + right * .1 - UP * .3 * k, 62 * k)
    dip = math.sin(math.tau * 2 * t) * .02
    pocket = grab('l', (-.05 + dip, .56, .24), (.1, .7, -.8), (1, .1, 0), (.15, .02, 0))
    above = grab('l', (-.10, .48, .46), (.1, .8, -.6), (1, .1, 0), (.15, .02, 0))
    found = grab('l', (-.10, .38, .95), (.4, .8, .3), (0, -.2, 1), objetos.CARD_AT)
    reach('l', [(0, FREE), (.28, above), (.38, pocket), (.68, pocket), (.76, above), (1, found)], t)


def act_print(t):
    """Aperta a tecla da impressora e acompanha o papel com a mão."""
    lean, drop, back = curve([(0, 0, 0, 0), (.2, 26, .05, .07), (.35, 26, .05, .07), (.9, 20, .04, .06), (1, 14, .03, .04)], t)
    stand(lean, drop, back, looks=8)
    key = ((.05, 1, -.45), RIGHT)
    before = grab('l', (-.04, .53, .98), *key, (.19, .0, .0))
    pressed = grab('l', (-.04, .56, .915), *key, (.19, .0, .0))
    wait = [grab('l', (-.14 - .02 * (i % 2), .52, .95), (.1, 1, -.25), RIGHT, (.10, .03, 0)) for i in range(4)]
    reach('l', [(0, FREE), (.15, before), (.21, pressed), (.27, pressed), (.36, before)]
          + [(.48 + .14 * i, w) for i, w in enumerate(wait)] + [(1, wait[-1])], t)


def spray(t):
    """Ergue o extintor pela alça e o aponta para a frente; o fim é para o jogo tremer em cima dele."""
    reset()
    ready = grab('l', (-.17, .34, 1.12), (.12, 1, -.05), UPWARD, objetos.TANK_AT)
    side = grab('l', (-.30, .10, .82), (.05, 1, -.3), UPWARD, objetos.TANK_AT)
    kick = .012 * math.sin(math.tau * (t - .7) / .15) if t > .7 else 0
    reach('l', [(0, FREE), (.25, side), (.7, ready), (1, ready)], t)
    if kick:
        turn('lowerarm_l', pitch(-kick * 160))


# ---------------------------------------------------------------- o golpe do pé de cabra

# Três variações do mesmo golpe (`swing`, em rust/src/rules/tuning.rs), e cada animação vai de 0 a 1 junto com ele; o
# acerto cai em `lands / seconds`. Duras, como num jogo de PS1: guarda, armado, acerto e volta, em linha de uma à outra,
# sem acompanhamento. O armado e o acerto seguram a pose por um instante, o tronco gira pouco e o pé quase não sai do
# lugar. A cada chave: onde a mão direita segura a barra (lado, frente, altura) e para onde a garra aponta, os dois
# vistos do peito; o giro do tronco (negativo vira para a direita), a inclinação, o quanto o quadril desce e avança e o
# passo do pé esquerdo. As três começam e terminam na guarda.
# Meia largura e meia fundura do tronco com a grossura do antebraço, e o raio em volta da cabeça.
TORSO, HEAD_ROOM = (.19, .16), .15
GUARD = ((.16, .34, 1.12), (.05, .55, .80), -8, 6, .04, .02, .12)
IMPACT = .18 / .52


def blow_keys(armed, hit):
    return [(0.0, *GUARD), (.15, *armed), (.24, *armed), (IMPACT, *hit), (.66, *hit), (.90, *GUARD), (1.0, *GUARD)]


# Da direita para a esquerda.
BLOW_1 = blow_keys(((.28, .24, 1.44), (.45, -.55, .70), -20, 2, .04, 0, .12),
                   ((-.06, .52, 1.18), (-.65, .75, -.10), 14, 14, .07, .07, .22))
# O revés: da esquerda para a direita, com as costas da garra.
BLOW_2 = blow_keys(((-.20, .30, 1.40), (-.60, -.45, .66), 18, 4, .04, 0, .12),
                   ((.18, .52, 1.16), (.70, .70, -.10), -16, 14, .07, .07, .22))
# De cima para baixo: a barra acima da cabeça, de um lado dela.
BLOW_3 = blow_keys(((.24, .22, 1.72), (.15, -.55, .82), -14, -6, .02, -.03, .12),
                   ((.17, .55, 1.06), (-.04, .92, -.39), 4, 18, .11, .09, .24))


def mix(keys, t):
    """A chave em `t`: entre duas, em linha; de duas iguais, parada."""
    for a, b in zip(keys, keys[1:]):
        if t <= b[0]:
            k = (t - a[0]) / (b[0] - a[0])
            blend = lambda x, y: x + (y - x) * k
            return [blend(V(a[1]), V(b[1])), blend(V(a[2]), V(b[2])).normalized()] + [blend(x, y) for x, y in zip(a[3:], b[3:])]
    return [V(keys[-1][1]), V(keys[-1][2]).normalized(), *keys[-1][3:]]


def swing_pose(grip, way, twist, lean, drop, ahead, step, out_by=0.0, lifted=0.0):
    """A barra nas duas mãos, o tronco por trás dela e os pés plantados, o esquerdo à frente. `out_by` afasta as mãos
    do peito, em metros."""
    reset()
    hips = REST['pelvis']
    torso((hips.x, hips.y + ahead, hips.z - drop), lean=lean, twist=twist, nod=-lean * .5)
    left = V(REST['foot_l']) + forward * step + UP * lifted
    keep_foot('l', left, forward - right * .2)
    keep_foot('r', V(REST['foot_r']) - forward * step * .25, forward + right * .25)
    chest = Quaternion(UP, math.radians(twist))
    front, aside = chest @ forward, chest @ right
    middle = V((at('spine_02').x, at('spine_02').y, 0))
    grip = middle + aside * grip.x + front * (grip.y + out_by) + UP * grip.z
    way = (chest @ way).normalized()
    across = chest @ V((-1, 0, .1))
    if abs(across.normalized().dot(way)) > .9:
        across = V((0, 0, 1))
    fingers = across - way * across.dot(way)
    wrist, f, th = grab('r', grip, fingers, way, objetos.BAR_AT)
    BAR[:] = grip - way * .34, grip + way * .52
    # os cotovelos abertos, cada um para o seu lado
    hand('r', V(wrist), aside * 1.0 - UP * .35 + front * .1, V(f), V(th))
    other = grip - way * .15
    inward = -fingers - way * (-fingers).dot(way)
    wrist, f, th = grab('l', other, inward, way, (.09, .03, 0))
    hand('l', V(wrist), -aside * 1.0 - UP * .45 + front * .15, V(f), V(th))


CLEARANCE = .025
ARM_BONES = ('clavicle', 'upperarm', 'lowerarm', 'hand', 'index', 'middle', 'ring', 'pinky', 'thumb')


def bar_cuts():
    """Se o pé de cabra, na mão, corta a malha do corpo na pose de agora; braços e mãos não contam."""
    deps = bpy.context.evaluated_depsgraph_get()
    groups = [g.name for g in body.vertex_groups]
    of_arm = [sum(g.weight for g in v.groups if groups[g.group].startswith(ARM_BONES)) > .25 for v in body.data.vertices]

    def tree(thing, keep):
        posed = thing.evaluated_get(deps)
        return BVHTree.FromPolygons([posed.matrix_world @ v.co for v in posed.data.vertices],
                                    [list(p.vertices) for p in posed.data.polygons if keep(p)])

    trunk = tree(body, lambda p: not any(of_arm[i] for i in p.vertices))
    bar = bpy.data.objects['pe_de_cabra'].evaluated_get(deps)
    # Com folga: entre uma pose gravada e a outra o jogo mistura os giros, e a barra sai um pouco do caminho.
    return bool(trunk.overlap(tree(bpy.data.objects['pe_de_cabra'], lambda p: True))) \
        or any(trunk.find_nearest(bar.matrix_world @ v.co)[3] < CLEARANCE for v in bar.data.vertices)


def clearing(keys, frames):
    """Quanto afastar as mãos do peito em cada quadro para nenhum braço o atravessar, sem trancos de um ao outro."""
    need = []
    for i in range(frames):
        values = mix(keys, i / (frames - 1))
        out_by = 0.0
        swing_pose(*values, out_by)
        while (arm_depth()[0] < 1.02 or bar_cuts()) and out_by < .3:
            out_by += .01
            swing_pose(*values, out_by)
        need.append(out_by)
    wide = [max(need[max(i - 2, 0):i + 3]) for i in range(frames)]
    smoothed = [sum(wide[max(i - 1, 0):i + 2]) / len(wide[max(i - 1, 0):i + 2]) for i in range(frames)]
    # As pontas são a guarda, como o clipe dela: a correção dos vizinhos não as desloca.
    return [need[0], *smoothed[1:-1], need[-1]]


CLEAR = {}
BAR = [V((0, 9, 0)), V((0, 9, 0))]


def blow(keys, i, frames):
    if id(keys) not in CLEAR:
        CLEAR[id(keys)] = clearing(keys, frames)
    swing_pose(*mix(keys, i / (frames - 1)), CLEAR[id(keys)][i])


HELD = [(0.0, *GUARD), (1.0, *GUARD)]


def guard():
    blow(HELD, 0, 2)


# ---------------------------------------------------------------- o bloqueio

# A barra atravessada diante do peito, uma mão perto de cada ponta: (onde a direita segura, lado, frente e altura a
# partir do peito; para onde a garra aponta; quanto o tronco se inclina; quanto o quadril desce).
BLOCK = ((.12, .41, 1.35), (-1, .04, .10), 9, .07)
# O golpe chega: a barra volta para o corpo, uma ponta cede e o corpo afunda atrás dela.
JOLT = ((.14, .31, 1.31), (-1, .12, -.06), -5, .12)
# Entre as duas mãos, na barra.
SPREAD = .28


def block_pose(grip, way, lean, drop, out_by=0.0):
    reset()
    hips = REST['pelvis']
    torso((hips.x, hips.y, hips.z - drop), lean=lean, nod=6)
    keep_foot('l', V(REST['foot_l']) + forward * .18, forward - right * .2)
    keep_foot('r', V(REST['foot_r']) - forward * .10, forward + right * .25)
    middle = V((at('spine_02').x, at('spine_02').y, 0))
    grip = middle + right * grip.x + forward * (grip.y + out_by) + UP * grip.z
    way = way.normalized()
    BAR[:] = grip - way * .30, grip + way * .36
    # as duas palmas para a frente, os polegares um para o outro, os cotovelos baixos e abertos
    wrist, f, th = grab('r', grip, forward + UP * .35, way, objetos.BAR_AT)
    hand('r', V(wrist), right * .8 - UP * 1.0 - forward * .1, V(f), V(th))
    wrist, f, th = grab('l', grip + way * SPREAD, forward + UP * .35, -way, (.09, .03, 0))
    hand('l', V(wrist), -right * .8 - UP * 1.0 - forward * .1, V(f), V(th))


def block_values(k):
    """De 0, a barra firme, a 1, o fundo do tranco."""
    return [V(BLOCK[0]).lerp(V(JOLT[0]), k), V(BLOCK[1]).lerp(V(JOLT[1]), k),
            BLOCK[2] + (JOLT[2] - BLOCK[2]) * k, BLOCK[3] + (JOLT[3] - BLOCK[3]) * k]


def blocking(k):
    out_by = 0.0
    block_pose(*block_values(k), out_by)
    while arm_depth()[0] < 1.02 and out_by < .3:
        out_by += .01
        block_pose(*block_values(k), out_by)


def parry(t):
    """O tranco: entra de uma vez e volta devagar à barra firme."""
    blocking(t / .15 if t < .15 else 1 - smooth((t - .15) / .85))


# ---------------------------------------------------------------- o pé de cabra carregado, e o fôlego

# Com a barra na mão e sem golpear, o jogo usa só os braços destas duas poses, por cima dos passos: atravessada diante
# do peito, a garra para cima e para a esquerda dele. De pé, e agachado, em que o tronco dobrado as levaria para dentro
# das coxas. (onde a direita segura: lado, frente e altura a partir de `spine_02`; para onde a garra aponta)
CARRY = ((.13, .33, .13), (-.75, .40, .50))
CARRY_LOW = ((.17, .52, -.12), (-1.0, .40, -.10))


def carried(grip, way, base=None):
    """`base` é a pose de um passo, osso a osso: os braços são resolvidos em cima do tronco dela."""
    reset()
    if base:
        for b in arm.pose.bones:
            b.matrix_basis = base[b.name].copy()
        update()
    chest = (arm.matrix_world @ arm.pose.bones['spine_03'].matrix).to_quaternion() \
        @ arm.data.bones['spine_03'].matrix_local.to_quaternion().inverted()
    front = chest @ V((0, 1, 0))
    front.z = 0
    front.normalize()
    aside = front.cross(UP)
    spine = at('spine_02')
    grip = V((spine.x, spine.y, spine.z)) + aside * grip[0] + front * grip[1] + UP * grip[2]
    way = (aside * way[0] + front * way[1] + UP * way[2]).normalized()
    fingers = V((-1, 0, .1)) - way * V((-1, 0, .1)).dot(way)
    wrist, f, th = grab('r', grip, fingers, way, objetos.BAR_AT)
    hand('r', V(wrist), aside - UP * .6 + front * .1, V(f), V(th))
    inward = -fingers.normalized()
    wrist, f, th = grab('l', grip - way * .17, inward, way, (.09, .03, 0))
    hand('l', V(wrist), -aside - UP * .6 + front * .1, V(f), V(th))
    BAR[:] = grip - way * .34, grip + way * .52


def carry():
    carried(*CARRY)


def carry_low():
    carried(*CARRY_LOW, base=CROUCHED)


# Quanto faltou às mãos para chegar aos joelhos, em cada pose: se faltar, elas pendem no ar.
SHORT = []

# Poses de uma tomada de ar: as costas sobem e descem. A volta inteira dura o que o jogo disser (`gestos.rs`).
PANT = 16


def doubled_over(full):
    """Curvado, os pés abertos e os joelhos dobrados; `full` é quanto o peito está cheio, de 0 a 1."""
    reset()
    hips = REST['pelvis']
    torso((hips.x, hips.y - .17, hips.z - .25 + .045 * full), lean=62 - 17 * full, nod=2 - 30 * full)
    for s, sign in SIDES:
        keep_foot(s, place(sign * .17, REST[f'foot_{s}'].y + (.04 if s == 'l' else -.03), REST[f'foot_{s}'].z),
                  forward + right * sign * .2)


def pant(i):
    """De mãos nas coxas, rente aos joelhos, os cotovelos para fora."""
    doubled_over(.5 - .5 * math.cos(math.tau * i / PANT))
    for s, sign in SIDES:
        wrist = at(f'thigh_{s}').lerp(at(f'calf_{s}'), .62) + forward * .075 + UP * .075
        hand(s, wrist, right * sign + UP * .25 - forward * .2,
             -UP * .8 + forward * .35 - right * sign * .35, forward * .5 - right * sign + UP * .2)
        SHORT.append((at(f'hand_{s}') - wrist).length)


def pant_with_bar(i):
    """A barra deitada à frente dos joelhos, uma mão perto de cada um: os braços descansam sobre as coxas."""
    doubled_over(.5 - .5 * math.cos(math.tau * i / PANT))
    knees = at('calf_l').lerp(at('calf_r'), .5)
    way = (-right + UP * .04).normalized()
    middle = knees + forward * .13 + UP * .13
    grip = middle - way * .17
    BAR[:] = grip - way * .20, grip + way * .50
    wrist, f, th = grab('r', grip, forward - UP * .5, way, objetos.BAR_AT)
    hand('r', V(wrist), right * 1.0 + UP * .1 - forward * .2, V(f), V(th))
    wrist, f, th = grab('l', grip + way * .34, forward - UP * .5, -way, (.09, .03, 0))
    hand('l', V(wrist), -right * 1.0 + UP * .1 - forward * .2, V(f), V(th))


ACTS = {'cafe': act_coffee, 'cracha': act_card, 'chave': act_key, 'barra': act_bar, 'alavanca': act_lever,
        'fusivel': act_fuse, 'gaveta': act_drawer, 'pe_de_cabra': act_pry, 'revistar': act_search,
        'imprimir': act_print}

# ---------------------------------------------------------------- os clips

PATHS = 13
CYCLE = 24
# Os quadros de cada golpe, igualmente espaçados no tempo dele.
BLOW_FRAMES = 27
CLIPS = {
    # nome: (poses, metros por volta)
    'iluminar': ([lambda i=i: light(i / (PATHS - 1)) for i in range(PATHS)], None),
    'ler': ([lambda i=i: read(i / (PATHS - 1)) for i in range(PATHS)], None),
    'beber': ([lambda i=i: drink(i / round(DRINK_SECONDS * FPS)) for i in range(round(DRINK_SECONDS * FPS) + 1)], None),
    'mancando_parado': ([limp_still, limp_still], None),
    'mancando': ([lambda i=i: limp('mancando', i / CYCLE) for i in range(CYCLE + 1)], LIMP_WALK),
    'mancando_correndo': ([lambda i=i: limp('mancando_correndo', i / CYCLE) for i in range(CYCLE + 1)], LIMP_RUN),
    'esconder': ([lambda i=i: under_desk(i / (PATHS + 3)) for i in range(PATHS + 4)], None),
    'escondido': ([lambda i=i: breathing(i) for i in range(BREATH + 1)], None),
    'golpe': ([lambda i=i: blow(BLOW_1, i, BLOW_FRAMES) for i in range(BLOW_FRAMES)], None),
    'golpe2': ([lambda i=i: blow(BLOW_2, i, BLOW_FRAMES) for i in range(BLOW_FRAMES)], None),
    'golpe3': ([lambda i=i: blow(BLOW_3, i, BLOW_FRAMES) for i in range(BLOW_FRAMES)], None),
    'guarda': ([guard, guard], None),
    'bloqueio': ([lambda: blocking(0.0), lambda: blocking(0.0)], None),
    'aparo': ([lambda i=i: parry(i / 11) for i in range(12)], None),
    'carregando': ([carry, carry], None),
    'carregando_agachado': ([carry_low, carry_low], None),
    'ofegante': ([lambda i=i: pant(i) for i in range(PANT + 1)], None),
    'ofegante_barra': ([lambda i=i: pant_with_bar(i) for i in range(PANT + 1)], None),
    'extintor': ([lambda i=i: spray(i / (PATHS - 1)) for i in range(PATHS)], None),
}
for act, seconds in ACT_SECONDS.items():
    last = round(seconds * FPS)
    CLIPS[act] = ([lambda i=i, last=last, pose=ACTS[act]: pose(i / last) for i in range(last + 1)], None)


def sample():
    """A pose como o personagem.py a grava: o giro de cada osso desde o repouso, em eixos do mundo, e onde está o quadril."""
    world = arm.matrix_world
    turns = [(world @ arm.pose.bones[n].matrix).to_quaternion()
             @ arm.data.bones[n].matrix_local.to_quaternion().inverted() for n in NAMES]
    return [tuple(q) for q in turns], tuple(at('pelvis'))


def posed_mesh():
    posed = body.evaluated_get(bpy.context.evaluated_depsgraph_get())
    matrix = posed.matrix_world
    return np.array([matrix @ v.co for v in posed.data.vertices])


def check_planted():
    """O pé apoiado não pode sair do lugar, com o corpo avançando os metros da volta."""
    for name, g in GAITS.items():
        for side, offset in (('l', 0), ('r', g['hurt_at'])):
            held = []
            for i in range(CYCLE):
                limp(name, i / CYCLE)
                p = (i / CYCLE - LEAD[name] - offset) % 1
                if p < g['stance'][0 if side == 'l' else 1]:
                    toe = at(f'ball_{side}')
                    held.append((toe.x, toe.y + g['metres'] * p, toe.z))
            worst = max(max(h[a] for h in held) - min(h[a] for h in held) for a in range(3))
            print('PE_DESLIZA_MM', name, side, round(worst * 1000, 1))
            assert worst < .012, (name, side, worst)


def arm_depth():
    """Quanto o antebraço ou a mão entram no tronco ou na cabeça, na pose de agora: abaixo de 1, está dentro."""
    chest = (arm.matrix_world @ arm.pose.bones['spine_03'].matrix).to_quaternion() \
        @ arm.data.bones['spine_03'].matrix_local.to_quaternion().inverted()
    # os eixos do peito, que giram e se inclinam com ele
    side, front = chest @ V((1, 0, 0)), chest @ V((0, 1, 0))
    axis = [at(n) for n in ('pelvis', 'spine_01', 'spine_02', 'spine_03', 'neck_01')]
    head = at('head') + chest @ V((0, .02, .09))
    worst = (9.0, '')
    for s, _ in SIDES:
        elbow, wrist, knuckle = at(f'lowerarm_{s}'), at(f'hand_{s}'), at(f'middle_01_{s}')
        points = [elbow.lerp(wrist, k / 6) for k in range(1, 7)] + [wrist.lerp(knuckle, .7)]
        for i, p in enumerate(points):
            for a, b in zip(axis, axis[1:]):
                k = min(max((p - a).dot(b - a) / (b - a).length_squared, 0.0), 1.0)
                off = p - a.lerp(b, k)
                depth = math.hypot(off.dot(side) / TORSO[0], off.dot(front) / TORSO[1])
                if (off - side * off.dot(side) - front * off.dot(front)).length < .08:
                    worst = min(worst, (depth, f'{s}{i} tronco'))
            worst = min(worst, ((p - head).length / HEAD_ROOM, f'{s}{i} cabeca'))
    # a barra também: da cunha à garra, fina
    for k in range(13):
        p = BAR[0].lerp(BAR[1], k / 12)
        for a, b in zip(axis, axis[1:]):
            u = min(max((p - a).dot(b - a) / (b - a).length_squared, 0.0), 1.0)
            off = p - a.lerp(b, u)
            if (off - side * off.dot(side) - front * off.dot(front)).length < .08:
                worst = min(worst, (math.hypot(off.dot(side) / (TORSO[0] - .04), off.dot(front) / (TORSO[1] - .04)), f'barra {k} tronco'))
        worst = min(worst, ((p - head).length / (HEAD_ROOM - .04), f'barra {k} cabeca'))
    return worst


def check_arms():
    """Nas três variações do golpe, na guarda e no bloqueio, quadro a quadro, nenhum braço atravessa o corpo."""
    failed = []
    for name in ('golpe', 'golpe2', 'golpe3', 'guarda', 'bloqueio', 'aparo'):
        found = []
        for i, pose in enumerate(CLIPS[name][0]):
            pose()
            found.append((*arm_depth(), i))
        depth, what, frame = min(found)
        print('BRACO', name, round(depth, 2), what, 'quadro', frame, 'dentro', sum(d < 1 for d, _, _ in found))
        if depth < 1:
            failed.append(name)
    assert not failed, failed


NAMES = [b.name for b in arm.data.bones]
if out is None:
    data = {'ossos': np.array(NAMES)}
    for clip, (poses, metres) in CLIPS.items():
        frames = []
        for pose in poses:
            pose()
            frames.append(sample())
        data[f'{clip}|giros'] = np.array([f[0] for f in frames], dtype=np.float32)
        data[f'{clip}|quadril'] = np.array([f[1] for f in frames], dtype=np.float32)
        if metres:
            data[f'{clip}|metros'] = np.float32(metres)
    check_planted()
    check_arms()
    print('BRACO carregando e folego: faltam_cm', round(max(SHORT) * 100, 1))
    for pose, what in ((curled_up, 'escondido'), (lambda: under_desk(.6), 'entrando')):
        pose()
        points = posed_mesh()
        print('CAIXA', what, 'x', points[:, 0].min().round(2), points[:, 0].max().round(2),
              'y', points[:, 1].min().round(2), points[:, 1].max().round(2), 'topo', points[:, 2].max().round(2))
    np.savez_compressed(os.path.join(here, 'movimentos_gestos.npz'), **data)
    print('PRONTO movimentos_gestos.npz')
    sys.exit(0)


# ---------------------------------------------------------------- fotos
floor = bpy.data.meshes.new('chao')
floor.from_pydata([(-3, -3, -.012), (3, -3, -.012), (3, 3, -.012), (-3, 3, -.012)], [], [(0, 1, 2, 3)])
scene.collection.objects.link(bpy.data.objects.new('chao', floor))
scene.render.engine = 'BLENDER_WORKBENCH'
scene.view_settings.view_transform = 'Standard'
shading = scene.display.shading
shading.light, shading.color_type = 'STUDIO', 'TEXTURE'
shading.show_specular_highlight = False
scene.display.render_aa = '5'
world = bpy.data.worlds.new('w')
world.color = (.35, .36, .38)
scene.world = world
camera = bpy.data.cameras.new('c')
camera.type, camera.ortho_scale = 'ORTHO', 2.2
eye = bpy.data.objects.new('c', camera)
scene.collection.objects.link(eye)
scene.camera = eye
scene.render.resolution_x, scene.render.resolution_y = 300, 440
SHOWN = {'celular': ('iluminar', 'ler'), 'caneca': ('beber', 'cafe'), 'cracha': ('cracha', 'revistar'),
         'chave': ('chave',), 'fusivel': ('fusivel',), 'extintor': ('extintor',), 'pe_de_cabra': ('pe_de_cabra', 'golpe', 'golpe2', 'golpe3', 'guarda', 'bloqueio', 'aparo', 'carregando', 'carregando_agachado', 'ofegante_barra')}
# Só em parte da ação, como em gestos.rs: (de, até).
PART = {('caneca', 'cafe'): (0, .1), ('chave', 'chave'): (.08, .74), ('cracha', 'revistar'): (.68, 1),
        ('cracha', 'cracha'): (.08, 1), ('fusivel', 'fusivel'): (.08, 1), ('extintor', 'extintor'): (.3, 1)}
# Onde fica a coisa em cada ação, só para as prévias: (centro, tamanho).
STAGE = {'cafe': [((0, .58, .48), (1.6, .6, .96)), ((-.10, .88, 1.17), (.34, .32, .42))],
         'cracha': [((0, .72, 1.1), (1.2, .1, 2.2)), ((-.15, .66, 1.35), (.08, .06, .12))],
         'chave': [((0, .67, 1.1), (1.2, .05, 2.2)), ((-.215, .555, 1.29), (.13, .025, .025))],
         'barra': [((0, .69, 1.1), (1.2, .05, 2.2))],
         'alavanca': [((-.15, .66, 1.45), (.42, .08, .6))], 'fusivel': [((-.15, .66, 1.45), (.42, .08, .6))],
         'gaveta': [((-.15, .95, .5), (.66, .6, 1.0))], 'pe_de_cabra': [((-.09, .79, .85), (.8, .26, 1.7))],
         'imprimir': [((-.3, .69, .76), (1.0, .42, .24))], 'revistar': [((0, .75, .1), (1.4, .4, .2))]}


def look(degrees):
    """0 é de frente; 90, do lado direito dele."""
    a = math.radians(degrees)
    offset = V((math.sin(a), math.cos(a), 0)) * 6 + UP * .5
    eye.location = V((0, 0, .98)) + offset
    eye.rotation_euler = (-offset).to_track_quat('-Z', 'Y').to_euler()


def load(path):
    image = bpy.data.images.load(path)
    w, h = image.size
    pixels = np.array(image.pixels[:], dtype=np.float32).reshape(h, w, 4)
    bpy.data.images.remove(image)
    return pixels


os.makedirs(out, exist_ok=True)
for clip, (poses, _) in CLIPS.items():
    if wanted and clip not in wanted:
        continue
    for o in bpy.data.objects:
        if o.type == 'MESH' and o.name != 'chao' and not o.name.startswith('cena'):
            o.hide_render = o is not body and clip not in SHOWN.get(o.name, ())
    for old in [o for o in bpy.data.objects if o.name.startswith('cena')]:
        bpy.data.objects.remove(old)
    for centre, size in STAGE.get(clip, ()):
        bpy.ops.mesh.primitive_cube_add(size=1, location=centre)
        bpy.context.object.name, bpy.context.object.scale = 'cena', size
        bpy.context.object.display_type = 'WIRE'
        bpy.context.object.color = (.5, .5, .5, 1)
        wire = bpy.context.object.modifiers.new('w', 'WIREFRAME')
        wire.thickness = .012 / max(size)
    count = len(poses)
    picks = sorted({round(k * (count - 1) / 7) for k in range(8)})
    rows = []
    # o bloqueio, de frente, dos dois lados e de costas
    views = (0, 90, -90, 180) if clip in ('bloqueio', 'aparo') else (-35, -90) if clip in ACTS or clip == 'extintor' else (20, 90)
    for view in views:
        tiles = []
        for i in picks:
            poses[i]()
            for name in SHOWN:
                first, last = PART.get((name, clip), (0, 1))
                bpy.data.objects[name].hide_render = clip not in SHOWN[name] or not first <= i / (count - 1) <= last
            look(view)
            path = os.path.join(out, '_q.png')
            scene.render.filepath = path
            bpy.ops.render.render(write_still=True)
            tiles.append(load(path))
            os.remove(path)
        rows.append(np.hstack(tiles))
    sheet = np.vstack(rows[::-1])
    image = bpy.data.images.new(clip, sheet.shape[1], sheet.shape[0], alpha=True)
    image.pixels = sheet.ravel()
    image.filepath_raw, image.file_format = os.path.join(out, f'{clip}.png'), 'PNG'
    image.save()
    print('PRONTO', clip)
