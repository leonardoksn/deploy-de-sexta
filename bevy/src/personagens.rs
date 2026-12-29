//! O vilão e o jogador.
//!
//! Cada um pode ter um arquivo `modelos/<nome>.glb` ao lado do programa, com esqueleto e animações, em metros,
//! com os pés na origem e olhando para -Z. Quem não
//! tem aparece feito por código. Os nomes estão em `FILES`; as animações, em
//! `clip_of`.

use crate::andar::{Floor, Piece, part_of};
use crate::estoque::Body;
use crate::gestos;
use crate::materiais::{Paint, placed, tangents, vec};
use crate::partida::Match;
use crate::passos::POSES;
use bevy::animation::graph::{AnimationGraph, AnimationGraphHandle, AnimationNodeIndex};
use bevy::animation::{ActiveAnimation, AnimationTargetId, RepeatAnimation};
use bevy::asset::{LoadState, RenderAssetUsages};
use bevy::camera::visibility::{NoFrustumCulling, VisibilityRange};
use bevy::gltf::{Gltf, GltfMaterialName};
use bevy::light::NotShadowCaster;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::world_serialization::{WorldAssetRoot, WorldInstanceReady};
use nucleo::prelude as jogo;
use nucleo::prelude::{Foe, Stance};
use std::path::Path;

/// Abaixo disto, a luz própria de uma parte do corpo é só para ele não sumir no escuro.
const SELF_LIT: f32 = 0.1;

/// Uma peça do vilão que emite mais do que isto é a fenda do rosto.
const EMBER: f32 = 1.0;
/// O nome do material do manto no arquivo: é o que sobra dele no fim.
const CLOAK: &str = "manto";
/// Quanto o manto vazio tomba, em radianos: a barra ainda fica um pouco no ar.
const LIES: f32 = 1.42;
/// Até onde a fenda aparece inteira, e onde some: a névoa não a cobre, e de mais longe ela entregaria o vilão.
const EMBER_SEEN: std::ops::Range<f32> = 9.0..12.0;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Role {
    Manager,
    /// Quem joga, que só aparece na terceira pessoa.
    Player,
}

/// O arquivo de cada um. Os nomes que aparecem no jogo mudam com o `nomes.cfg`; estes não.
pub fn file_of(role: Role) -> &'static str {
    match role {
        Role::Manager => "vilao.glb",
        Role::Player => "jogador.glb",
    }
}

/// O nome da animação de cada postura do gerente. `parado` serve para a que faltar.
pub fn clip_of(stance: Stance, moving: bool) -> &'static str {
    match stance {
        Stance::Walk if !moving => IDLE,
        Stance::Walk => "andando",
        Stance::Chase => "correndo",
        Stance::Reach => "agarrando",
        Stance::Stoop => "abaixando",
        Stance::Hurt => "ferido",
        Stance::Kneel => "ajoelhando",
        Stance::Fallen => FALL,
        Stance::Raise => "erguendo",
        Stance::Strike => "golpeando",
        Stance::Draw => "armando",
        Stance::Thrust => "estocando",
        Stance::Missed => "desequilibrado",
        Stance::Rise => "levantando",
    }
}

/// O que faz as vezes de uma postura do golpe que o arquivo ainda não tem: outra animação e quantos graus o corpo pende,
/// para trás ou para a frente. Com a animação própria no arquivo, nada disto conta.
fn stand_in(clip: &str) -> Option<(&'static str, f32)> {
    match clip {
        "erguendo" => Some(("agarrando", 14.0)),
        "golpeando" => Some(("agarrando", -30.0)),
        "armando" => Some((IDLE, 8.0)),
        "estocando" => Some(("agarrando", -22.0)),
        "desequilibrado" => Some((IDLE, -34.0)),
        "levantando" => Some((IDLE, -20.0)),
        _ => None,
    }
}

const IDLE: &str = "parado";
const FALL: &str = "caindo";
/// O andar com os braços e o manto fechados, para caber numa porta.
const NARROW: &str = "estreito";
/// Até onde do vão ele fica encolhido, para os lados e através dele.
const DOORWAY: (f32, f32) = (0.8, 0.95);

/// Em que ponto da animação ele está, de 0 a 1. `None` deixa ela correr sozinha. Os passos seguem o chão, e
/// não o relógio: assim o pé não escorrega.
fn phase_of(clip: &str, stride: f32) -> Option<f32> {
    match clip {
        "andando" | "correndo" | "agachado_andando" | NARROW => Some((stride * 0.5).rem_euclid(1.0)),
        FALL => Some(stride.clamp(0.0, 0.999)),
        _ => None,
    }
}

/// O segundo da animação que segue o relógio, em degraus de `POSES`. Parado não se mexe: sem respiração.
fn clock_of(clip: &str, since: f32, seconds: f32) -> f32 {
    if clip == IDLE { 0.0 } else { ((since * POSES).floor() / POSES).rem_euclid(seconds) }
}

