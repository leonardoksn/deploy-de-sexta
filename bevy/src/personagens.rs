//! O vilão e o jogador.
//!
//! Cada um pode ter um arquivo `modelos/<nome>.glb` ao lado do programa, com esqueleto e animações, em metros,
//! com os pés na origem e olhando para -Z. Quem não
//! tem aparece feito por código. Os nomes estão em `FILES`; as animações, em
//! `clip_of`.

use crate::andar::{Floor, Piece, part_of};
use crate::estoque::Body;
use crate::etapas::{self, BodyStage};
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
/// Quanto a fenda cresce de luz enquanto ele mira, em vezes, e até onde então aparece: o tiro chega a doze metros.
const EMBER_GAIN: f32 = 5.0;
const AIMING_SEEN: std::ops::Range<f32> = 15.0..19.0;
/// Quanto o manto vazio tomba, em radianos: a barra ainda fica um pouco no ar.
const LIES: f32 = 1.42;
/// Até onde a fenda aparece inteira, e onde some: a névoa não a cobre, e de mais longe ela entregaria o vilão.
const EMBER_SEEN: std::ops::Range<f32> = 9.0..12.0;

/// O material das telas acesas das criaturas digitais. Sem ele, aparece o vidro apagado que fica atrás.
const SCREEN: &str = "tela";
/// A pele de borda clara, do corpo de raízes pequeno: a névoa também não a cobre, para ele se ler no escuro.
const EDGED: &str = "borda";
/// A luz que a tela do pequeno dá em volta: apaga com ela.
const GLARE: &str = "clarao";
/// No aviso do golpe, quanto a tela clareia, em vezes, e a luz que joga no corpo. Acende uma vez e fica até o fim do golpe.
const SCREEN_GAIN: f32 = 4.0;
const FLOOD: f32 = 260.0;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Role {
    Manager,
    /// O mesmo, na segunda forma.
    Grown,
    /// Quem joga, que não aparece no título.
    Player,
    /// As criaturas menores do escritório, e os dois que saem da máquina velha.
    Glitch,
    Daemon,
}

impl Role {
    /// Se é ele, em qualquer das formas.
    fn is_foe(self) -> bool {
        matches!(self, Role::Manager | Role::Grown)
    }

    /// O meio da fenda visto do osso da cabeça, e meia altura dela.
    fn slit(self) -> (Vec3, Vec2) {
        if self == Role::Grown { (GROWN_SLIT_AT, GROWN_SLIT_HALF) } else { (SLIT_AT, SLIT_HALF) }
    }
}

/// O arquivo de cada um. Os nomes que aparecem no jogo mudam com o `nomes.cfg`; estes não.
pub fn file_of(role: Role) -> &'static str {
    match role {
        Role::Manager => "vilao.glb",
        Role::Grown => "vilao_2.glb",
        Role::Player => "jogador.glb",
        Role::Glitch => "glitch.glb",
        Role::Daemon => "daemon_pequeno.glb",
    }
}

/// O corpo de cada tipo de criatura menor. As do ato 2 ainda não aparecem: ficam com o do primeiro. Trocar um corpo é trocar o
/// nome do arquivo, em `file_of`, e, se ele tiver outros tempos, `clip_of_act`.
pub fn role_of(kind: jogo::ClothKind) -> Role {
    if kind == jogo::ClothKind::SmallDaemon { Role::Daemon } else { Role::Glitch }
}

/// Em que segundo de `apontando` a seta trava.
const ARROW_LOCKS: f32 = 0.53;

/// Em que segundo de `golpeando` a mão chega: é quando a regra acerta.
fn lands_at(role: Role) -> f32 {
    if role == Role::Glitch { 0.13 } else { 0.9 }
}

/// Em que parte de `ferido` e de `caindo` o corpo já está dobrado pelo golpe.
const REEL_FROM: f32 = 0.11;
const FALL_FROM: f32 = 0.09;
/// Quanto o corpo se dobra para trás no golpe, em radianos: o dele e o das criaturas menores.
const HIS_FLINCH: f32 = 0.2;
const THEIR_JOLT: f32 = 0.35;

/// A animação de cada coisa que uma criatura menor faz, e em que segundo dela está, pelo ponto da ação; `None` segue o chão.
/// Os corpos só têm cinco: a que se ergue cai de trás para a frente, e a caída é o fim da queda.
pub fn clip_of_act(role: Role, act: jogo::ClothAct, part: f32, seconds: impl Fn(&str) -> f32) -> (&'static str, Option<f32>) {
    use jogo::ClothAct::*;
    let of = |clip: &'static str, second: f32| (clip, Some(second));
    let lands = lands_at(role);
    match act {
        Stands | Wakes => of(IDLE, 0.0),
        Drags => ("andando", None),
        // O Glitch Man tem o aviso numa animação à parte, que acaba onde a do golpe começa.
        Raises if role == Role::Glitch => {
            let warning = jogo::cloth_tunings()[jogo::ClothKind::GlitchMan as usize].warning;
            let (time, raised) = (warning * part, warning - lands);
            if time < raised { of("erguendo", seconds("erguendo") * time / raised) } else { of("golpeando", time - raised) }
        }
        Raises => of("golpeando", lands * part),
        Strikes => of("golpeando", lands + (seconds("golpeando") - lands) * part),
        // Já na pose do golpe: o começo do arquivo é o corpo ainda de pé, e a parada o mostraria assim.
        Reels => of("ferido", seconds("ferido") * (REEL_FROM + (1.0 - REEL_FROM) * part)),
        Falls => of(FALL, seconds(FALL) * (FALL_FROM + (1.0 - FALL_FROM) * part)),
        Lies => of(FALL, seconds(FALL)),
        Stirs => of(FALL, seconds(FALL) - 0.15 * (part * std::f32::consts::PI).sin()),
        Rises => of(FALL, seconds(FALL) * (1.0 - part)),
        // A seta trava no arquivo quando trava na regra. A última pose a mantém assim.
        Points => of("apontando", (ARROW_LOCKS * part).min(seconds("apontando"))),
    }
}

/// O nome da animação de cada postura do gerente. `parado` serve para a que faltar.
pub fn clip_of(stance: Stance, moving: bool) -> &'static str {
    match stance {
        Stance::Walk if !moving => IDLE,
        Stance::Walk => "andando",
        // Em perseguição e parado, ele encara: é como a regra avisa que ela vai começar.
        Stance::Chase if !moving => STARE,
        Stance::Chase => "correndo",
        Stance::Reach => "agarrando",
        Stance::Stoop => "abaixando",
        Stance::Hurt => "ferido",
        Stance::Kneel => "ajoelhando",
        Stance::Fallen => FALL,
        Stance::Raise => "erguendo",
        Stance::Strike => "golpeando",
        Stance::Draw => "erguendo_porta",
        Stance::Thrust => "golpeando_porta",
        Stance::Missed => "presa",
        Stance::Rise => "levantando",
        Stance::Crawl => CRAWL,
        Stance::Defeat => "derrota",
        Stance::Brace => "preparando",
        Stance::Rush => "investindo",
        Stance::Dazed => "atordoado",
        Stance::Coil => "recolhendo",
        Stance::Sweep => "varrendo",
        Stance::Aim => "mirando",
        Stance::Hurl => "lancando",
    }
}

