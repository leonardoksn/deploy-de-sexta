//! O visual retrô: a câmera desenha em 240 linhas, e uma segunda amplia isso até a janela pelo
//! `shaders/retro.wesl`. Os textos vêm depois, em resolução cheia. Desligado nas opções, a câmera volta a
//! desenhar direto na janela e nada aqui vale.

use crate::camera::{Eyes, Onto};
use crate::partida::Match;
use bevy::anti_alias::taa::TemporalAntiAliasing;
use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::camera::visibility::RenderLayers;
use bevy::camera::{RenderTarget, ScalingMode};
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::image::ImageSampler;
use bevy::post_process::effect_stack::{ChromaticAberration, Vignette};
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, TextureFormat};
use bevy::render::view::ColorGrading;
use bevy::shader::ShaderRef;
use bevy::sprite_render::{Material2d, Material2dPlugin};
use nucleo::prelude as jogo;

/// Só a câmera que amplia vê o que está aqui.
const LAYER: usize = 8;
pub const LINES: u32 = 240;
/// Com que pressa a cor muda de um cômodo para o outro.
const BLEND: f32 = 2.5;
/// Quanto da cor se perde com metade da vida, e com um quarto. Só uma parte: a cor do cômodo continua
/// legível.
const HURT: f32 = 0.7;
const BADLY_HURT: f32 = 0.9;

/// Se o visual retrô está ligado.
#[derive(Resource, Default, Clone, Copy, PartialEq, Eq)]
pub struct Retro(pub bool);

/// A cor do cômodo de agora, já a caminho se acabou de mudar.
#[derive(Resource)]
pub struct Mood(pub Vec3);

/// Quanto da cor já se perdeu, a caminho do que a vida pede.
#[derive(Resource, Default)]
pub struct Faded(pub f32);

/// Quanto da cor se perde com esta fração da vida.
fn fade_of(life: f32) -> f32 {
    if life > 0.5 {
        0.0
    } else if life > 0.25 {
        HURT
    } else {
        BADLY_HURT
    }
}

impl Default for Mood {
    fn default() -> Mood {
        Mood(tint_of(None))
    }
}

/// A cor forte de cada ambiente.
fn tint_of(zone: Option<usize>) -> Vec3 {
    const BLUE: Vec3 = Vec3::new(0.55, 0.72, 1.0);
    const TEAL: Vec3 = Vec3::new(0.45, 1.0, 0.85);
    const GREEN: Vec3 = Vec3::new(0.55, 1.0, 0.45);
    const AMBER: Vec3 = Vec3::new(1.0, 0.72, 0.38);
    const RED: Vec3 = Vec3::new(1.0, 0.38, 0.34);
    const VIOLET: Vec3 = Vec3::new(0.76, 0.58, 1.0);
    let (Some(zone), is_market) =
        (zone.and_then(|i| jogo::ZONES.get(i)), zone.is_some_and(|i| jogo::Map::Market.zones().contains(&i)))
    else {
        return BLUE;
    };
    if is_market {
        // Pelo piso, que diz o tipo da área.
        return match zone.ground.tile {
            jogo::T_VINYL => GREEN.lerp(AMBER, 0.45),
            jogo::T_QUARRY | jogo::T_TILE => TEAL,
            jogo::T_WAREHOUSE | jogo::T_PLANKS | jogo::T_CARPET => AMBER,
            _ => BLUE,
        };
    }
    match zone.name {
        "MESAS LESTE" | "MESAS OESTE" => TEAL,
        "SALA DA TI" | "SERVIDORES" => GREEN,
        name if name.starts_with("BANHEIRO") => GREEN,
        "JURÍDICO" | "RH" | "COPA" | "COZINHA" | "DESPENSA" | "DEPÓSITO" => AMBER,
        "ELEVADOR" | "ESCADA" => RED,
        "RECEPÇÃO" | "AUDITÓRIO" | "PALANQUE" => VIOLET,
        name if name.starts_with("SALA ") => VIOLET,
        _ => BLUE,
    }
}

/// O tamanho da imagem pequena para uma janela deste tamanho: 240 linhas, ou mais em uma janela em pé.
pub fn small_size(window: UVec2) -> UVec2 {
    let window = window.max(UVec2::ONE).as_vec2();
    let height = (320.0 * window.y / window.x).max(LINES as f32).round();
    UVec2::new((height * window.x / window.y).round() as u32, height as u32)
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Enlarge {
    /// A cor do cômodo e o quanto ela pesa.
    #[uniform(0)]
    tint: Vec4,
    #[texture(1)]
    small: Handle<Image>,
    /// Em `x`, quanto da cor se perde: quem joga está ferido.
    #[uniform(2)]
    hurt: Vec4,
}

impl Material2d for Enlarge {
    fn fragment_shader() -> ShaderRef {
        "embedded://deploy_de_sexta_bevy/shaders/retro.wesl".into()
    }
}

/// A câmera que amplia e o quadro em que ela desenha.
#[derive(Component)]
struct Screen;

/// A imagem pequena de agora.
#[derive(Resource, Default)]
struct Small(Option<(Handle<Image>, UVec2)>);

pub struct RetroPlugin;

impl Plugin for RetroPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shaders/retro.wesl");
        app.add_plugins(Material2dPlugin::<Enlarge>::default())
            .init_resource::<Retro>()
            .init_resource::<Mood>()
            .init_resource::<Faded>()
            .init_resource::<Small>()
            .add_systems(Startup, raise)
            .add_systems(Update, (turn, paint).chain().before(crate::partida::Turn::Show).after(crate::partida::Turn::Play));
    }
}

