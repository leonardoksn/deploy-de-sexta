//! As texturas e os modelos do jogo nos formatos do Bevy.
//!
//! O jogo guarda tudo em uma textura de camadas e diz em cada vértice qual usar, quanto reflete e quanto
//! brilha. O `StandardMaterial` não tem nada disso por vértice, fora a cor: cada modelo é cortado em
//! partes, uma para cada textura e brilho.

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::platform::collections::{HashMap, HashSet};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use nucleo::prelude as jogo;

/// Do jogo para o Bevy.
pub fn vec(v: jogo::Vec3) -> Vec3 {
    Vec3::new(v.x, v.y, v.z)
}

pub fn placed(at: jogo::Transform) -> Transform {
    let axes = Mat3::from_cols(vec(at.x), vec(at.y), vec(at.z));
    Transform::from_matrix(Mat4::from_translation(vec(at.translation)) * Mat4::from_mat3(axes))
}

/// Textura, acabamento e brilho de uma parte de um modelo.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct Look {
    pub kind: u32,
    /// Em passos de 6%: o que pisca não faz um material novo a cada quadro.
    glow: [i16; 3],
}

const GLOW_STEP: f32 = 0.06;

impl Look {
    pub fn new(kind: u32, glow: [f32; 3]) -> Look {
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

    pub fn finish(self) -> u32 {
        self.kind / 100
    }

    pub fn tile(self) -> u32 {
        self.kind % 100
    }

    /// Vidro, letras e o que dá luz não fazem sombra.
    pub fn casts(self) -> bool {
        self.finish() == 0
    }
}

/// Uma parte de um modelo: a aparência, e que vértices do modelo são os dela, para os corpos que mudam.
pub struct Cut {
    pub look: Look,
    pub from: Vec<u16>,
    pub indices: Vec<u32>,
    pub mesh: Mesh,
}

/// Corta um modelo pelas aparências dos seus triângulos.
pub fn cut(model: &jogo::Mesh) -> Vec<Cut> {
    type Piece = (Look, Vec<u16>, Vec<u32>, HashMap<u16, u32>);
    let mut parts: Vec<Piece> = Vec::new();
    let mut known: HashMap<Look, usize> = HashMap::default();
    for three in model.indices.as_chunks::<3>().0 {
        let corners = three.map(|i| &model.vertices[usize::from(i)]);
        let mean = |of: fn(&jogo::Corner) -> f32| corners.iter().map(|c| of(c)).sum::<f32>() / 3.0;
        let glow = [mean(|c| c.glow.x), mean(|c| c.glow.y), mean(|c| c.glow.z)];
        let look = Look::new(corners[0].kind.round() as u32, glow);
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
    let build = |(look, from, indices, _): Piece| {
        let mesh = built(&model.vertices, look, &from, &indices);
        Cut { look, from, indices, mesh }
    };
    parts.into_iter().map(build).collect()
}

/// A malha de uma parte.
fn built(all: &[jogo::Corner], look: Look, from: &[u16], indices: &[u32]) -> Mesh {
    let vertices: Vec<&jogo::Corner> = from.iter().map(|i| &all[usize::from(*i)]).collect();
    // Letras e telas ficam um pouco à frente da parede em que estão.
    let gap = match look.finish() {
        2 => 0.004,
        3 => 0.006,
        _ => 0.0,
    };
    let at: Vec<Vec3> = vertices.iter().map(|v| vec(v.at) + vec(v.normal) * gap).collect();
    let normal: Vec<Vec3> = vertices.iter().map(|v| vec(v.normal)).collect();
    let uv: Vec<[f32; 2]> = vertices.iter().map(|v| [v.uv.x, v.uv.y]).collect();
    let tangents = tangents(&at, &normal, &uv, indices);
    let color: Vec<[f32; 4]> = vertices.iter().map(|v| [v.color.x, v.color.y, v.color.z, 1.0]).collect();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normal)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, color)
        .with_inserted_indices(Indices::U32(indices.to_vec()))
}

/// As da textura: sem elas o relevo não aparece.
pub fn tangents(at: &[Vec3], normal: &[Vec3], uv: &[[f32; 2]], indices: &[u32]) -> Vec<[f32; 4]> {
    let mut along = vec![(Vec3::ZERO, Vec3::ZERO); at.len()];
    for three in indices.as_chunks::<3>().0 {
        let [a, b, c] = three.map(|i| i as usize);
        let (e1, e2) = (at[b] - at[a], at[c] - at[a]);
        let (u1, v1) = (uv[b][0] - uv[a][0], uv[b][1] - uv[a][1]);
        let (u2, v2) = (uv[c][0] - uv[a][0], uv[c][1] - uv[a][1]);
        let area = u1 * v2 - u2 * v1;
        if area.abs() < 1e-10 {
            continue;
        }
        let across = ((e1 * v2 - e2 * v1) / area).normalize_or_zero();
        let down = ((e2 * u1 - e1 * u2) / area).normalize_or_zero();
        for i in [a, b, c] {
            along[i].0 += across;
            along[i].1 += down
        }
    }
    let tangent = |(n, (across, down)): (&Vec3, &(Vec3, Vec3))| {
        let n = n.normalize_or(Vec3::Y);
        let flat = (*across - n * n.dot(*across)).normalize_or(n.any_orthonormal_vector());
        let hand = if n.cross(flat).dot(*down) < 0.0 { -1.0 } else { 1.0 };
        [flat.x, flat.y, flat.z, hand]
    };
    normal.iter().zip(&along).map(tangent).collect()
}