/// Até onde a fenda se vê, com `glow` de 0 a 1.
fn ember_seen(glow: f32) -> std::ops::Range<f32> {
    EMBER_SEEN.start.lerp(AIMING_SEEN.start, glow)..EMBER_SEEN.end.lerp(AIMING_SEEN.end, glow)
}

const IDLE: &str = "parado";
const FALL: &str = "caindo";
/// De bruços, puxando-se pelos braços.
const CRAWL: &str = "arrastando";
/// A segunda forma, correndo com as mãos no chão.
const LOPE: &str = "correndo_no_chao";
/// Quantas voltas dela cabem num passo da perseguição, que tem 1,45 m: a volta anda 3,93 m.
const LOPE_LAPS: f32 = 1.45 / 3.93;
/// Imóvel, de frente para quem ele viu: o rosto vira antes do corpo.
const STARE: &str = "encarando";
/// O que ele faz no vão de uma porta em vez do que faria fora dela: os braços e o manto fechados. O golpe de lá quem
/// escolhe é a regra.
const IN_DOORWAY: [(&str, &str); 2] = [("andando", "estreito"), ("correndo", "estreito_correndo")];
/// As que vão até a última pose e ficam nela, em vez de recomeçar.
const ONCE: [&str; 27] = [
    "crescendo",
    "de_joelhos",
    "levantando_dos_joelhos",
    "arrombando",
    "refazendo",
    "erguendo",
    "erguendo_porta",
    "golpeando",
    "golpeando_porta",
    "presa",
    "ferido",
    "ajoelhando",
    "levantando",
    "agarrando",
    "abaixando",
    STARE,
    "derrota",
    "preparando",
    "atordoado",
    "recolhendo",
    "varrendo",
    "mirando",
    "lancando",
    "arrancando_lampada",
    "cravando",
    "rasgando",
    "dobrando_portao",
];
/// Quanto a cintura avança nas animações do golpe, em metros, até que segundo de `presa` ela fica lá, e quando ele já
/// está de pé outra vez.
const ADVANCE: f32 = 0.9;
const STUCK_THERE: f32 = 0.55;
const UPRIGHT_AGAIN: f32 = 0.93;
/// Em que segundo de `presa` começa o segundo puxão.
const SECOND_TUG: f32 = 0.4;
/// Até onde do vão ele fica encolhido, para os lados e através dele.
const DOORWAY: (f32, f32) = (0.8, 1.5);

/// Em que ponto da animação ele está, de 0 a 1. `None` deixa ela correr sozinha. Os passos seguem o chão, e
/// não o relógio: assim o pé não escorrega.
fn phase_of(clip: &str, stride: f32) -> Option<f32> {
    match clip {
        "andando" | "correndo" | "agachado_andando" | "estreito" | "estreito_correndo" | "investindo" | CRAWL => {
            Some((stride * 0.5).rem_euclid(1.0))
        }
        LOPE => Some((stride * LOPE_LAPS).rem_euclid(1.0)),
        FALL => Some(stride.clamp(0.0, 0.999)),
        _ => None,
    }
}

/// O segundo da animação que segue o relógio, em degraus de `POSES`.
fn clock_of(clip: &str, since: f32, seconds: f32) -> f32 {
    match clip {
        _ if ONCE.contains(&clip) => held_at(since, seconds),
        _ => ((since * POSES).floor() / POSES).rem_euclid(seconds),
    }
}

/// Em quantos segundos uma animação do vilão toma o lugar da outra. O golpe e o tranco de um tiro entram de uma vez: o
/// aviso tem de estar inteiro na segunda pose.
fn blend_of(from: &str, to: &str) -> f32 {
    match (from, to) {
        ("", _) | (_, "erguendo" | "erguendo_porta" | "golpeando" | "golpeando_porta" | "ferido" | FALL) => 0.0,
        (_, "preparando" | "investindo" | "atordoado" | "recolhendo" | "varrendo" | "mirando" | "lancando") => 0.0,
        // A última pose de uma é a primeira da outra.
        ("golpeando" | "golpeando_porta", "presa" | "derrota") => 0.0,
        // Do chão até de pé.
        ("golpeando" | "golpeando_porta", _) => 0.5,
        _ => 0.3,
    }
}

