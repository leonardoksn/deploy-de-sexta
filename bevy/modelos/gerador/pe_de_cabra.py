# O pé de cabra: barra sextavada, a garra curva com a fenda de arrancar prego numa ponta e a cunha chata na outra. Tinta
# vermelha lascada, aço à mostra onde ele trabalha.
#   blender -b --factory-startup --python-exit-code 1 -P pe_de_cabra.py
# Grava ../pe_de_cabra.glb e rust/src/world/pe_de_cabra_malha.rs. O do boneco sai daqui também: objetos.py chama `bar()`.
#
# A barra corre ao longo de `l`, com a mão direita na origem e a garra no fim de +l, virada para +x. Deitada, `y` é para cima.
import math
import os
import sys

from mathutils import Vector as V

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from pecas import Part, noise, save  # noqa: E402

THICK = .0170  # do meio à quina da barra: um tanto mais grossa que uma de verdade, para se ver de longe
BEND, TURN = .054, 122  # o raio da curva da garra e quantos graus ela vira
START, END = .300, -.265  # onde a barra reta acaba, de um lado e do outro
FLOOR = .0282  # deitado, ele se apoia nas duas pontas, que são mais largas: o meio da barra fica a esta altura

# Cor vista de cada material, a do gasto, a da ferrugem, e quanto de cada: como em revolver.py.
PAINT = ((.68, .115, .085), (.80, .25, .18), (.34, .07, .05), .35, .50)
STEEL = ((.55, .54, .53), (.82, .81, .79), (.38, .22, .13), .45, .28)
BARE = ((.27, .25, .25), (.50, .48, .47), (.33, .17, .09), .40, .60)


def ring(l, x, wide, thick, full, turned=0.0, side=0.0):
    """Seis cantos em volta da barra. `full` vai de .5, que é o sextavado, a 1, que é uma chapa; `turned` acompanha a curva."""
    c, s = math.cos(math.radians(turned)), math.sin(math.radians(turned))
    spots = [(wide, 0), (wide * full, thick), (-wide * full, thick), (-wide, 0), (-wide * full, -thick), (wide * full, -thick)]
    # `across` é a largura, que fica em pé quando a barra está deitada; `deep`, a grossura, no plano da curva
    return [V((x + deep * c, side + across, -(l - deep * s))) for across, deep in spots]


def bar(name='pe_de_cabra'):
    part = Part(name)

    def skin(rings, paint, chips=0.0, worn=0.0, caps=(False, False)):
        """Pele entre anéis. Onde a tinta lascou, a face é toda de aço escuro: uma falha de borda dura, não um borrão."""
        middles = [sum(r, V()) / len(r) for r in rings]
        for i, (a, b) in enumerate(zip(rings, rings[1:])):
            for k in range(len(a)):
                n = (k + 1) % len(a)
                quad = [a[k], a[n], b[n], b[k]]
                bare = noise(sum(quad, V()) / 4, .0125, 5) < chips
                part.face(quad, BARE if bare else paint, (middles[i] + middles[i + 1]) / 2, worn)
        for r, wanted in ((rings[0], caps[0]), (rings[-1], caps[1])):
            if wanted:
                part.face(r, paint, sum(middles, V()) / len(middles), worn)

    hexagon = (THICK, THICK * .866, .5)
    # A barra, em trechos desiguais, para as lascas não virarem listras.
    cuts = [END, -.246, -.215, -.196, -.158, -.125, -.108, -.066, -.030, .012, .050, .069, .108, .150, .168, .205, .240, .262, .283, START]
    skin([ring(l, 0, *hexagon) for l in cuts], PAINT, chips=.33)
    # A curva: a barra se achata e alarga até a raiz da garra.
    bend = []
    for i in range(6):
        t = i / 5
        turned = TURN * t
        a = math.radians(turned)
        l, x = START + BEND * math.sin(a), BEND * (1 - math.cos(a))
        k = max(0, t - .3) / .7
        bend.append(ring(l, x, THICK + .0088 * k, THICK * .866 - .0068 * k, .5 + .42 * k, turned))
    skin(bend[:4], PAINT, chips=.36)
    skin(bend[3:], STEEL, worn=.15)
    # As duas unhas, com a fenda em V entre elas, cada uma até um fio.
    a = math.radians(TURN)
    root = V((START + BEND * math.sin(a), BEND * (1 - math.cos(a))))
    ahead = V((math.cos(a), math.sin(a)))
    part.face(bend[-1], STEEL, V((root.y, 0, -root.x)) - V((ahead.y, 0, -ahead.x)) * .01)
    for side in (-1, 1):
        nail = []
        for along, inner, outer, thick in ((0, .0014, .0258, .0079), (.026, .0056, .0276, .0056), (.062, .0112, .0281, .0010)):
            # uma leve volta para dentro, como a de uma unha
            turned = TURN + along * 330
            at = root + ahead * along + V((-ahead.y, ahead.x)) * (along ** 2 * 2.6)
            nail.append(ring(at.x, at.y, (outer - inner) / 2, thick, .94, turned, side * (inner + outer) / 2))
        skin(nail, STEEL, worn=.35, caps=(False, True))
    # A outra ponta: a barra vira cunha, um pouco dobrada para o lado de trás da garra.
    wedge = [ring(END, 0, *hexagon), ring(-.285, -.0005, .0186, .0130, .62), ring(-.315, -.0050, .0228, .0074, .92), ring(-.355, -.0145, .0258, .0011, .97)]
    skin(wedge[:2], PAINT, chips=.4)
    skin(wedge[1:], STEEL, worn=.3, caps=(False, True))
    return part


if __name__ == '__main__':
    lying = bar()
    lying.points = [p + V((0, FLOOR, 0)) for p in lying.points]
    save('pe_de_cabra', [lying], way='a garra para +Z e a mão\n//! na origem')