/// Uma textura com as cópias menores, que o Bevy não faz sozinho para o que nasce na memória.
pub fn with_mips(mut level: Vec<[u8; 4]>, side: usize, format: TextureFormat) -> Image {
    let mut data = level.as_flattened().to_vec();
    let (mut now, mut count) = (side, 1);
    while now > 1 {
        let half = now / 2;
        level = (0..half * half)
            .map(|i| {
                let (x, y) = (i % half * 2, i / half * 2);
                let four = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(a, b)| level[(y + b) * now + x + a]);
                std::array::from_fn(|c| (four.iter().map(|p| u32::from(p[c])).sum::<u32>() / 4) as u8)
            })
            .collect();
        data.extend_from_slice(level.as_flattened());
        now = half;
        count += 1
    }
    let size = Extent3d { width: side as u32, height: side as u32, depth_or_array_layers: 1 };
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

/// O que se tira de cada pintura do jogo.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Way {
    Colour,
    /// O claro é o quanto o vidro tapa.
    Glass,
    /// Brancas onde a pintura é clara, e nada no resto.
    Letters,
    /// Só o que é claro na pintura: as luzes da cidade, sem o azul do céu.
    Lights,
    Relief,
}

fn ways_of(look: Look) -> &'static [Way] {
    match look.finish() {
        0 if look.tile() == jogo::T_NIGHT_WINDOW => &[Way::Colour, Way::Relief, Way::Lights],
        1 => &[Way::Glass],
        2 | 4 => &[Way::Colour],
        3 => &[Way::Letters],
        _ => &[Way::Colour, Way::Relief],
    }
}

/// O canal mais forte de uma luz da cidade, de 0 a 255; o céu e os prédios ficam abaixo.
const LAMP_FROM: u8 = 60;

fn lamp_of(pixel: [u8; 4]) -> [u8; 4] {
    if pixel[0].max(pixel[1]).max(pixel[2]) >= LAMP_FROM { pixel } else { [0, 0, 0, pixel[3]] }
}

fn picture(sheet: &jogo::Sheet, tile: u32, way: Way) -> Image {
    let (own, side) = (sheet.tile(tile), sheet.side);
    let (pixels, format) = match way {
        Way::Colour => (own.to_vec(), TextureFormat::Rgba8UnormSrgb),
        Way::Glass => {
            (own.iter().map(|p| [255, 255, 255, (f32::from(p[0]) * 0.8) as u8]).collect(), TextureFormat::Rgba8UnormSrgb)
        }
        Way::Lights => (own.iter().map(|p| lamp_of(*p)).collect(), TextureFormat::Rgba8UnormSrgb),
        Way::Letters => (own.iter().map(|p| [255, 255, 255, p[0]]).collect(), TextureFormat::Rgba8UnormSrgb),
        Way::Relief => (slopes(own, side), TextureFormat::Rgba8Unorm),
    };
    with_mips(pixels, side, format)
}

pub type Pictures = Vec<((u32, Way), Image)>;

/// As texturas de que estas aparências precisam, feitas por todos os processadores.
pub fn pictures(sheet: &jogo::Sheet, looks: impl Iterator<Item = Look>) -> Pictures {
    let wanted: HashSet<(u32, Way)> = looks.flat_map(|look| ways_of(look).iter().map(move |way| (look.tile(), *way))).collect();
    let wanted: Vec<(u32, Way)> = wanted.into_iter().collect();
    let made = jogo::in_parallel(wanted.len(), |i| picture(sheet, wanted[i].0, wanted[i].1));
    wanted.into_iter().zip(made).collect()
}

/// As texturas na placa, e o que já virou material.
#[derive(Resource, Default)]
pub struct Paint {
    pictures: HashMap<(u32, Way), Handle<Image>>,
    made: HashMap<Look, Handle<StandardMaterial>>,
}

impl Paint {
    pub fn new(pictures: Pictures, images: &mut Assets<Image>) -> Paint {
        let pictures = pictures.into_iter().map(|(key, image)| (key, images.add(image))).collect();
        Paint { pictures, made: HashMap::default() }
    }

