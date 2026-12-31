//! A lanterna, as lâmpadas do teto e as telas.
//!
//! O jogo diz quais luzes estão acesas; aqui elas ganham a queda com o quadrado da distância, que é a do
//! Bevy, e se escolhe quem faz sombra. Só quem faz sombra respeita as paredes.

use crate::camera::{Grade, is_off};
use crate::materiais::vec;
use crate::partida::Match;
use bevy::asset::RenderAssetUsages;
use bevy::light::{SpotLightTexture, VolumetricFog, VolumetricLight};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use nucleo::prelude as jogo;
use std::f32::consts::PI;

/// A que distância uma lâmpada daqui, que cai com o quadrado, é tão forte quanto a do jogo.
const SAME_AT: f32 = 1.7;
/// O mesmo para as luzes pequenas, como as das telas, que só alcançam o que está perto.
const SAME_AT_SMALL: f32 = 0.7;
const SMALL: f32 = 4.0;
const LAMP_GAIN: f32 = 0.42;
const SHAFT_GAIN: f32 = 1.3;
const SHAFT_UP: f32 = 0.4;
const TORCH_COLOR: Color = Color::linear_rgb(1.0, 0.76, 0.44);
const TORCH_GAIN: f32 = 330.0;
/// O alcance da luz passa um pouco o das regras: cortada a 13 m, ela morreria antes de onde a névoa fecha. Quem faz a
/// queda continua sendo o quadrado da distância, e de perto nada fica mais forte.
/// A poeira acesa não vai junto: mais comprida, ela encheria a névoa. A luz do celular, sem pilha, também não.
const THROW: f32 = 1.1;
/// O cone das regras, estreitado em um terço.
const NARROW: f32 = 2.0 / 3.0;
/// Alcance abaixo disto nas regras é a luz do celular.
const PHONE_REACH: f32 = 10.0;
/// Quem cai na derrota cai de costas: o meio do corpo fica isto atrás de onde ele estava. E quanta luz ele recebe.
const FALLEN_BACK: f32 = 0.9;
const FALLEN_LIGHT: f32 = 550.0;

/// Um derramado fraco em volta do facho, curto: o chão entre os pés e onde o facho toca acende aos poucos.
/// Sai do celular, como o facho: nada que ilumina fica preso ao corpo de quem joga.
const SPILL: f32 = 0.12;
const SPILL_WIDE: f32 = 1.9;
const SPILL_RANGE: f32 = 6.0;
const BEAM_GAIN: f32 = 2.8;
/// A luz do Bevy cai com o quadrado: de tão perto, queimaria o que está na frente e não chegaria ao fundo.
/// Ela sai um pouco de trás de quem segura, e só faz sombra do que está adiante.
const TORCH_BACK: f32 = 0.9;
const BEAM_BACK: f32 = 0.6;
/// Uma luz sem sombra atravessa a parede: mais longe que isto, a névoa esconde o que ela mostraria.
const FAR: f32 = 24.0;
/// No retrô, a luz sai à frente do corpo e mais fraca: de trás, as costas estouram em branco.
const CHASE_BACK: f32 = -0.3;
const CHASE_GAIN: f32 = 0.9;
/// Saindo do celular: um pouco à frente dele, para o aparelho não tapar, e com a sombra começando perto. O corpo
/// de quem joga não faz sombra (`personagens.rs`).
const PHONE_CLEAR: f32 = 0.06;
const PHONE_NEAR: f32 = 0.1;
/// Mirando, a mão vai à frente da luz, e de tão perto o punho e a arma estourariam: a luz nasce isto à frente dos olhos.
const AIM_CLEAR: f32 = 0.95;
/// Quanto a luz fica de uma parede.
const WALL_CLEAR: f32 = 0.18;
/// Olhando para dentro de uma gaveta ou de um armário, a lanterna aponta para lá, de cima, e fraca: de tão perto, a de
/// sempre estouraria em branco.
const INTERIOR_GAIN: f32 = 0.05;
#[derive(Component)]
pub struct Torch;