/// O que ele faz no vão de uma porta em vez de `clip`.
fn through_door(clip: &'static str) -> &'static str {
    IN_DOORWAY.iter().find(|(open, _)| *open == clip).map_or(clip, |(_, narrow)| narrow)
}

/// Quantos metros a cintura já avançou neste segundo da animação. A regra anda o passo do golpe, e o desenho desconta o
/// da animação: senão ele andaria duas vezes, e voltaria no fim.
fn advance_of(clip: &str, second: f32) -> f32 {
    match clip {
        "golpeando" | "golpeando_porta" => ADVANCE.min(0.65 + second * 2.3),
        "presa" => ADVANCE * (1.0 - (second - STUCK_THERE) / (UPRIGHT_AGAIN - STUCK_THERE)).clamp(0.0, 1.0),
        "derrota" => ADVANCE,
        _ => 0.0,
    }
}

/// O segundo da garra que desce duas vezes: desce, sobe pelo caminho de volta e desce de novo a partir de `again`.
fn twice(time: f32, again: f32, lead: f32) -> f32 {
    const DOWN: f32 = 0.2;
    if time < DOWN {
        time + lead
    } else if time < again {
        (DOWN + lead) * (again - time) / (again - DOWN)
    } else {
        time - again
    }
}

/// A animação do golpe e o segundo dela, pelo relógio da regra. A que desce começa uma pose antes do acerto: na segunda
/// a garra chega, e é aí que a regra acerta.
fn blow_clip(o: &jogo::Office, stance: Stance) -> Option<(&'static str, f32)> {
    const LEAD: f32 = 1.2 / POSES;
    let time = o.blow_shown(stance)?;
    let strike = &o.villain.strike;
    let falls_at = strike.tuning.warning_of(strike.kind) - LEAD;
    Some(match stance {
        Stance::Raise if time >= falls_at => (clip_of(Stance::Strike, false), time - falls_at),
        Stance::Strike if strike.is_double => (clip_of(stance, false), twice(time, strike.tuning.second_claw - LEAD, LEAD)),
        Stance::Strike => (clip_of(stance, false), time + LEAD),
        Stance::Draw if time >= falls_at => (clip_of(Stance::Thrust, false), time - falls_at),
        Stance::Coil if time >= falls_at => (clip_of(Stance::Sweep, false), time - falls_at),
        Stance::Aim if time >= falls_at => (clip_of(Stance::Hurl, false), time - falls_at),
        // Correndo, quem conta é o chão que passa.
        Stance::Rush => return None,
        Stance::Thrust | Stance::Sweep | Stance::Hurl => (clip_of(stance, false), time + LEAD),
        // O erro da regra é mais curto: só o segundo puxão, e ele está de pé quando ela o solta.
        Stance::Missed => (clip_of(stance, false), time + SECOND_TUG),
        _ => (clip_of(stance, false), time),
    })
}

/// O que ele faz fora dos golpes com o tempo contado pela regra: crescer, os joelhos, a porta e refazer-se.
fn told_clip(o: &jogo::Office) -> Option<(&'static str, f32)> {
    let him = &o.villain;
    if let Some(time) = o.his_moment() {
        return Some(("crescendo", time));
    }
    if let Some((stance, time)) = o.arms.kneeling() {
        return Some((if stance == Stance::Kneel { "de_joelhos" } else { "levantando_dos_joelhos" }, time));
    }
    him.ram.map(|time| ("arrombando", time)).or(him.remade.map(|time| ("refazendo", time)))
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
    /// Se este papel aparece com o arquivo dele, e não feito por código.
    pub fn has(&self, role: Role) -> bool {
        self.ready.contains_key(&role)
    }

    pub fn is_waiting(&self) -> bool {
        !self.waiting.is_empty()
    }
}

/// Pede só os arquivos que existem: os outros são o caso comum, e não um erro.
pub fn ask_for_files(folder: &Path, server: &AssetServer) -> Cast {
    let all = [Role::Manager, Role::Grown, Role::Player, Role::Glitch, Role::Daemon].into_iter();
    // Nas fotos, `DEPLOY_MODELO=glitch.glb` põe outro corpo no lugar do monstro.
    let asked = std::env::var("DEPLOY_MODELO").ok();
    let file = |role| asked.clone().filter(|_| role == Role::Manager).unwrap_or_else(|| file_of(role).to_string());
    let waiting = all.filter(|role| folder.join(file(*role)).is_file()).map(|role| (role, server.load(file(role))));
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
    /// A animação de antes, enquanto a de agora ainda não tomou o lugar dela, e em quantos segundos toma.
    leaving: Option<(String, f32)>,
    /// Quanto da animação o desenho desconta (`advance_of`), e quanto descontava na de antes.
    advance: f32,
    advance_before: f32,
    stride: f32,
    gait: crate::passos::Gait,
    /// Há quantos segundos começou a animação que toca.
    since: f32,
    /// A última pose mostrada, contada em `POSES` por segundo.
    tick: Option<u64>,
    /// E no golpe, no dobro disso.
    fine: u64,
    arms: gestos::Arms,
    /// Os grupos de ossos que os passos largaram para um gesto.
    taken: u64,
    /// Os golpes estão sem as pernas, que seguem os passos.
    upper: bool,
    /// O que ele segura nos gestos, preso às mãos no arquivo.
    props: [Option<Entity>; gestos::PROPS.len()],
    /// A lâmpada do celular.
    lamp: Option<Entity>,
    /// Do monstro: as partes do corpo sem o manto, e a fenda. Da criatura menor: o corpo, e o que só aparece com a tela acesa.
    flesh: Vec<Entity>,
    slit: Vec<Entity>,
    /// Do Glitch Man: o contorno claro do monitor, que não tem luz de tela. Some só com ele parado, antes de acordar.
    edge: Vec<Entity>,
    /// Da criatura menor: cada tela com o material de sempre e o mais claro, a luz que ela dá no aviso, e se está nele.
    screens: Vec<(Entity, Handle<StandardMaterial>, Handle<StandardMaterial>)>,
    flood: Option<Entity>,
    warns: bool,
    /// A luz com que a fenda está agora, e o miolo que a mostra de longe.
    ember: f32,
    core: Option<Entity>,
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
    /// A criatura menor que vai bater: a tela clareia.
    warns: bool,
    /// Quanto do caminho para baixo da mesa já foi feito, de 0 a 1.
    under: f32,
    /// O monstro que se desfaz, no fim.
    has_slit: bool,
    has_edge: bool,
    /// Quanto a fenda se acendeu além do de sempre, enquanto ele mira.
    ember: f32,
    has_body: bool,
    /// Ainda não apareceu: fica pronto e escondido para tomar o lugar do outro sem piscar.
    is_waiting: bool,
}

/// Põe `node` a tocar e para todas as outras menos `kept`, que ainda está cedendo o lugar. As `AnimationTransitions` do
/// Bevy não param uma animação pausada, como são todas aqui, e as antigas continuavam misturadas à nova.
fn show_only(player: &mut AnimationPlayer, node: AnimationNodeIndex, kept: Option<AnimationNodeIndex>) -> &mut ActiveAnimation {
    let playing: Vec<_> = player.playing_animations().map(|(other, _)| *other).collect();
    for other in playing.into_iter().filter(|other| Some(*other) != kept) {
        player.stop(other);
    }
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
            // Desconfiado, ele também para e encara.
            Stance::Walk if !foe.pose.moving && o.villain.brain.is_suspicious() => STARE,
            stance => clip_of(stance, foe.pose.moving),
        };
        let clip = if is_in_doorway(o, foe.pose.at) { through_door(clip) } else { clip };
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
        // O golpe do pé de cabra o dobra para trás no instante em que pega.
        if foe.undoing.is_none() {
            root.rotation *= Quat::from_rotation_x(HIS_FLINCH * o.arms.weight * o.arms.flinch().powi(2))
        }
        let (clip, held) = match foe.undoing {
            Some(_) => (clip, None),
            None => {
                told_clip(o).or_else(|| blow_clip(o, foe.pose.stance)).map_or((clip, None), |(clip, second)| (clip, Some(second)))
            }
        };
        Cue {
            role: Role::Manager,
            id: foe.id,
            root,
            clip,
            stride: foe.pose.stride,
            held,
            under: 0.0,
            warns: false,
            has_slit: foe.has_slit,
            has_edge: true,
            ember: if foe.undoing.is_none() { o.villain.strike.slit_glow() } else { 0.0 },
            has_body: foe.has_body,
            is_waiting: false,
        }
    });
    foes.collect()
}

/// As criaturas menores: a regra diz em que ponto da ação cada uma está, e a tela só fica acesa na que acordou.
fn creature_cues(o: &jogo::Office, cast: &Cast) -> Vec<Cue> {
    let cue = |figure: jogo::ClothFigure| {
        let role = role_of(figure.kind);
        let seconds = |clip: &str| cast.ready.get(&role).and_then(|rig| rig.clips.get(clip)).map_or(0.0, |(_, seconds)| *seconds);
        let (clip, held) = clip_of_act(role, figure.act, figure.part, seconds);
        Cue {
            is_waiting: false,
            role,
            id: figure.id,
            // Os corpos olham para -Z: girar em X os joga para trás.
            root: placed(jogo::placed_yaw(figure.at, figure.yaw.to_degrees()))
                * Transform::from_rotation(Quat::from_rotation_x(THEIR_JOLT * figure.jolt.powi(2))),
            clip,
            stride: if held.is_none() { figure.part } else { 0.0 },
            held,
            under: 0.0,
            warns: figure.warns,
            has_slit: figure.is_lit,
            // Caído, o contorno fica, para o corpo se achar no chão.
            has_edge: figure.is_lit || figure.act == jogo::ClothAct::Falls,
            ember: 0.0,
            has_body: true,
        }
    };
    o.cloth_figures().into_iter().map(cue).collect()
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
    Cue {
        role: Role::Player,
        id: 0,
        root,
        clip,
        stride: o.fallen_part(),
        held: None,
        under: figure.under,
        warns: false,
        has_slit: true,
        has_edge: true,
        ember: 0.0,
        has_body: true,
        is_waiting: false,
    }
}

/// De agachado até encolhido embaixo de uma mesa: fica no ponto que as regras pedem.
const HIDE: &str = "esconder";
/// Já lá embaixo, parado: respira, em volta.
const HIDDEN: &str = "escondido";

