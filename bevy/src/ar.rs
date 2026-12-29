//! O ar: a poeira que se vê perto dos olhos.
//!
//! Nada disto é simulado: o programa da placa põe cada partícula pelo número dela e pela hora, e por isso uma
//! partida gravada tem sempre o mesmo ar.

use crate::camera::COLD;
use crate::materiais::vec;
use crate::partida::Match;
use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::camera::visibility::NoFrustumCulling;
use bevy::image::{ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor};
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, Extent3d, ShaderType, TextureDimension, TextureFormat};
use bevy::shader::ShaderRef;
use nucleo::prelude as jogo;

const LIGHTS: usize = 8;
const MOTES: u32 = 700;

#[derive(Component)]
pub struct Dust;

#[derive(Clone, Copy, ShaderType, Default)]
pub struct AirState {
    /// Lugar e alcance.
    light_at: [Vec4; LIGHTS],
    /// Cor e queda.
    light_color: [Vec4; LIGHTS],
    torch_at: Vec4,
    /// Para onde aponta, e o cosseno da borda.
    torch_axis: Vec4,
    fog: Vec4,
    lights: u32,
    time: f32,
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct Air {
    #[uniform(0)]
    state: AirState,
}

impl Material for Air {
    fn vertex_shader() -> ShaderRef {
        "embedded://deploy_de_sexta_bevy/shaders/ar.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://deploy_de_sexta_bevy/shaders/ar.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

pub struct AirPlugin;

impl Plugin for AirPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shaders/ar.wesl");
        app.add_plugins(MaterialPlugin::<Air>::default()).add_systems(Startup, raise);
    }
}

/// Quadrados soltos: em cada ponto vai só o canto e o número da partícula.
fn squares(count: u32) -> Mesh {
    let corners = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    let at: Vec<[f32; 3]> = (0..count).flat_map(|i| corners.map(|[x, y]| [x, y, i as f32])).collect();
    let indices = (0..count).flat_map(|i| [0, 1, 2, 0, 2, 3].map(|k| i * 4 + k)).collect();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
        .with_inserted_indices(Indices::U32(indices))
}

fn raise(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut airs: ResMut<Assets<Air>>) {
    commands.spawn((
        Dust,
        Mesh3d(meshes.add(squares(MOTES))),
        MeshMaterial3d(airs.add(Air { state: default() })),
        NoFrustumCulling,
        NotShadowCaster,
        NotShadowReceiver,
    ));
}

pub fn blow(
    now: Res<Match>,
    mut airs: ResMut<Assets<Air>>,
    dust: Single<&MeshMaterial3d<Air>, With<Dust>>,
    mut lights: Local<Vec<jogo::Light>>,
) {
    let camera = &now.camera;
    let eye = vec(camera.eye);
    lights.clear();
    now.office().lights(&mut lights);
    lights.retain(|l| l.color.x.max(l.color.y).max(l.color.z) > 0.0 && vec(l.at).distance(eye) < l.reach + 12.0);
    lights.sort_by(|a, b| vec(a.at).distance(eye).total_cmp(&vec(b.at).distance(eye)));
    lights.truncate(LIGHTS);
    let mut state = AirState {
        torch_at: eye.extend(camera.torch),
        torch_axis: vec(camera.ahead()).extend(crate::luzes::half_angle(camera).cos()),
        fog: COLD.to_vec4().truncate().extend(0.105),
        lights: lights.len() as u32,
        time: now.time(),
        ..default()
    };
    for (i, l) in lights.iter().enumerate() {
        state.light_at[i] = vec(l.at).extend(l.reach);
        state.light_color[i] = vec(l.color).extend(l.decay)
    }
    if let Some(mut air) = airs.get_mut(&dust.0) {
        air.state = state
    }
}

/// Nuvens que se repetem nos três sentidos, para a névoa não ser lisa.
pub fn cloud_picture() -> Image {
    const SIDE: usize = 48;
    let noise = |p: [f32; 3], cells: usize, seed: i32| {
        let corner = p.map(|c| (c * cells as f32).floor());
        let part = std::array::from_fn::<f32, 3, _>(|i| {
            let t = p[i] * cells as f32 - corner[i];
            t * t * (3.0 - 2.0 * t)
        });
        (0..8)
            .map(|k| {
                let bit = |i: usize| k >> i & 1;
                let at = |i: usize| (corner[i] as usize + bit(i)) % cells;
                let weight: f32 = (0..3).map(|i| if bit(i) == 1 { part[i] } else { 1.0 - part[i] }).product();
                weight * jogo::hash(at(0) as i32 + 31 * at(1) as i32, at(2) as i32, (900 + seed) as u32)
            })
            .sum::<f32>()
    };
    let data = (0..SIDE * SIDE * SIDE)
        .map(|i| {
            let p = [i % SIDE, i / SIDE % SIDE, i / SIDE / SIDE].map(|n| n as f32 / SIDE as f32);
            let much = noise(p, 4, 0) * 0.5 + noise(p, 8, 1) * 0.3 + noise(p, 16, 2) * 0.2;
            ((0.25 + (much - 0.3).max(0.0) * 1.9).min(1.0) * 255.0) as u8
        })
        .collect();
    let size = Extent3d { width: SIDE as u32, height: SIDE as u32, depth_or_array_layers: SIDE as u32 };
    let mut image = Image::new(size, TextureDimension::D3, data, TextureFormat::R8Unorm, RenderAssetUsages::RENDER_WORLD);
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        address_mode_w: ImageAddressMode::Repeat,
        mag_filter: ImageFilterMode::Linear,
        min_filter: ImageFilterMode::Linear,
        ..default()
    });
    image
}
