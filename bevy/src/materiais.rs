//! As texturas e os modelos do jogo nos formatos do Bevy.
//!
//! O jogo guarda tudo em uma textura de camadas e diz em cada vértice qual usar, quanto reflete e quanto
//! brilha. O `StandardMaterial` não tem nada disso por vértice, fora a cor: cada modelo é cortado em
//! partes, uma para cada textura e brilho.

use crate::rl::{Model, Sheet, Vertex};
use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, Face, TextureDimension, TextureFormat};

/// Textura, acabamento e brilho de uma parte de um modelo.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Look {
    pub kind: u32,
    /// Em passos de 6%: o que pisca não faz um material novo a cada quadro.
    glow: [i16; 3],
}

const GLOW_STEP: f32 = 0.06;

impl Look {
    fn new(kind: u32, glow: [f32; 3]) -> Look {
        let step = |g: f32| if g < 0.002 { i16::MIN } else { (g.ln() / GLOW_STEP).round() as i16 };
        Look { kind, glow: glow.map(step) }
    }

    fn glow(self) -> [f32; 3] {
        self.glow.map(|g| if g == i16::MIN { 0.0 } else { (f32::from(g) * GLOW_STEP).exp() })
    }

    /// O mesmo com a lâmpada mais forte ou mais fraca.
    pub fn times(self, more: f32) -> Look {
        Look::new(self.kind, self.glow().map(|g| g * more))
    }
}

/// Uma parte de um modelo: a aparência, e que vértices do modelo são os dela, para os corpos que mudam.
pub struct Part {
    pub look: Look,
    pub mesh: Handle<Mesh>,
    pub from: Vec<u16>,
    pub indices: Vec<u32>,
}

/// Aparência, vértices do jogo, índices, e onde cada vértice do jogo foi parar.
type Cut = (Look, Vec<u16>, Vec<u32>, HashMap<u16, u32>);

/// Corta um modelo pelas aparências dos seus triângulos.
pub fn cut(model: &Model, meshes: &mut Assets<Mesh>) -> Vec<Part> {
    let mut parts: Vec<Cut> = Vec::new();
    let mut known: HashMap<Look, usize> = HashMap::default();
    for three in model.indices.as_chunks::<3>().0 {
        let corners = three.map(|i| model.vertices[usize::from(i)]);
        let glow = std::array::from_fn(|c| corners.iter().map(|v| v.glow[c]).sum::<f32>() / 3.0);
        let look = Look::new(corners[0].kind, glow);
        let place = *known.entry(look).or_insert_with(|| {
            parts.push((look, Vec::new(), Vec::new(), HashMap::default()));
            parts.len() - 1
        });
        let (_, from, indices, own) = &mut parts[place];
        for i in three {
            indices.push(*own.entry(*i).or_insert_with(|| {
                from.push(*i);
                from.len() as u32 - 1
            }))
        }
    }
    let build = |(look, from, indices, _): (Look, Vec<u16>, Vec<u32>, _)| {
        let mesh = meshes.add(built(&model.vertices, look, &from, &indices));
        Part { look, mesh, from, indices }
    };
    parts.into_iter().map(build).collect()
}

