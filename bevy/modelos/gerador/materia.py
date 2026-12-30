"""Materiais foscos de textura em blocos, com a cor e a luz própria de cada parte. Só dentro do Blender."""

import bpy
import numpy as np
from PIL import Image

# O corpo só tem um mínimo de luz própria, para a silhueta existir no escuro. A textura dela vai até GLOW.
GLOW = .11


def linear(c):
    c = np.asarray(c, np.float32)
    return np.where(c <= .04045, c / 12.92, ((c + .055) / 1.055) ** 2.4)


def encoded(c):
    c = np.clip(c, 0, 1)
    return np.where(c <= .0031308, c * 12.92, 1.055 * c ** (1 / 2.4) - .055)


def picture(name, rgba):
    """Uma imagem de blocos; `rgba` de 0 a 1, com a primeira linha no alto."""
    h, w = rgba.shape[:2]
    image = bpy.data.images.new(name, w, h, alpha=True)
    image.pixels = rgba[::-1].astype(np.float32).ravel()
    image.pack()
    return image


def few_colours(rgb, count):
    small = Image.fromarray((np.clip(rgb, 0, 1) * 255).astype(np.uint8))
    return np.asarray(small.quantize(count, method=Image.MEDIANCUT, dither=Image.NONE).convert('RGB'), np.float32) / 255


def painted(name, colour, light, cut=False):
    """Material fosco com a cor e a luz própria em texturas sem suavização."""
    material = bpy.data.materials.new(name)
    material.use_nodes = True
    nodes, links = material.node_tree.nodes, material.node_tree.links
    bsdf = nodes['Principled BSDF']
    bsdf.inputs['Roughness'].default_value, bsdf.inputs['Metallic'].default_value = 1, 0
    bsdf.inputs['IOR'].default_value = 1.05
    texture = nodes.new('ShaderNodeTexImage')
    texture.image, texture.interpolation = colour, 'Closest'
    links.new(texture.outputs['Color'], bsdf.inputs['Base Color'])
    glow = nodes.new('ShaderNodeTexImage')
    glow.image, glow.interpolation = light, 'Closest'
    links.new(glow.outputs['Color'], bsdf.inputs['Emission Color'])
    bsdf.inputs['Emission Strength'].default_value = GLOW
    if cut:
        step = nodes.new('ShaderNodeMath')
        step.operation = 'GREATER_THAN'
        step.inputs[1].default_value = .5
        links.new(texture.outputs['Alpha'], step.inputs[0])
        links.new(step.outputs[0], bsdf.inputs['Alpha'])
    material.use_backface_culling = True
    return material


def lit(name, rgb, own, cut=False):
    """O material de uma textura cuja luz própria é `own` vezes a cor dela."""
    solid = np.ones((*rgb.shape[:2], 1), np.float32)
    glow = encoded(linear(rgb) * own / GLOW)
    return painted(name, picture(name, np.concatenate([rgb, solid], -1)),
                   picture(f'{name}_luz', np.concatenate([glow, solid], -1)), cut)