/// A névoa do Bevy não sabe o quanto cada luz deve aparecer nela: uma segunda lanterna, fraca, fica só para a
/// poeira do ar. O mapa de sombra dela tem de começar em 0,1, que é o padrão: a 0.20.1 tem esse número escrito
/// em `volumetric_fog.wesl` e não olha o `shadow_map_near_z` da luz.
#[derive(Component)]
pub struct Beam;

#[derive(Component)]
pub struct Spill;

/// As lâmpadas do teto com sombra: um cone bem aberto, com uma vista só em vez das seis de uma luz pontual.
#[derive(Component)]
pub struct Ceiling;

/// Metade do cone delas. O pouco que escapa por cima quem ilumina é a pontual, sem sombra e curta.
const WIDE: f32 = 1.38;
const HUNG: f32 = 2.0;
/// Quantas das outras, como o telão, fazem sombra para todos os lados.
const ROUND: usize = 2;
/// O brilho em volta de uma lâmpada do teto.
const HALO: f32 = 1.3;

/// As lâmpadas e os fachos já criados, usados de novo a cada quadro.
#[derive(Resource, Default)]
pub struct Lamps {
    points: Vec<Entity>,
    shafts: Vec<Entity>,
    ceiling: Vec<Entity>,
    lights: Vec<jogo::Light>,
}

pub fn raise(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    commands.spawn((
        Torch,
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
        SpotLightTexture { image: images.add(torch_picture()) },
    ));
    let beam = SpotLight { color: TORCH_COLOR, intensity: 0.0, shadow_maps_enabled: true, ..default() };
    commands.spawn((Beam, beam, VolumetricLight));
    let spill = SpotLight {
        color: TORCH_COLOR,
        intensity: 0.0,
        range: SPILL_RANGE,
        // Sem sombra ela acendia o que está atrás de paredes, estantes e divisórias.
        shadow_maps_enabled: !is_off("derramada"),
        shadow_map_near_z: PHONE_NEAR,
        ..default()
    };
    commands.spawn((Spill, spill));
}

/// Que parte do caminho dos olhos até a lanterna está do lado de cá das paredes. Encostado numa, o celular a atravessa,
/// e a luz nasceria do outro lado.
fn this_side(o: &jogo::Office, eye: Vec3, from: Vec3) -> f32 {
    let way = from - eye;
    let long = way.length().max(0.01);
    // Um pouco além, para a luz não sair colada na parede.
    let end = eye + way * (1.0 + WALL_CLEAR / long);
    let point = |at: Vec3| jogo::v3(at.x, at.y, at.z);
    let hits = o.solids.iter().filter(|s| s.layer & crate::planos::WALLS != 0).filter_map(|s| s.hit(point(eye), point(end)));
    let free = hits.fold(1.0_f32, f32::min) * (1.0 + WALL_CLEAR / long);
    if free < 1.0 + WALL_CLEAR / long { (free - WALL_CLEAR / long).clamp(0.0, 1.0) } else { 1.0 }
}

/// O desenho do facho: miolo forte, borda macia e um anel mais escuro.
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

/// Metade da abertura do facho, em radianos.
pub fn half_angle(camera: &jogo::Camera) -> f32 {
    (camera.torch_angle.to_radians() * NARROW).clamp(0.05, 1.5)
}

