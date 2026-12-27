//! A névoa só abre para onde a lanterna aponta. A do Bevy é a mesma para todos os lados e se conta da lente:
//! um quadrado na tela toda fecha de novo, a poucos metros de quem joga, o que ficou fora do cone, e tudo com
//! ela apagada. O vidro, desenhado depois do quadrado, some pela mesma conta no material dele.

use bevy::camera::visibility::RenderLayers;
use crate::camera::{Eyes, sight};
use crate::materiais::vec;
use crate::partida::Match;
use crate::porta;
use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::camera::visibility::NoFrustumCulling;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::PrimitiveTopology;
use bevy::pbr::{DistanceFog, ExtendedMaterial, FogFalloff, MaterialExtension};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;
use nucleo::prelude as jogo;

/// O quanto o cone da névoa começa e acaba, em relação ao da luz: a borda é macia.
const SOFT: (f32, f32) = (0.85, 1.25);
/// Numa sala em plano fixo, o quanto se vê do que está longe: olhos acostumados, sem parecer aceso.
const ROOM_LEFT: f32 = 0.45;
/// A sala vai até a face das paredes, e um pouco: a folha da porta está na linha.
const WALL_FACE: f32 = 0.15;
/// A ponta dele fica um pouco atrás dos olhos, para o chão ao pé de quem olha contar como dentro.
const BEHIND: f32 = 0.6;

#[derive(Clone, Copy, PartialEq, ShaderType, Default)]
struct Cone {
    apex: Vec4,
    axis: Vec4,
    eyes: Vec4,
    reach: Vec4,
    color: Vec4,
    room: Vec4,
    inside: Vec4,
    guides: [Vec4; 2],
    guide_colors: [Vec4; 2],
}

/// O que guia sem lanterna no oeste da recepção: a placa da saída e o botão do elevador. Onde, até onde a
/// parede em volta aparece, e a cor. Os dois olham para o leste, e atrás deles nada acende.
fn guides() -> ([Vec4; 2], [Vec4; 2]) {
    let sign = jogo::EXIT.point(jogo::v3(0.0, jogo::DOOR_HEIGHT + 0.27, 0.115));
    let button = jogo::ELEVATOR.point(jogo::v3(1.1, 1.35, 0.146));
    ([vec(sign).extend(2.6), vec(button).extend(1.8)], [Vec4::new(0.30, 0.03, 0.02, 0.0), Vec4::new(0.15, 0.09, 0.045, 0.0)])
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct Mask {
    #[uniform(0)]
    cone: Cone,
}

impl Material for Mask {
    fn vertex_shader() -> ShaderRef {
        "embedded://deploy_de_sexta_bevy/shaders/facho.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://deploy_de_sexta_bevy/shaders/facho.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Premultiplied
    }

    /// Antes de tudo o que é transparente: a poeira e o vidro vêm por cima.
    fn depth_bias(&self) -> f32 {
        -1.0e6
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

/// O que o material do vidro leva a mais.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct Pane {
    #[uniform(100)]
    cone: Cone,
}

impl MaterialExtension for Pane {
    fn fragment_shader() -> ShaderRef {
        "embedded://deploy_de_sexta_bevy/shaders/vidro.wesl".into()
    }
}

type Glass = ExtendedMaterial<StandardMaterial, Pane>;

pub struct FachoPlugin;

impl Plugin for FachoPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shaders/facho.wesl");
        embedded_asset!(app, "shaders/vidro.wesl");
        app.add_plugins((MaterialPlugin::<Mask>::default(), MaterialPlugin::<Glass>::default()))
            .add_systems(Startup, raise)
            .add_systems(PostUpdate, glaze);
    }
}

/// A camada da máscara do escuro.
pub const LAYER: usize = 9;

fn raise(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut masks: ResMut<Assets<Mask>>) {
    if crate::camera::is_off("facho") {
        return;
    }
    // Um triângulo que cobre a tela.
    let corners = vec![[-1.0_f32, -1.0, 0.0], [3.0, -1.0, 0.0], [-1.0, 3.0, 0.0]];
    let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, corners);
    commands.spawn((
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(masks.add(Mask { cone: Cone::default() })),
        NoFrustumCulling,
        NotShadowCaster,
        NotShadowReceiver,
        // Numa camada que só a câmera de quem joga vê: nas câmeras das coisas da mochila, o escuro as apagaria.
        RenderLayers::layer(LAYER),
    ));
}

