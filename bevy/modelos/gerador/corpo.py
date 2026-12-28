"""O corpo de cada personagem no Blender, com o MPFB: medidas, rosto, pele, roupa, cabelo e esqueleto.

Só medidas inventadas a partir da descrição do jogo; nenhuma foto. Os assets são os de sistema do
MakeHuman e os CC0 da comunidade listados em ../FONTES.md.
"""

import os

import bpy
from bl_ext.user_default.mpfb.services.humanservice import HumanService
from bl_ext.user_default.mpfb.services.locationservice import LocationService
from bl_ext.user_default.mpfb.services.targetservice import TargetService

CACHE = os.environ.get("MODELOS_CACHE", os.path.expanduser("~/.cache/deploy-de-sexta-modelos"))
DADOS = os.path.join(CACHE, "dados")
SISTEMA = os.path.join(DADOS, "makehuman_system_assets")


def both(name, value):
    """O mesmo ajuste nos dois lados do corpo."""
    folder, target = name.split("/")
    return {f"{folder}/l-{target}": value, f"{folder}/r-{target}": value}


VILAO = {
    "macro": {
        "gender": 1.0, "age": 0.68, "muscle": 0.40, "weight": 1.0, "proportions": 0.32, "height": 0.52,
        "cupsize": 0.5, "firmness": 0.4, "race": {"asian": 0.04, "caucasian": 0.9, "african": 0.06},
    },
    "targets": {
        "stomach/stomach-pregnant-incr": 0.6,
        "stomach/stomach-tone-decr": 0.7,
        "neck/neck-double-incr": 0.95,
        "neck/neck-scale-vert-decr": 0.45,
        "head/head-fat-incr": 1.0,
        "head/head-round": 0.35,
        "head/head-age-incr": 0.35,
        "forehead/forehead-scale-vert-incr": 0.35,
        "forehead/forehead-temple-decr": 0.2,
        "chin/chin-width-incr": 0.35,
        "chin/chin-jaw-drop-incr": 0.35,
        "chin/chin-prominent-decr": 0.3,
        "nose/nose-volume-incr": 0.4,
        "nose/nose-point-width-incr": 0.55,
        "nose/nose-width3-incr": 0.35,
        "nose/nose-hump-incr": 0.35,
        "nose/nose-point-down": 0.35,
        "mouth/mouth-angles-down": 0.35,
        "mouth/mouth-laugh-lines-in": 0.75,
        "mouth/mouth-upperlip-height-decr": 0.4,
        "mouth/mouth-lowerlip-height-decr": 0.2,
        "eyebrows/eyebrows-trans-down": 0.35,
        "eyebrows/eyebrows-angle-down": 0.25,
        "eyes/r-eye-corner2-down": 0.5,
        "eyes/l-eye-corner2-down": 0.35,
        "ears/r-ear-wing-incr": 0.3,
        "ears/l-ear-wing-incr": 0.2,
        **both("eyes/eye-bag-incr", 0.7),
        **both("eyes/eye-bag-out", 0.5),
        **both("eyes/eye-height2-decr", 0.15),
        **both("eyes/eye-eyefold-down", 0.45),
        **both("eyes/eye-scale-decr", 0.1),
        **both("cheek/cheek-volume-incr", 0.9),
        **both("cheek/cheek-trans-down", 0.45),
        **both("ears/ear-lobe-incr", 0.4),
    },
    "skin": "makehuman_system_assets/skins/middleage_caucasian_male/middleage_caucasian_male.mhmat",
    "clothes": {
        "terno": "suits01/clothes/toigo_male_suit_tie_and_jacket/toigo_male_suit_tie_and_jacket.mhclo",
        "sapato": "makehuman_system_assets/clothes/shoes04/shoes04.mhclo",
    },
    "hair": "makehuman_system_assets/hair/short04/short04.mhclo",
    "brows": "makehuman_system_assets/eyebrows/eyebrow006/eyebrow006.mhclo",
}

