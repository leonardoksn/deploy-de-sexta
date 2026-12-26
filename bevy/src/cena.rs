//! Cada quadro que o jogo manda vira objetos do Bevy: malhas, luzes, câmera e ar.

use crate::materiais::{Look, Paint, Part, built, cut};
use crate::rl::{Frame, STOCK, Stock, Wish};
use bevy::anti_alias::taa::TemporalAntiAliasing;
use bevy::app::SubApps;
use bevy::asset::RenderAssetUsages;
use bevy::camera::{Exposure, Hdr, PerspectiveProjection, RenderTarget, ShadowLodOrigin};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::image::{CompressedImageFormats, ImageAddressMode, ImageFilterMode, ImageSampler, ImageSamplerDescriptor, ImageType};
use bevy::light::cluster::ClusterConfig;
use bevy::light::{
    DirectionalLightShadowMap, FogVolume, GlobalAmbientLight, NotShadowCaster, NotShadowReceiver, PointLightShadowMap,
    ShadowFilteringMethod, SpotLightTexture, VolumetricFog, VolumetricLight,
};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::pbr::{
    ContactShadows, DefaultOpaqueRendererMethod, DistanceFog, FogFalloff, ScreenSpaceAmbientOcclusion, ScreenSpaceReflections,
};
use bevy::platform::collections::HashMap;
use bevy::post_process::bloom::Bloom;
use bevy::post_process::effect_stack::{ChromaticAberration, Vignette};
use bevy::prelude::*;
use bevy::render::camera::TemporalJitter;
use bevy::render::pipelined_rendering::PipelinedRenderingPlugin;
use bevy::render::render_asset::RenderAssets;
use bevy::render::render_resource::{
    BufferDescriptor, BufferUsages, CommandEncoderDescriptor, Extent3d, MapMode, PollType, TexelCopyBufferInfo,
    TexelCopyBufferLayout, TextureDimension, TextureFormat, TextureUsages,
};
use bevy::render::renderer::{RenderDevice, RenderQueue};
use bevy::render::texture::GpuImage;
use bevy::render::view::{ColorGrading, ColorGradingGlobal, ColorGradingSection};
use bevy::render::{RenderApp, RenderPlugin};
use bevy::window::{ExitCondition, PresentMode, WindowResolution};
use bevy::winit::WinitPlugin;
use std::path::Path;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, SyncSender};
use std::time::Instant;

pub const SIZE: (u32, u32) = (960, 720);
/// Com esta exposição, uma vela vale um na conta da cor: as forças abaixo são as do jogo, convertidas.
const PLAIN_EXPOSURE: f32 = -0.263_034_4;
/// A que distância uma lâmpada daqui, que cai com o quadrado, é tão forte quanto a do jogo.
const SAME_AT: f32 = 1.7;
/// O mesmo para as luzes pequenas, como as das telas, que só alcançam o que está perto.
const SAME_AT_SMALL: f32 = 0.7;
const SHAFT_GAIN: f32 = 1.3;
const SHAFT_UP: f32 = 0.4;
const TORCH_COLOR: Color = Color::linear_rgb(1.0, 0.76, 0.44);
const TORCH_GAIN: f32 = 330.0;
/// O que volta das paredes, sem sombra, em volta de quem segura a lanterna.
const BOUNCE_GAIN: f32 = 0.7;
const BEAM_GAIN: f32 = 2.8;
/// A luz do Bevy cai com o quadrado: de tão perto, queimaria o que está na frente e não chegaria ao fundo.
/// Ela sai um pouco de trás de quem segura, e só faz sombra do que está adiante.
const TORCH_BACK: f32 = 0.9;
const BEAM_BACK: f32 = 0.6;
/// Quantas lâmpadas do teto fazem sombra ao mesmo tempo.
const CASTERS: usize = 4;
/// Quadros iguais para o antisserrilhado, a névoa e as sombras assentarem em uma foto.
const SETTLE: usize = 16;
const MOTES: usize = 700;
/// Tamanho da caixa de poeira em volta de quem olha.
const DUST_BOX: Vec3 = Vec3::new(20.0, 3.0, 20.0);

type Asked = Receiver<(Frame, Wish)>;
type Reply = SyncSender<Vec<[u8; 4]>>;