/// A lanterna acompanha os olhos.
#[allow(clippy::type_complexity)]
pub fn point_torch(
    now: Res<Match>,
    chase: Res<crate::terceira::Chase>,
    retro: Res<crate::retro::Retro>,
    mut torch: Single<(&mut SpotLight, &mut Transform), (With<Torch>, Without<Beam>)>,
    mut beam: Single<(&mut SpotLight, &mut Transform), (With<Beam>, Without<Torch>)>,
    mut spill: Single<(&mut SpotLight, &mut Transform), (With<Spill>, Without<Torch>, Without<Beam>)>,
    lamp: Res<crate::gestos::Lamp>,
    places: Query<&GlobalTransform>,
    misty: Query<(), (With<crate::camera::Eyes>, With<VolumetricFog>)>,
) {
    let camera = &now.camera;
    let (eye, ahead, right) = (vec(camera.eye), vec(camera.ahead()), vec(camera.right()));
    let hand = eye + right * 0.18 - right.cross(ahead) * 0.16;
    let half = half_angle(camera);
    // O feixe sai do olho: ao lado dele, a névoa de perto se junta em um canto da imagem.
    let behind = retro.0 && chase.active;
    let (gain, back) = if behind { (TORCH_GAIN * CHASE_GAIN, CHASE_BACK) } else { (TORCH_GAIN, TORCH_BACK) };
    torch.0.shadow_map_near_z = back.max(0.05);
    let aims = [(&mut torch, hand, gain, back, 0.85)];
    for (one, from, gain, back, inner) in aims {
        one.0.intensity = camera.torch * gain;
        let throw = if camera.torch_reach < PHONE_REACH { 1.0 } else { THROW };
        one.0.range = camera.torch_reach * throw + back;
        one.0.outer_angle = half;
        one.0.inner_angle = half * inner;
        *one.1 = Transform::from_translation(from - ahead * back).looking_to(ahead, Vec3::Y)
    }
    spill.0.intensity = camera.torch * gain * SPILL;
    spill.0.outer_angle = half * SPILL_WIDE;
    spill.0.inner_angle = 0.0;
    *spill.1 = Transform::from_translation(hand - ahead * back).looking_to(ahead, Vec3::Y);
    // A sombra dela só recorta a poeira: sem névoa, seria o andar desenhado mais uma vez para nada.
    beam.0.shadow_maps_enabled = !misty.is_empty();
    beam.0.intensity = camera.torch * BEAM_GAIN;
    beam.0.range = camera.torch_reach + BEAM_BACK;
    beam.0.outer_angle = half;
    beam.0.inner_angle = 0.0;
    *beam.1 = Transform::from_translation(eye - ahead * BEAM_BACK).looking_to(ahead, Vec3::Y);
    // A ponta do facho junta poeira acesa: ela não pode ficar na nuca.
    if behind {
        beam.1.translation = eye - ahead * CHASE_BACK
    }
    // Com o celular na mão, o facho desenhado sai dele, e acaba onde acabava.
    let phone = lamp
        .from
        .and_then(|e| places.get(e).ok())
        .filter(|_| chase.active && lamp.weight > 0.0 && now.office().his_moment().is_none());
    if let Some(phone) = phone {
        let from = phone.translation() + ahead * PHONE_CLEAR;
        let carry = |light: &mut SpotLight, place: &mut Transform| {
            let moved = place.translation.lerp(from, lamp.weight) - place.translation;
            place.translation += moved;
            light.range = (light.range - moved.dot(ahead)).max(0.0);
        };
        let (light, place) = &mut *torch;
        carry(light, place);
        let (light, place) = &mut *beam;
        carry(light, place);
        let (light, place) = &mut *spill;
        carry(light, place);
        torch.0.shadow_map_near_z = torch.0.shadow_map_near_z.lerp(PHONE_NEAR, lamp.weight);
    }
    if behind && now.office().player.aiming {
        let past_the_hand = |light: &mut SpotLight, place: &mut Transform| {
            let short = (AIM_CLEAR - (place.translation - eye).dot(ahead)).max(0.0);
            place.translation += ahead * short;
            light.range = (light.range - short).max(0.0)
        };
        let (light, place) = &mut *torch;
        past_the_hand(light, place);
        let (light, place) = &mut *spill;
        past_the_hand(light, place);
        let (light, place) = &mut *beam;
        past_the_hand(light, place)
    }
    if behind && !is_off("recuo") {
        let pull = |place: &mut Transform| {
            place.translation = eye.lerp(place.translation, this_side(now.office(), eye, place.translation))
        };
        pull(&mut torch.1);
        pull(&mut spill.1);
        pull(&mut beam.1)
    }
    // Na derrota, a luz fraca do celular cai sobre quem caiu: de roupa escura no chão escuro, ele sumia.
    let o = now.office();
    if behind && let Some(time) = o.downed {
        let toward = (vec(o.him()) - vec(o.player.at)).with_y(0.0).normalize_or(Vec3::NEG_Z);
        let body = vec(o.player.at) - toward * FALLEN_BACK;
        spill.0.intensity = FALLEN_LIGHT * ((time - 0.5) / 0.8).clamp(0.0, 1.0);
        spill.0.range = 4.0;
        spill.0.outer_angle = 0.75;
        *spill.1 = Transform::from_translation(body + Vec3::Y * 1.9).looking_to(Vec3::NEG_Y, toward);
        return;
    }
    if chase.interior {
        let inward = |light: &mut SpotLight, place: &mut Transform| {
            light.intensity *= INTERIOR_GAIN;
            light.outer_angle = light.outer_angle.max(0.6);
            *place = Transform::from_translation(chase.eye + Vec3::Y * 0.1).looking_to(chase.ahead, Vec3::Y)
        };
        let (light, place) = &mut *torch;
        inward(light, place);
        let (light, place) = &mut *spill;
        inward(light, place);
        beam.0.intensity = 0.0
    }
}