/// Um modelo com esqueleto que já foi lido.
struct Rig {
    scene: Handle<bevy::world_serialization::WorldAsset>,
    graph: Handle<AnimationGraph>,
    clips: HashMap<String, (AnimationNodeIndex, f32)>,
}

/// Quem tem arquivo próprio, e em que pé ele está.
#[derive(Resource, Default)]
pub struct Cast {
    waiting: Vec<(Role, Handle<Gltf>)>,
    ready: HashMap<Role, Rig>,
}

impl Cast {
    pub fn is_waiting(&self) -> bool {
        !self.waiting.is_empty()
    }
}

/// Pede só os arquivos que existem: os outros são o caso comum, e não um erro.
pub fn ask_for_files(folder: &Path, server: &AssetServer) -> Cast {
    let all = [Role::Manager, Role::Player].into_iter();
    let waiting = all.filter(|role| folder.join(file_of(*role)).is_file()).map(|role| (role, server.load(file_of(role))));
    Cast { waiting: waiting.collect(), ready: HashMap::default() }
}

pub fn receive_files(
    mut cast: ResMut<Cast>,
    files: Res<Assets<Gltf>>,
    clips: Res<Assets<AnimationClip>>,
    server: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    if cast.waiting.is_empty() {
        return;
    }
    let cast = &mut *cast;
    cast.waiting.retain(|(role, handle)| {
        if let LoadState::Failed(why) = server.load_state(handle) {
            eprintln!("deploy: não consegui ler {}: {why}", file_of(*role));
            return false;
        }
        if !server.is_loaded_with_dependencies(handle) {
            return true;
        }
        let Some(file) = files.get(handle) else { return true };
        let Some(scene) = file.default_scene.clone().or_else(|| file.scenes.first().cloned()) else {
            eprintln!("deploy: {} não tem nenhuma cena", file_of(*role));
            return false;
        };
        let mut graph = AnimationGraph::new();
        let root = graph.root;
        let known = file.named_animations.iter().filter_map(|(name, clip)| {
            let seconds = clips.get(clip)?.duration();
            Some((name.to_lowercase(), (graph.add_clip(clip.clone(), 1.0, root), seconds)))
        });
        let known: HashMap<String, (AnimationNodeIndex, f32)> = known.collect();
        // Cada gesto mexe só no grupo de ossos dele.
        for (name, groups) in gestos::CLIPS {
            if let Some(node) = known.get(name).and_then(|(node, _)| graph.get_mut(*node)) {
                node.mask = gestos::mask_of(groups);
            }
        }
        cast.ready.insert(*role, Rig { scene, graph: graphs.add(graph), clips: known });
        false
    })
}

/// Um corpo com esqueleto no mundo.
#[derive(Component)]
pub struct Actor {
    role: Role,
    /// Qual deles, quando há mais de um com o mesmo papel.
    id: usize,
    player: Option<Entity>,
    playing: String,
    stride: f32,
    gait: crate::passos::Gait,
    /// Há quantos segundos começou a animação que toca.
    since: f32,
    /// A última pose mostrada, contada em `POSES` por segundo.
    tick: Option<u64>,
    arms: gestos::Arms,
    /// Os grupos de ossos que os passos largaram para um gesto.
    taken: u64,
    /// O que ele segura nos gestos, preso às mãos no arquivo.
    props: [Option<Entity>; gestos::PROPS.len()],
    /// A lâmpada do celular.
    lamp: Option<Entity>,
    /// Do monstro: as partes do corpo sem o manto, e a fenda.
    flesh: Vec<Entity>,
    slit: Vec<Entity>,
}

impl Actor {
    pub fn role(&self) -> Role {
        self.role
    }
}

/// O que um corpo com esqueleto tem de fazer agora.
struct Cue {
    role: Role,
    id: usize,
    root: Transform,
    clip: &'static str,
    stride: f32,
    /// O segundo da animação, quando são as regras que o contam.
    held: Option<f32>,
    /// Quanto do caminho para baixo da mesa já foi feito, de 0 a 1.
    under: f32,
    /// O monstro que se desfaz, no fim.
    undoing: Option<jogo::Undoing>,
}

/// A troca de animação é seca: as outras param antes. As `AnimationTransitions` do Bevy não param uma animação
/// pausada, como são todas aqui, e as antigas continuavam misturadas à nova.
fn show_only(player: &mut AnimationPlayer, node: AnimationNodeIndex) -> &mut ActiveAnimation {
    player.stop_all();
    player.play(node)
}

/// Se o ponto está no vão de uma porta aberta, ou a um passo dele.
fn is_in_doorway(o: &jogo::Office, at: jogo::Vec3) -> bool {
    o.doors.iter().filter(|door| door.is_open).any(|door| {
        let here = door.local(at);
        here.x.abs() < DOORWAY.0 && here.z.abs() < DOORWAY.1
    })
}

