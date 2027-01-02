//! Os olhos: câmera, névoa, cor e os efeitos da imagem inteira.

use crate::materiais::vec;
use crate::partida::Match;
use bevy::anti_alias::taa::TemporalAntiAliasing;
use bevy::asset::embedded_asset;
use bevy::camera::{Exposure, Hdr, PerspectiveProjection, RenderTarget, ShadowLodOrigin};
use bevy::core_pipeline::Core3dSystems;
use bevy::core_pipeline::fullscreen_material::{FullscreenMaterial, FullscreenMaterialPlugin};
use bevy::core_pipeline::prepass::{DeferredPrepass, DepthPrepass};
use bevy::core_pipeline::tonemapping::{Tonemapping, tonemapping};
use bevy::ecs::schedule::ScheduleConfigs;
use bevy::ecs::system::BoxedSystem;
use bevy::light::{FogVolume, ShadowFilteringMethod, VolumetricFog};
use bevy::pbr::{
    ContactShadows, DistanceFog, FogFalloff, ScreenSpaceAmbientOcclusion, ScreenSpaceAmbientOcclusionQualityLevel,
    ScreenSpaceReflections,
};
use bevy::post_process::bloom::Bloom;
use bevy::post_process::effect_stack::{ChromaticAberration, Vignette};
use bevy::prelude::*;
use bevy::render::RenderApp;
use bevy::render::extract_component::ExtractComponent;
use bevy::render::render_resource::ShaderType;
use bevy::render::view::{ColorGrading, ColorGradingGlobal};
use bevy::shader::ShaderRef;
use nucleo::prelude::{Frame, Quality};

/// Onde a névoa começa e onde fecha tudo, em metros contados de quem joga, e não da lente. Sem lanterna o
/// mundo acaba perto: só ela abre o fundo, e só para onde aponta (`facho.rs`).
const DARK: (f32, f32) = (1.2, 5.4);
const TORCH: (f32, f32) = (3.0, 13.0);
/// Sem pilha, sobra a luz do celular, que abre pouco.
const PHONE: (f32, f32) = (1.5, 7.5);

pub fn sight(is_lit: bool, is_empty: bool) -> (f32, f32) {
    match (is_lit, is_empty) {
        (false, _) => DARK,
        (true, false) => TORCH,
        (true, true) => PHONE,
    }
}

/// A sala de treino é clara de ponta a ponta.
const TRAINING: (f32, f32) = (30.0, 60.0);

/// O `sight` deste lugar.
pub fn sight_in(office: &nucleo::prelude::Office, is_lit: bool) -> (f32, f32) {
    if office.training.is_some() { TRAINING } else { sight(is_lit, office.player.battery.is_empty()) }
}

/// Com esta exposição, uma vela vale um na conta da cor: as forças das luzes são as do jogo, convertidas.
pub const PLAIN_EXPOSURE: f32 = -0.263_034_4;
/// Tamanho da caixa de poeira em volta de quem olha.
const DUST_BOX: Vec3 = Vec3::new(20.0, 3.0, 20.0);
pub const COLD: LinearRgba = LinearRgba::rgb(0.0014, 0.0021, 0.0025);

/// A luz que há em todo lugar, sem o visual retrô.
pub fn ambient() -> GlobalAmbientLight {
    GlobalAmbientLight { color: Color::linear_rgb(0.55, 0.75, 1.0), brightness: 0.08, ..default() }
}

/// A câmera de quem joga.
#[derive(Component)]
pub struct Eyes;

/// Para onde vai a imagem. `None` é a janela.
#[derive(Resource, Default, Clone)]
pub struct Onto(pub Option<Handle<Image>>);

/// A forma da imagem em que o andar é desenhado: por ela se sabe onde fica o que está na mão.
#[derive(Resource, Default)]
pub struct View(pub Frame);

/// A forma da janela, como a interface e o mouse a contam. O celular fica onde ela diz, e não onde diria a
/// imagem do andar, que no retrô tem outro número de linhas: senão os botões dele não ficam debaixo do cursor.
#[derive(Resource, Default)]
pub struct Board(pub Frame);