pub fn read_png(file: &[u8]) -> Option<(usize, Vec<[u8; 4]>)> {
    let kind = ImageType::Extension("png");
    let (formats, sampler) = (CompressedImageFormats::NONE, ImageSampler::Default);
    let image = Image::from_buffer(file, kind, formats, true, sampler, RenderAssetUsages::MAIN_WORLD).ok()?;
    let pixels = image.try_into_dynamic().ok()?.into_rgba8();
    Some((pixels.width() as usize, pixels.pixels().map(|p| p.0).collect()))
}

fn save_png(pixels: &[[u8; 4]], path: &Path) -> bool {
    let size = Extent3d { width: SIZE.0, height: SIZE.1, depth_or_array_layers: 1 };
    let data = pixels.as_flattened().to_vec();
    let usage = RenderAssetUsages::MAIN_WORLD;
    let image = Image::new(size, TextureDimension::D2, data, TextureFormat::Rgba8UnormSrgb, usage);
    image.try_into_dynamic().is_ok_and(|image| image.into_rgb8().save(path).is_ok())
}

/// O quadro que falta pôr na cena.
#[derive(Resource, Default)]
struct Next(Option<Frame>);

/// Um objeto do jogo: uma entidade para cada parte do modelo.
struct Placed {
    place: [[f32; 4]; 4],
    glow: f32,
    parts: Vec<Entity>,
}

#[derive(Resource, Default)]
struct Stage {
    paint: Option<Paint>,
    models: HashMap<u32, Vec<Part>>,
    /// Pela malha e pela vez em que ela aparece no quadro.
    placed: HashMap<(u32, usize), Placed>,
    lamps: HashMap<[u32; 3], Entity>,
    shafts: HashMap<[u32; 3], Entity>,
    torch: Option<Entity>,
    beam: Option<Entity>,
    bounce: Option<Entity>,
    camera: Option<Entity>,
    air: Option<Entity>,
    motes: Option<(Entity, Handle<Mesh>)>,
    eye: Vec3,
}

#[derive(Resource, Clone)]
struct Onto(Option<Handle<Image>>);

fn build(window: Option<Window>) -> App {
    let is_seen = window.is_some();
    let mut plugins = DefaultPlugins
        .set(WindowPlugin {
            primary_window: window,
            exit_condition: if is_seen { ExitCondition::OnAllClosed } else { ExitCondition::DontExit },
            ..default()
        })
        // Nenhum quadro sai antes de os programas da placa estarem prontos.
        .set(AssetPlugin { file_path: crate::gente::folder(), ..default() })
        .set(RenderPlugin { synchronous_pipeline_compilation: true, ..default() })
        // Um quadro começa e acaba na mesma volta: dá para ler a imagem na hora.
        .disable::<PipelinedRenderingPlugin>();
    if !is_seen {
        plugins = plugins.disable::<WinitPlugin>()
    }
    let mut app = App::new();
    app.add_plugins(plugins)
        // Os reflexos em espaço de tela só existem com o desenho adiado.
        .insert_resource(if is_off("adiado") {
            DefaultOpaqueRendererMethod::forward()
        } else {
            DefaultOpaqueRendererMethod::deferred()
        })
        .insert_resource(ClearColor(Color::linear_rgb(0.0014, 0.0021, 0.0025)))
        .insert_resource(GlobalAmbientLight { color: Color::linear_rgb(0.55, 0.75, 1.0), brightness: 0.09, ..default() })
        .insert_resource(PointLightShadowMap { size: 1024 })
        .insert_resource(DirectionalLightShadowMap { size: 2048 })
        .init_resource::<Next>()
        .init_resource::<Stage>()
        .init_resource::<crate::gente::Cast>()
        .add_systems(Startup, raise)
        .add_systems(Update, set_scene);
    app
}