fn cues(o: &jogo::Office) -> Vec<Cue> {
    let foes = jogo::foes(o).into_iter().map(|foe| {
        let clip = match foe.pose.stance {
            Stance::Walk | Stance::Chase if is_in_doorway(o, foe.pose.at) => NARROW,
            stance => clip_of(stance, foe.pose.moving),
        };
        // Quem tem a animação da queda cai por ela, e não como uma tábua.
        let mut root = placed(jogo::placed_yaw(foe.pose.at, foe.pose.yaw.to_degrees()));
        if let Some(undoing) = foe.undoing {
            // Vazio, o manto desaba para longe de quem joga e se estende, com o forro para cima.
            let fallen = undoing.fallen();
            let facing = root.rotation;
            let toward = jogo::forward_of(undoing.yaw);
            let over = Vec3::Y.cross(Vec3::new(-toward.x, 0.0, -toward.z)).normalize_or_zero();
            root.rotation = Quat::from_axis_angle(over, fallen * LIES) * facing;
            root.scale = Vec3::new(1.0 + 0.2 * fallen, 1.0 - 0.4 * fallen, 1.0 - 0.9 * fallen);
            root.translation.y += 0.13 * fallen
        }
        Cue {
            role: Role::Manager,
            id: foe.id,
            root,
            clip,
            stride: foe.pose.stride,
            held: if foe.undoing.is_none() { o.blow_shown(foe.pose.stance) } else { None },
            under: 0.0,
            undoing: foe.undoing,
        }
    });
    foes.collect()
}

fn player_cue(o: &jogo::Office) -> Cue {
    let p = &o.player;
    let figure = o.figure();
    let speed = figure.speed;
    // Quem vai para baixo de uma mesa chega agachado, e sai assim.
    let hideout = p.spot.or_else(|| p.passage.map(|way| way.place));
    let crouching = hideout.map_or(p.crouching, |i| o.hideouts[i].place.low);
    let clip = match () {
        () if o.downed.is_some() => FALL,
        // Atingido, ele se encolhe: ainda não há animação própria disso.
        () if o.helpless_left > 0.0 => "agachado",
        () if crouching && speed < 0.15 => "agachado",
        () if crouching => "agachado_andando",
        () if speed < 0.15 => IDLE,
        () if p.running => "correndo",
        () => "andando",
    };
    // Em cima do palco do auditório, os pés sobem com ele.
    let at = vec(figure.at) + Vec3::Y * jogo::step_at(figure.at);
    // O jogo olha para -Z com o giro zero, e os arquivos também.
    let ahead = jogo::forward_of(figure.yaw);
    let root = Transform::from_translation(at).looking_to(Vec3::new(ahead.x, 0.0, ahead.z), Vec3::Y);
    Cue { role: Role::Player, id: 0, root, clip, stride: o.fallen_part(), held: None, under: figure.under, undoing: None }
}

/// De agachado até encolhido embaixo de uma mesa: fica no ponto que as regras pedem.
const HIDE: &str = "esconder";
/// Já lá embaixo, parado: respira, em volta.
const HIDDEN: &str = "escondido";

/// O segundo mostrado de uma animação que as regras contam: em degraus, e parada na última pose em vez de recomeçar.
fn held_at(elapsed: f32, seconds: f32) -> f32 {
    ((elapsed * POSES).floor() / POSES).clamp(0.0, (seconds - 0.001).max(0.0))
}

