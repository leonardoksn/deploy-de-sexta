//! Os personagens feitos no Blender, de `modelos/*.glb`, nas mesmas cenas e câmeras dos corpos do jogo.
//!
//! O jogo não sabe deles: esta parte tira de cena o corpo de hoje e diz ao Bevy quem pôr no lugar.
//!
//!   sala-bevy modelos <pasta>        fotos, `<cena>-atual.png` e `<cena>-novo.png`
//!   sala-bevy modelos-video <pasta>  `atual.mp4`, `novo.mp4` e `movimentos.mp4`
//!   sala-bevy modelos-medir <pasta>  tempo por quadro e memória, com cada corpo

use crate::gfx::rl::{self, Image as Picture};
use crate::prelude::*;
use bevy::animation::graph::{AnimationGraph, AnimationGraphHandle, AnimationNodeIndex};
use bevy::app::SubApps;
use bevy::asset::{AssetServer, Assets, Handle, LoadState};
use bevy::camera::visibility::NoFrustumCulling;
use bevy::ecs::{prelude as ecs, system::SystemState};
use bevy::gltf::Gltf;
use bevy::light::NotShadowCaster;
use bevy::platform::collections::HashMap;
use bevy::prelude::{
    AnimationPlayer, Children, Color, Entity, Image, PointLight, LinearRgba, MeshMaterial3d, Name, Quat, StandardMaterial,
    Transform as Place, Visibility, World, WorldAssetRoot,
};
use std::io::Write;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;
use std::time::Instant;

/// Onde estão os arquivos, se `SALA_MODELOS` não disser outro lugar.
pub fn folder() -> String {
    std::env::var("SALA_MODELOS").unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/modelos").into())
}