/// A câmera, a lanterna e o ar, que não mudam de quadro para quadro.
fn raise(world: &mut World) {
    let target = world.get_resource::<Onto>().and_then(|onto| onto.0.clone());
    let cookie = world.resource_mut::<Assets<Image>>().add(torch_picture());
    let clouds = world.resource_mut::<Assets<Image>>().add(cloud_picture());
    let motes = world.resource_mut::<Assets<Mesh>>().add(mote_mesh(Vec3::ZERO, Vec3::NEG_Z, 0.0));
    let speck = world.resource_mut::<Assets<Image>>().add(speck_picture());
    let speck = world.resource_mut::<Assets<StandardMaterial>>().add(StandardMaterial {
        base_color_texture: Some(speck),
        alpha_mode: AlphaMode::Add,
        fog_enabled: false,
        perceptual_roughness: 1.0,
        reflectance: 0.0,
        cull_mode: None,
        ..default()
    });
    let camera = world
        .spawn((
            Camera3d::default(),
            Hdr,
            Msaa::Off,
            Projection::Perspective(PerspectiveProjection {
                fov: 72.0_f32.to_radians(),
                aspect_ratio: 4.0 / 3.0,
                near: 0.04,
                far: 60.0,
                ..default()
            }),
            Exposure { ev100: PLAIN_EXPOSURE },
            Tonemapping::TonyMcMapface,
            grading(),
            (
                TemporalAntiAliasing::default(),
                ScreenSpaceAmbientOcclusion::default(),
                ScreenSpaceReflections {
                    max_perceptual_roughness: 0.62..0.75,
                    linear_steps: 24,
                    edge_fadeout: 0.0..0.12,
                    ..default()
                },
                ContactShadows::default(),
                ShadowFilteringMethod::Temporal,
                ShadowLodOrigin,
                if is_off("grade") { ClusterConfig::Single } else { ClusterConfig::default() },
            ),
            (
                Bloom { intensity: 0.12, ..Bloom::NATURAL },
                Vignette { intensity: 0.55, ..default() },
                ChromaticAberration { intensity: 0.006, ..default() },
            ),
            VolumetricFog { ambient_intensity: 0.0, step_count: 48, jitter: 0.25, ..default() },
            DistanceFog::default(),
        ))
        .id();
    if let Some(target) = target {
        world.entity_mut(camera).insert(RenderTarget::Image(target.into()));
    }
    let mut without = world.entity_mut(camera);
    if is_off("ssr") {
        without.remove::<ScreenSpaceReflections>();
    }
    if is_off("ssao") {
        without.remove::<ScreenSpaceAmbientOcclusion>();
    }
    if is_off("taa") {
        without.remove::<(TemporalAntiAliasing, TemporalJitter)>();
    }
    if is_off("nevoa") {
        without.remove::<VolumetricFog>();
    }
    if is_off("contato") {
        without.remove::<ContactShadows>();
    }
    if is_off("final") {
        without.remove::<(Bloom, Vignette, ChromaticAberration)>();
    }
    let torch = world
        .spawn((
            SpotLight {
                color: TORCH_COLOR,
                intensity: 0.0,
                shadow_maps_enabled: true,
                contact_shadows_enabled: true,
                soft_shadows_enabled: true,
                radius: 0.03,
                shadow_depth_bias: 0.01,
                shadow_map_near_z: TORCH_BACK,
                ..default()
            },
            SpotLightTexture { image: cookie },
        ))
        .id();
    // A névoa do Bevy não sabe o quanto cada luz deve aparecer nela: uma segunda lanterna, fraca, fica só
    // para a poeira do ar. O mapa de sombra dela tem de começar em 0,1, que é o padrão: a 0.20.1 tem esse
    // número escrito em `volumetric_fog.wesl` e não olha o `shadow_map_near_z` da luz.
    let beam = world
        .spawn((SpotLight { color: TORCH_COLOR, intensity: 0.0, shadow_maps_enabled: true, ..default() }, VolumetricLight))
        .id();
    let bounce = world.spawn(PointLight { color: TORCH_COLOR, intensity: 0.0, range: 9.0, ..default() }).id();
    let air = world
        .spawn((
            FogVolume { density_texture: Some(clouds), scattering_asymmetry: 0.3, absorption: 0.05, ..default() },
            Transform::from_scale(DUST_BOX),
        ))
        .id();
    let floating =
        world.spawn((Mesh3d(motes.clone()), MeshMaterial3d(speck), NotShadowCaster, NotShadowReceiver, Transform::IDENTITY)).id();
    let mut stage = world.resource_mut::<Stage>();
    stage.camera = Some(camera);
    stage.torch = Some(torch);
    stage.beam = Some(beam);
    stage.bounce = Some(bounce);
    stage.air = Some(air);
    stage.motes = Some((floating, motes))
}