pub fn direct(
    mut commands: Commands,
    now: Res<Match>,
    cast: Res<Cast>,
    chase: Res<crate::terceira::Chase>,
    time: Res<Time<Real>>,
    floor: Single<Entity, With<Floor>>,
    mut actors: Query<(Entity, &mut Actor, &mut Transform)>,
    mut players: Query<&mut AnimationPlayer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut lamp: ResMut<gestos::Lamp>,
) {
    if !chase.active {
        lamp.weight = 0.0;
    }
    let mut cues = cues(now.office());
    if chase.active {
        cues.push(player_cue(now.office()));
    }
    cues.retain(|cue| cast.ready.contains_key(&cue.role));
    for cue in &mut cues {
        if !cast.ready[&cue.role].clips.contains_key(cue.clip)
            && let Some((clip, tilt)) = stand_in(cue.clip)
        {
            cue.clip = clip;
            cue.root.rotate_local_x(tilt.to_radians());
        }
        if cue.held.is_none()
            && cue.under > 0.0
            && let Some(&(_, seconds)) = cast.ready[&cue.role].clips.get(HIDE)
        {
            cue.clip = HIDE;
            cue.held = Some(cue.under * seconds);
        }
        if cue.clip == HIDE
            && now.office().player.spot.is_some()
            && let Some(&(_, seconds)) = cast.ready[&cue.role].clips.get(HIDDEN)
        {
            cue.clip = HIDDEN;
            cue.held = Some(time.elapsed_secs() % seconds);
        }
    }
    let tick = (time.elapsed_secs_f64() * f64::from(POSES)) as u64;
    for (entity, mut actor, mut at) in &mut actors {
        let Some(i) = cues.iter().position(|cue| cue.role == actor.role && cue.id == actor.id) else {
            commands.entity(entity).despawn();
            continue;
        };
        let cue = cues.swap_remove(i);
        let rig = &cast.ready[&cue.role];
        let walked = at.translation.distance(cue.root.translation);
        *at = cue.root;
        if cue.clip == FALL && !rig.clips.contains_key(FALL) {
            // Sem a animação, cai de costas como uma tábua.
            at.rotate_local_x(cue.stride.clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2)
        }
        // O jogo muda o passo poucas vezes por segundo; aqui ele desliza.
        let gap = cue.stride - actor.stride;
        if actor.role != Role::Player {
            actor.stride += if gap.abs() > 2.0 { gap } else { gap * (1.0 - (-time.delta_secs() * 16.0).exp()) };
        }
        let Some(mut player) = actor.player.and_then(|p| players.get_mut(p).ok()) else { continue };
        // Uma foto não espera o braço subir.
        actor.since = if chase.instant { 1.0 } else { actor.since + time.delta_secs() };
        // Entre uma pose e outra o esqueleto fica parado; o corpo continua deslizando pelo mundo.
        let is_new_pose = actor.tick != Some(tick);
        if actor.role == Role::Player {
            // Com a câmera encostada numa parede, o corpo taparia a tela inteira.
            let close = chase.eye.distance(crate::materiais::vec(now.camera.eye)) < 0.9;
            commands.entity(entity).insert(if close { Visibility::Hidden } else { Visibility::Inherited });
            let p = &now.office().player;
            let figure = now.office().figure();
            let speed = figure.speed;
            // Só o esconderijo de mesa é baixo: no armário entra-se de pé.
            let hidden = p.passage.is_some() || p.spot.is_some();
            let hideout = p.spot.or_else(|| p.passage.map(|way| way.place));
            let desk = hideout.is_some_and(|i| now.office().hideouts[i].place.low);
            // O que está no chão se pega abaixado: o corpo desce pelo mesmo caminho de quem agacha.
            let stoops = now.office().reaching.is_some_and(|reaching| reaching.stoops());
            let low = desk || (p.crouching || stoops) && !hidden;
            let mut mix = crate::passos::wanted(speed, p.tuning.walk_speed, p.tuning.run_speed, low);
            mix.aim = p.aiming;
            mix.hurt = now.office().life.is_hurt() && rig.clips.contains_key("mancando");
            // Mirando, as pernas seguem o rumo, e de costas a volta anda ao contrário.
            let ahead = jogo::forward_of(p.yaw);
            let v = p.velocity;
            mix.toward = (v.x * ahead.x + v.z * ahead.z, v.z * ahead.x - v.x * ahead.z);
            let walked = if mix.backwards() { -walked } else { walked };
            if let Some(elapsed) = cue.held
                && let Some(&(node, seconds)) = rig.clips.get(cue.clip)
            {
                // Sozinha: as dos passos saem da mistura até ele se soltar.
                if actor.playing != cue.clip || is_new_pose {
                    actor.playing = cue.clip.to_string();
                    actor.tick = Some(tick);
                    for name in crate::passos::CLIPS {
                        if let Some(animation) = rig.clips.get(name).and_then(|(node, _)| player.animation_mut(*node)) {
                            animation.set_weight(0.0);
                        }
                    }
                    // As outras de corpo inteiro param, para não se misturarem a esta.
                    for (other, (old, _)) in &rig.clips {
                        if *old != node && is_whole(other) {
                            player.stop(*old);
                        }
                    }
                    // Sem gesto: o que toca agora é do corpo inteiro.
                    for (name, _) in gestos::CLIPS {
                        if let Some(&(node, _)) = rig.clips.get(name) {
                            player.stop(node);
                        }
                    }
                    for prop in actor.props.into_iter().flatten() {
                        commands.entity(prop).insert(Visibility::Hidden);
                    }
                    leave_to_gesture(&mut graphs, rig, &mut actor.taken, 0);
                    actor.arms = default();
                    lamp.weight = 0.0;
                    player.play(node).set_weight(1.0).pause().seek_to(held_at(elapsed, seconds));
                }
                continue;
            }
            if is_whole(&actor.playing) {
                for (_, (node, _)) in rig.clips.iter().filter(|(name, _)| is_whole(name)) {
                    player.stop(*node);
                }
                actor.playing.clear();
                actor.tick = None;
            }
            let mut gait = actor.gait;
            // Uma foto não espera o corpo abaixar.
            gait.step(mix, walked, if chase.instant { 1.0 } else { time.delta_secs() });
            actor.gait = gait;
            let mut arms = actor.arms;
            let hands = arms.step(now.office(), time.delta_secs(), chase.instant);
            actor.arms = arms;
            (lamp.from, lamp.weight) = (actor.lamp, hands.play[0].map_or(0.0, |(at, weight)| at * weight));
            if !is_new_pose {
                continue;
            }
            actor.tick = Some(tick);
            for (i, name) in crate::passos::CLIPS.into_iter().enumerate() {
                let Some((node, seconds)) = rig.clips.get(name).copied() else { continue };
                let animation = player.play(node);
                // Com um resto de peso, o braço em que a ação não mexe continua com a pose dos passos.
                animation.set_repeat(RepeatAnimation::Forever).set_weight(gait.weights[i] * hands.steps.max(0.0005));
                // Parado e agachado ficam numa pose só: sem respiração.
                let at = if crate::passos::Gait::is_step(i) {
                    gait.held_phase(speed)
                } else if i == crate::passos::LOWERING {
                    // No fim exato ela voltaria ao começo.
                    gait.crouch.min(0.999)
                } else {
                    0.0
                };
                animation.pause().seek_to(at * seconds);
            }
            for ((name, _), play) in gestos::CLIPS.into_iter().zip(hands.play) {
                let Some(&(node, seconds)) = rig.clips.get(name) else { continue };
                let Some((at, weight)) = play else {
                    player.stop(node);
                    continue;
                };
                player.play(node).set_weight(weight).pause().seek_to(at.min(0.999) * seconds);
            }
            // Um arquivo sem os gestos não larga osso nenhum.
            let taken = if gestos::CLIPS.iter().all(|(name, _)| rig.clips.contains_key(*name)) { hands.taken() } else { 0 };
            leave_to_gesture(&mut graphs, rig, &mut actor.taken, taken);
            for (prop, shown) in actor.props.into_iter().zip(hands.props) {
                if let Some(prop) = prop {
                    commands.entity(prop).insert(if shown { Visibility::Inherited } else { Visibility::Hidden });
                }
            }
            continue;
        }
        for (parts, is_there) in [
            (&actor.flesh, cue.undoing.is_none_or(|undoing| undoing.has_body())),
            (&actor.slit, cue.undoing.is_none_or(|undoing| undoing.has_slit())),
        ] {
            for part in parts {
                commands.entity(*part).insert(if is_there { Visibility::Inherited } else { Visibility::Hidden });
            }
        }
        let (name, clip) = match rig.clips.get(cue.clip) {
            Some(clip) => (cue.clip, clip),
            None => match rig.clips.get(IDLE) {
                Some(clip) => (IDLE, clip),
                None => continue,
            },
        };
        let (node, seconds) = *clip;
        let changed = actor.playing != name;
        if changed {
            actor.playing = name.to_string();
            actor.since = if chase.instant { 1.0 } else { 0.0 };
            show_only(&mut player, node).set_repeat(RepeatAnimation::Forever).pause();
        }
        if !changed && !is_new_pose {
            continue;
        }
        actor.tick = Some(tick);
        if let Some(animation) = player.animation_mut(node) {
            let at = match cue.held {
                Some(elapsed) => held_at(elapsed, seconds),
                None => phase_of(name, actor.stride).map_or_else(|| clock_of(name, actor.since, seconds), |p| p * seconds),
            };
            animation.pause().seek_to(at);
        }
    }
    for cue in cues {
        let rig = &cast.ready[&cue.role];
        let actor = Actor {
            role: cue.role,
            id: cue.id,
            player: None,
            playing: String::new(),
            stride: cue.stride,
            gait: default(),
            since: 0.0,
            tick: None,
            arms: default(),
            // O grafo é de todos os corpos e guarda o que o anterior largou: a máscara é escrita de novo.
            taken: u64::MAX,
            props: [None; gestos::PROPS.len()],
            lamp: None,
            flesh: Vec::new(),
            slit: Vec::new(),
        };
        let actor = commands.spawn((actor, cue.root, Visibility::default(), ChildOf(*floor))).id();
        // Os arquivos olham para -Z, como tudo no jogo.
        commands.spawn((WorldAssetRoot(rig.scene.clone()), ChildOf(actor))).observe(find_player);
    }
}