/// Alguém em cena em um quadro.
#[derive(Clone, PartialEq)]
pub struct Person {
    pub who: &'static str,
    pub at: Vec3,
    /// Em graus; com zero, olha para -Z.
    pub yaw: f32,
    /// Movimento, em que parte da volta está, e quanto vale na mistura.
    pub clips: Vec<(&'static str, f32, f32)>,
}

static PEOPLE: Mutex<Vec<Person>> = Mutex::new(Vec::new());

fn set_people(people: Vec<Person>) {
    *PEOPLE.lock().expect("ninguém falha com a lista na mão") = people
}

fn people() -> Vec<Person> {
    PEOPLE.lock().expect("ninguém falha com a lista na mão").clone()
}

/// A luz das fotos daqui, igual para os corpos de hoje e os novos: quanto da lanterna chega, e onde fica uma
/// luminária acrescentada à frente de quem posa. De perto, a lanterna da sala queima qualquer corpo.
#[derive(Clone, Copy)]
struct Studio {
    torch: f32,
    lamp: Option<Vec3>,
}

static STUDIO: Mutex<Studio> = Mutex::new(Studio { torch: 1.0, lamp: None });
const DIM_TORCH: f32 = 0.30;

fn studio() -> Studio {
    *STUDIO.lock().expect("ninguém falha com a luz na mão")
}

fn set_studio(lamp: Option<Vec3>) {
    *STUDIO.lock().expect("ninguém falha com a luz na mão") = Studio { torch: DIM_TORCH, lamp }
}

pub fn torch_share() -> f32 {
    studio().torch
}

#[derive(ecs::Component)]
struct StudioLamp;

fn light_up(world: &mut World) {
    let old: Vec<Entity> = world.query_filtered::<ecs::Entity, ecs::With<StudioLamp>>().iter(world).collect();
    let Some(at) = studio().lamp else {
        old.into_iter().for_each(|e| {
            world.despawn(e);
        });
        return;
    };
    let place = Place::from_xyz(at.x, at.y, at.z);
    if let Some(lamp) = old.first() {
        world.entity_mut(*lamp).insert(place);
        return;
    }
    let light = PointLight {
        color: Color::linear_rgb(1.0, 0.93, 0.82),
        intensity: 75.0,
        range: 7.0,
        radius: 0.12,
        shadow_maps_enabled: true,
        contact_shadows_enabled: true,
        soft_shadows_enabled: true,
        ..Default::default()
    };
    world.spawn((light, place, StudioLamp));
}

/// Um arquivo aberto e a pessoa dele, que fica guardada fora de cena quando não aparece.
struct Actor {
    file: Handle<Gltf>,
    root: Option<Entity>,
    player: Option<Entity>,
    clips: HashMap<Box<str>, (AnimationNodeIndex, f32)>,
}

#[derive(ecs::Resource, Default)]
pub struct Cast(HashMap<&'static str, Actor>);

/// Abre os arquivos de quem entra neste quadro e espera, com o Bevy andando, até estarem prontos.
pub fn prepare(apps: &mut SubApps) {
    let wanted = people();
    let started = Instant::now();
    while !wanted.iter().all(|p| ready(apps.main.world_mut(), p.who)) {
        assert!(started.elapsed().as_secs() < 60, "um modelo não abriu em um minuto");
        apps.update();
        std::thread::sleep(std::time::Duration::from_millis(2))
    }
}

fn ready(world: &mut World, who: &'static str) -> bool {
    let mut cast = std::mem::take(&mut *world.resource_mut::<Cast>());
    let actor = cast.0.entry(who).or_insert_with(|| Actor {
        file: world.resource::<AssetServer>().load(format!("{who}.glb")),
        root: None,
        player: None,
        clips: HashMap::default(),
    });
    let done = actor.player.is_some() || raise(world, who, actor);
    *world.resource_mut::<Cast>() = cast;
    done
}

/// Põe a pessoa no mundo quando o arquivo termina de abrir. Verdadeiro quando ela já pode se mexer.
fn raise(world: &mut World, who: &str, actor: &mut Actor) -> bool {
    let server = world.resource::<AssetServer>();
    if let LoadState::Failed(why) = server.load_state(&actor.file) {
        panic!("{who}.glb não abriu: {why}")
    }
    if !server.is_loaded_with_dependencies(&actor.file) {
        return false;
    }
    let Some(gltf) = world.resource::<Assets<Gltf>>().get(&actor.file) else { return false };
    let (scene, animations) = (gltf.scenes[0].clone(), gltf.named_animations.clone());
    let root = *actor.root.get_or_insert_with(|| world.spawn((WorldAssetRoot(scene), Place::IDENTITY, Visibility::Hidden)).id());
    let mut state = SystemState::<(
        ecs::Query<&Children>,
        ecs::Query<ecs::Entity, ecs::With<AnimationPlayer>>,
        ecs::Query<(&MeshMaterial3d<StandardMaterial>, &Name)>,
    )>::new(world);
    let (children, players, dressed) = state.get(world).expect("são só consultas");
    let all: Vec<Entity> = children.iter_descendants(root).collect();
    let Some(player) = all.iter().copied().find(|e| players.contains(*e)) else { return false };
    let parts: Vec<(Entity, Handle<StandardMaterial>)> =
        all.iter().filter_map(|e| dressed.get(*e).ok().map(|(m, _)| (*e, m.0.clone()))).collect();
    let mut graph = AnimationGraph::new();
    for (name, clip) in animations {
        let long = world.resource::<Assets<bevy::prelude::AnimationClip>>().get(&clip).map_or(1.0, |c| c.duration());
        actor.clips.insert(name, (graph.add_clip(clip, 1.0, graph.root), long));
    }
    let graph = world.resource_mut::<Assets<AnimationGraph>>().add(graph);
    world.entity_mut(player).insert(AnimationGraphHandle(graph));
    for (part, material) in parts {
        // A caixa da malha é a da pose de repouso: um braço esticado sairia dela.
        world.entity_mut(part).insert(NoFrustumCulling);
        dress(world, part, &material);
    }
    actor.player = Some(player);
    true
}

/// O que o arquivo não diz: as cópias menores de cada figura, e a luz da tela na medida desta sala.
fn dress(world: &mut World, part: Entity, handle: &Handle<StandardMaterial>) {
    let mut pictures = Vec::new();
    let mut is_thin = false;
    if let Some(mut m) = world.resource_mut::<Assets<StandardMaterial>>().get_mut(handle) {
        is_thin = matches!(m.alpha_mode, bevy::prelude::AlphaMode::Blend);
        if m.emissive != LinearRgba::BLACK {
            m.emissive = LinearRgba::rgb(0.55, 0.55, 0.55)
        }
        // A pele e o pano refletem menos do que o padrão, que é o do plástico.
        m.reflectance = if m.perceptual_roughness < 0.2 { 0.55 } else { 0.38 };
        pictures.extend([&m.base_color_texture, &m.normal_map_texture, &m.metallic_roughness_texture, &m.emissive_texture].map(Clone::clone))
    }
    // As pontas dos fios são finas demais para a sombra.
    if is_thin {
        world.entity_mut(part).insert(NotShadowCaster);
    }
    let mut images = world.resource_mut::<Assets<Image>>();
    for handle in pictures.into_iter().flatten() {
        let Some(image) = images.get(&handle).filter(|i| i.texture_descriptor.mip_level_count == 1) else { continue };
        let Some(data) = &image.data else { continue };
        let (wide, high) = (image.width() as usize, image.height() as usize);
        if data.len() != wide * high * 4 || !wide.is_power_of_two() || !high.is_power_of_two() {
            continue;
        }
        let made = crate::materiais::with_mips(data.as_chunks::<4>().0.to_vec(), (wide, high), image.texture_descriptor.format);
        let _ = images.insert(&handle, made);
    }
}

/// Cada um no lugar e na pose deste quadro; quem não entra fica escondido.
pub fn show(world: &mut World) {
    light_up(world);
    let shown = people();
    let cast = std::mem::take(&mut *world.resource_mut::<Cast>());
    for (who, actor) in &cast.0 {
        let (Some(root), Some(player)) = (actor.root, actor.player) else { continue };
        let Some(person) = shown.iter().find(|p| p.who == *who) else {
            world.entity_mut(root).insert(Visibility::Hidden);
            continue;
        };
        let place = Place::from_xyz(person.at.x, person.at.y, person.at.z)
            .with_rotation(Quat::from_rotation_y(person.yaw.to_radians()));
        world.entity_mut(root).insert((place, Visibility::Inherited));
        let mut entity = world.entity_mut(player);
        let Some(mut animation) = entity.get_mut::<AnimationPlayer>() else { continue };
        animation.stop_all();
        for (name, turn, weight) in &person.clips {
            let (node, long) = actor.clips.get(*name).unwrap_or_else(|| panic!("{who}.glb não tem o movimento {name}"));
            animation.play(*node).set_seek_time(turn.rem_euclid(1.0) * long).set_weight(*weight).pause();
        }
    }
    *world.resource_mut::<Cast>() = cast
}

/// O tamanho das fotos: o mesmo das outras da sala.
const WINDOW: (i32, i32) = (960, 720);

/// O jogador em um lugar, olhando para um ponto, com ou sem lanterna e com os setores de luz pedidos.
fn stand(game: &mut Game, at: Vec3, look: Vec3, torch: bool, fused: &[usize]) {
    let s = &mut game.session;
    s.start_attempt();
    let o = &mut s.office;
    for i in fused {
        o.breakers[*i].is_powered = true
    }
    o.player.at = at;
    if torch {
        o.player.battery.toggle();
    }
    for _ in 0..31 {
        let controls = Bot::look_at(o, look);
        o.tick(TICK, controls);
        o.player.at = at
    }
    o.player.flicker = 1.0;
    s.hud = Hud::default()
}

/// Um trigésimo de segundo.
fn tick(game: &mut Game, at: Vec3, look: Vec3) {
    let o = &mut game.session.office;
    for _ in 0..2 {
        o.player.at = at;
        let controls = Bot::look_at(o, look);
        o.tick(TICK, controls)
    }
    o.player.at = at
}

fn picture(game: &mut Game) -> Option<Picture> {
    let camera = game.camera();
    game.renderer.draw(&game.session.office, camera, 0.0);
    let window = *game.sampled.get_or_insert_with(|| rl::render_texture(WINDOW.0, WINDOW.1));
    Picture::from_render(window)
}

/// Daniel com o corpo de hoje ou com um dos novos.
fn put_daniel(game: &mut Game, new: Option<&'static str>, pose: Pose, clips: Vec<(&'static str, f32, f32)>) {
    let o = &mut game.session.office;
    o.daniel.pose = pose;
    o.arrived = new.is_none();
    set_people(new.map(|who| Person { who, at: pose.at, yaw: pose.yaw.to_degrees(), clips }).into_iter().collect())
}

/// Michel no lugar dele na sala de reunião.
fn put_michel(game: &mut Game, is_new: bool, clips: Vec<(&'static str, f32, f32)>) {
    let o = &mut game.session.office;
    o.arrived = false;
    o.coworkers[Who::Meeting.index()].is_here = !is_new;
    let stand = coworker_stand(Who::Meeting);
    let him = Person { who: "michel", at: stand.at, yaw: stand.yaw, clips };
    set_people(if is_new { vec![him] } else { Vec::new() })
}

const EVERY_SECTOR: [usize; 8] = [0, 1, 2, 3, 4, 5, 6, 7];

pub fn photos(game: &mut Game, folder: &Path) -> bool {
    let mut all_saved = std::fs::create_dir_all(folder).is_ok();
    let mut save = |game: &mut Game, name: String| {
        let path = folder.join(format!("{name}.png"));
        let saved = picture(game).is_some_and(|p| p.save(&path));
        eprintln!("{}: salvo = {saved}", path.display());
        all_saved &= saved
    };
    let him = v3(7.46, 0.0, -26.5);
    // Cena, de onde se olha, para onde, lanterna, e se as luminárias estão ligadas.
    let near = ("perto", v3(7.38, 0.0, -27.14), v3(7.45, 1.62, -26.6), false, true);
    let middle = ("media", v3(7.15, 0.0, -29.5), v3(7.44, 1.0, -26.6), false, true);
    let torch = ("lanterna", v3(7.4, 0.0, -28.35), v3(7.42, 1.52, -26.6), true, false);
    for (scene, at, look, is_torch, is_lit) in [near, middle, torch] {
        for (name, new) in [("atual", None), ("novo", Some("daniel")), ("novo-monstro", Some("monstro"))] {
            // De perto, a câmera fica no mesmo lugar e se vira para o rosto de cada um.
            let up = if scene == "perto" && new != Some("daniel") { v3(0.0, 0.24, 0.0) } else { Vec3::ZERO };
            stand(game, at, look.add(up), is_torch, if is_lit { &EVERY_SECTOR } else { &[] });
            // De perto parado, e nas outras andando.
            let is_still = scene == "perto";
            let pose = Pose { at: him, yaw: radians(4.0), stance: Stance::Walk, stride: 0.4, moving: !is_still };
            set_studio((!is_torch).then_some(v3(6.8, 2.2, -28.0)));
            put_daniel(game, new, pose, vec![if is_still { ("parado", 0.1, 1.0) } else { ("andando", 0.2, 1.0) }]);
            save(game, format!("daniel-{scene}-{name}"))
        }
    }
    // O rosto a um palmo, só dos novos: no corpo de hoje, esta câmera fica dentro da boca.
    for (who, high) in [("daniel", 1.625), ("monstro", 1.80)] {
        stand(game, v3(7.33, 0.0, -26.97), v3(7.45, high, -26.6), false, &EVERY_SECTOR);
        set_studio(Some(v3(6.8, 2.1, -27.8)));
        let pose = Pose { at: him, yaw: radians(4.0), stance: Stance::Walk, stride: 0.0, moving: false };
        put_daniel(game, Some(who), pose, vec![("parado", 0.1, 1.0)]);
        save(game, format!("rosto-{who}-novo"))
    }
    set_studio(None);
    for (name, new) in [("atual", None), ("novo-monstro", Some("monstro"))] {
        stand(game, v3(7.5, 0.0, -29.3), v3(7.5, 1.0, -26.6), true, &[]);
        let pose = Pose { at: v3(7.5, 0.0, -26.6), yaw: 0.0, stance: Stance::Chase, stride: 0.5, moving: true };
        put_daniel(game, new, pose, vec![("correndo", 0.25, 1.0)]);
        save(game, format!("daniel-corre-{name}"));
        stand(game, v3(7.5, 0.0, -27.55), v3(7.4, 1.7, -26.6), true, &[]);
        let pose = Pose { at: v3(7.5, 0.0, -26.6), yaw: 0.0, stance: Stance::Reach, stride: 0.0, moving: false };
        put_daniel(game, new, pose, vec![("agarrando", 0.2, 1.0)]);
        save(game, format!("daniel-agarra-{name}"))
    }
    let place = coworker_stand(Who::Meeting);
    for (scene, at, high, is_torch, is_lit) in [
        ("perto", v3(-0.12, 0.0, -0.56), 1.72, false, true),
        ("rosto", v3(-0.10, 0.0, -0.40), 1.745, false, true),
        ("media", v3(-0.5, 0.0, -1.95), 1.0, false, true),
        ("lanterna", v3(-0.32, 0.0, -1.12), 1.46, true, false),
    ] {
        for (name, is_new) in [("atual", false), ("novo", true)] {
            let look = place.at.add(v3(0.0, high, 0.0));
            stand(game, place.point(at), look, is_torch, if is_lit { &EVERY_SECTOR } else { &[] });
            set_studio((!is_torch).then_some(place.point(v3(0.75, 2.45, -1.3))));
            put_michel(game, is_new, vec![("parado", 0.1, 1.0)]);
            save(game, format!("michel-{scene}-{name}"))
        }
    }
    // As fases de uma volta, com os três lado a lado.
    for (clip, name) in [("parado", "parado"), ("andando", "andando"), ("correndo", "correndo")] {
        for k in 0..4 {
            stand(game, v3(5.35, 0.0, -28.9), v3(7.9, 0.95, -28.9), false, &EVERY_SECTOR);
            game.session.office.arrived = false;
            set_studio(Some(v3(5.6, 2.45, -28.3)));
            let trio = [("daniel", -1.0), ("monstro", 0.0), ("michel", 1.0)];
            let one = |(who, aside): (&'static str, f32)| {
                let clips = vec![(clip, k as f32 / 4.0, 1.0)];
                Person { who, at: v3(7.9, 0.0, -28.9 + aside), yaw: 50.0, clips }
            };
            set_people(trio.map(one).to_vec());
            save(game, format!("movimento-{name}-{k}"))
        }
    }
    set_people(Vec::new());
    all_saved
}

fn film(path: &Path) -> Option<Child> {
    let size = format!("{}x{}", WINDOW.0, WINDOW.1);
    let input = ["-v", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgba", "-s", &size, "-r", "30", "-i", "-"];
    let output = ["-c:v", "libx264", "-preset", "medium", "-crf", "19", "-pix_fmt", "yuv420p", "-movflags", "+faststart"];
    Command::new("ffmpeg").args(input).args(output).arg(path).stdin(Stdio::piped()).spawn().ok()
}

fn soft(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn videos(game: &mut Game, folder: &Path) -> bool {
    let mut is_whole = std::fs::create_dir_all(folder).is_ok();
    for (name, is_new) in [("atual", false), ("novo", true)] {
        is_whole &= record(&folder.join(format!("{name}.mp4")), |take| {
            corridor(game, is_new, take);
            around_michel(game, is_new, take)
        })
    }
    is_whole &= record(&folder.join("movimentos.mp4"), |take| side_by_side(game, take));
    set_people(Vec::new());
    is_whole
}

fn record(path: &Path, act: impl FnOnce(&mut dyn FnMut(&mut Game))) -> bool {
    let Some(mut writer) = film(path) else {
        eprintln!("o vídeo precisa do ffmpeg");
        return false;
    };
    let Some(mut into) = writer.stdin.take() else { return false };
    let mut is_whole = true;
    act(&mut |game| is_whole &= picture(game).is_some_and(|i| into.write_all(i.pixels().as_flattened()).is_ok()));
    drop(into);
    is_whole && writer.wait().is_ok_and(|end| end.success())
}

/// O mesmo corredor do vídeo da amostra C: ele vem, corre, e chega.
fn corridor(game: &mut Game, is_new: bool, take: &mut dyn FnMut(&mut Game)) {
    let eye = v3(7.4, 0.0, -31.0);
    stand(game, eye, v3(7.42, 1.45, -20.0), true, &[1]);
    set_studio(None);
    let (mut z, mut stride, mut run) = (-19.5_f32, 0.0_f32, 0.0_f32);
    let mut since = 0.0;
    for frame in 0..175 {
        let time = frame as f32 / 30.0;
        let arrived = z <= -29.65;
        let speed = if arrived { 0.0 } else { 1.35 + 2.25 * soft(1.9, 2.3, time) };
        z = (z - speed / 30.0).max(-29.65);
        stride += speed / 30.0 / if speed > 2.0 { 1.0 } else { 0.62 };
        run = if arrived { run } else { soft(1.9, 2.3, time) };
        since += if arrived { 1.0 / 30.0 } else { 0.0 };
        let stance = if arrived {
            Stance::Reach
        } else if speed > 2.0 {
            Stance::Chase
        } else {
            Stance::Walk
        };
        let him = v3(7.45 + 0.12 * (z * 0.8).sin(), 0.0, z);
        let back = ((time - 2.4) * 0.35).clamp(0.0, 0.5);
        tick(game, v3(eye.x, 0.0, eye.z - back), him.add(v3(0.0, 1.5, 0.0)));
        let pose = Pose { at: him, yaw: 0.0, stance, stride, moving: !arrived };
        let (step, held) = (stride * 0.5, soft(0.0, 0.25, since));
        let clips = [("andando", step, (1.0 - run) * (1.0 - held)), ("correndo", step, run * (1.0 - held)), ("agarrando", since / 1.2, held)];
        put_daniel(game, is_new.then_some("monstro"), pose, clips.into_iter().filter(|c| c.2 > 0.0).collect());
        take(game)
    }
}

/// Uma volta curta em torno de Michel, com a luz acesa e depois com a lanterna.
fn around_michel(game: &mut Game, is_new: bool, take: &mut dyn FnMut(&mut Game)) {
    let place = coworker_stand(Who::Meeting);
    for (is_torch, count) in [(false, 80), (true, 60)] {
        let eye = |t: f32| {
            let turn = -0.75 + 1.3 * t;
            place.point(v3(turn.sin() * 1.25, 0.0, -turn.cos() * (1.75 - 0.6 * t)))
        };
        let look = place.at.add(v3(0.0, 1.45, 0.0));
        stand(game, eye(0.0), look, is_torch, if is_torch { &[] } else { &EVERY_SECTOR });
        for frame in 0..count {
            let t = frame as f32 / count as f32;
            set_studio((!is_torch).then_some(place.point(v3(0.75, 2.45, -1.3))));
            tick(game, eye(t), look);
            put_michel(game, is_new, vec![("parado", frame as f32 / 120.0, 1.0)]);
            take(game)
        }
    }
}

/// Daniel antes de virar monstro e Michel, andando e correndo pelo corredor aceso.
fn side_by_side(game: &mut Game, take: &mut dyn FnMut(&mut Game)) {
    for (who, metres, speed) in [("daniel", 1.24, 1.13), ("michel", 1.24, 1.13), ("daniel", 2.0, 2.78), ("michel", 2.0, 2.78)] {
        let clip = if metres > 1.5 { "correndo" } else { "andando" };
        let count = if metres > 1.5 { 60 } else { 90 };
        let start = v3(7.6, 0.0, -24.5);
        let eye = |z: f32| v3(6.35, 0.0, z - 2.1);
        stand(game, eye(start.z), start.add(v3(0.0, 1.05, 0.0)), false, &EVERY_SECTOR);
        for frame in 0..count {
            let walked = speed * frame as f32 / 30.0;
            let at = v3(start.x, 0.0, start.z - walked);
            // Quem olha anda junto, um pouco mais devagar.
            tick(game, eye(start.z - walked * 0.86), at.add(v3(0.0, 1.05, 0.0)));
            set_studio(Some(at.add(v3(-0.9, 2.45, -1.3))));
            game.session.office.arrived = false;
            set_people(vec![Person { who, at, yaw: 0.0, clips: vec![(clip, walked / metres, 1.0)] }]);
            take(game)
        }
    }
}

fn memory(line: &str) -> f64 {
    let all = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let found = all.lines().find_map(|l| l.strip_prefix(line)).unwrap_or("");
    found.split_whitespace().find_map(|n| n.parse::<f64>().ok()).unwrap_or(0.0) / 1024.0
}

/// O mesmo quadro muitas vezes, com cada corpo: a mediana do tempo e a memória.
pub fn measure(game: &mut Game) -> bool {
    for new in [None, Some("monstro"), None, Some("monstro")] {
        stand(game, v3(7.4, 0.0, -28.35), v3(7.42, 1.52, -26.6), true, &[1]);
        let mut times = Vec::new();
        for frame in 0..260 {
            let stride = frame as f32 / 20.0;
            let pose = Pose { at: v3(7.46, 0.0, -26.5), yaw: 0.0, stance: Stance::Walk, stride, moving: true };
            put_daniel(game, new, pose, vec![("andando", stride * 0.5, 1.0)]);
            let camera = game.camera();
            let began = Instant::now();
            game.renderer.draw(&game.session.office, camera, 0.0);
            rl::show();
            if frame >= 60 {
                times.push(began.elapsed().as_secs_f64() * 1000.0)
            }
        }
        times.sort_by(f64::total_cmp);
        eprintln!(
            "{}: {:.2} ms por quadro na mediana, {:.2} ms no pior de cem; {:.0} MB em uso",
            new.unwrap_or("corpo atual"),
            times[times.len() / 2],
            times[times.len() * 99 / 100],
            memory("VmRSS:")
        )
    }
    set_people(Vec::new());
    true
}