/// `SALA_SEM=ssr,ssao,taa,nevoa,contato,final,sombras,adiado` desliga partes, para ver o que cada uma faz e custa.
fn is_off(part: &str) -> bool {
    std::env::var("SALA_SEM").is_ok_and(|all| all.split(',').any(|name| name == part))
}

/// As cores da amostra C: um pouco lavadas, frias no escuro e quentes no claro.
fn grading() -> ColorGrading {
    ColorGrading {
        global: ColorGradingGlobal { exposure: 1.0, temperature: 0.0, post_saturation: 1.12, ..default() },
        shadows: ColorGradingSection { contrast: 1.0, ..default() },
        ..default()
    }
}

/// O desenho do facho: miolo forte, borda macia e um anel mais escuro, como em `torch_cone`.
fn torch_picture() -> Image {
    const SIDE: usize = 256;
    let half = 27.0_f32.to_radians();
    let smooth = |a: f32, b: f32, x: f32| {
        let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let one = |i: usize| {
        let at = |n: usize| (n as f32 + 0.5) / SIDE as f32 * 2.0 - 1.0;
        let edge = (at(i % SIDE).hypot(at(i / SIDE)) * half.tan()).atan().cos();
        let rim = (1.0 - edge) / (1.0 - half.cos());
        let ring = (rim - 0.4) * 9.0;
        let strong = 0.75 * (-rim * 6.0).exp() + 0.42 * (1.0 - smooth(0.42, 1.0, rim)) - 0.045 * (-ring * ring).exp();
        let grey = (strong.clamp(0.0, 1.0) * 255.0) as u8;
        [grey, grey, grey, 255]
    };
    let data: Vec<[u8; 4]> = (0..SIDE * SIDE).map(one).collect();
    let size = Extent3d { width: SIDE as u32, height: SIDE as u32, depth_or_array_layers: 1 };
    let usage = RenderAssetUsages::RENDER_WORLD;
    Image::new(size, TextureDimension::D2, data.as_flattened().to_vec(), TextureFormat::Rgba8Unorm, usage)
}

/// Poeira que não é igual em todo lugar: ruído em três dimensões que se repete sem emenda.
fn cloud_picture() -> Image {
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
                weight * crate::prelude::hash(at(0) as i32 + 31 * at(1) as i32, at(2) as i32, (900 + seed) as u32)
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

fn speck_picture() -> Image {
    let one = |i: usize| {
        let at = |n: usize| (n as f32 + 0.5) / 8.0 - 1.0;
        let round = (1.0 - at(i % 16).powi(2) - at(i / 16).powi(2)).max(0.0);
        [255, 255, 255, (round * round * 200.0) as u8]
    };
    let data: Vec<[u8; 4]> = (0..256).map(one).collect();
    let size = Extent3d { width: 16, height: 16, depth_or_array_layers: 1 };
    let usage = RenderAssetUsages::RENDER_WORLD;
    Image::new(size, TextureDimension::D2, data.as_flattened().to_vec(), TextureFormat::Rgba8UnormSrgb, usage)
}

/// A poeira que se vê de perto, nos mesmos lugares da amostra C. O Bevy não traz partículas.
fn mote_mesh(eye: Vec3, ahead: Vec3, time: f32) -> Mesh {
    let hash = |n: f32| ((n * 127.1).sin() * 43758.547).rem_euclid(1.0);
    let right = ahead.cross(Vec3::Y).normalize_or(Vec3::X);
    let up = right.cross(ahead);
    let space = Vec3::new(7.0, 2.8, 7.0);
    let (mut at, mut uv, mut indices) = (Vec::new(), Vec::new(), Vec::new());
    for n in 0..MOTES {
        let i = n as f32;
        let drift = Vec3::new(
            (time * 0.31 + i).sin() * 0.35 + time * 0.05,
            (time * 0.23 + i * 1.7).sin() * 0.2 - time * 0.025,
            (time * 0.27 + i * 2.3).cos() * 0.35,
        );
        let own = Vec3::new(hash(i), hash(i + 311.0), hash(i + 617.0)) * space + drift;
        let place = eye + (own - eye).rem_euclid(space) - space * 0.5;
        let away = place.distance(eye);
        let near = ((away - 0.6) / 0.7).clamp(0.0, 1.0) * (1.0 - ((away - 2.6) / 0.9).clamp(0.0, 1.0));
        let size = (0.0022 + 0.004 * hash(i + 41.0) * hash(i + 43.0)) * near;
        if size < 0.0005 {
            continue;
        }
        let first = at.len() as u32;
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            at.push((place + (right * x + up * y) * size).to_array());
            uv.push([x * 0.5 + 0.5, y * 0.5 + 0.5])
        }
        indices.extend([0, 1, 2, 0, 2, 3].map(|k| first + k))
    }
    if at.is_empty() {
        // Uma malha vazia não vai para a placa.
        at = vec![[0.0, -9.0, 0.0]; 3];
        uv = vec![[0.0; 2]; 3];
        indices = vec![0, 1, 2]
    }
    let normals = vec![(-ahead).to_array(); at.len()];
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
        .with_inserted_indices(Indices::U32(indices))
}

fn set_scene(world: &mut World) {
    let Some(frame) = world.resource_mut::<Next>().0.take() else { return };
    let mut stage = std::mem::take(&mut *world.resource_mut::<Stage>());
    let mut held = STOCK.lock().expect("ninguém falha com o estoque na mão");
    if let Some(stock) = held.as_mut() {
        stage.show(world, &frame, stock)
    }
    drop(held);
    *world.resource_mut::<Stage>() = stage;
    crate::gente::show(world)
}

impl Stage {
    fn show(&mut self, world: &mut World, frame: &Frame, stock: &mut Stock) {
        if self.paint.is_none() {
            self.paint = stock.sheet.take().map(|sheet| Paint::new(sheet, std::mem::take(&mut stock.gloss)))
        }
        self.show_things(world, frame, stock);
        self.show_living(world, frame);
        self.show_lamps(world, frame);
        self.show_view(world, frame)
    }

    fn show_things(&mut self, world: &mut World, frame: &Frame, stock: &mut Stock) {
        let mut times: HashMap<u32, usize> = HashMap::default();
        let mut before = std::mem::take(&mut self.placed);
        for draw in frame.draws.iter().chain(&frame.casting) {
            let turn = times.entry(draw.mesh).or_default();
            let key = (draw.mesh, *turn);
            *turn += 1;
            let mut known = before.remove(&key);
            let is_same = known.as_ref().is_some_and(|p| p.place == draw.place && p.glow == draw.glow);
            if let Some(same) = known.take_if(|_| is_same) {
                self.placed.insert(key, same);
                continue;
            }
            let at = Transform::from_matrix(Mat4::from_cols_array_2d(&draw.place));
            if !self.models.contains_key(&draw.mesh) {
                let Some(model) = stock.models.remove(&draw.mesh) else { continue };
                let parts = cut(&model, &mut world.resource_mut::<Assets<Mesh>>());
                self.models.insert(draw.mesh, parts);
            }
            let looks: Vec<(Look, Handle<Mesh>)> = self.models[&draw.mesh].iter().map(|p| (p.look, p.mesh.clone())).collect();
            let Some(paint) = &mut self.paint else { return };
            let mut material = |world: &mut World, look: Look| {
                world.resource_scope(|world, mut images: Mut<Assets<Image>>| {
                    let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
                    paint.material(look.times(draw.glow), &mut images, &mut materials)
                })
            };
            let parts = match known {
                Some(known) => {
                    for (entity, (look, _)) in known.parts.iter().zip(looks) {
                        let dressed = (known.glow != draw.glow).then(|| material(world, look));
                        let mut entity = world.entity_mut(*entity);
                        entity.insert(at);
                        if let Some(dressed) = dressed {
                            entity.insert(MeshMaterial3d(dressed));
                        }
                    }
                    known.parts
                }
                None => looks
                    .into_iter()
                    .map(|(look, mesh)| {
                        let dressed = material(world, look);
                        let mut entity = world.spawn((Mesh3d(mesh), MeshMaterial3d(dressed), at));
                        // Vidro, letras e o que dá luz não fazem sombra.
                        if look.kind >= 100 {
                            entity.insert(NotShadowCaster);
                        }
                        entity.id()
                    })
                    .collect(),
            };
            self.placed.insert(key, Placed { place: draw.place, glow: draw.glow, parts });
        }
        for gone in before.into_values().flat_map(|p| p.parts) {
            world.despawn(gone);
        }
    }

    fn show_living(&mut self, world: &mut World, frame: &Frame) {
        let Some((mesh, vertices)) = &frame.living else { return };
        let Some(parts) = self.models.get(mesh) else { return };
        let mut meshes = world.resource_mut::<Assets<Mesh>>();
        for part in parts {
            // A mesma malha com outros vértices.
            let _ = meshes.insert(&part.mesh, built(vertices, part.look, &part.from, &part.indices));
        }
    }

    fn show_lamps(&mut self, world: &mut World, frame: &Frame) {
        let (eye, ahead) = (Vec3::from(frame.eye), Vec3::from(frame.ahead));
        let focus = eye + Vec3::new(ahead.x, 0.0, ahead.z).normalize_or_zero() * 2.2;
        let place = |lamp: &[[f32; 4]; 2]| Vec3::new(lamp[0][0], lamp[0][1], lamp[0][2]);
        let mut near: Vec<_> = frame.lamps.iter().filter(|l| l[0][3] > 5.0 && place(l).y > 1.8).collect();
        near.sort_by(|a, b| place(a).distance(focus).total_cmp(&place(b).distance(focus)));
        let casters: Vec<[u32; 3]> = near.iter().take(CASTERS).map(|l| place(l).to_array().map(f32::to_bits)).collect();
        let mut before = std::mem::take(&mut self.lamps);
        let mut before_shafts = std::mem::take(&mut self.shafts);
        for lamp in &frame.lamps {
            let at = place(lamp);
            let key = at.to_array().map(f32::to_bits);
            let [r, g, b, decay] = lamp[1];
            let strong = r.max(g).max(b);
            if strong <= 0.0 || self.lamps.contains_key(&key) {
                continue;
            }
            let casts = casters.contains(&key) && !is_off("sombras");
            let light = PointLight {
                color: Color::linear_rgb(r / strong, g / strong, b / strong),
                intensity: strong
                    * 0.86
                    * 4.0
                    * std::f32::consts::PI.powi(2)
                    * if lamp[0][3] > 4.0 { SAME_AT } else { SAME_AT_SMALL }.powf(2.0 - decay),
                range: lamp[0][3],
                radius: 0.05,
                shadow_maps_enabled: casts,
                contact_shadows_enabled: casts,
                soft_shadows_enabled: casts,
                ..default()
            };
            let entity = match before.remove(&key) {
                Some(entity) => {
                    world.entity_mut(entity).insert(light);
                    entity
                }
                None => world.spawn((light, Transform::from_translation(at))).id(),
            };
            // Na névoa, uma luz pontual vira uma bola branca no ar: o facho de cada lâmpada é outra luz, que sai
            // do vidro dela. Sem sombra, atravessaria as paredes.
            if casts {
                let shaft = SpotLight {
                    color: light.color,
                    intensity: light.intensity * SHAFT_GAIN,
                    range: 4.6,
                    outer_angle: 0.85,
                    inner_angle: 0.0,
                    shadow_maps_enabled: true,
                    ..default()
                };
                let place = Transform::from_translation(at + Vec3::Y * SHAFT_UP).looking_to(Vec3::NEG_Y, Vec3::Z);
                let old = before_shafts.remove(&key);
                let shaft = match old {
                    Some(old) => world.entity_mut(old).insert(shaft).id(),
                    None => world.spawn((shaft, VolumetricLight, place)).id(),
                };
                self.shafts.insert(key, shaft);
            }
            self.lamps.insert(key, entity);
        }
        for gone in before.into_values().chain(before_shafts.into_values()) {
            world.despawn(gone);
        }
    }

    fn show_view(&mut self, world: &mut World, frame: &Frame) {
        let (eye, ahead) = (Vec3::from(frame.eye), Vec3::from(frame.ahead));
        let was_cut = eye.distance(self.eye) > 1.0;
        self.eye = eye;
        let smoke = frame.smoke;
        for (torch, gain, back) in [(self.torch, TORCH_GAIN, TORCH_BACK), (self.beam, BEAM_GAIN, BEAM_BACK)] {
            let Some(torch) = torch else { continue };
            let [x, y, z, strong] = frame.torch;
            let mut torch = world.entity_mut(torch);
            if let Some(mut light) = torch.get_mut::<SpotLight>() {
                light.intensity = strong * gain * crate::gente::torch_share();
                light.range = frame.torch_shape[0] + back;
                light.outer_angle = frame.torch_shape[1].clamp(0.1, 0.999).acos();
                light.inner_angle = light.outer_angle * if gain == BEAM_GAIN { 0.0 } else { 0.85 }
            }
            // O feixe sai do olho: ao lado dele, a névoa de perto se junta em um canto da imagem.
            let from = if gain == BEAM_GAIN { eye } else { Vec3::new(x, y, z) };
            torch.insert(Transform::from_translation(from - ahead * back).looking_to(ahead, Vec3::Y));
        }
        if let Some(bounce) = self.bounce {
            let mut bounce = world.entity_mut(bounce);
            bounce.insert(Transform::from_translation(eye - ahead * 0.8));
            if let Some(mut light) = bounce.get_mut::<PointLight>() {
                light.intensity = frame.torch[3] * BOUNCE_GAIN * crate::gente::torch_share()
            }
        }
        if let Some(camera) = self.camera {
            let mut camera = world.entity_mut(camera);
            camera.insert(Transform::from_translation(eye).looking_to(ahead, Vec3::Y));
            let cold = LinearRgba::rgb(0.0014, 0.0021, 0.0025);
            camera.insert(DistanceFog {
                color: cold.mix(&LinearRgba::rgb(0.030, 0.011, 0.005), smoke).into(),
                falloff: FogFalloff::ExponentialSquared { density: 0.105 + 0.08 * smoke },
                ..default()
            });
            if was_cut && let Some(mut taa) = camera.get_mut::<TemporalAntiAliasing>() {
                taa.reset = true
            }
        }
        if let Some(air) = self.air {
            let mut air = world.entity_mut(air);
            let middle = Vec3::new(eye.x, 1.4, eye.z);
            air.insert(Transform::from_translation(middle).with_scale(DUST_BOX));
            if let Some(mut fog) = air.get_mut::<FogVolume>() {
                // A caixa anda com quem olha; a poeira fica onde estava, fora o vento.
                let wind = Vec3::new(0.013, -0.006, 0.009) * frame.time;
                fog.density_texture_offset = (middle + wind * 4.0) / DUST_BOX;
                fog.density_factor = 0.05 + 0.25 * smoke;
                fog.scattering = 0.3
            }
        }
        if let Some((_, motes)) = &self.motes {
            let _ = world.resource_mut::<Assets<Mesh>>().insert(motes, mote_mesh(eye, ahead, frame.time));
        }
    }
}

/// Sem janela: um quadro por pedido, e a imagem volta para o jogo.
pub fn unseen(asked: Asked, reply: Reply) {
    let mut app = build(None);
    let mut target = Image::new_target_texture(SIZE.0, SIZE.1, TextureFormat::Rgba8UnormSrgb, None);
    target.asset_usage = RenderAssetUsages::RENDER_WORLD;
    target.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let target = app.world_mut().resource_mut::<Assets<Image>>().add(target);
    app.insert_resource(Onto(Some(target.clone())));
    app.finish();
    app.cleanup();
    let mut apps = std::mem::take(app.sub_apps_mut());
    let mut eye = Vec3::INFINITY;
    // Para experimentar depressa: só as fotos com este nome, e com menos quadros para assentar.
    let only = std::env::var("SALA_CENA").unwrap_or_default();
    let settled = std::env::var("SALA_QUADROS").ok().and_then(|n| n.parse().ok()).unwrap_or(SETTLE);
    let times = std::env::var_os("SALA_TEMPOS").is_some();
    while let Ok((frame, wish)) = asked.recv() {
        if let Wish::Photo(path) = &wish
            && !only.split(',').any(|name| path.to_string_lossy().contains(name))
        {
            let _ = reply.send(vec![[0; 4]]);
            continue;
        }
        let is_cut = eye.distance(Vec3::from(frame.eye)) > 1.0;
        eye = Vec3::from(frame.eye);
        crate::gente::prepare(&mut apps);
        apps.main.world_mut().resource_mut::<Next>().0 = Some(frame);
        let settle = match wish {
            Wish::Photo(_) => settled,
            // Depois de um corte, a névoa e as sombras também precisam assentar.
            Wish::Picture if is_cut => 10,
            _ => 1,
        };
        for _ in 0..settle {
            let began = Instant::now();
            apps.update();
            wait(&apps);
            if times {
                eprintln!("quadro em {:.2} s", began.elapsed().as_secs_f32())
            }
        }
        let pixels = match wish {
            Wish::Show => Vec::new(),
            Wish::Picture => read_back(&apps, &target),
            Wish::Photo(path) => {
                let pixels = read_back(&apps, &target);
                if save_png(&pixels, &path) { pixels } else { Vec::new() }
            }
        };
        if reply.send(pixels).is_err() {
            break;
        }
    }
}

fn wait(apps: &SubApps) {
    let device = apps.main.world().resource::<RenderDevice>();
    let _ = device.wgpu_device().poll(PollType::Wait { submission_index: None, timeout: None });
}

fn read_back(apps: &SubApps, target: &Handle<Image>) -> Vec<[u8; 4]> {
    let render = apps.sub_apps.get(&bevy::app::AppLabel::intern(&RenderApp)).expect("o desenho está ligado").world();
    let (device, queue) = (render.resource::<RenderDevice>(), render.resource::<RenderQueue>());
    let Some(picture) = render.resource::<RenderAssets<GpuImage>>().get(target) else { return Vec::new() };
    let row = RenderDevice::align_copy_bytes_per_row(SIZE.0 as usize * 4);
    let buffer = device.create_buffer(&BufferDescriptor {
        label: Some("imagem pronta"),
        size: (row * SIZE.1 as usize) as u64,
        usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&CommandEncoderDescriptor::default());
    encoder.copy_texture_to_buffer(
        picture.texture.as_image_copy(),
        TexelCopyBufferInfo {
            buffer: &buffer,
            layout: TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row as u32), rows_per_image: None },
        },
        picture.texture_descriptor.size,
    );
    queue.submit([encoder.finish()]);
    let slice = buffer.slice(..);
    slice.map_async(MapMode::Read, |_| {});
    let _ = device.wgpu_device().poll(PollType::Wait { submission_index: None, timeout: None });
    let bytes = slice.get_mapped_range().expect("a cópia terminou");
    let rows = bytes.chunks(row).flat_map(|line| line[..SIZE.0 as usize * 4].as_chunks::<4>().0.iter().copied());
    rows.collect()
}