/// As animações do corpo inteiro que ficam num ponto pedido pelas regras.
fn is_whole(clip: &str) -> bool {
    clip == HIDE || clip == HIDDEN
}

/// Tira dos passos os grupos de ossos que um gesto vai usar, e devolve os que ele largou.
fn leave_to_gesture(graphs: &mut Assets<AnimationGraph>, rig: &Rig, now: &mut u64, taken: u64) {
    if *now == taken {
        return;
    }
    *now = taken;
    let Some(mut graph) = graphs.get_mut(&rig.graph) else { return };
    for name in crate::passos::CLIPS {
        if let Some(node) = rig.clips.get(name).and_then(|(node, _)| graph.get_mut(*node)) {
            node.mask = taken;
        }
    }
}

/// Liga o esqueleto recém-nascido às animações do arquivo dele.
fn find_player(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    cast: Res<Cast>,
    parents: Query<&ChildOf>,
    children: Query<&Children>,
    mut actors: Query<&mut Actor>,
    players: Query<(), With<AnimationPlayer>>,
    dressed: Query<(&MeshMaterial3d<StandardMaterial>, Option<&GltfMaterialName>)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    named: Query<(&Name, Option<&AnimationTargetId>)>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut look: ResMut<crate::olhar::Look>,
    mut reacher: ResMut<crate::alcance::Reacher>,
) {
    let (mut flesh, mut slit) = (Vec::new(), Vec::new());
    for part in children.iter_descendants(ready.entity) {
        let Ok((material, stuff)) = dressed.get(part) else { continue };
        // A caixa da malha é a da pose de repouso: um braço esticado sairia dela.
        commands.entity(part).insert(NoFrustumCulling);
        // A lanterna sai da cabeça de quem joga: o próprio corpo taparia o facho.
        let is_player = parents
            .get(ready.entity)
            .ok()
            .and_then(|parent| actors.get(parent.parent()).ok())
            .is_some_and(|actor| actor.role == Role::Player);
        if is_player {
            commands.entity(part).insert(NotShadowCaster);
            // O corpo não tem luz própria nem brilho: no escuro, não fica mais claro que o que está em volta. A tela
            // do celular e o clarão do tiro, que emitem muito mais, continuam.
            if let Some(mut own) = materials.get_mut(&material.0)
                && own.emissive.red.max(own.emissive.green).max(own.emissive.blue) < SELF_LIT
            {
                own.emissive = LinearRgba::BLACK;
                own.emissive_texture = None;
                own.perceptual_roughness = 1.0;
                own.reflectance = 0.0;
            }
        }
        // Fosco: o brilho somava à lanterna de perto, e a pele virava branco puro.
        if !is_player && let Some(mut own) = materials.get_mut(&material.0) {
            own.reflectance = 0.0;
            if own.emissive.red > EMBER {
                own.fog_enabled = false;
                let range = VisibilityRange { start_margin: 0.0..0.0, end_margin: EMBER_SEEN, use_aabb: false };
                commands.entity(part).insert((range, NotShadowCaster));
                slit.push(part)
            } else if stuff.is_none_or(|stuff| stuff.0 != CLOAK) {
                flesh.push(part)
            }
        }
        let Some(material) = materials.get(&material.0) else { continue };
        // As pontas dos fios são finas demais para a sombra.
        if matches!(material.alpha_mode, AlphaMode::Blend) {
            commands.entity(part).insert(NotShadowCaster);
        }
    }
    let Ok(parent) = parents.get(ready.entity) else { return };
    let Ok(mut actor) = actors.get_mut(parent.parent()) else { return };
    (actor.flesh, actor.slit) = (flesh, slit);
    let Some(rig) = cast.ready.get(&actor.role) else { return };
    let Some(player) = children.iter_descendants(ready.entity).find(|child| players.contains(*child)) else { return };
    commands.entity(player).insert(AnimationGraphHandle(rig.graph.clone()));
    if actor.role == Role::Player {
        for part in children.iter_descendants(ready.entity) {
            let Ok((name, target)) = named.get(part) else { continue };
            if let Some(&target) = target
                && let Some(mut graph) = graphs.get_mut(&rig.graph)
            {
                graph.add_target_to_mask_group(target, gestos::group_of(name.as_str()));
            }
            if let Some(i) = gestos::PROPS.iter().position(|prop| *prop == name.as_str()) {
                commands.entity(part).insert(Visibility::Hidden);
                actor.props[i] = Some(part);
            }
            if let Some(i) = crate::olhar::BONES.iter().position(|(bone, _)| *bone == name.as_str()) {
                look.bones[i] = Some(part);
            }
            if let Some(i) = crate::alcance::BONES.iter().position(|bone| *bone == name.as_str()) {
                reacher.bones[i] = Some(part);
            }
            if name.as_str() == gestos::LAMP {
                actor.lamp = Some(part);
            }
        }
    }
    actor.player = Some(player)
}