/// Tudo o que é transparente e do material comum, o vidro, passa a sumir no escuro.
fn glaze(
    mut commands: Commands,
    fresh: Query<(Entity, &MeshMaterial3d<StandardMaterial>), Changed<MeshMaterial3d<StandardMaterial>>>,
    plain: Res<Assets<StandardMaterial>>,
    mut glasses: ResMut<Assets<Glass>>,
    mut made: Local<HashMap<AssetId<StandardMaterial>, Handle<Glass>>>,
) {
    if crate::camera::is_off("facho") {
        return;
    }
    for (entity, material) in &fresh {
        let Some(base) = plain.get(&material.0).filter(|base| base.alpha_mode == AlphaMode::Blend) else { continue };
        let glass = made
            .entry(material.0.id())
            .or_insert_with(|| glasses.add(ExtendedMaterial { base: base.clone(), extension: Pane { cone: Cone::default() } }));
        commands.entity(entity).remove::<MeshMaterial3d<StandardMaterial>>().insert(MeshMaterial3d(glass.clone()));
    }
}

/// Depois de `camera::look`, que diz até onde a névoa vai.
pub fn aim(
    now: Res<Match>,
    chase: Res<crate::terceira::Chase>,
    fog: Single<&DistanceFog, With<Eyes>>,
    quad: Single<&MeshMaterial3d<Mask>>,
    mut masks: ResMut<Assets<Mask>>,
    mut glasses: ResMut<Assets<Glass>>,
) {
    let camera = &now.camera;
    let fog = *fog;
    let is_lit = camera.torch > 0.0;
    let FogFalloff::Linear { start, end } = fog.falloff else { return };
    let office = now.office();
    let (eye, ahead) = (vec(camera.eye), vec(camera.ahead()));
    let (clear, blind) = sight(false, office.player.battery.is_empty(), office.fire.is_some());
    let thick = 1.0 - 0.35 * now.smoke();
    let half = crate::luzes::half_angle(camera);
    // Escondido, o plano mostra a sala do esconderijo; de pé, só as salas fechadas têm plano fixo.
    let place = office.player.spot.map(|i| office.hideouts[i].place);
    let zone = match place.filter(|_| chase.hiding) {
        Some(place) => porta::room_of(place.entrance),
        None => porta::room_of(office.player.at).filter(|zone| chase.active && porta::has_passage(*zone)),
    };
    let (mut room, mut inside, mut far) = (Vec4::ZERO, Vec4::ZERO, blind);
    if let Some(area) = zone.map(|zone| jogo::ZONES[zone].area) {
        room = Vec4::new(area.x, area.z, area.x + area.width, area.z + area.depth)
            + Vec4::new(-WALL_FACE, -WALL_FACE, WALL_FACE, WALL_FACE);
        inside = Vec4::new(ROOM_LEFT, jogo::HEIGHT + WALL_FACE, 0.0, 0.0);
    } else if let Some(door) = chase.door_of_shot.filter(|_| chase.hiding) {
        // Escondido fora de uma sala, não há paredes que digam até onde: vai até a porta que o plano mostra.
        far = far.max(eye.distance(door) + 1.5);
    }
    let cone = Cone {
        apex: (eye - ahead * BEHIND).extend((half * SOFT.0).cos()),
        axis: ahead.extend((half * SOFT.1).cos()),
        eyes: eye.extend(if is_lit { 1.0 } else { 0.0 }),
        reach: Vec4::new(clear, far * thick, start, end),
        color: fog.color.to_linear().to_vec4(),
        room,
        inside,
        guides: guides().0,
        guide_colors: guides().1,
    };
    // Escrever num material o manda de novo à placa: só quando a luz se mexeu ou o vidro é novo.
    if masks.get(&quad.0).is_some_and(|mask| mask.cone != cone)
        && let Some(mut mask) = masks.get_mut(&quad.0)
    {
        mask.cone = cone
    }
    let old: Vec<_> = glasses.iter().filter(|(_, glass)| glass.extension.cone != cone).map(|(id, _)| id).collect();
    for id in old {
        if let Some(mut glass) = glasses.get_mut(id) {
            glass.extension.cone = cone
        }
    }
}