#[derive(Resource)]
struct Line(Mutex<Asked>, Reply);

/// Quadros desde a última vez que o título da janela mudou.
#[derive(Resource)]
struct Pace(Instant, u32);

/// Em uma janela, na velocidade que der: é o jeito de medir em um computador com placa de vídeo.
pub fn in_window(asked: Asked, reply: Reply) {
    let window = Window {
        title: "Deploy de Sexta no Bevy".into(),
        resolution: WindowResolution::new(SIZE.0, SIZE.1),
        present_mode: PresentMode::AutoNoVsync,
        ..default()
    };
    let mut app = build(Some(window));
    app.insert_resource(Onto(None))
        .insert_resource(Line(Mutex::new(asked), reply))
        .insert_resource(Pace(Instant::now(), 0))
        .add_systems(Update, take_asked.before(set_scene));
    app.run();
    std::process::exit(0)
}

fn take_asked(line: Res<Line>, mut next: ResMut<Next>, mut pace: ResMut<Pace>, mut window: Single<&mut Window>) {
    let Ok(asked) = line.0.lock() else { return };
    let Ok((frame, _)) = asked.try_recv() else { return };
    next.0 = Some(frame);
    let _ = line.1.send(vec![[0; 4]; (SIZE.0 * SIZE.1) as usize]);
    pace.1 += 1;
    let seconds = pace.0.elapsed().as_secs_f32();
    if seconds > 1.0 {
        window.title = format!("Deploy de Sexta no Bevy: {:.0} quadros por segundo", pace.1 as f32 / seconds);
        *pace = Pace(Instant::now(), 0)
    }
}