/// O corpo do gerente feito por código, para quando não há arquivo.
#[derive(Resource)]
pub struct Sculpted {
    body: Body,
    pieces: Vec<Piece>,
    /// O que não muda de uma pose para a outra: a textura e a cor de cada ponto.
    skins: Vec<(Vec<[f32; 2]>, Vec<[f32; 4]>)>,
    shown: Option<Entity>,
    last: f32,
}

impl Sculpted {
    pub fn new(mut body: Body, meshes: &mut Assets<Mesh>) -> Sculpted {
        let mut skins = Vec::new();
        let mut pieces = Vec::new();
        for part in &mut body.parts {
            let mesh =
                std::mem::replace(&mut part.mesh, Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD));
            let uv = match mesh.attribute(Mesh::ATTRIBUTE_UV_0) {
                Some(bevy::mesh::VertexAttributeValues::Float32x2(uv)) => uv.clone(),
                _ => Vec::new(),
            };
            let color = match mesh.attribute(Mesh::ATTRIBUTE_COLOR) {
                Some(bevy::mesh::VertexAttributeValues::Float32x4(color)) => color.clone(),
                _ => Vec::new(),
            };
            skins.push((uv, color));
            pieces.push(Piece { look: part.look, mesh: meshes.add(mesh) })
        }
        Sculpted { body, pieces, skins, shown: None, last: 0.0 }
    }

    /// As manchas dos tiros que já o acertaram.
    pub fn stains(&self, foe: &Foe) -> Vec<jogo::Shown> {
        use std::ops::Mul;
        let root = foe.root();
        let wounds = self.body.wounds[jogo::body_of(foe.pose)].into_iter().zip(jogo::STAINS).take(foe.wounds);
        wounds
            .map(|(at, size)| jogo::Shown {
                shape: jogo::Shape::BloodDrop,
                at: root.mul(at).mul(jogo::stretched(jogo::Vec3::ZERO, jogo::v3(size, size * 1.4, 0.03))),
                glow: 1.0,
            })
            .collect()
    }
}