MICHEL = {
    "macro": {
        "gender": 1.0, "age": 0.55, "muscle": 0.55, "weight": 0.52, "proportions": 0.55, "height": 0.6,
        "cupsize": 0.5, "firmness": 0.5, "race": {"asian": 0.08, "caucasian": 0.8, "african": 0.12},
    },
    "targets": {
        "head/head-oval": 0.35,
        "head/head-rectangular": 0.3,
        "forehead/forehead-scale-vert-incr": 0.15,
        "chin/chin-width-incr": 0.2,
        "chin/chin-prominent-incr": 0.25,
        "chin/chin-cleft-incr": 0.35,
        "nose/nose-scale-vert-incr": 0.25,
        "nose/nose-hump-incr": 0.45,
        "nose/nose-width1-decr": 0.3,
        "nose/nose-point-up": 0.15,
        "nose/nose-trans-in": 0.2,
        "mouth/mouth-scale-horiz-incr": 0.2,
        "mouth/mouth-laugh-lines-in": 0.35,
        "mouth/mouth-upperlip-height-decr": 0.25,
        "eyebrows/eyebrows-trans-down": 0.45,
        "ears/r-ear-wing-incr": 0.45,
        "ears/l-ear-wing-incr": 0.35,
        "eyes/r-eye-corner2-down": 0.25,
        **both("eyes/eye-bag-incr", 0.4),
        **both("eyes/eye-height2-decr", 0.05),
        **both("cheek/cheek-bones-incr", 0.4),
        **both("cheek/cheek-volume-decr", 0.35),
    },
    "skin": "makehuman_system_assets/skins/young_caucasian_male2/young_caucasian_male2.mhmat",
    "clothes": {
        "roupa": "makehuman_system_assets/clothes/male_casualsuit02/male_casualsuit02.mhclo",
        "sapato": "makehuman_system_assets/clothes/shoes05/shoes05.mhclo",
    },
    "hair": "makehuman_system_assets/hair/short02/short02.mhclo",
    "brows": "makehuman_system_assets/eyebrows/eyebrow010/eyebrow010.mhclo",
}

# O mesmo homem, depois de sextas demais.
MONSTRO = {
    **VILAO,
    # Comprido demais, como o corpo de hoje.
    "macro": {**VILAO["macro"], "height": 0.72, "proportions": 0.25},
    "targets": {
        **VILAO["targets"],
        "eyes/r-eye-scale-incr": 0.9,
        "eyes/r-eye-scale-decr": 0.0,
        "eyes/r-eye-height2-decr": 0.0,
        "head/head-angle-in": 0.4,
        "mouth/mouth-scale-horiz-incr": 0.8,
        "neck/neck-scale-vert-decr": 0.0,
        "neck/neck-scale-vert-incr": 0.8,
        **both("cheek/cheek-inner-decr", 0.7),
        **both("cheek/cheek-volume-incr", 0.0),
        **both("cheek/cheek-volume-decr", 0.6),
        **both("cheek/cheek-bones-incr", 0.8),
    },
    "face": {
        "jawOpen": 1.0, "browInnerUp": 0.7, "browDownLeft": 0.6, "eyeWideRight": 1.0, "eyeWideLeft": 0.5,
        "noseSneerLeft": 0.9, "noseSneerRight": 0.6, "mouthUpperUpLeft": 0.9, "mouthUpperUpRight": 0.6,
        "mouthLowerDownLeft": 0.6, "mouthLowerDownRight": 0.8, "mouthStretchLeft": 0.8, "mouthStretchRight": 0.5,
    },
}