/// O segundo mostrado de uma animação que as regras contam: em degraus, e parada na última pose em vez de recomeçar.
fn held_at(elapsed: f32, seconds: f32) -> f32 {
    ((elapsed * POSES).floor() / POSES).clamp(0.0, (seconds - 0.001).max(0.0))
}

/// Troca o corpo dele pelo da segunda forma. No começo do corte ainda é o primeiro que se vê, e o segundo já espera.
fn put_the_grown_body(cues: &mut Vec<Cue>) {
    let mut waiting = Vec::new();
    for cue in cues.iter_mut().filter(|cue| cue.role == Role::Manager) {
        if etapas::body_at(etapas::LAST, cue.clip, cue.held) == etapas::LAST {
            cue.role = Role::Grown;
            cue.root.scale *= etapas::size_during(etapas::LAST, cue.clip, cue.held)
        } else {
            waiting.push(Cue { role: Role::Grown, is_waiting: true, ..*cue })
        }
    }
    cues.append(&mut waiting)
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
    stage: Res<BodyStage>,
) {
    if !chase.active {
        lamp.weight = 0.0;
    }
    let mut cues = cues(now.office());
    if chase.active {
        cues.push(player_cue(now.office()));
    }
    cues.extend(creature_cues(now.office(), &cast));
    cues.retain(|cue| cast.ready.contains_key(&cue.role));
    // Nas fotos, `DEPLOY_POSE=animação:segundo` põe o vilão nela, mesmo que nenhuma regra ainda a peça. Sem o segundo, ele é
    // o passo da cena: é como `m-troca` fotografa o corte inteiro.
    let asked = if chase.instant { std::env::var("DEPLOY_POSE").ok() } else { None };
    if let Some(asked) = asked.as_deref()
        && let (name, second) = asked.split_once(':').unwrap_or((asked, ""))
        && let Some(cue) = cues.iter_mut().find(|cue| cue.role == Role::Manager)
        && let Some(&(_, seconds)) = [Role::Manager, Role::Grown].iter().find_map(|role| cast.ready.get(role)?.clips.get(name))
    {
        // Uma só por programa: só as fotos passam por aqui.
        static ASKED: std::sync::OnceLock<String> = std::sync::OnceLock::new();
        cue.clip = ASKED.get_or_init(|| name.to_string());
        let second = second.parse().unwrap_or(cue.stride);
        cue.held = Some(if ONCE.contains(&name) { second } else { second.rem_euclid(seconds) });
    }
    if stage.0 == etapas::LAST && cast.ready.contains_key(&Role::Grown) {
        put_the_grown_body(&mut cues)
    }
    for cue in &mut cues {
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
        // Trocar de cópia no patamar da escada não é andar.
        let walked = Some(at.translation.distance(cue.root.translation)).filter(|far| *far < jogo::ACROSS * 0.5).unwrap_or(0.0);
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
            // Na derrota ela fica rente a quem caiu de propósito: é ele que se quer ver.
            // Diante de um ponto que se examina, só ele importa.
            let looks = now.office().is_examining();
            let close = looks
                || now.office().downed.is_none()
                    && chase.eye.distance(crate::materiais::vec(now.camera.eye)) < crate::terceira::HIDES_BODY;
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
            let mut arms = actor.arms;
            let hands = arms.step(now.office(), time.delta_secs(), chase.instant);
            actor.arms = arms;
            // Andando no golpe, as pernas vão para onde se vai, e não só para a frente.
            let sideways = hands.upper && !p.aiming;
            mix.aim |= sideways;
            let walked = if sideways && mix.backwards() { -walked } else { walked };
            let mut gait = actor.gait;
            // Uma foto não espera o corpo abaixar.
            gait.step(mix, walked, if chase.instant { 1.0 } else { time.delta_secs() });
            actor.gait = gait;
            (lamp.from, lamp.weight) = (actor.lamp, hands.play[0].map_or(0.0, |(at, weight)| at * weight));
            // O golpe é curto demais para as poses de sempre: anda no dobro.
            let fine = (time.elapsed_secs_f64() * f64::from(POSES) * 2.0) as u64;
            let is_quick = now.office().arms.swing.is_some() || now.office().arms.parried().is_some();
            if !is_new_pose && (!is_quick || actor.fine == fine) {
                continue;
            }
            actor.fine = fine;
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
            if actor.upper != hands.upper {
                actor.upper = hands.upper;
                let groups = if hands.upper { gestos::UPPER } else { !0 };
                if let Some(mut graph) = graphs.get_mut(&rig.graph) {
                    for (name, _) in &gestos::CLIPS[gestos::COMBAT] {
                        if let Some(node) = rig.clips.get(*name).and_then(|(node, _)| graph.get_mut(*node)) {
                            node.mask = gestos::mask_of(groups);
                        }
                    }
                }
            }
            for (prop, shown) in actor.props.into_iter().zip(hands.props) {
                if let Some(prop) = prop {
                    commands.entity(prop).insert(if shown { Visibility::Inherited } else { Visibility::Hidden });
                }
            }
            continue;
        }
        commands.entity(entity).insert(if cue.is_waiting { Visibility::Hidden } else { Visibility::Inherited });
        for (parts, is_there) in [(&actor.flesh, cue.has_body), (&actor.slit, cue.has_slit), (&actor.edge, cue.has_edge)] {
            for part in parts {
                commands.entity(*part).insert(if is_there { Visibility::Inherited } else { Visibility::Hidden });
            }
        }
        if actor.warns != cue.warns {
            actor.warns = cue.warns;
            for (part, plain, bright) in &actor.screens {
                commands.entity(*part).insert(MeshMaterial3d(if cue.warns { bright } else { plain }.clone()));
            }
            if let Some(flood) = actor.flood {
                commands.entity(flood).insert(if cue.warns { Visibility::Inherited } else { Visibility::Hidden });
            }
        }
        if let Some(core) = actor.core {
            let (eye, lens) = if chase.active { (chase.eye, chase.lens) } else { (vec(now.camera.eye), 1.0) };
            let wide = core_width(eye.distance(cue.root.translation), lens);
            let lit = cue.ember > 0.0 && cue.has_slit;
            let (slit_at, half) = cue.role.slit();
            let shape = Transform::from_translation(slit_at).with_scale(Vec3::new(wide, half.y.max(wide), 0.02));
            commands.entity(core).insert((shape, if lit { Visibility::Inherited } else { Visibility::Hidden }));
        }
        if actor.ember != cue.ember {
            actor.ember = cue.ember;
            for part in &actor.slit {
                let range = VisibilityRange { start_margin: 0.0..0.0, end_margin: ember_seen(cue.ember), use_aabb: false };
                commands.entity(*part).insert(range);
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
            let old = std::mem::replace(&mut actor.playing, name.to_string());
            actor.since = if chase.instant { 1.0 } else { 0.0 };
            let blend = if chase.instant { 0.0 } else { blend_of(&old, name) };
            // Só a de antes fica, e parada na pose em que estava: a que ela mesma substituía some.
            let kept = rig.clips.get(&old).filter(|_| blend > 0.0).map(|(node, _)| *node);
            actor.leaving = kept.map(|_| (old, blend));
            actor.advance_before = actor.advance;
            show_only(&mut player, node, kept).set_repeat(RepeatAnimation::Forever).set_weight(1.0).pause();
        }
        // O desconto só muda com a pose.
        let ahead = vec(jogo::forward_of(now.office().villain.pose.yaw));
        if !changed && !is_new_pose {
            at.translation -= ahead * actor.advance;
            continue;
        }
        actor.tick = Some(tick);
        if let Some(animation) = player.animation_mut(node) {
            let second = match cue.held {
                Some(elapsed) => held_at(elapsed, seconds),
                None => phase_of(name, actor.stride).map_or_else(|| clock_of(name, actor.since, seconds), |p| p * seconds),
            };
            animation.pause().seek_to(second);
            // O golpe da criatura menor não sai do lugar.
            actor.advance = if actor.role == Role::Manager { advance_of(name, second) } else { 0.0 };
        }
        // Uma cede lugar à outra em poucas poses, e os passos das duas seguem o mesmo chão.
        if let Some((old, blend)) = actor.leaving.take()
            && let Some(&(before, seconds)) = rig.clips.get(&old)
        {
            let share = (actor.since + 1.0 / POSES) / blend;
            if share >= 1.0 {
                player.stop(before);
            } else if let Some(animation) = player.animation_mut(before) {
                animation.set_weight(1.0 - share);
                if let Some(p) = phase_of(&old, actor.stride) {
                    animation.seek_to(p * seconds);
                }
                actor.leaving = Some((old, blend));
            }
            if let Some(animation) = player.animation_mut(node) {
                animation.set_weight(share.min(1.0));
            }
            actor.advance = actor.advance_before.lerp(actor.advance, share.min(1.0));
        }
        at.translation -= ahead * actor.advance;
    }
    for cue in cues {
        let rig = &cast.ready[&cue.role];
        let actor = Actor {
            role: cue.role,
            id: cue.id,
            player: None,
            playing: String::new(),
            leaving: None,
            advance: 0.0,
            advance_before: 0.0,
            stride: cue.stride,
            gait: default(),
            since: 0.0,
            tick: None,
            arms: default(),
            // O grafo é de todos os corpos e guarda o que o anterior largou: a máscara é escrita de novo.
            taken: u64::MAX,
            upper: false,
            fine: 0,
            props: [None; gestos::PROPS.len()],
            lamp: None,
            flesh: Vec::new(),
            slit: Vec::new(),
            edge: Vec::new(),
            screens: Vec::new(),
            flood: None,
            warns: false,
            ember: 0.0,
            core: None,
        };
        let seen = if cue.is_waiting { Visibility::Hidden } else { Visibility::Inherited };
        let actor = commands.spawn((actor, cue.root, seen, ChildOf(*floor))).id();
        // Os arquivos olham para -Z, como tudo no jogo.
        commands.spawn((WorldAssetRoot(rig.scene.clone()), ChildOf(actor))).observe(find_player);
    }
}