/// Hoje as regras têm um inimigo só; o corpo por código também é um só. Os com arquivo podem ser vários.
pub fn sculpt(
    mut commands: Commands,
    now: Res<Match>,
    cast: Res<Cast>,
    mut him: ResMut<Sculpted>,
    mut paint: ResMut<Paint>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    floor: Single<Entity, With<Floor>>,
) {
    let him = &mut *him;
    let foe = jogo::foes(now.office()).into_iter().next().filter(|_| !cast.ready.contains_key(&Role::Manager));
    let Some(foe) = foe else {
        if let Some(gone) = him.shown.take() {
            commands.entity(gone).despawn()
        }
        return;
    };
    let elapsed = now.time();
    let delta = elapsed - him.last;
    let is_new = him.shown.is_none();
    if delta != 0.0 || is_new {
        // Depois de um corte, a pose já vem pronta.
        let steps = if is_new || !(0.0..1.0).contains(&delta) { 20 } else { 1 };
        for _ in 0..steps {
            him.body.living.tick(foe.pose, elapsed, if steps > 1 { 0.05 } else { delta.min(0.05) })
        }
        him.last = elapsed;
        let posed: Vec<(jogo::Vec3, jogo::Vec3)> = jogo::posed(&him.body.living).collect();
        for ((part, piece), (uv, color)) in him.body.parts.iter().zip(&him.pieces).zip(&him.skins) {
            let at: Vec<Vec3> = part.from.iter().map(|i| vec(posed[usize::from(*i)].0)).collect();
            let normal: Vec<Vec3> = part.from.iter().map(|i| vec(posed[usize::from(*i)].1).normalize_or(Vec3::Y)).collect();
            let tangents = tangents(&at, &normal, uv, &part.indices);
            let mesh = Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::RENDER_WORLD)
                .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, at)
                .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normal)
                .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv.clone())
                .with_inserted_attribute(Mesh::ATTRIBUTE_TANGENT, tangents)
                .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, color.clone())
                .with_inserted_indices(Indices::U32(part.indices.clone()));
            // A mesma malha com outros pontos. Só falha se ela tiver sido jogada fora, e aqui ela é guardada.
            let _ = meshes.insert(&piece.mesh, mesh);
        }
    }
    let root = placed(foe.root());
    match him.shown {
        Some(shown) => {
            commands.entity(shown).insert(root);
        }
        None => {
            let shown = commands.spawn((root, Visibility::default(), ChildOf(*floor))).id();
            for piece in &him.pieces {
                let part = part_of(&mut commands, shown, piece, 1.0, &mut paint, &mut materials);
                commands.entity(part).insert(NoFrustumCulling);
            }
            him.shown = Some(shown)
        }
    }
}

