"""Grava um personagem em glTF binário: uma malha com esqueleto, os materiais, as figuras e os movimentos.

O jogo olha para -Z, com Y para cima e em metros; por isso o arquivo também. (O costume do glTF é +Z:
um visualizador comum mostra as costas primeiro.)
"""

import io
import json
import struct

import numpy as np
from PIL import Image

FLOAT, BYTE, SHORT = 5126, 5121, 5123


def turned(v):
    """Do Blender, que olha para -Y com Z para cima, para o jogo. É um giro, sem espelhar."""
    v = np.asarray(v)
    return np.stack([-v[..., 0], v[..., 2], v[..., 1]], -1)


class File:
    def __init__(self):
        self.data = bytearray()
        self.json = {
            "asset": {"version": "2.0", "generator": "deploy-de-sexta/bevy/modelos/gerador"},
            "bufferViews": [],
            "accessors": [],
            "images": [],
            "samplers": [{"magFilter": 9729, "minFilter": 9987, "wrapS": 33071, "wrapT": 33071}],
            "textures": [],
            "materials": [],
        }

    def view(self, raw, target=None):
        self.data += b"\0" * (-len(self.data) % 4)
        view = {"buffer": 0, "byteOffset": len(self.data), "byteLength": len(raw)}
        if target:
            view["target"] = target
        self.data += raw
        self.json["bufferViews"].append(view)
        return len(self.json["bufferViews"]) - 1

    def numbers(self, values, kind=FLOAT, target=None, normalized=False, limits=False):
        values = np.asarray(values, {FLOAT: "<f4", BYTE: "u1", SHORT: "<u2"}[kind])
        size = 1 if values.ndim == 1 else values.shape[1]
        accessor = {
            "bufferView": self.view(values.tobytes(), target),
            "componentType": kind,
            "count": len(values),
            "type": {1: "SCALAR", 3: "VEC3", 4: "VEC4", 2: "VEC2", 16: "MAT4"}[size],
        }
        if normalized:
            accessor["normalized"] = True
        if limits:
            flat = values.reshape(len(values), -1)
            accessor["min"], accessor["max"] = flat.min(0).tolist(), flat.max(0).tolist()
        self.json["accessors"].append(accessor)
        return len(self.json["accessors"]) - 1

    def picture(self, name, image, quality=92):
        """JPEG no que é opaco, PNG no que tem transparência."""
        pixels = (np.clip(image, 0, 1) * 255 + 0.5).astype(np.uint8)
        out = io.BytesIO()
        is_clear = pixels.shape[-1] == 4
        if is_clear:
            Image.fromarray(pixels, "RGBA").save(out, "PNG", optimize=True)
        else:
            Image.fromarray(pixels, "RGB").save(out, "JPEG", quality=quality, subsampling=0, optimize=True)
        view = self.view(out.getvalue())
        self.json["images"].append({"name": name, "bufferView": view, "mimeType": "image/png" if is_clear else "image/jpeg"})
        self.json["textures"].append({"source": len(self.json["images"]) - 1, "sampler": 0})
        return len(self.json["textures"]) - 1

    def material(self, name, **fields):
        self.json["materials"].append({"name": name, **fields})
        return len(self.json["materials"]) - 1

    def write(self, path):
        self.data += b"\0" * (-len(self.data) % 4)
        self.json["buffers"] = [{"byteLength": len(self.data)}]
        text = json.dumps(self.json, ensure_ascii=False, separators=(",", ":")).encode()
        text += b" " * (-len(text) % 4)
        with open(path, "wb") as f:
            f.write(struct.pack("<4sII", b"glTF", 2, 12 + 8 + len(text) + 8 + len(self.data)))
            f.write(struct.pack("<I4s", len(text), b"JSON") + text)
            f.write(struct.pack("<I4s", len(self.data), b"BIN\0") + self.data)
        return 28 + len(text) + len(self.data)


def unit(v, other):
    """Comprimento 1; o que não tem direção vira `other`."""
    long = np.linalg.norm(v, axis=1, keepdims=True)
    return np.where(long > 1e-6, v / np.maximum(long, 1e-6), other)