    pub fn material(&mut self, look: Look, materials: &mut Assets<StandardMaterial>) -> Handle<StandardMaterial> {
        if let Some(known) = self.made.get(&look) {
            return known.clone();
        }
        let made = materials.add(self.dress(look));
        self.made.insert(look, made.clone());
        made
    }

    fn dress(&self, look: Look) -> StandardMaterial {
        let tile = look.tile();
        let own = |way| self.pictures.get(&(tile, way)).cloned();
        let [r, g, b] = look.glow();
        let emissive = LinearRgba::rgb(r, g, b);
        // O que dá luz e não recebe: preto por baixo.
        let dark =
            StandardMaterial { base_color: Color::BLACK, emissive, perceptual_roughness: 1.0, reflectance: 0.0, ..default() };
        match look.finish() {
            // Quase sem cor própria: a sujeira clara, com a lanterna de frente, taparia a sala atrás.
            1 => StandardMaterial {
                base_color: Color::linear_rgb(0.12, 0.12, 0.12),
                base_color_texture: own(Way::Glass),
                alpha_mode: AlphaMode::Blend,
                perceptual_roughness: 1.0,
                reflectance: 0.0,
                ..default()
            },
            2 => StandardMaterial { emissive_texture: own(Way::Colour), ..dark },
            // Molhado: a figura diz só onde há sangue, e a cor é a de cada ponto.
            3 if tile == jogo::T_BLOOD => StandardMaterial {
                base_color: Color::linear_rgb(0.13, 0.13, 0.13),
                base_color_texture: own(Way::Letters),
                alpha_mode: AlphaMode::Mask(0.5),
                perceptual_roughness: 1.0,
                reflectance: 0.0,
                ..default()
            },
            3 => StandardMaterial {
                base_color: Color::WHITE,
                base_color_texture: own(Way::Letters),
                alpha_mode: AlphaMode::Mask(0.5),
                ..dark
            },
            // Várias labaredas se somam no mesmo lugar: cada uma traz só a parte dela.
            4 => StandardMaterial {
                emissive: emissive * 0.4,
                emissive_texture: own(Way::Colour),
                alpha_mode: AlphaMode::Add,
                cull_mode: None,
                fog_enabled: false,
                ..dark
            },
            _ => {
                StandardMaterial {
                    base_color: Color::WHITE,
                    base_color_texture: own(Way::Colour),
                    normal_map_texture: own(Way::Relief),
                    // Fosco, como no PS1: um brilho de quem segura a lanterna anda junto e se lê como outra luz.
                    perceptual_roughness: 1.0,
                    metallic: 0.0,
                    reflectance: 0.0,
                    emissive,
                    // A janela da noite só dá a luz das lâmpadas lá fora: o vidro, quem ilumina é a lanterna.
                    emissive_texture: if r + g + b > 0.0 { own(Way::Lights).or_else(|| own(Way::Colour)) } else { None },
                    ..default()
                }
            }
        }
    }
}

fn brightness(p: [u8; 4]) -> f32 {
    (f32::from(p[0]) * 0.3 + f32::from(p[1]) * 0.59 + f32::from(p[2]) * 0.11) / 255.0
}

/// O relevo da proposta C sai do claro e do escuro da pintura; aqui, do mesmo jeito, em um mapa de normais.
fn slopes(own: &[[u8; 4]], side: usize) -> Vec<[u8; 4]> {
    let strong = 1.6 * side as f32 / 512.0;
    let high: Vec<f32> = own.iter().map(|p| brightness(*p)).collect();
    let high = |x: usize, y: usize| high[y % side * side + x % side];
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cut_model_keeps_every_triangle() {
        for shape in jogo::Shape::fixed() {
            let model = shape.build().expect("não é do catálogo");
            let parts = cut(&model);
            assert_eq!(parts.iter().map(|p| p.indices.len()).sum::<usize>(), model.indices.len(), "{shape:?}");
            for p in &parts {
                assert!(p.indices.iter().all(|i| (*i as usize) < p.from.len()))
            }
        }
    }

    #[test]
    fn a_transform_of_the_game_takes_points_to_the_same_place() {
        let at = jogo::placed(jogo::v3(3.0, 1.0, -7.0), jogo::v3(20.0, 130.0, -8.0));
        let at = at.mul(jogo::stretched(jogo::Vec3::ZERO, jogo::v3(0.8, 1.2, 0.5)));
        let p = jogo::v3(0.3, -0.4, 0.9);
        assert!(placed(at).transform_point(vec(p)).distance(vec(at.transform_point3(p))) < 1e-4);
        use std::ops::Mul;
    }

    #[test]
    fn a_dark_lamp_and_a_lit_one_look_different() {
        let look = Look::new(205, [1.0, 0.8, 0.6]);
        assert!(look.times(0.0).glow() == [0.0; 3] && look.times(1.0) == look && look.times(0.5) != look);
    }
}