/// A cor da pele do vilão como veio do arquivo, para escurecê-la de perto.
#[derive(Resource, Default)]
pub struct Pale(
    bevy::platform::collections::HashMap<AssetId<StandardMaterial>, (Handle<StandardMaterial>, LinearRgba, Role)>,
    u32,
);

/// O material da fenda de cada forma como veio do arquivo, o do miolo, e a luz que ela tem agora: acende e apaga aos poucos, sem piscar.
#[derive(Resource, Default)]
pub struct Ember {
    slit: Vec<(Handle<StandardMaterial>, LinearRgba)>,
    core: Option<Handle<StandardMaterial>>,
    glow: f32,
}

/// O meio da fenda visto do osso da cabeça, meia altura dela, e a menor meia largura do miolo, em pixels do retrô: a oito
/// metros a fenda é mais fina do que um, e sumia de um quadro para o outro.
const SLIT_AT: Vec3 = Vec3::new(0.0, 0.146, -0.16);
const SLIT_HALF: Vec2 = Vec2::new(0.02, 0.098);
const GROWN_SLIT_AT: Vec3 = Vec3::new(0.0, 0.037, -0.252);
const GROWN_SLIT_HALF: Vec2 = Vec2::new(0.02, 0.139);
const CORE_PIXELS: f32 = 0.75;
/// A tangente de meia altura do quadro, com a lente de sempre.
const HALF_VIEW: f32 = 0.7265;

/// A meia largura do miolo a esta distância, com a câmera nesta lente.
fn core_width(distance: f32, lens: f32) -> f32 {
    let line = 2.0 * HALF_VIEW * lens * distance / crate::retro::LINES as f32;
    SLIT_HALF.x.max(line * CORE_PIXELS)
}

pub fn light_the_slit(now: Res<Match>, mut ember: ResMut<Ember>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let glow = now.office().villain.strike.slit_glow();
    if ember.glow == glow {
        return;
    }
    for (handle, own) in &ember.slit {
        if let Some(mut material) = materials.get_mut(handle) {
            material.emissive = *own * (1.0 + (EMBER_GAIN - 1.0) * glow);
        }
    }
    let Some((_, own)) = ember.slit.first() else { return };
    if let Some(mut core) = ember.core.as_ref().and_then(|core| materials.get_mut(core)) {
        core.base_color = Color::LinearRgba((*own * (EMBER_GAIN * glow)).with_alpha(1.0))
    }
    ember.glow = glow
}

/// A lanterna cai com o quadrado da distância: daqui para perto, a pele clara dele viraria um borrão branco.
const PALE_FROM: f32 = 4.0;
const PALE_LEAST: f32 = 0.1;
/// Em quantos degraus ela escurece: escrever num material o manda de novo à placa.
const PALE_STEPS: f32 = 16.0;

/// Quanto da cor da pele fica com a lanterna a esta distância.
fn paleness(distance: f32) -> f32 {
    (distance / PALE_FROM).powi(2).clamp(PALE_LEAST, 1.0)
}