fn point_light(light: &jogo::Light, casts: bool, is_soft: bool) -> PointLight {
    let color = light.color;
    let strong = color.x.max(color.y).max(color.z);
    let same_at: f32 = if light.reach > SMALL { SAME_AT } else { SAME_AT_SMALL };
    PointLight {
        color: Color::linear_rgb(color.x / strong, color.y / strong, color.z / strong),
        intensity: strong * LAMP_GAIN * 4.0 * PI.powi(2) * same_at.powf(2.0 - light.decay),
        range: light.reach,
        radius: 0.05,
        shadow_maps_enabled: casts,
        contact_shadows_enabled: casts,
        soft_shadows_enabled: casts && is_soft,
        ..default()
    }
}

/// As placas de saída também ficam no alto, mas o vermelho delas no ar taparia a sala.
fn is_lamp(light: &jogo::Light) -> bool {
    let c = light.color;
    c.x.min(c.y).min(c.z) > c.x.max(c.y).max(c.z) * 0.3
}

/// As da escada são todas do teto: a altura delas muda de uma cópia do bloco para a outra.
fn hangs(light: &jogo::Light) -> bool {
    light.at.y > HUNG || jogo::is_in_well(light.at)
}

fn hanging(light: &jogo::Light, point: &PointLight, is_soft: bool) -> (SpotLight, Transform) {
    let cone = SpotLight {
        color: point.color,
        intensity: point.intensity,
        range: point.range,
        radius: point.radius,
        outer_angle: WIDE,
        inner_angle: WIDE * 0.86,
        shadow_maps_enabled: true,
        contact_shadows_enabled: true,
        soft_shadows_enabled: is_soft,
        ..default()
    };
    (cone, Transform::from_translation(vec(light.at)).looking_to(Vec3::NEG_Y, Vec3::Z))
}

/// As luzes deste momento, com as que fazem sombra primeiro.
fn chosen(lights: &mut Vec<jogo::Light>, eye: Vec3, ahead: Vec3, casters: usize) -> usize {
    // As do outro andar não atravessam a laje: cada cópia da escada tem as dela, iguais.
    let above = jogo::is_upstairs(jogo::v3(eye.x, 0.0, eye.z));
    lights.retain(|l| jogo::is_upstairs(l.at) == above);
    lights.retain(|l| l.color.x.max(l.color.y).max(l.color.z) > 0.0 && vec(l.at).distance(eye) < FAR + l.reach);
    let focus = eye + Vec3::new(ahead.x, 0.0, ahead.z).normalize_or_zero() * 2.2;
    let casts = |l: &jogo::Light| l.reach > SMALL && (l.at.y > 1.0 || jogo::is_in_well(l.at));
    // Uma lâmpada atrás de quem olha ainda ilumina o que está na frente, mas conta menos.
    let gap = |l: &jogo::Light| vec(l.at).distance(focus);
    lights.sort_by(|a, b| casts(b).cmp(&casts(a)).then(gap(a).total_cmp(&gap(b))));
    lights.iter().take_while(|l| casts(l)).count().min(casters)
}