# O mais novo: rosto mais redondo, cabelo curto e cacheado, sem barba, camiseta azul royal.
BRIAN = {
    **MICHEL,
    "macro": {**MICHEL["macro"], "age": 0.47, "muscle": 0.48, "weight": 0.48, "height": 0.55,
              "race": {"asian": 0.05, "caucasian": 0.75, "african": 0.2}},
    "targets": {
        "head/head-oval": 0.7,
        "head/head-scale-horiz-decr": 0.35,
        "chin/chin-width-decr": 0.25,
        "nose/nose-width1-decr": 0.3,
        "mouth/mouth-scale-horiz-incr": 0.15,
        "ears/r-ear-wing-incr": 0.2,
        "ears/l-ear-wing-incr": 0.2,
        **both("cheek/cheek-volume-decr", 0.45),
        **both("cheek/cheek-bones-incr", 0.3),
    },
    "face": {"mouthSmileLeft": 0.9, "mouthSmileRight": 0.9, "jawOpen": 0.08, "mouthUpperUpLeft": 0.3, "mouthUpperUpRight": 0.3},
}

# Quem joga: barba cheia e comprida, cabelo penteado para trás, óculos e moletom azul-marinho.
JOGADOR = {
    **MICHEL,
    "macro": {**MICHEL["macro"], "age": 0.53, "muscle": 0.5, "weight": 0.6},
    "targets": {"head/head-oval": 0.3, "nose/nose-volume-incr": 0.3, **both("cheek/cheek-volume-incr", 0.15)},
}

# Capuz xadrez e barba cheia escura; o rosto quase some dentro do capuz.
GABRIEL = {
    **MICHEL,
    "macro": {**MICHEL["macro"], "age": 0.52, "muscle": 0.45, "weight": 0.62, "height": 0.56},
    "targets": {"head/head-round": 0.35, "nose/nose-width1-incr": 0.25, **both("cheek/cheek-volume-incr", 0.3)},
}

# Colete de couro com remendos, barba muito longa e cabelo comprido preso.
BENHUR = {
    **MICHEL,
    "macro": {**MICHEL["macro"], "age": 0.6, "muscle": 0.62, "weight": 0.68, "height": 0.66},
    "targets": {"head/head-rectangular": 0.4, "nose/nose-volume-incr": 0.35, "eyebrows/eyebrows-trans-down": 0.4},
}

PEOPLE = {"jogador": JOGADOR, "vilao": VILAO, "monstro": MONSTRO, "michel": MICHEL, "brian": BRIAN,
          "gabriel": GABRIEL, "benhur": BENHUR}


def make(name):
    """Devolve a malha do corpo, o esqueleto e as peças por nome."""
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.ops.preferences.addon_enable(module="bl_ext.user_default.mpfb")
    p = PEOPLE[name]
    body = HumanService.create_human(scale=0.1, macro_detail_dict=p["macro"])
    folder = LocationService.get_mpfb_data("targets")
    for target, value in p["targets"].items():
        if value:
            TargetService.load_target(body, os.path.join(folder, target + ".target.gz"), weight=value)
    for unit, value in p.get("face", {}).items():
        path = next(
            os.path.join(at, f"{unit}.target")
            for at, _, files in os.walk(os.path.join(DADOS, "faceunits01", "targets"))
            if f"{unit}.target" in files
        )
        TargetService.load_target(body, path, weight=value)
    rig = HumanService.add_builtin_rig(body, "game_engine")
    parts = {}

    def put(key, path, kind):
        full = os.path.join(SISTEMA if path.startswith(("teeth", "eyes", "tongue", "eyelashes")) else DADOS, path)
        parts[key] = HumanService.add_mhclo_asset(full, body, asset_type=kind, subdiv_levels=0, material_type="MAKESKIN")
        parts[key].name = key

    put("olhos", "eyes/high-poly/high-poly.mhclo", "Eyes")
    put("dentes", "teeth/teeth_base/teeth_base.mhclo", "Teeth")
    put("lingua", "tongue/tongue01/tongue01.mhclo", "Tongue")
    put("cilios", "eyelashes/eyelashes02/eyelashes02.mhclo", "Eyelashes")
    put("sobrancelhas", p["brows"], "Eyebrows")
    put("cabelo", p["hair"], "Hair")
    for key, path in p["clothes"].items():
        put(key, path, "Clothes")
    HumanService.set_character_skin(os.path.join(DADOS, p["skin"]), body, skin_type="MAKESKIN", material_instances=False)
    body.name = "corpo"
    return body, rig, parts