/// A malha de uma parte. As tangentes são as da textura: sem elas o relevo não aparece.
pub fn built(all: &[Vertex], look: Look, from: &[u16], indices: &[u32]) -> Mesh {
    let vertices: Vec<Vertex> = from.iter().map(|i| all[usize::from(*i)]).collect();
    // Letras e telas ficam um pouco à frente da parede em que estão.
    let gap = match look.kind / 100 {
        2 => 0.004,
        3 => 0.006,
        _ => 0.0,
    };
    let at = |v: &Vertex| Vec3::from(v.at) + Vec3::from(v.normal) * gap;
    let mut along = vec![(Vec3::ZERO, Vec3::ZERO); vertices.len()];
    for three in indices.as_chunks::<3>().0 {
        let [a, b, c] = three.map(|i| &vertices[i as usize]);
        let (e1, e2) = (at(b) - at(a), at(c) - at(a));
        let (u1, v1) = (b.uv[0] - a.uv[0], b.uv[1] - a.uv[1]);
        let (u2, v2) = (c.uv[0] - a.uv[0], c.uv[1] - a.uv[1]);
        let area = u1 * v2 - u2 * v1;
        if area.abs() < 1e-10 {
            continue;
        }
        let across = ((e1 * v2 - e2 * v1) / area).normalize_or_zero();
        let down = ((e2 * u1 - e1 * u2) / area).normalize_or_zero();
        for i in three {
            along[*i as usize].0 += across;
            along[*i as usize].1 += down
        }
    }
    let tangent = |(v, (across, down)): (&Vertex, &(Vec3, Vec3))| {
        let n = Vec3::from(v.normal).normalize_or(Vec3::Y);
        let flat = (*across - n * n.dot(*across)).normalize_or(n.any_orthonormal_vector());
        let hand = if n.cross(flat).dot(*down) < 0.0 { -1.0 } else { 1.0 };
        [flat.x, flat.y, flat.z, hand]
    };
    let tangents: Vec<[f32; 4]> = vertices.iter().zip(&along).map(tangent).collect();
    let color = |v: &Vertex| [v.albedo[0], v.albedo[1], v.albedo[2], 1.0];
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vertices.iter().map(|v| at(v).to_array()).collect::<Vec<_>>())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vertices.iter().map(|v| v.normal).collect::<Vec<_>>())
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, vertices.iter().map(|v| v.uv).collect::<Vec<_>>())
        .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, vertices.iter().map(color).collect::<Vec<_>>())
        .with_inserted_indices(Indices::U32(indices.to_vec()))
}

/// Uma textura com as cópias menores, que o Bevy não faz sozinho para o que nasce na memória.
pub fn with_mips(mut level: Vec<[u8; 4]>, (wide, high): (usize, usize), format: TextureFormat) -> Image {
    let mut data = level.as_flattened().to_vec();
    let (mut now, mut tall, mut count) = (wide, high, 1);
    while now > 1 || tall > 1 {
        let (half, low) = ((now / 2).max(1), (tall / 2).max(1));
        level = (0..half * low)
            .map(|i| {
                let (x, y) = (i % half * 2, i / half * 2);
                let four = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(a, b)| level[(y + b).min(tall - 1) * now + (x + a).min(now - 1)]);
                std::array::from_fn(|c| (four.iter().map(|p| u32::from(p[c])).sum::<u32>() / 4) as u8)
            })
            .collect();
        data.extend_from_slice(level.as_flattened());
        (now, tall) = (half, low);
        count += 1
    }
    let size = Extent3d { width: wide as u32, height: high as u32, depth_or_array_layers: 1 };
    let mut image = Image::new_uninit(size, TextureDimension::D2, format, RenderAssetUsages::RENDER_WORLD);
    image.texture_descriptor.mip_level_count = count;
    image.data = Some(data);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        mipmap_filter: ImageFilterMode::Linear,
        anisotropy_clamp: 8,
        ..default()
    });
    image
}

/// Todas as texturas do jogo, e o que já virou material.
pub struct Paint {
    sheet: Sheet,
    gloss: Vec<f32>,
    made: HashMap<Look, Handle<StandardMaterial>>,
    pictures: HashMap<(u32, u8), Handle<Image>>,
}

impl Paint {
    pub fn new(sheet: Sheet, gloss: Vec<f32>) -> Paint {
        Paint { sheet, gloss, made: HashMap::default(), pictures: HashMap::default() }
    }

    fn picture(
        &mut self,
        tile: u32,
        way: u8,
        images: &mut Assets<Image>,
        format: TextureFormat,
        make: impl FnOnce(&[[u8; 4]], usize) -> Vec<[u8; 4]>,
    ) -> Handle<Image> {
        let side = self.sheet.side;
        let first = tile as usize * side * side;
        let own = &self.sheet.pixels[first..first + side * side];
        self.pictures.entry((tile, way)).or_insert_with(|| images.add(with_mips(make(own, side), (side, side), format))).clone()
    }