pub fn light_up(
    mut commands: Commands,
    now: Res<Match>,
    grade: Res<Grade>,
    mut lamps: ResMut<Lamps>,
    mut points: Query<(&mut PointLight, &mut Transform, &mut Visibility), Without<SpotLight>>,
    mut shafts: Query<(&mut SpotLight, &mut Transform, &mut Visibility), (Without<Torch>, Without<Beam>, With<VolumetricLight>)>,
    mut ceiling: Query<
        (&mut SpotLight, &mut Transform, &mut Visibility),
        (With<Ceiling>, Without<VolumetricLight>, Without<Torch>),
    >,
) {
    let lamps = &mut *lamps;
    lamps.lights.clear();
    now.office().lights(&mut lamps.lights);
    let casting = chosen(&mut lamps.lights, vec(now.camera.eye), vec(now.camera.ahead()), grade.casters());
    let mut hung = 0;
    let mut round = 0;
    for (i, light) in lamps.lights.iter().enumerate() {
        let casts = i < casting;
        let is_hung = casts && hangs(light);
        let mut made = point_light(light, casts && !is_hung && round < ROUND, grade.is_soft());
        if is_hung {
            let (cone, at) = hanging(light, &made, grade.is_soft());
            match lamps.ceiling.get(hung).map(|known| ceiling.get_mut(*known)) {
                Some(Ok((mut spot, mut place, mut seen))) => {
                    *spot = cone;
                    *place = at;
                    *seen = Visibility::Inherited
                }
                _ => lamps.ceiling.push(commands.spawn((Ceiling, cone, at)).id()),
            }
            hung += 1;
            made.range = HALO;
        } else if casts {
            round += 1
        }
        let at = Transform::from_translation(vec(light.at));
        match lamps.points.get(i).map(|known| points.get_mut(*known)) {
            Some(Ok((mut point, mut place, mut seen))) => {
                *point = made;
                *place = at;
                *seen = Visibility::Inherited
            }
            _ => lamps.points.push(commands.spawn((made, at)).id()),
        }
    }
    for unused in lamps.points.iter().skip(lamps.lights.len()) {
        if let Ok((mut point, _, mut seen)) = points.get_mut(*unused) {
            point.shadow_maps_enabled = false;
            *seen = Visibility::Hidden
        }
    }
    for unused in lamps.ceiling.iter().skip(hung) {
        if let Ok((mut spot, _, mut seen)) = ceiling.get_mut(*unused) {
            spot.shadow_maps_enabled = false;
            *seen = Visibility::Hidden
        }
    }
    // Na névoa, uma luz pontual vira uma bola branca no ar: o facho de cada lâmpada é outra luz, que sai do
    // vidro dela. Sem sombra, atravessaria as paredes.
    let shining: Vec<&jogo::Light> =
        lamps.lights[..casting].iter().filter(|l| hangs(l) && is_lamp(l)).take(grade.shafts()).collect();
    for i in 0..grade.shafts().max(lamps.shafts.len()) {
        let shaft = shining.get(i).map(|light| {
            let point = point_light(light, true, false);
            let shaft = SpotLight {
                color: point.color,
                intensity: point.intensity * SHAFT_GAIN,
                range: 4.6,
                outer_angle: 0.85,
                inner_angle: 0.0,
                shadow_maps_enabled: true,
                ..default()
            };
            (shaft, Transform::from_translation(vec(light.at) + Vec3::Y * SHAFT_UP).looking_to(Vec3::NEG_Y, Vec3::Z))
        });
        match (lamps.shafts.get(i).map(|known| shafts.get_mut(*known)), shaft) {
            (Some(Ok((mut spot, mut place, mut seen))), Some((made, at))) => {
                *spot = made;
                *place = at;
                *seen = Visibility::Inherited
            }
            (Some(Ok((mut spot, _, mut seen))), None) => {
                spot.shadow_maps_enabled = false;
                *seen = Visibility::Hidden
            }
            (_, Some((made, at))) => lamps.shafts.push(commands.spawn((made, at, VolumetricLight)).id()),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn light(x: f32, y: f32, reach: f32, strong: f32) -> jogo::Light {
        jogo::Light { at: jogo::v3(x, y, 0.0), color: jogo::v3(strong, strong, strong), reach, layers: u32::MAX, decay: 1.0 }
    }

    #[test]
    fn the_nearest_big_lamps_cast_and_the_unlit_do_not_count() {
        let mut all: Vec<jogo::Light> = (0..20).map(|i| light(i as f32, 2.4, 5.5, 1.0)).collect();
        all.push(light(0.1, 1.2, 1.6, 1.0));
        all.push(light(0.2, 2.4, 5.5, 0.0));
        let casting = chosen(&mut all, Vec3::ZERO, Vec3::NEG_Z, 8);
        assert!(casting == 8 && all.len() == 21);
        assert!(all[..casting].iter().all(|l| l.at.x < 8.0 && l.reach > SMALL))
    }

    /// Encostado numa parede, o celular a atravessa: a luz tem de nascer do lado de quem o segura.
    #[test]
    fn the_flashlight_never_starts_on_the_other_side_of_a_wall() {
        let o = jogo::Office::new(&jogo::Plan::build(jogo::Font { glyphs: Vec::new() }), 1);
        let (mut near, mut through) = (0, 0);
        for i in 0..4000 {
            let around = i as f32 * 2.399;
            let eye = Vec3::new(-16.0 + (i % 40) as f32 * 0.8, 1.6, -4.0 - (i / 40) as f32 * 0.75);
            let from = eye + Vec3::new(around.cos(), -0.15, around.sin()) * 0.7;
            let point = |at: Vec3| jogo::v3(at.x, at.y, at.z);
            let crosses = |to: Vec3| {
                o.solids.iter().filter(|s| s.layer & crate::planos::WALLS != 0).any(|s| s.hit(point(eye), point(to)).is_some())
            };
            if !crosses(from) {
                continue;
            }
            near += 1;
            through += usize::from(crosses(eye.lerp(from, this_side(&o, eye, from) * 0.999)))
        }
        assert!(near > 50 && through == 0, "{through} de {near}")
    }

    #[test]
    fn a_lamp_is_as_strong_as_that_of_the_game_where_they_meet() {
        let ours = point_light(&light(0.0, 2.4, 5.5, 0.6), true, true);
        // Lúmens em volta de uma bola viram candelas; a do jogo cai com a distância à potência `decay`.
        let here = ours.intensity / (4.0 * PI) / SAME_AT.powi(2) / PI;
        assert!((here - 0.6 * LAMP_GAIN / SAME_AT).abs() < 0.01, "{here}")
    }

    /// Toda luz fixa do andar tem uma coisa acesa por perto. Uma sem fonte seria uma mancha no chão, ou, sem se
    /// desenhar, um ponto escuro na tela em que o vilão vê o jogador.
    #[test]
    fn every_fixed_light_has_something_lit_beside_it() {
        /// Mais longe que isto de tudo o que brilha, uma luz não tem de onde vir.
        const NEAR: f32 = 2.0;
        let plan = jogo::Plan::build(jogo::Font { glyphs: Vec::new() });
        let glows = |g: jogo::Vec3| g.x.max(g.y).max(g.z) >= 0.01;
        let mut lit: Vec<Vec3> =
            plan.chunks.iter().flat_map(|c| &c.mesh.vertices).filter(|v| glows(v.glow)).map(|v| vec(v.at)).collect();
        for piece in &plan.pieces {
            let model = &plan.models[piece.model];
            let mut mesh = jogo::Mesh::default();
            (model.build)(&mut mesh, model.variant);
            lit.extend(mesh.vertices.iter().filter(|v| glows(v.glow)).map(|v| vec(piece.at.transform_point3(v.at))));
        }
        let lone: Vec<Vec3> = plan
            .lights
            .iter()
            .map(|l| vec(l.at))
            .filter(|at| !lit.iter().any(|from| from.distance_squared(*at) < NEAR * NEAR))
            .collect();
        assert!(lone.is_empty(), "{lone:?}");
    }
}
