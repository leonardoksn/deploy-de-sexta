//! O ar: a poeira que se vê perto dos olhos, a fumaça e as brasas onde queima.
//!
//! Nada disto é simulado: o programa da placa põe cada partícula pelo número dela e pela hora, e por isso uma
//! partida gravada tem sempre o mesmo ar.

use crate::camera::{COLD, SMOKY};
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
const FIRES: usize = 6;
const MOTES: u32 = 700;
const PUFFS: u32 = 220;
const EMBERS: u32 = 160;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Component)]
pub enum Kind {
    Dust,
    Smoke,
    Embers,
    /// A espuma do extintor. Esta tem lugar próprio, dado pelas regras.
    Foam,
}

#[derive(Clone, Copy, ShaderType, Default)]
pub struct AirState {
    /// Lugar e alcance.
    light_at: [Vec4; LIGHTS],
    /// Cor e queda.
    light_color: [Vec4; LIGHTS],
    /// Lugar e força.
    fires: [Vec4; FIRES],
    torch_at: Vec4,
    /// Para onde aponta, e o cosseno da borda.
    torch_axis: Vec4,
    fog: Vec4,
    lights: u32,
    burning: u32,
    kind: u32,
    time: f32,
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct Air {
    #[uniform(0)]
    state: AirState,
    #[texture(1, dimension = "3d")]
    #[sampler(2)]
    clouds: Handle<Image>,
}

impl Material for Air {
    fn vertex_shader() -> ShaderRef {
        "embedded://deploy_de_sexta_bevy/shaders/ar.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://deploy_de_sexta_bevy/shaders/ar.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        if self.state.kind == Kind::Smoke as u32 || self.state.kind == Kind::Foam as u32 {
            AlphaMode::Blend
        } else {
            AlphaMode::Add
        }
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

/// Quadrados soltos: em cada ponto vai só o canto e o número da partícula. `places` é o lugar e o tamanho de
/// cada uma, para as que não se põem sozinhas.
fn squares(count: u32, places: &[Vec4]) -> Mesh {
    let corners = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    let at: Vec<[f32; 3]> = (0..count).flat_map(|i| corners.map(|[x, y]| [x, y, i as f32])).collect();
    let own: Vec<[f32; 4]> =
        (0..count as usize).flat_map(|i| [places.get(i).copied().unwrap_or_default().to_array(); 4]).collect();
    let indices = (0..count).flat_map(|i| [0, 1, 2, 0, 2, 3].map(|k| i * 4 + k)).collect();
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, own)
        .with_inserted_indices(Indices::U32(indices))
}

fn raise(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut airs: ResMut<Assets<Air>>,
) {
    let clouds = images.add(cloud_picture());
    for (kind, count) in [(Kind::Dust, MOTES), (Kind::Smoke, PUFFS), (Kind::Embers, EMBERS), (Kind::Foam, 1)] {
        let state = AirState { kind: kind as u32, ..default() };
        commands.spawn((
            kind,
            Mesh3d(meshes.add(squares(count, &[]))),
            MeshMaterial3d(airs.add(Air { state, clouds: clouds.clone() })),
            NoFrustumCulling,
            NotShadowCaster,
            NotShadowReceiver,
        ));
    }
}

pub fn blow(
    now: Res<Match>,
    mut airs: ResMut<Assets<Air>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut kinds: Query<(&Kind, &MeshMaterial3d<Air>, &Mesh3d, &mut Visibility)>,
    mut lights: Local<Vec<jogo::Light>>,
) {
    let camera = &now.camera;
    let eye = vec(camera.eye);
    lights.clear();
    now.office().lights(&mut lights);
    lights.retain(|l| l.color.x.max(l.color.y).max(l.color.z) > 0.0 && vec(l.at).distance(eye) < l.reach + 12.0);
    lights.sort_by(|a, b| vec(a.at).distance(eye).total_cmp(&vec(b.at).distance(eye)));
    lights.truncate(LIGHTS);
    let fires = now.office().fire.as_ref().map_or(Vec::new(), |fire| fire.places(camera.eye, FIRES));
    let smoke = now.smoke();
    let mut state = AirState {
        torch_at: eye.extend(camera.torch),
        torch_axis: vec(camera.ahead()).extend(crate::luzes::half_angle(camera).cos()),
        fog: COLD.mix(&SMOKY, smoke).to_vec4().truncate().extend(0.105 + 0.08 * smoke),
        lights: lights.len() as u32,
        burning: fires.len() as u32,
        time: now.time(),
        ..default()
    };
    for (i, l) in lights.iter().enumerate() {
        state.light_at[i] = vec(l.at).extend(l.reach);
        state.light_color[i] = vec(l.color).extend(l.decay)
    }
    for (place, fire) in state.fires.iter_mut().zip(&fires) {
        *place = Vec4::from_array(*fire)
    }
    // As mais distantes primeiro: elas se misturam por cima umas das outras.
    let mut foam: Vec<Vec4> = now.office().pack.foam.iter().map(|p| vec(p.at).extend(0.07 + 0.42 * p.age)).collect();
    foam.sort_by(|a, b| b.truncate().distance(eye).total_cmp(&a.truncate().distance(eye)));
    for (kind, air, mesh, mut seen) in &mut kinds {
        let is_seen = match kind {
            Kind::Dust => true,
            Kind::Smoke | Kind::Embers => !fires.is_empty(),
            Kind::Foam => !foam.is_empty(),
        };
        if *kind == Kind::Foam && is_seen {
            // A malha existe enquanto esta entidade existir.
            let _ = meshes.insert(&mesh.0, squares(foam.len() as u32, &foam));
        }
        *seen = if is_seen { Visibility::Inherited } else { Visibility::Hidden };
        if is_seen && let Some(mut air) = airs.get_mut(&air.0) {
            air.state = AirState { kind: *kind as u32, ..state }
        }
    }
}

/// Nuvens que se repetem nos três sentidos, para a poeira e a fumaça não serem lisas.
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