    pub fn material(
        &mut self,
        look: Look,
        images: &mut Assets<Image>,
        materials: &mut Assets<StandardMaterial>,
    ) -> Handle<StandardMaterial> {
        if let Some(known) = self.made.get(&look) {
            return known.clone();
        }
        let (finish, tile) = (look.kind / 100, look.kind % 100);
        let [r, g, b] = look.glow();
        let emissive = LinearRgba::rgb(r, g, b);
        let gloss = self.gloss.get(tile as usize).copied().unwrap_or(0.03);
        let color = TextureFormat::Rgba8UnormSrgb;
        let shines = r + g + b > 0.0;
        // O que dá luz e não recebe: preto por baixo.
        let dark =
            StandardMaterial { base_color: Color::BLACK, emissive, perceptual_roughness: 1.0, reflectance: 0.0, ..default() };
        let made = match finish {
            // Vidro: o claro da textura é o quanto ele tapa.
            1 => StandardMaterial {
                base_color_texture: Some(self.picture(tile, 1, images, color, |own, _| {
                    own.iter().map(|p| [255, 255, 255, (f32::from(p[0]) * 0.8) as u8]).collect()
                })),
                alpha_mode: AlphaMode::Blend,
                perceptual_roughness: 0.12,
                reflectance: 0.5,
                ..default()
            },
            2 => StandardMaterial {
                emissive_texture: Some(self.picture(tile, 0, images, color, |own, _| own.to_vec())),
                fog_enabled: false,
                ..dark
            },
            // Letras: brancas onde a textura é clara, e nada no resto.
            3 => StandardMaterial {
                base_color: Color::WHITE,
                base_color_texture: Some(
                    self.picture(tile, 2, images, color, |own, _| own.iter().map(|p| [255, 255, 255, p[0]]).collect()),
                ),
                alpha_mode: AlphaMode::Mask(0.5),
                ..dark
            },
            4 => {
                let flame = self.picture(tile, 3, images, color, |own, _| own.iter().map(|p| [p[0], p[1], p[2], p[0]]).collect());
                StandardMaterial {
                    base_color_texture: Some(flame.clone()),
                    emissive_texture: Some(flame),
                    alpha_mode: AlphaMode::Mask(0.2),
                    cull_mode: None,
                    ..dark
                }
            }
            _ => {
                let picture = self.picture(tile, 0, images, color, |own, _| own.to_vec());
                let relief = self.picture(tile, 4, images, TextureFormat::Rgba8Unorm, slopes);
                // Onde o verniz está gasto, brilha menos.
                let worn = (gloss > 0.4)
                    .then(|| self.picture(tile, 5, images, TextureFormat::Rgba8Unorm, |own, _| roughness(own, gloss)));
                StandardMaterial {
                    base_color_texture: Some(picture.clone()),
                    normal_map_texture: Some(relief),
                    perceptual_roughness: if worn.is_some() { 1.0 } else { 0.95 - gloss * 0.9 },
                    metallic_roughness_texture: worn,
                    metallic: 0.0,
                    reflectance: 0.35 + gloss * 0.55,
                    emissive,
                    emissive_texture: shines.then_some(picture),
                    ..default()
                }
            }
        };
        self.made.entry(look).insert(materials.add(made)).get().clone()
    }
}

fn brightness(p: [u8; 4]) -> f32 {
    (f32::from(p[0]) * 0.3 + f32::from(p[1]) * 0.59 + f32::from(p[2]) * 0.11) / 255.0
}

/// O relevo da amostra C sai do claro e do escuro da pintura; aqui, do mesmo jeito, em um mapa de normais.
fn slopes(own: &[[u8; 4]], side: usize) -> Vec<[u8; 4]> {
    let strong = 1.6 * side as f32 / 512.0;
    let high = |x: usize, y: usize| brightness(own[y % side * side + x % side]);
    (0..side * side)
        .map(|i| {
            let (x, y) = (i % side + side, i / side + side);
            let across = high(x + 1, y) - high(x - 1, y);
            let down = high(x, y + 1) - high(x, y - 1);
            let n = Vec3::new(-across * strong, -down * strong, 1.0).normalize();
            let packed = |c: f32| ((c * 0.5 + 0.5) * 255.0).round() as u8;
            [packed(n.x), packed(n.y), packed(n.z), 255]
        })
        .collect()
}

/// No verde, como no glTF.
fn roughness(own: &[[u8; 4]], gloss: f32) -> Vec<[u8; 4]> {
    let one = |p: &[u8; 4]| {
        let worn = 1.0 - (brightness(*p) * 1.6).clamp(0.0, 1.0);
        [0, ((0.5 - gloss * 0.5 + worn * 0.24).clamp(0.08, 1.0) * 255.0) as u8, 0, 255]
    };
    own.iter().map(one).collect()
}