/// O quanto se desenha, conforme as opções. `None` são os gráficos leves.
#[derive(Resource, Default, Clone, Copy, PartialEq, Debug)]
pub struct Grade(pub Option<Quality>);

impl Grade {
    /// Quantas lâmpadas, além da lanterna, fazem sombra ao mesmo tempo.
    pub fn casters(self) -> usize {
        self.0.map_or(2, |quality| [4, 8, 9][quality as usize])
    }

    /// Quantas delas aparecem no ar como um facho.
    pub fn shafts(self) -> usize {
        self.0.map_or(0, |quality| [2, 4, 6][quality as usize])
    }

    pub fn is_soft(self) -> bool {
        self.0.is_some_and(|quality| quality > Quality::Low)
    }
}

/// O último passo da imagem: grão de filme e o vermelho do perigo.
#[derive(Component, ExtractComponent, Clone, Copy, ShaderType, Default)]
#[extract_app(RenderApp)]
pub struct Film {
    pub danger: f32,
    pub time: f32,
    /// Quanto a lanterna clareia as bordas.
    pub lit: f32,
    pub grain: f32,
}

impl FullscreenMaterial for Film {
    fn fragment_shader() -> ShaderRef {
        "embedded://deploy_de_sexta_bevy/shaders/filme.wesl".into()
    }

    fn schedule_configs(system: ScheduleConfigs<BoxedSystem>) -> ScheduleConfigs<BoxedSystem> {
        system.in_set(Core3dSystems::PostProcess).after(tonemapping)
    }
}

pub struct EyesPlugin;

impl Plugin for EyesPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shaders/filme.wesl");
        app.add_plugins(FullscreenMaterialPlugin::<Film>::default())
            .init_resource::<Onto>()
            .init_resource::<View>()
            .init_resource::<Board>()
            .init_resource::<Grade>()
            .add_systems(Startup, raise);
    }
}

/// `DEPLOY_SEM=ssr,ssao,taa,nevoa,contato,final,adiado,retro,facho` desliga partes, para ver o que cada uma faz e custa.
pub fn is_off(part: &str) -> bool {
    std::env::var("DEPLOY_SEM").is_ok_and(|all| all.split(',').any(|name| name == part))
}

/// Em pé, a janela mostra mais para cima e para baixo. A imagem do jogo passa um pouco da janela, por ter um
/// número inteiro de pixels: aqui só se vê o que cabe.
pub fn field_of_view(frame: Frame, height: f32) -> f32 {
    2.0 * (frame.lens().1 * height / (frame.height * frame.scale)).atan()
}

pub fn raise(mut commands: Commands, mut images: ResMut<Assets<Image>>, onto: Res<Onto>) {
    let projection = PerspectiveProjection { near: 0.04, far: 60.0, ..default() };
    let mut eyes = commands.spawn((
        Eyes,
        bevy::camera::visibility::RenderLayers::from_layers(&[0, crate::facho::LAYER]),
        Camera3d::default(),
        Hdr,
        Msaa::Off,
        Projection::Perspective(projection),
        Exposure { ev100: PLAIN_EXPOSURE },
        Tonemapping::TonyMcMapface,
        ColorGrading { global: ColorGradingGlobal { exposure: 1.0, post_saturation: 1.12, ..default() }, ..default() },
        ShadowFilteringMethod::Temporal,
        ShadowLodOrigin,
        DistanceFog::default(),
        Visibility::default(),
    ));
    if !is_off("taa") {
        eyes.insert(TemporalAntiAliasing::default());
    }
    // Os materiais são todos do modo adiado, com ou sem os reflexos, que também pedem isto.
    if !is_off("adiado") {
        eyes.insert((DepthPrepass, DeferredPrepass));
    }
    if !is_off("final") {
        eyes.insert((
            Bloom { intensity: 0.12, ..Bloom::NATURAL },
            Vignette { intensity: 0.55, ..default() },
            ChromaticAberration { intensity: 0.006, ..default() },
            Film::default(),
        ));
    }
    if let Some(target) = &onto.0 {
        eyes.insert(RenderTarget::Image(target.clone().into()));
    }
    commands.spawn((
        FogVolume {
            density_texture: Some(images.add(crate::ar::cloud_picture())),
            scattering_asymmetry: 0.3,
            absorption: 0.05,
            scattering: 0.3,
            ..default()
        },
        Transform::from_scale(DUST_BOX),
    ));
}