def quantized(weights):
    """Pesos em bytes que somam exatamente 255."""
    whole = np.round(weights * 255).astype(int)
    biggest = whole.argmax(1)
    whole[np.arange(len(whole)), biggest] += 255 - whole.sum(1)
    return whole


def save(path, name, bones, primitives, clips):
    """`bones`: (nome, pai, articulação, ponta). `primitives`: (malha, tangentes, mão, material). `clips`:
    nome -> (segundos da volta, metros da volta, quadros). `primitives` recebe o arquivo antes, por `File`."""
    out, pieces = primitives
    g = out.json
    heads = turned(np.array([b[2] for b in bones]))
    # O nó 0 é a pessoa; o 1, a malha; os ossos vêm depois.
    first = 2
    nodes = [{"name": name, "children": [1]}, {"name": "corpo", "mesh": 0, "skin": 0}]
    for i, (bone, parent, _, _) in enumerate(bones):
        at = heads[i] - (heads[parent] if parent >= 0 else 0)
        nodes.append({"name": bone, "translation": [float(c) for c in at]})
    for i, (_, parent, _, _) in enumerate(bones):
        nodes[first + parent if parent >= 0 else 0].setdefault("children", []).append(first + i)
    bind = np.tile(np.eye(4), (len(bones), 1, 1))
    # O glTF guarda matrizes por coluna.
    bind[:, 3, :3] = -heads
    g["nodes"], g["scenes"], g["scene"] = nodes, [{"name": name, "nodes": [0]}], 0
    g["skins"] = [
        {"inverseBindMatrices": out.numbers(bind.reshape(-1, 16)), "joints": [first + i for i in range(len(bones))], "skeleton": 0}
    ]
    ready = []
    known = {}
    for p, tangent, hand, material in pieces:
        if id(p) not in known:
            known[id(p)] = (
                {
                    "POSITION": out.numbers(turned(p.at), target=34962, limits=True),
                    "NORMAL": out.numbers(turned(unit(p.normal, [0, 0, 1])), target=34962),
                    # O V do glTF desce: a mão da base é o contrário da nossa.
                    "TANGENT": out.numbers(np.column_stack([turned(unit(tangent, [1, 0, 0])), -hand]), target=34962),
                    "TEXCOORD_0": out.numbers(p.uv, target=34962),
                    "COLOR_0": out.numbers(
                        np.column_stack([np.round(np.clip(p.shade, 0, 1) * 255)] * 3 + [np.full(len(p.at), 255)]), BYTE, 34962, True
                    ),
                    "JOINTS_0": out.numbers(np.where(p.weights > 0, p.bones, 0), BYTE, 34962),
                    "WEIGHTS_0": out.numbers(quantized(p.weights), BYTE, 34962, True),
                },
                out.numbers(p.faces.reshape(-1), SHORT, 34963),
            )
        attributes, indices = known[id(p)]
        ready.append({"attributes": attributes, "indices": indices, "material": material})
    g["meshes"] = [{"name": name, "primitives": ready}]
    g["animations"] = []
    for clip, (seconds, metres, frames) in clips.items():
        # O primeiro quadro volta no fim, para a volta fechar sem salto.
        frames = [*frames, frames[0]]
        times = out.numbers(np.linspace(0, seconds, len(frames)), limits=True)
        samplers, channels = [], []

        def channel(node, what, values):
            samplers.append({"input": times, "output": out.numbers(values), "interpolation": "LINEAR"})
            channels.append({"sampler": len(samplers) - 1, "target": {"node": node, "path": what}})

        roots = turned(np.array([f[0] for f in frames]))
        for i, (_, parent, _, _) in enumerate(bones):
            if parent < 0:
                channel(first + i, "translation", heads[i] + roots)
            q = np.array([f[1][i] for f in frames])
            q = np.column_stack([turned(q[:, :3]), q[:, 3]])
            q /= np.linalg.norm(q, axis=1, keepdims=True)
            for k in range(1, len(q)):
                if q[k] @ q[k - 1] < 0:
                    q[k] = -q[k]
            channel(first + i, "rotation", q)
        # `metros`: quanto a pessoa anda em uma volta, para o pé não escorregar.
        g["animations"].append({"name": clip, "samplers": samplers, "channels": channels, "extras": {"metros": metres}})
    return out.write(path)