/// De perto, a pele dele escurece o que a lanterna cresce: a forma e a sujeira continuam à vista. O cenário não muda.
pub fn keep_the_skin(now: Res<Match>, mut pale: ResMut<Pale>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let o = now.office();
    let lit = now.camera.torch > 0.0;
    let step_of = |gap: f32| (if lit { paleness(gap) * PALE_STEPS } else { PALE_STEPS }).ceil() as u32;
    let step = step_of(jogo::flat_distance(o.player.at, o.villain.pose.at));
    // Todas usam o mesmo material: vale a mais perto.
    let cloths = o.cloth_figures().into_iter().map(|figure| jogo::flat_distance(o.player.at, figure.at));
    let cloth_step = step_of(cloths.fold(PALE_FROM, f32::min));
    let known = pale.0.len() as u32;
    let mark = (step * 100 + cloth_step) * 100 + known;
    if pale.1 == mark {
        return;
    }
    pale.1 = mark;
    for (handle, own, role) in pale.0.values() {
        if let Some(mut material) = materials.get_mut(handle) {
            let part = if matches!(role, Role::Glitch | Role::Daemon) { cloth_step } else { step } as f32 / PALE_STEPS;
            material.base_color =
                LinearRgba { red: own.red * part, green: own.green * part, blue: own.blue * part, alpha: own.alpha }.into()
        }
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

/// A barra na mão do corpo, no arquivo, a tinta dela (a de `gerador/pe_de_cabra.py`) e quanto dessa cor ela emite.
const BAR: &str = "pe_de_cabra";
const BAR_PAINT: Color = Color::srgb(0.68, 0.115, 0.085);
const BAR_SHINE: f32 = 0.25;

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
    mut pale: ResMut<Pale>,
    mut ember: ResMut<Ember>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let (mut flesh, mut slit, mut screens, mut edge) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    // Nas fotos, `DEPLOY_SEM_PARTE=tela,...` tira os materiais com esses nomes.
    let left_out = std::env::var("DEPLOY_SEM_PARTE").unwrap_or_default();
    let is_left_out = |name: &str| left_out.split(',').any(|out| out == name);
    for part in children.iter_descendants(ready.entity) {
        // O clarão de uma tela é uma luz do modelo, e não um material: sai pelo nome.
        if named.get(part).is_ok_and(|(name, _)| is_left_out(name)) {
            commands.entity(part).try_despawn();
            continue;
        }
        if named.get(part).is_ok_and(|(name, _)| name.as_str() == GLARE) {
            slit.push(part);
            continue;
        }
        let Ok((material, stuff)) = dressed.get(part) else { continue };
        if stuff.is_some_and(|stuff| is_left_out(&stuff.0)) {
            commands.entity(part).despawn();
            continue;
        }
        // A caixa da malha é a da pose de repouso: um braço esticado sairia dela.
        commands.entity(part).insert(NoFrustumCulling);
        // A lanterna sai da cabeça de quem joga: o próprio corpo taparia o facho.
        let role = parents.get(ready.entity).ok().and_then(|parent| actors.get(parent.parent()).ok()).map(|actor| actor.role);
        let is_player = role == Some(Role::Player);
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
        // A barra é a exceção: sem um resto de luz, o golpe some no escuro.
        let is_bar = is_player
            && std::iter::once(part)
                .chain(parents.iter_ancestors(part))
                .any(|one| named.get(one).is_ok_and(|(name, _)| name.as_str() == BAR));
        if is_bar && let Some(mut shining) = materials.get(&material.0).cloned() {
            // A cor dela vem pintada nos vértices, que o brilho não enxerga: sem dizer qual, ele sairia branco.
            shining.emissive = BAR_PAINT.to_linear() * BAR_SHINE;
            shining.fog_enabled = false;
            commands.entity(part).insert(MeshMaterial3d(materials.add(shining)));
        }
        // Fosco: o brilho somava à lanterna de perto, e a pele virava branco puro.
        if stuff.is_some_and(|stuff| stuff.0 == EDGED) {
            edge.push(part)
        }
        if stuff.is_some_and(|stuff| stuff.0 == SCREEN)
            && let Some(mut bright) = materials.get(&material.0).cloned()
        {
            bright.emissive *= SCREEN_GAIN;
            bright.fog_enabled = false;
            screens.push((part, material.0.clone(), materials.add(bright)))
        }
        if !is_player && let Some(mut own) = materials.get_mut(&material.0) {
            own.reflectance = 0.0;
            pale.0.entry(material.0.id()).or_insert((
                material.0.clone(),
                own.base_color.to_linear(),
                role.unwrap_or(Role::Manager),
            ));
            // A tela acesa de uma criatura digital se vê de longe, como a fenda dele: a névoa não a cobre.
            if stuff.is_some_and(|stuff| stuff.0 == SCREEN || stuff.0 == EDGED) {
                own.fog_enabled = false
            }
            if stuff.is_some_and(|stuff| stuff.0 == SCREEN) {
                slit.push(part)
            } else if own.emissive.red > EMBER {
                own.fog_enabled = false;
                if ember.slit.iter().all(|(known, _)| *known != material.0) {
                    ember.slit.push((material.0.clone(), own.emissive));
                    // A luz de agora vale também para a que chegou.
                    ember.glow = f32::NAN
                }
                let range = VisibilityRange { start_margin: 0.0..0.0, end_margin: EMBER_SEEN, use_aabb: false };
                commands.entity(part).insert((range, NotShadowCaster));
                slit.push(part)
            } else if stuff.is_none_or(|stuff| stuff.0 != "manto") {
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
    if actor.role.is_foe()
        && let Some(head) =
            children.iter_descendants(ready.entity).find(|e| named.get(*e).is_ok_and(|(n, _)| n.as_str() == "head"))
    {
        // Soma luz ao que está atrás: apagado, não se vê.
        let look = StandardMaterial {
            base_color: Color::BLACK,
            unlit: true,
            fog_enabled: false,
            alpha_mode: AlphaMode::Add,
            ..default()
        };
        let look = ember.core.get_or_insert_with(|| materials.add(look)).clone();
        let core = (Mesh3d(meshes.add(Sphere::new(1.0))), MeshMaterial3d(look), Transform::from_translation(actor.role.slit().0));
        actor.core = Some(commands.spawn((core, Visibility::Hidden, NotShadowCaster, NoFrustumCulling, ChildOf(head))).id())
    }
    if actor.role == Role::Glitch {
        // Diante dele e por cima: mostra o braço erguido, que sozinho some no escuro.
        let light = PointLight { color: Color::srgb(0.78, 0.9, 1.0), intensity: FLOOD, range: 1.7, ..default() };
        let at = Transform::from_xyz(0.0, 1.75, -0.65);
        actor.flood = Some(commands.spawn((light, at, Visibility::Hidden, ChildOf(parent.parent()))).id())
    }
    // No Data Daemon, este material é a pele.
    if actor.role != Role::Glitch {
        edge.clear()
    }
    (actor.flesh, actor.slit, actor.screens, actor.edge) = (flesh, slit, screens, edge);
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
    fn the_second_claw_goes_up_again_and_comes_down_when_the_rule_says() {
        let (again, lead) = (0.33, 0.1);
        let held = |time: f32| twice(time, again, lead);
        assert!(held(0.19) > held(0.25) && held(0.25) > held(0.32), "sobe pelo caminho de volta");
        assert!((held(again + lead) - lead).abs() < 0.001, "chega no segundo do acerto")
    }

    #[test]
    fn a_step_goes_around_and_a_fall_only_goes_down() {
        assert_eq!(phase_of("andando", 2.5), Some(0.25));
        assert_eq!(phase_of("andando", 4.5), Some(0.25));
        // As duas trocam de lugar no meio de um passo.
        assert_eq!(phase_of(through_door("andando"), 2.5), Some(0.25));
        assert_eq!(phase_of(through_door("correndo"), 2.5), Some(0.25));
        assert!(phase_of(FALL, 1.0).is_some_and(|p| p < 1.0));
        assert_eq!(phase_of("parado", 3.0), None)
    }

    #[test]
    fn the_clock_goes_in_steps_and_he_breathes_while_standing() {
        // Parado, ele respira; encarando, não.
        assert!(clock_of(IDLE, 1.0, 3.2) < clock_of(IDLE, 2.0, 3.2));
        assert_eq!(clock_of("dança", 0.08, 1.0), 0.0);
        assert_eq!(clock_of("dança", 1.55, 1.0), 0.5);
        // O aviso, o golpe e as outras de uma vez só ficam na última pose.
        assert!(clock_of("erguendo", 7.3, 1.0) > 0.99)
    }

    #[test]
    fn the_blow_walks_in_the_rule_and_the_drawing_takes_its_own_step_away() {
        assert!((advance_of("golpeando", 0.11) - ADVANCE).abs() < 0.03);
        // De uma para a outra ele não pula, e no fim está onde a regra o deixou.
        assert_eq!(advance_of("presa", SECOND_TUG), advance_of("golpeando", 0.9));
        assert_eq!(advance_of("presa", 0.95), 0.0);
        assert_eq!(advance_of("andando", 0.1), 0.0)
    }

    #[test]
    fn the_claw_arrives_when_the_rule_strikes() {
        let plan = jogo::Plan::build(jogo::Font { glyphs: Vec::new() });
        let mut o = jogo::Office::new(&plan, 3);
        let warning = o.villain.strike.tuning.warning_seconds;
        o.villain.strike.blow = Some(jogo::Blow::Warning);
        o.villain.strike.time = 0.3;
        assert_eq!(blow_clip(&o, Stance::Raise), Some(("erguendo", 0.3)));
        o.villain.strike.time = warning - 0.05;
        assert!(blow_clip(&o, Stance::Raise).is_some_and(|(clip, second)| clip == "golpeando" && held_at(second, 0.9) == 0.0));
        assert!(blow_clip(&o, Stance::Draw).is_some_and(|(clip, _)| clip == "golpeando_porta"));
        o.villain.strike.blow = Some(jogo::Blow::Landed);
        o.villain.strike.time = 0.0;
        assert!(blow_clip(&o, Stance::Strike).is_some_and(|(_, second)| held_at(second, 0.9) > 0.05));
        assert_eq!(blow_clip(&o, Stance::Walk), None);
        // Os outros golpes também: o desenho do aviso acaba quando a regra acerta, seja qual for a duração dele.
        for (kind, stance, lands) in
            [(jogo::BlowKind::Sweep, Stance::Coil, "varrendo"), (jogo::BlowKind::Shard, Stance::Aim, "lancando")]
        {
            o.villain.strike.blow = Some(jogo::Blow::Warning);
            o.villain.strike.kind = kind;
            o.villain.strike.time = 0.1;
            assert!(blow_clip(&o, stance).is_some_and(|(clip, _)| clip != lands));
            o.villain.strike.time = o.villain.strike.tuning.warning_of(kind) - 0.05;
            assert!(blow_clip(&o, stance).is_some_and(|(clip, _)| clip == lands))
        }
    }

    /// De onde ele atira, o miolo cobre sempre o meio de um pixel: não some de um quadro para o outro.
    #[test]
    fn the_lit_slit_is_never_thinner_than_a_pixel() {
        for (distance, lens) in [(3.5, 1.0), (8.0, 0.75), (14.0, 1.0), (20.0, 0.5)] {
            let line = 2.0 * HALF_VIEW * lens * distance / crate::retro::LINES as f32;
            assert!(core_width(distance, lens) * 2.0 >= line * 1.4)
        }
        assert_eq!(core_width(1.0, 1.0), SLIT_HALF.x)
    }

    #[test]
    fn the_slit_is_seen_from_as_far_as_he_throws() {
        let reach = jogo::StrikeTuning::default().shard.most;
        assert!(ember_seen(0.0) == EMBER_SEEN && ember_seen(1.0).start > reach + 2.0);
        assert!(ember_seen(0.5).start > EMBER_SEEN.start && ember_seen(0.5).start < ember_seen(1.0).start)
    }

    #[test]
    fn a_warning_is_never_blended_and_a_door_closes_him_little_by_little() {
        assert_eq!(blend_of("correndo", "erguendo"), 0.0);
        assert_eq!(blend_of("golpeando", "presa"), 0.0);
        assert!(blend_of("correndo", "estreito_correndo") > 0.2);
        assert_eq!(through_door("andando"), "estreito");
        assert_eq!(through_door("presa"), "presa")
    }

    /// Os nomes das animações dentro do arquivo da segunda forma, que tem todas as da primeira: quem confere isso é o
    /// `etapas.rs`.
    #[test]
    fn his_file_has_every_animation_asked_by_name() {
        let file = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("modelos/vilao_2.glb")).unwrap();
        let size = u32::from_le_bytes(file[12..16].try_into().unwrap()) as usize;
        let text = std::str::from_utf8(&file[20..20 + size]).unwrap();
        let stances = [Stance::Walk, Stance::Chase, Stance::Reach, Stance::Stoop, Stance::Hurt, Stance::Kneel, Stance::Fallen]
            .into_iter()
            .chain([Stance::Raise, Stance::Strike, Stance::Draw, Stance::Thrust, Stance::Missed, Stance::Rise, Stance::Defeat])
            .chain([Stance::Brace, Stance::Rush, Stance::Dazed, Stance::Coil, Stance::Sweep, Stance::Aim, Stance::Hurl]);
        let asked = stances.flat_map(|stance| [clip_of(stance, true), clip_of(stance, false)]);
        for name in asked.chain(ONCE).chain(IN_DOORWAY.map(|(_, narrow)| narrow)).chain([CRAWL, LOPE]) {
            assert!(text.contains(&format!("\"name\":\"{name}\"")), "falta {name}")
        }
    }

    /// As duas do jogo têm todas as animações que as regras pedem, e a tela que se apaga; as outras são protótipos.
    #[test]
    fn the_digital_creatures_have_their_clips_and_screens() {
        for (name, screen) in
            [("glitch", true), ("processo", false), ("janelas", true), ("daemon", true), ("daemon_pequeno", true)]
        {
            let file = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("modelos/{name}.glb"))).unwrap();
            let size = u32::from_le_bytes(file[12..16].try_into().unwrap()) as usize;
            let text = std::str::from_utf8(&file[20..20 + size]).unwrap();
            for wanted in [IDLE, "andando", "golpeando", "ferido", FALL] {
                assert!(text.contains(&format!("\"name\":\"{wanted}\"")), "{name}: falta {wanted}")
            }
            if screen {
                for wanted in [SCREEN, "tela_apagada"] {
                    assert!(text.contains(&format!("\"name\":\"{wanted}\"")), "{name}: falta {wanted}")
                }
            }
        }
    }

    /// O programa só com os corpos: um o jogador com todas as animações, sem a malha.
    struct Stage {
        app: App,
        graph: Handle<AnimationGraph>,
        walk: AnimationNodeIndex,
    }

    impl Stage {
        fn new() -> Stage {
            let names = crate::passos::CLIPS.into_iter().chain(gestos::CLIPS.map(|(name, _)| name)).chain([HIDE, HIDDEN]);
            Stage::of(Role::Player, names)
        }

        fn of(role: Role, names: impl Iterator<Item = &'static str>) -> Stage {
            let mut graph = AnimationGraph::new();
            let root = graph.root;
            let clips: HashMap<String, _> =
                names.map(|name| (name.to_string(), (graph.add_clip(Handle::default(), 1.0, root), 1.0))).collect();
            let walk = clips["andando"].0;
            let mut graphs = Assets::<AnimationGraph>::default();
            let graph = graphs.add(graph);
            let rig = Rig { scene: Handle::default(), graph: graph.clone(), clips };
            let plan = jogo::Plan::build(jogo::Font { glyphs: Vec::new() });
            let mut app = App::new();
            app.insert_resource(Match::new(jogo::Session::new(&plan, 3)))
                .insert_resource(Cast { waiting: Vec::new(), ready: [(role, rig)].into_iter().collect() })
                .insert_resource(graphs)
                .insert_resource(Time::<Real>::default())
                .init_resource::<crate::terceira::Chase>()
                .init_resource::<gestos::Lamp>()
                .init_resource::<BodyStage>()
                .add_systems(Update, direct);
            app.world_mut().spawn(Floor { id: 0 });
            Stage { app, graph, walk }
        }

        fn office(&mut self) -> &mut jogo::Office {
            &mut self.app.world_mut().resource_mut::<Match>().into_inner().session.office
        }

        /// Meio segundo na partida, ou fora dela. O esqueleto de um corpo novo chega no primeiro quadro.
        fn look(&mut self, playing: bool) {
            self.app.world_mut().resource_mut::<crate::terceira::Chase>().active = playing;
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
        fn gestures(&mut self) -> Vec<bool> {
            let world = self.app.world_mut();
            let player = world.query::<&Actor>().single(world).unwrap().player.unwrap();
            let playing = world.get::<AnimationPlayer>(player).unwrap();
            let clips = &world.resource::<Cast>().ready[&Role::Player].clips;
            gestos::CLIPS.iter().map(|(name, _)| playing.animation(clips[*name].0).is_some()).collect()
        }

        fn arms(&mut self) -> (u64, u64) {
            let used = gestos::CLIPS.into_iter().zip(self.gestures()).take(gestos::OVER_STEPS);
            let used = used.filter(|(_, plays)| *plays).fold(0, |mask, ((_, groups), _)| mask | groups);
            let world = self.app.world_mut();
            let graph = world.resource::<Assets<AnimationGraph>>().get(&self.graph).unwrap();
            (graph.get(self.walk).unwrap().mask, used)
        }
    }

    /// As animações do vilão que tocam agora, com o peso de cada uma.
    fn shown(stage: &mut Stage) -> Vec<(String, f32)> {
        let world = stage.app.world_mut();
        let player = world.query::<&Actor>().single(world).unwrap().player.unwrap();
        let clips = &world.resource::<Cast>().ready[&Role::Manager].clips;
        let playing = world.get::<AnimationPlayer>(player).unwrap();
        let mut all: Vec<_> = clips
            .iter()
            .filter_map(|(name, (node, _))| playing.animation(*node).map(|animation| (name.clone(), animation.weight())))
            .collect();
        all.sort_by(|a, b| a.0.cmp(&b.0));
        all
    }

    #[test]
    fn one_pose_gives_way_to_the_next_and_the_blow_comes_at_once() {
        let mut stage = Stage::of(Role::Manager, [IDLE, "andando", "correndo", "abaixando", "ferido"].into_iter());
        let take = |stage: &mut Stage, stance: Stance| {
            let o = stage.office();
            o.arrived = true;
            o.villain.active = true;
            o.villain.pose.stance = stance;
            o.villain.pose.moving = true;
        };
        let step = |stage: &mut Stage| {
            stage.app.world_mut().resource_mut::<Time<Real>>().advance_by(std::time::Duration::from_millis(100));
            stage.app.update()
        };
        take(&mut stage, Stance::Walk);
        stage.look(false);
        assert_eq!(shown(&mut stage), [("andando".to_string(), 1.0)]);
        take(&mut stage, Stance::Stoop);
        step(&mut stage);
        let both = shown(&mut stage);
        assert_eq!(both.len(), 2, "{both:?}");
        assert!((both[0].1 + both[1].1 - 1.0).abs() < 1e-4 && both[0].1 > 0.0 && both[1].1 > both[0].1, "{both:?}");
        for _ in 0..4 {
            step(&mut stage)
        }
        assert_eq!(shown(&mut stage), [("abaixando".to_string(), 1.0)]);
        // O tranco de um tiro não espera, nem no meio de uma troca.
        take(&mut stage, Stance::Chase);
        step(&mut stage);
        take(&mut stage, Stance::Hurt);
        step(&mut stage);
        assert_eq!(shown(&mut stage), [("ferido".to_string(), 1.0)])
    }

    type State = (&'static str, fn(&mut jogo::Office), fn(&mut jogo::Office));

    #[test]
    fn leaving_the_night_in_any_state_leaves_no_arm_behind() {
        let states: [State; 7] = [
            (
                "lanterna",
                |o| {
                    o.player.battery.toggle();
                },
                |o| o.player.battery.turn_off(),
            ),
            ("celular", |o| o.player.handset = jogo::Handset::held(1.0), |o| o.player.handset = jogo::Handset::default()),
            ("curativo", |o| o.pack.wrapping = 1.0, |o| o.pack.wrapping = 0.0),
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
            // Sai da partida no meio do gesto e volta com ele, ou já sem ele.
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
                assert!(!stage.gestures().contains(&true), "{name}, depois");
            }
        }
    }

    #[test]
    fn changing_clips_leaves_only_the_new_one_playing() {
        let (walk, grip) = (AnimationNodeIndex::new(1), AnimationNodeIndex::new(2));
        let mut player = AnimationPlayer::default();
        let playing = |player: &AnimationPlayer| player.playing_animations().map(|(node, _)| *node).collect::<Vec<_>>();
        show_only(&mut player, walk, None).pause();
        show_only(&mut player, grip, None).pause();
        assert_eq!(playing(&player), [grip]);
        // Numa troca aos poucos, a de antes fica, e a que ela substituía não.
        let stare = AnimationNodeIndex::new(3);
        show_only(&mut player, walk, Some(grip)).pause();
        show_only(&mut player, stare, Some(walk)).pause();
        let mut both = playing(&player);
        both.sort();
        assert_eq!(both, [walk, stare])
    }

    #[test]
    fn a_struggle_is_played_once_and_stays_in_its_last_pose() {
        assert_eq!(held_at(0.0, 1.5), 0.0);
        assert_eq!(held_at(0.55, 1.5), 0.5);
        assert!(held_at(9.0, 1.5) < 1.5 && held_at(9.0, 1.5) > 1.49)
    }

    /// A lanterna dobra a cada passo que ele dá: de perto a pele escurece, de longe é a do arquivo.
    #[test]
    fn his_skin_darkens_only_up_close_and_never_goes_black() {
        assert!(paleness(PALE_FROM) == 1.0 && paleness(12.0) == 1.0);
        assert!(paleness(2.0) < 0.5 && paleness(0.0) >= PALE_LEAST && paleness(1.0) <= paleness(2.0))
    }

    /// A garra chega no instante em que a regra acerta, em cada corpo, e o aviso emenda no golpe sem salto.
    #[test]
    fn criaturas_a_garra_chega_quando_a_regra_acerta() {
        use jogo::ClothAct::{Raises, Strikes};
        let seconds = |clip: &str| if clip == "erguendo" { 0.93 } else { 1.3 };
        for (role, lands) in [(Role::Glitch, 0.13), (Role::Daemon, 0.9)] {
            let (clip, second) = clip_of_act(role, Raises, 0.9999, seconds);
            assert!(clip == "golpeando" && (second.unwrap() - lands).abs() < 0.01);
            assert_eq!(clip_of_act(role, Strikes, 0.0, seconds), ("golpeando", Some(lands)))
        }
        assert_eq!(clip_of_act(Role::Glitch, Raises, 0.0, seconds), ("erguendo", Some(0.0)));
        assert!(clip_of_act(Role::Glitch, Raises, 0.8, seconds).0 == "erguendo")
    }
}