/// Põe e tira da câmera o que cada qualidade tem. Quem chega aqui pela primeira vez ainda não tem nada.
pub fn regrade(
    mut commands: Commands,
    now: Res<Match>,
    eyes: Single<Entity, With<Eyes>>,
    mut grade: ResMut<Grade>,
    mut is_set: Local<bool>,
    mut turns: Local<Option<bool>>,
) {
    let wanted = if *turns.get_or_insert_with(|| std::env::var("DEPLOY_GRAFICOS").is_ok_and(|name| name == "troca")) {
        let all = [None, Some(Quality::Low), Some(Quality::Medium), Some(Quality::High)];
        Grade(all[now.time() as usize % all.len()])
    } else {
        Grade(now.session.settings.look(now.session.has_card))
    };
    if *is_set && *grade == wanted {
        return;
    }
    *is_set = true;
    *grade = wanted;
    let mut eyes = commands.entity(*eyes);
    eyes.remove::<(ScreenSpaceAmbientOcclusion, ScreenSpaceReflections, ContactShadows, VolumetricFog)>();
    let Some(quality) = wanted.0 else { return };
    let of = |all: [u32; 3]| all[quality as usize];
    if !is_off("ssao") {
        let level = match quality {
            Quality::Low => ScreenSpaceAmbientOcclusionQualityLevel::Low,
            Quality::Medium | Quality::High => ScreenSpaceAmbientOcclusionQualityLevel::High,
        };
        eyes.insert(ScreenSpaceAmbientOcclusion { quality_level: level, ..default() });
    }
    if !is_off("ssr") && !is_off("adiado") && quality > Quality::Low {
        eyes.insert(ScreenSpaceReflections {
            max_perceptual_roughness: 0.62..0.75,
            linear_steps: of([0, 24, 32]),
            edge_fadeout: 0.0..0.12,
            ..default()
        });
    }
    if !is_off("contato") && quality > Quality::Low {
        eyes.insert(ContactShadows::default());
    }
    if !is_off("nevoa") {
        eyes.insert(VolumetricFog { ambient_intensity: 0.0, step_count: of([20, 48, 64]), jitter: 0.25, ..default() });
    }
}