/// Para as manchas aparecerem junto com o resto do que se mexe.
pub fn stains(him: &Sculpted, cast: &Cast, o: &jogo::Office) -> Vec<jogo::Shown> {
    if cast.ready.contains_key(&Role::Manager) {
        return Vec::new();
    }
    jogo::foes(o).iter().flat_map(|foe| him.stains(foe)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_step_goes_around_and_a_fall_only_goes_down() {
        assert_eq!(phase_of("andando", 2.5), Some(0.25));
        assert_eq!(phase_of("andando", 4.5), Some(0.25));
        assert_eq!(phase_of(NARROW, 2.5), Some(0.25));
        assert!(phase_of(FALL, 1.0).is_some_and(|p| p < 1.0));
        assert_eq!(phase_of("parado", 3.0), None)
    }

    #[test]
    fn the_clock_goes_in_steps_and_standing_does_not_breathe() {
        assert_eq!(clock_of(IDLE, 7.3, 10.0), 0.0);
        assert_eq!(clock_of("agarrando", 0.08, 1.0), 0.0);
        assert_eq!(clock_of("agarrando", 1.55, 1.0), 0.5)
    }

    /// O programa só com os corpos: um o jogador com todas as animações, sem a malha.
    struct Stage {
        app: App,
        graph: Handle<AnimationGraph>,
        walk: AnimationNodeIndex,
    }

    impl Stage {
        fn new() -> Stage {
            let mut graph = AnimationGraph::new();
            let root = graph.root;
            let names = crate::passos::CLIPS.into_iter().chain(gestos::CLIPS.map(|(name, _)| name)).chain([HIDE, HIDDEN]);
            let clips: HashMap<String, _> =
                names.map(|name| (name.to_string(), (graph.add_clip(Handle::default(), 1.0, root), 1.0))).collect();
            let walk = clips["andando"].0;
            let mut graphs = Assets::<AnimationGraph>::default();
            let graph = graphs.add(graph);
            let rig = Rig { scene: Handle::default(), graph: graph.clone(), clips };
            let plan = jogo::Plan::build(jogo::Font { glyphs: Vec::new() });
            let mut app = App::new();
            app.insert_resource(Match::new(jogo::Session::new(&plan, 3)))
                .insert_resource(Cast { waiting: Vec::new(), ready: [(Role::Player, rig)].into_iter().collect() })
                .insert_resource(graphs)
                .insert_resource(Time::<Real>::default())
                .init_resource::<crate::terceira::Chase>()
                .init_resource::<gestos::Lamp>()
                .add_systems(Update, direct);
            app.world_mut().spawn(Floor { id: 0 });
            Stage { app, graph, walk }
        }

        fn office(&mut self) -> &mut jogo::Office {
            &mut self.app.world_mut().resource_mut::<Match>().into_inner().session.office
        }

        /// Meio segundo numa das câmeras. O esqueleto de um corpo novo chega no primeiro quadro.
        fn look(&mut self, third: bool) {
            self.app.world_mut().resource_mut::<crate::terceira::Chase>().active = third;
            for _ in 0..5 {
                self.app.world_mut().resource_mut::<Time<Real>>().advance_by(std::time::Duration::from_millis(100));
                self.app.update();
                let world = self.app.world_mut();
                let bare: Vec<Entity> = world
                    .query::<(Entity, &Actor)>()
                    .iter(world)
                    .filter(|(_, actor)| actor.player.is_none())
                    .map(|(entity, _)| entity)
                    .collect();
                for body in bare {
                    let player = world.spawn(AnimationPlayer::default()).id();
                    world.get_mut::<Actor>(body).unwrap().player = Some(player);
                }
            }
        }

        /// Os ossos que os passos largaram: no grafo, que é de todos, e o que os gestos do corpo usam.
        fn arms(&mut self) -> (u64, u64) {
            let world = self.app.world_mut();
            let actor = world.query::<&Actor>().single(world).unwrap();
            let player = actor.player.unwrap();
            let playing = world.get::<AnimationPlayer>(player).unwrap();
            let used = gestos::CLIPS
                .into_iter()
                .filter(|(name, _)| {
                    let node = world.resource::<Cast>().ready[&Role::Player].clips[*name].0;
                    playing.animation(node).is_some()
                })
                .fold(0, |mask, (_, groups)| mask | groups);
            let graph = world.resource::<Assets<AnimationGraph>>().get(&self.graph).unwrap();
            (graph.get(self.walk).unwrap().mask, used)
        }
    }

    type State = (&'static str, fn(&mut jogo::Office), fn(&mut jogo::Office));

    #[test]
    fn switching_cameras_in_any_state_leaves_no_arm_behind() {
        let states: [State; 7] = [
            (
                "lanterna",
                |o| {
                    o.player.battery.toggle();
                },
                |o| o.player.battery.turn_off(),
            ),
            ("celular", |o| o.player.handset = jogo::Handset::held(1.0), |o| o.player.handset = jogo::Handset::default()),
            ("café", |o| o.pack.drinking = 1.0, |o| o.pack.drinking = 0.0),
            ("mirando", |o| o.player.aiming = true, |o| o.player.aiming = false),
            (
                "ferido",
                |o| {
                    o.life.hurt(o.life.quarters - 1);
                },
                |_| {},
            ),
            ("agachado", |o| o.player.crouching = true, |o| o.player.crouching = false),
            ("escondido", |o| o.player.spot = Some(0), |o| o.player.spot = None),
        ];
        for (name, start, stop) in states {
            // Sai da terceira pessoa no meio do gesto e volta com ele, ou já sem ele.
            for over_there in [false, true] {
                let mut stage = Stage::new();
                stage.look(true);
                start(stage.office());
                stage.look(true);
                let (mask, used) = stage.arms();
                assert_eq!(mask, used, "{name}");
                stage.look(false);
                if over_there {
                    stop(stage.office());
                }
                stage.look(true);
                let (mask, used) = stage.arms();
                assert_eq!(mask, used, "{name}, voltando (parou lá: {over_there})");
                stop(stage.office());
                stage.look(true);
                assert_eq!(stage.arms(), (0, 0), "{name}, depois");
            }
        }
    }

    #[test]
    fn changing_clips_leaves_only_the_new_one_playing() {
        let (walk, grip) = (AnimationNodeIndex::new(1), AnimationNodeIndex::new(2));
        let mut player = AnimationPlayer::default();
        show_only(&mut player, walk).pause();
        show_only(&mut player, grip).pause();
        let playing: Vec<_> = player.playing_animations().map(|(node, _)| *node).collect();
        assert_eq!(playing, [grip])
    }

    #[test]
    fn a_struggle_is_played_once_and_stays_in_its_last_pose() {
        assert_eq!(held_at(0.0, 1.5), 0.0);
        assert_eq!(held_at(0.55, 1.5), 0.5);
        assert!(held_at(9.0, 1.5) < 1.5 && held_at(9.0, 1.5) > 1.49)
    }
}