fn raise(mut commands: Commands, onto: Res<Onto>) {
    let mut projection = OrthographicProjection::default_2d();
    projection.scaling_mode = ScalingMode::Fixed { width: 1.0, height: 1.0 };
    let mut camera = commands.spawn((
        Screen,
        Camera2d,
        Camera { order: 5, is_active: false, ..default() },
        Projection::Orthographic(projection),
        Msaa::Off,
        Tonemapping::None,
        DebandDither::Disabled,
        RenderLayers::layer(LAYER),
    ));
    if let Some(target) = &onto.0 {
        camera.insert(RenderTarget::Image(target.clone().into()));
    }
}

/// Liga, desliga e acompanha o tamanho da janela.
fn turn(
    mut commands: Commands,
    now: Res<Match>,
    onto: Res<Onto>,
    mut retro: ResMut<Retro>,
    mut small: ResMut<Small>,
    eyes: Single<(Entity, Option<&mut ColorGrading>, Option<&mut Vignette>, Option<&mut ChromaticAberration>), With<Eyes>>,
    mut screen: Single<(Entity, &mut Camera), With<Screen>>,
    quads: Query<Entity, With<MeshMaterial2d<Enlarge>>>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Enlarge>>,
) {
    let (eyes, grading, vignette, aberration) = eyes.into_inner();
    let wanted = now.session.settings.retro && !crate::camera::is_off("retro");
    let changed = retro.0 != wanted;
    if changed {
        retro.0 = wanted;
        if let Some(mut grading) = grading {
            grading.global.exposure = if wanted { 1.2 } else { 1.0 };
        }
        if let Some(mut vignette) = vignette {
            vignette.intensity = if wanted { 0.3 } else { 0.55 };
        }
        if let Some(mut aberration) = aberration {
            aberration.intensity = if wanted { 0.0 } else { 0.006 };
        }
        screen.1.is_active = wanted;
        // Com poucas linhas, juntar os quadros borra o que era para ser um ponto.
        if wanted {
            commands.entity(eyes).remove::<TemporalAntiAliasing>();
        } else if !crate::camera::is_off("taa") {
            commands.entity(eyes).insert(TemporalAntiAliasing::default());
        }
    }
    if !wanted {
        if changed {
            let out = onto.0.clone().map_or_else(RenderTarget::default, |image| RenderTarget::Image(image.into()));
            commands.entity(eyes).insert(out);
            quads.iter().for_each(|quad| commands.entity(quad).despawn());
            small.0 = None;
        }
        return;
    }
    // O tamanho do fim: o da janela, ou o da imagem das fotos.
    let Some(end) = screen.1.physical_target_size().filter(|size| size.min_element() > 0) else {
        // Ainda não se sabe: a câmera que amplia precisa de um quadro para dizer.
        retro.0 = false;
        screen.1.is_active = true;
        return;
    };
    let size = small_size(end);
    if small.0.as_ref().is_some_and(|(_, has)| *has == size) {
        return;
    }
    let mut image = Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None);
    image.asset_usage = RenderAssetUsages::RENDER_WORLD;
    image.sampler = ImageSampler::nearest();
    let image = images.add(image);
    commands.entity(eyes).insert(RenderTarget::Image(image.clone().into()));
    quads.iter().for_each(|quad| commands.entity(quad).despawn());
    commands.spawn((
        Mesh2d(meshes.add(Rectangle::new(1.0, 1.0))),
        MeshMaterial2d(materials.add(Enlarge { tint: Vec4::ONE, small: image.clone(), hurt: Vec4::ZERO })),
        RenderLayers::layer(LAYER),
    ));
    small.0 = Some((image, size));
}

/// A cor do cômodo vai para a luz que sobra, para a névoa (em `camera::look`) e para a ampliação.
fn paint(
    now: Res<Match>,
    retro: Res<Retro>,
    time: Res<Time<Real>>,
    mut mood: ResMut<Mood>,
    mut faded: ResMut<Faded>,
    mut ambient: ResMut<GlobalAmbientLight>,
    quads: Query<&MeshMaterial2d<Enlarge>>,
    mut materials: ResMut<Assets<Enlarge>>,
    still: Option<Res<crate::terceira::Chase>>,
) {
    if !retro.0 {
        *ambient = crate::camera::ambient();
        return;
    }
    // Só um pouco da cor do cômodo: forte, ela clareia e achata o escuro.
    let wanted = Vec3::splat(0.75).lerp(tint_of(jogo::zone_of(now.office().player.at)), 0.4);
    // Nas fotos, a cor entra de uma vez.
    let step = if still.is_some_and(|chase| chase.instant) { 1.0 } else { 1.0 - (-BLEND * time.delta_secs()).exp() };
    mood.0 = mood.0.lerp(wanted, step);
    faded.0 += (fade_of(now.office().life.ratio()) - faded.0) * step;
    let [r, g, b] = mood.0.to_array();
    *ambient = GlobalAmbientLight { color: Color::linear_rgb(r, g, b), brightness: 0.062, ..default() };
    for quad in &quads {
        if let Some(mut enlarge) = materials.get_mut(&quad.0) {
            enlarge.tint = mood.0.extend(0.12);
            enlarge.hurt = Vec4::new(faded.0, 0.0, 0.0, 0.0)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_small_picture_has_240_lines_in_the_shape_of_the_window() {
        assert_eq!(small_size(UVec2::new(1280, 720)), UVec2::new(427, 240));
        assert_eq!(small_size(UVec2::new(1920, 1200)), UVec2::new(384, 240));
        assert_eq!(small_size(UVec2::new(900, 1600)), UVec2::new(320, 569));
    }

    #[test]
    fn each_kind_of_room_has_its_own_strong_colour() {
        let of = |name| tint_of(jogo::ZONES.iter().position(|zone| zone.name == name));
        assert!(of("COPA") != of("SALA DA TI") && of("SALA 1") != of("MESAS LESTE"));
    }
}