pub fn look(
    now: Res<Match>,
    mut view: ResMut<View>,
    eyes: Single<
        (&mut Transform, &mut DistanceFog, Option<&mut Film>, Option<&mut TemporalAntiAliasing>, &Camera, &mut Projection),
        With<Eyes>,
    >,
    air: Single<(&mut Transform, &mut FogVolume), Without<Eyes>>,
    chase: Res<crate::terceira::Chase>,
    retro: Res<crate::retro::Retro>,
    mood: Res<crate::retro::Mood>,
) {
    let (mut at, mut fog, film, taa, camera, mut projection) = eyes.into_inner();
    if let Some(size) = camera.physical_target_size().filter(|size| size.min_element() > 0) {
        view.0 = Frame::of(size.x as f32, size.y as f32);
        let mut fov = field_of_view(view.0, size.y as f32);
        // Um plano fixo pode pedir a lente mais aberta.
        if chase.active && chase.half_of_shot > crate::planos::HALF_FRAME {
            let aspect = (size.x as f32 / size.y as f32).max(1.0);
            fov = fov.max(2.0 * (chase.half_of_shot.tan() / aspect).atan())
        }
        // E os das salas a fecham em quem joga.
        if chase.active {
            fov = 2.0 * ((fov * 0.5).tan() * chase.lens).atan()
        }
        if let Projection::Perspective(lens) = &mut *projection
            && lens.fov != fov
        {
            lens.fov = fov
        }
    }
    let (mut eye, mut ahead) = (vec(now.camera.eye), vec(now.camera.ahead()));
    if chase.active {
        (eye, ahead) = (chase.eye, chase.ahead)
    }
    // Um golpe que acerta sacode a câmera, sem a tirar do plano.
    let (aside, up) = now.office().arms.shake();
    let right = ahead.cross(Vec3::Y).normalize_or_zero();
    eye += right * aside + Vec3::Y * up;
    ahead = (ahead + (right * aside + Vec3::Y * up) * 0.25).normalize_or(ahead);
    // Depois de um corte, o quadro anterior não diz nada sobre este.
    if at.translation.distance(eye) > 1.0
        && let Some(mut taa) = taa
    {
        taa.reset = true
    }
    *at = Transform::from_translation(eye).looking_to(ahead, Vec3::Y);
    // No retrô, a névoa puxa um pouco para a cor do cômodo.
    let cold = if retro.0 {
        let [r, g, b] = (mood.0 * 0.0016).to_array();
        LinearRgba::rgb(r, g, b)
    } else {
        COLD
    };
    fog.color = cold.into();
    // A lente fica atrás: o que ela anda até quem joga não conta.
    let behind = eye.distance(vec(now.camera.eye));
    let office = now.office();
    let (clear, blind) = sight_in(office, now.camera.torch > 0.0);
    // Num plano fixo, a sala e a porta têm de se distinguir, ainda que no limite.
    let far = if chase.active { chase.reach_of_shot * 1.25 } else { 0.0 };
    let end = (behind + blind).max(far);
    fog.falloff = FogFalloff::Linear { start: behind + clear, end };
    if let Some(mut film) = film {
        *film = Film {
            danger: now.danger,
            time: now.time().rem_euclid(997.0),
            lit: (now.camera.torch).clamp(0.0, 1.0),
            // Com poucas linhas, o grão vira sujeira.
            grain: if retro.0 { 0.25 } else { 1.0 },
        }
    }
    let (mut place, mut dust) = air.into_inner();
    // A caixa anda com quem olha; a poeira fica onde estava, fora o vento.
    // Numa escada, do mesmo piso nas duas cópias: senão o ar mudaria de repente no meio do patamar.
    let on = nucleo::prelude::v3(eye.x, 0.0, eye.z);
    let floor = if nucleo::prelude::is_in_well(on) && nucleo::prelude::is_upstairs(on) { -nucleo::prelude::STOREY } else { 0.0 };
    let middle = Vec3::new(eye.x, floor + 1.4, eye.z);
    *place = Transform::from_translation(middle).with_scale(DUST_BOX);
    let wind = Vec3::new(0.013, -0.006, 0.009) * now.time();
    dust.density_texture_offset = (middle + wind * 4.0) / DUST_BOX;
    dust.density_factor = 0.05
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wide_window_sees_as_much_up_and_down_and_a_standing_one_sees_more() {
        let of = |width: f32, height: f32| field_of_view(Frame::of(width, height), height).to_degrees();
        assert!((of(1280.0, 960.0) - 72.0).abs() < 0.1);
        for (width, height) in [(1920.0, 1080.0), (2560.0, 1080.0), (1920.0, 1200.0)] {
            assert!((of(width, height) - 72.0).abs() < 1.0, "{width}x{height}: {}", of(width, height))
        }
        assert!(of(900.0, 1600.0) > 90.0)
    }

    #[test]
    fn only_the_torch_opens_the_distance() {
        let blind = |lit, empty| sight(lit, empty).1;
        // O raio antigo era de 9 m, com ou sem lanterna.
        assert!(blind(false, false) <= 9.0 * 0.6 && blind(true, false) >= 9.0 * 1.4);
        assert!(blind(false, false) < blind(true, true) && blind(true, true) < blind(true, false));
    }

    #[test]
    fn each_quality_has_more_than_the_one_below() {
        let all = [None, Some(Quality::Low), Some(Quality::Medium), Some(Quality::High)].map(Grade);
        assert!(all.is_sorted_by(|a, b| a.casters() < b.casters() && a.shafts() < b.shafts()))
    }
}
