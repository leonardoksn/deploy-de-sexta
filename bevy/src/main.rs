//! Deploy de Sexta no Bevy.
//!
//!   deploy-de-sexta-bevy                          joga
//!   deploy-de-sexta-bevy mercado                  joga já no segundo ato, no mercado: só para testar
//!   deploy-de-sexta-bevy treino                   a sala de treino de combate, sem história e sem gravar nada
//!   deploy-de-sexta-bevy print <arquivo>          abre o `.save` de um print do F12, pausado, sem gravar a partida
//!   deploy-de-sexta-bevy robo [semente]           um robô joga a noite inteira em uma janela, até o fim dela
//!   deploy-de-sexta-bevy janela <cena> <segundos> joga sozinho em uma janela e diz a velocidade
//!   deploy-de-sexta-bevy fotos [pasta] [nomes]    uma foto de cada situação, sem janela
//!   deploy-de-sexta-bevy fotos --lista [nomes]    os nomes das fotos, sem desenhar
//!   deploy-de-sexta-bevy fotos --ajuda            as variáveis `DEPLOY_*` das fotos
//!   deploy-de-sexta-bevy fotos --print <arquivo> [pasta]  a foto do que o `.save` de um print guarda
//!   deploy-de-sexta-bevy medir <cena> <segundos>  uma cena sem janela, na velocidade que der
//!   deploy-de-sexta-bevy planta [arquivo]         o andar construído, visto de cima, para comparar com o aprovado
//!   deploy-de-sexta-bevy percurso                 uma volta pelo andar, passo a passo
//!
//! `DEPLOY_ATO=treino` põe as fotos e as medições na sala de treino.
//! `DEPLOY_ATO=2` põe qualquer um deles no mercado, menos o robô. `DEPLOY_TELA=1920x1080` muda o tamanho das imagens sem janela. As regras são as de `../rust`, sem cópia:
//! veja `nucleo/`. Um `nomes.cfg` ao lado do programa muda os nomes, e um `modelos/vilao.glb`, o corpo.

#![cfg_attr(windows, windows_subsystem = "windows")]
// Os sistemas do Bevy dizem do que precisam pelos argumentos e pelos tipos deles.
#![allow(clippy::too_many_arguments, clippy::type_complexity)]

mod alcance;
mod andar;
mod ar;
mod camera;
mod contas;
mod controle;
#[cfg(test)]
mod controle_testes;
mod entrada;
mod estoque;
mod etapas;
mod facho;
mod fisica;
mod fotos;
mod gestos;
mod interface;
mod luzes;
mod materiais;
mod mercado;
mod olhar;
mod partida;
#[cfg(test)]
mod partida_testes;
mod passos;
mod perigo;
mod personagens;
mod planos;
mod planos_mercado;
mod porta;
mod print;
mod retro;
mod ritmo;
mod robo;
mod som;
mod terceira;
mod vitrine;

use bevy::app::AppExit;
use bevy::light::{DirectionalLightShadowMap, PointLightShadowMap};
use bevy::log::LogPlugin;
use bevy::pbr::DefaultOpaqueRendererMethod;
use bevy::prelude::*;
use bevy::render::settings::{RenderCreation, WgpuFeatures, WgpuSettings};
use bevy::window::{ExitCondition, PresentMode, WindowResolution};
use bevy::winit::WinitPlugin;
use estoque::Making;
use nucleo::prelude as jogo;
use nucleo::prelude::{Game, Palco, Pilot, Plan, Session};
use partida::{Match, Turn};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// A cor atrás de tudo. `DEPLOY_FUNDO=1` a troca por magenta, para a varredura de fotos achar onde ela aparece.
fn backdrop() -> Color {
    if std::env::var_os("DEPLOY_FUNDO").is_some() { Color::linear_rgb(1.0, 0.0, 1.0) } else { camera::COLD.into() }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |i: usize| args.get(i).map_or("", String::as_str);
    if let Some(text) = names_file() {
        jogo::use_names(&text)
    }
    match arg(0) {
        "" if std::env::var_os("DEPLOY_ROBO").is_none() => play(),
        "" => by_robot(robo::SEED),
        "mercado" => {
            // SAFETY: ainda não há outra linha de execução.
            unsafe { std::env::set_var("DEPLOY_ATO", "2") };
            play()
        }
        "treino" => {
            // SAFETY: ainda não há outra linha de execução.
            unsafe { std::env::set_var("DEPLOY_ATO", "treino") };
            play_training()
        }
        "print" => with_print(arg(1), play_print),
        "robo" => by_robot(arg(1).parse().unwrap_or(robo::SEED)),
        "janela" => watched(arg(1), arg(2).parse().unwrap_or(20.0)),
        "fotos" if arg(1) == "--ajuda" => {
            print!("{PHOTO_HELP}");
            ExitCode::SUCCESS
        }
        "fotos" if arg(1) == "--lista" => listed(args.get(2..).unwrap_or_default()),
        "fotos" if arg(1) == "--print" => {
            with_print(arg(2), |file, path| photo_of_print(file, path, Path::new(if args.len() > 3 { arg(3) } else { "." })))
        }
        "fotos" if arg(1).starts_with("--") => {
            eprintln!("deploy: não conheço \"{}\"; veja fotos --ajuda", arg(1));
            ExitCode::FAILURE
        }
        "fotos" => {
            let folder = PathBuf::from(if args.len() > 1 { arg(1) } else { "." });
            if let Err(why) = std::fs::create_dir_all(&folder) {
                eprintln!("deploy: não consegui criar {}: {why}", folder.display());
                return ExitCode::FAILURE;
            }
            unseen(true, None, |_| {}, |game| game.shots(&folder, args.get(2..).unwrap_or_default()))
        }
        // Só precisa do mundo: nem placa de vídeo.
        "planta" => {
            let to = if args.len() > 1 { arg(1) } else { "planta.png" };
            let drawn = jogo::save_blueprint(&Plan::build(interface::game_font()), Path::new(to));
            if drawn { ExitCode::SUCCESS } else { ExitCode::FAILURE }
        }
        "medir" => unseen(false, None, |_| {}, |game| game.measure(arg(1), 1000, arg(2).parse().unwrap_or(20.0))),
        "percurso" => unseen(
            false,
            None,
            |_| {},
            |game| {
                game.bench();
                true
            },
        ),
        other => {
            eprintln!("deploy: não conheço \"{other}\"; sem nada, abre o jogo");
            ExitCode::FAILURE
        }
    }
}

/// Lê o `.save` de um print; serve também o nome do `.png` ou do `.txt` ao lado dele.
fn with_print(name: &str, then: impl FnOnce(jogo::PrintFile, &Path) -> ExitCode) -> ExitCode {
    let mut path = PathBuf::from(name);
    if path.extension().is_some_and(|end| end == "png" || end == "txt") {
        path.set_extension(jogo::PRINT_SAVE);
    }
    let read = std::fs::read_to_string(&path).map_err(|why| why.to_string());
    match read.and_then(|text| jogo::PrintFile::parse(&text).ok_or("não é o salvamento de um print deste andar".to_string())) {
        Ok(file) => then(file, &path),
        Err(why) => {
            eprintln!("deploy: não abri \"{}\": {why}", path.display());
            ExitCode::FAILURE
        }
    }
}

/// O jogo no momento do print, pausado. Sem `partida::Kept`, nada se grava: nem a partida do dono nem as opções.
fn play_print(file: jogo::PrintFile, _: &Path) -> ExitCode {
    let settings_at = settings_path();
    let first = mercado::first_plan();
    let mut session = Session::new(&first, clock_seed());
    session.settings = kept_settings(settings_at.as_deref());
    file.open(&mut session);
    session.hud.notice = "Print aberto: nada do que se fizer aqui é gravado.".to_string();
    session.hud.notice_left = 6.0;
    session.go(jogo::Screen::Paused);
    let plan = session.plan.clone();
    let mut app = in_window(plan, session, PresentMode::AutoVsync, true);
    app.insert_resource(print::Folder(settings_at.as_deref().map(print::folder_beside)));
    if let Some([yaw, pitch]) = file.seen().own {
        app.world_mut().resource_mut::<terceira::Chase>().own = Some(terceira::Own { yaw, pitch });
    }
    let ended = app.run();
    som::Sound::close();
    if ended == AppExit::Success { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

/// Uma foto só, do print, com a lente e o tamanho dele. `DEPLOY_TELA` e `DEPLOY_GRAFICOS` continuam mandando.
fn photo_of_print(file: jogo::PrintFile, path: &Path, folder: &Path) -> ExitCode {
    if let Err(why) = std::fs::create_dir_all(folder) {
        eprintln!("deploy: não consegui criar {}: {why}", folder.display());
        return ExitCode::FAILURE;
    }
    // Outro nome: na mesma pasta, o print original fica.
    let name = format!("{}-reproducao", path.file_stem().unwrap_or_default().to_string_lossy());
    let seen = file.seen();
    let size = seen.window.map(|[width, height]| UVec2::new(width as u32, height as u32));
    let lens = |studio: &mut fotos::Studio| studio.lens = seen.lens;
    unseen(true, size, lens, |game| {
        file.open(&mut game.session);
        asked_graphics(&mut game.session.settings);
        game.shot_as_it_is(folder, &name)
    })
}

fn folder_of_program() -> PathBuf {
    std::env::current_exe().ok().and_then(|exe| exe.parent().map(Path::to_path_buf)).unwrap_or_default()
}

/// `modelos/` ao lado do programa. Num `cargo run` ela não está lá, e vale a do projeto: sem nenhuma, o jogador some e
/// os corpos são os antigos.
fn models_folder() -> PathBuf {
    let beside = folder_of_program().join("modelos");
    match beside.is_dir() {
        true => beside,
        false => Path::new(env!("CARGO_MANIFEST_DIR")).join("modelos"),
    }
}

/// Os nomes que quem tem o jogo escolheu, se escolheu.
fn names_file() -> Option<String> {
    let path = folder_of_program().join("nomes.cfg");
    match std::fs::read(&path) {
        Ok(file) => Some(jogo::decode_names(&file)),
        Err(why) => {
            if why.kind() != std::io::ErrorKind::NotFound {
                eprintln!("deploy: não consegui ler {}: {why}", path.display())
            }
            None
        }
    }
}

/// Na pasta do Bevy, e não na `deploy-de-sexta-rust` das versões antigas: quem já joga não perde nada.
fn settings_path() -> Option<PathBuf> {
    let official = jogo::settings_path()?;
    Some(official.parent()?.with_file_name("deploy-de-sexta-bevy").join(official.file_name()?))
}

/// `DEPLOY_GRAFICOS=leve`, `baixa`, `media` ou `alta` escolhe a imagem das fotos e das medições;
/// `troca` passa por todas, uma por segundo.
fn asked_graphics(settings: &mut jogo::Settings) {
    let Ok(name) = std::env::var("DEPLOY_GRAFICOS") else { return };
    match jogo::Quality::from_key(&name) {
        Some(quality) => (settings.graphics, settings.quality) = (jogo::Graphics::High, quality),
        None if name == "leve" => settings.graphics = jogo::Graphics::Light,
        None if name == "troca" => {}
        None => eprintln!("deploy: não conheço os gráficos \"{name}\""),
    }
}

/// Outro escritório a cada vez que o jogo abre.
fn clock_seed() -> usize {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    now.map_or(1, |now| now.as_millis() as usize)
}

fn kept_settings(path: Option<&Path>) -> jogo::Settings {
    let saved = path.filter(|path| path.exists()).map(jogo::load_settings);
    saved.unwrap_or_else(|| jogo::Settings { frame_limit: 60, ..jogo::Settings::default() })
}

fn play() -> ExitCode {
    let path = settings_path();
    let settings = kept_settings(path.as_deref());
    let plan = mercado::first_plan();
    let mut session = Session::new(&plan, clock_seed());
    session.settings = settings;
    session.find_saved_game(path.as_deref().map(jogo::save_path).as_deref());
    let mut app = in_window(plan, session, PresentMode::AutoVsync, true);
    app.insert_resource(print::Folder(path.as_deref().map(print::folder_beside)));
    app.insert_resource(partida::Kept(path));
    let ended = app.run();
    som::Sound::close();
    if ended == AppExit::Success { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

/// A sala de treino, já aberta. Como em `play_print`, sem `partida::Kept` nada se grava.
fn play_training() -> ExitCode {
    let plan = mercado::first_plan();
    let mut session = Session::new(&plan, clock_seed());
    session.settings = kept_settings(settings_path().as_deref());
    session.start_attempt();
    let mut app = in_window(plan, session, PresentMode::AutoVsync, true);
    let ended = app.run();
    som::Sound::close();
    if ended == AppExit::Success { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

/// O jogo de verdade, com as preferências de quem o tem, mas sem gravar nada: nem elas, nem a partida.
fn by_robot(seed: usize) -> ExitCode {
    let plan = Plan::build(interface::game_font());
    // Começar a partida passa à semente seguinte.
    let mut session = Session::new(&plan, seed.wrapping_sub(1));
    session.settings = kept_settings(settings_path().as_deref());
    asked_graphics(&mut session.settings);
    session.settings.fullscreen = false;
    let models = models_folder();
    if !models.is_dir() {
        eprintln!("robô: sem a pasta {}, o jogador pode ficar invisível e a medição não vale", models.display())
    }
    let keys = robo::Keys::new(&plan, seed);
    let mut app = in_window(plan, session, PresentMode::AutoVsync, true);
    robo::sit_down(&mut app, keys);
    let ended = app.run();
    som::Sound::close();
    if ended == AppExit::Success { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

fn in_window(plan: Plan, session: Session, present_mode: PresentMode, with_sound: bool) -> App {
    let window = Window {
        title: "Deploy de Sexta".into(),
        name: Some("deploy-de-sexta-bevy".into()),
        resolution: WindowResolution::new(1280, 720),
        mode: entrada::window_mode(session.settings.fullscreen),
        present_mode,
        ..default()
    };
    let mut app = build(plan, session, Some(window));
    app.init_resource::<partida::Kept>()
        .init_resource::<entrada::Entered>()
        .init_resource::<controle::Pad>()
        .insert_non_send(som::Sound::new(with_sound))
        .add_systems(Update, (entrada::read.in_set(Turn::Read), partida::play.in_set(Turn::Play)))
        .add_systems(Update, (terceira::turn_own, terceira::steer).chain().after(Turn::Read).before(Turn::Play))
        .add_systems(Update, entrada::set_window.after(Turn::Play).run_if(robo::is_away))
        .add_systems(Last, (partida::save_on_exit, partida::pace).chain());
    ritmo::watch(&mut app);
    app
}

/// A janela em que um robô joga, para medir.
struct Stage;

impl Palco for Stage {
    fn draw(&mut self, _: &mut Session) -> usize {
        0
    }

    fn run(&mut self, session: &mut Session, pilot: &mut Pilot) {
        let plan = mercado::first_plan();
        let mut own = Session::new(&plan, 7);
        std::mem::swap(&mut own, session);
        asked_graphics(&mut own.settings);
        own.settings.fullscreen = std::env::var_os("DEPLOY_JANELA").is_none();
        let mut app = in_window(plan, own, PresentMode::AutoNoVsync, false);
        // SAFETY: o `App` acaba nesta função, e o piloto é emprestado por mais tempo do que ela.
        app.insert_non_send(unsafe { partida::Robot::lent(pilot) });
        app.run();
    }
}

fn watched(scene: &str, seconds: f32) -> ExitCode {
    let mut game = Game::new(&mercado::first_plan(), 7, Box::new(Stage));
    if game.measure(scene, 1000, seconds) { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

fn unseen(
    still: bool,
    usual_size: Option<UVec2>,
    prepare: impl FnOnce(&mut fotos::Studio),
    what: impl FnOnce(&mut Game) -> bool,
) -> ExitCode {
    let size = std::env::var("DEPLOY_TELA").ok().and_then(|text| {
        let (width, height) = text.split_once('x')?;
        Some(UVec2::new(width.parse().ok()?, height.parse().ok()?))
    });
    let plan = mercado::first_plan();
    let mut session = Session::new(&plan, 7);
    // Já na abertura: quem passa dos altos aos leves fica com a névoa deles, que o Bevy não tira do desenho.
    asked_graphics(&mut session.settings);
    let again = mercado::first_plan();
    let size = size.or(usual_size).unwrap_or(UVec2::new(1280, 720));
    let mut studio = fotos::Studio::open(build(plan, session, None), size, still);
    prepare(&mut studio);
    let mut game = Game::new(&again, 7, Box::new(studio));
    game.session.offers_retro = true;
    asked_graphics(&mut game.session.settings);
    if what(&mut game) { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

/// Sem placa de vídeo: a lista das fotos só precisa da simulação.
struct Blind;

impl Palco for Blind {
    fn draw(&mut self, _: &mut Session) -> usize {
        0
    }

    fn run(&mut self, _: &mut Session, _: &mut Pilot) {}
}

fn listed(wanted: &[String]) -> ExitCode {
    let mut game = Game::new(&mercado::first_plan(), 7, Box::new(Blind));
    game.session.offers_retro = true;
    asked_graphics(&mut game.session.settings);
    game.list_shots(wanted);
    ExitCode::SUCCESS
}

const PHOTO_HELP: &str = "\
deploy-de-sexta-bevy fotos [pasta] [nomes]   grava as fotos cujo nome contém um dos nomes (sem nomes, todas)
deploy-de-sexta-bevy fotos --lista [nomes]   só escreve os nomes, sob o grupo de cada um, sem desenhar
deploy-de-sexta-bevy fotos --print <arquivo> [pasta]
                                             a foto do `.save` que o F12 grava, em <pasta>/<nome>-reproducao.png,
                                             com a câmera, o tamanho e os gráficos do print

`escada`, `pisca`, `varredura` e `cintila` só saem se pedidos por um desses nomes.
Os grupos estão em rust/src/game/tools.rs; as cenas, em rust/src/game/shots_*.rs.

Quais fotos e como:
  DEPLOY_ATO=2             as do mercado, no lugar das do escritório
  DEPLOY_FILME=1           em sequência, sem zerar o corpo entre uma e outra: para ver transições (30 por segundo)
  DEPLOY_ATO=treino        as da sala de treino
  DEPLOY_FOTOS=4,9         só essas, pela ordem entre as pedidas, a partir de 1
  DEPLOY_PARTE=1/3         a segunda de cada três (de 0/3 a 2/3), para dividir entre processos; DEPLOY_FOTOS tem precedência
  DEPLOY_TELA=1920x1080    tamanho das imagens (padrão 1280x720)
  DEPLOY_GRAFICOS=alta     leve, baixa, media ou alta
  DEPLOY_QUADROS=1         quadros antes de cada foto (padrão 16); `pisca` e `cintila` pedem 1

O que aparece:
  DEPLOY_OLHO=x,y,z,x,y,z  câmera num ponto, olhando para outro
  DEPLOY_GIRO=graus,recuo,subida  câmera ao lado e mais perto
  DEPLOY_ETAPA=2           prende a forma do vilão
  DEPLOY_POSE=animação:segundo  põe o vilão nessa pose
  DEPLOY_MODELO=glitch.glb outro corpo no lugar do monstro
  DEPLOY_SEM_PARTE=tela    tira os materiais do corpo com esses nomes
  DEPLOY_SEM=ssao,nevoa    desliga partes da imagem: ssr, ssao, taa, nevoa, contato, final, adiado, retro, facho
  DEPLOY_FUNDO=1           fundo magenta, para achar buracos
  DEPLOY_CONTROLE=1        as telas dizem os botões do controle no lugar das teclas

O que se grava ou se conta junto:
  DEPLOY_PRINTS=<pasta>    o print do F12, com o texto de estado, de cada foto
  DEPLOY_ALCANCE=1         diz quanto faltou para a mão chegar
  DEPLOY_ANDAR=1           o que há no mundo, o que se desenha e o que custa
";

/// O programa todo, menos quem o faz andar.
fn build(plan: Plan, mut session: Session, window: Option<Window>) -> App {
    session.offers_retro = true;
    let mut app = App::new();
    let features = WgpuSettings { features: WgpuFeatures::empty(), ..default() };
    let is_seen = window.is_some();
    let mut plugins = DefaultPlugins
        .set(WindowPlugin {
            primary_window: window,
            exit_condition: if is_seen { ExitCondition::OnPrimaryClosed } else { ExitCondition::DontExit },
            ..default()
        })
        .set(AssetPlugin { file_path: models_folder().to_string_lossy().into_owned(), ..default() })
        .set(LogPlugin { filter: "warn,wgpu=error,naga=error".into(), ..default() })
        .set(bevy::render::RenderPlugin { render_creation: RenderCreation::Automatic(Box::new(features)), ..default() });
    if !is_seen {
        plugins = plugins.disable::<WinitPlugin>().disable::<bevy::render::pipelined_rendering::PipelinedRenderingPlugin>()
    }
    app.add_plugins(plugins)
        .add_plugins((camera::EyesPlugin, ar::AirPlugin, fisica::FisicaPlugin, retro::RetroPlugin, facho::FachoPlugin))
        .insert_resource(ClearColor(backdrop()))
        .insert_resource(camera::ambient())
        .insert_resource(PointLightShadowMap { size: 1024 })
        .insert_resource(DirectionalLightShadowMap { size: 1024 })
        .insert_resource(Match::new(session))
        .insert_resource(Making::start(plan))
        .insert_resource(interface::Letters { font: interface::game_font() })
        .init_resource::<interface::Opening>()
        .init_resource::<luzes::Lamps>()
        .init_resource::<vitrine::Papers>()
        .init_resource::<vitrine::Showcase>()
        .init_resource::<vitrine::Boards>()
        .init_resource::<andar::Models>()
        .init_resource::<materiais::Paint>();
    if !camera::is_off("adiado") {
        app.insert_resource(DefaultOpaqueRendererMethod::deferred());
    }
    let cast = personagens::ask_for_files(&models_folder(), app.world().resource::<AssetServer>());
    app.insert_resource(cast);
    fotos::count_waiting(&mut app);
    if std::env::var_os("DEPLOY_CONTA").is_some() {
        app.add_plugins(bevy::render::diagnostic::RenderDiagnosticsPlugin);
    }
    app.init_resource::<personagens::Pale>()
        .init_resource::<personagens::Ember>()
        .init_resource::<terceira::Chase>()
        .init_resource::<gestos::Lamp>()
        .init_resource::<olhar::Look>();
    app.add_systems(PreUpdate, olhar::restore)
        .add_systems(PostUpdate, olhar::turn.after(bevy::app::AnimationSystems).before(TransformSystems::Propagate));
    app.init_resource::<alcance::Reacher>().add_systems(PreUpdate, alcance::restore).add_systems(
        PostUpdate,
        alcance::reach.after(bevy::app::AnimationSystems).after(olhar::turn).before(TransformSystems::Propagate),
    );
    // Nas fotos, `DEPLOY_PRINTS` diz onde gravar; no jogo, `play` põe a pasta dos dados.
    app.insert_resource(print::Folder(std::env::var_os("DEPLOY_PRINTS").map(PathBuf::from)))
        .init_resource::<print::Notice>()
        .add_systems(Update, print::take.after(Turn::Play).before(interface::draw));
    app.configure_sets(Update, (Turn::Read, Turn::Play, Turn::Show).chain())
        .add_systems(Startup, (luzes::raise, interface::raise, spawn_floor).after(camera::raise))
        .add_systems(PreUpdate, ((mercado::change_place, receive_stock).chain(), personagens::receive_files))
        .init_resource::<etapas::BodyStage>()
        .add_systems(Update, etapas::follow_the_match.after(Turn::Play).before(Turn::Show))
        .add_systems(Update, terceira::sight.after(terceira::watch_from).before(interface::draw).in_set(Turn::Show))
        .add_systems(Update, (personagens::keep_the_skin, personagens::light_the_slit).in_set(Turn::Show))
        .add_systems(
            Update,
            (
                (
                    camera::regrade,
                    (terceira::follow, terceira::watch_from, camera::look, facho::aim).chain(),
                    luzes::point_torch.after(terceira::watch_from),
                    luzes::light_up,
                    ar::blow,
                    perigo::warn,
                    andar::show_storey,
                ),
                (vitrine::blow_papers, vitrine::show, vitrine::write_boards, personagens::sculpt, personagens::direct)
                    .chain()
                    .run_if(resource_exists::<personagens::Sculpted>),
                (interface::watch_opening, interface::draw).chain(),
            )
                .in_set(Turn::Show),
        );
    app
}

fn spawn_floor(mut commands: Commands) {
    commands.spawn(andar::Floor { id: 0 });
}

/// O que a outra linha de execução fez entra no mundo de uma vez.
fn receive_stock(
    mut commands: Commands,
    making: Option<Res<Making>>,
    floor: Single<Entity, With<andar::Floor>>,
    mut models: ResMut<andar::Models>,
    mut paint: ResMut<materiais::Paint>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut images: ResMut<Assets<Image>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Some(mut stock) = making.and_then(|making| making.take(false)) else { return };
    *paint = materiais::Paint::new(std::mem::take(&mut stock.pictures), &mut images);
    andar::raise(&mut stock, *floor, &mut commands, &mut meshes, &mut paint, &mut materials);
    for (shape, parts) in std::mem::take(&mut stock.shapes) {
        models.0.insert(shape, andar::upload(parts, &mut meshes));
    }
    commands.insert_resource(personagens::Sculpted::new(stock.body, &mut meshes));
    commands.remove_resource::<Making>()
}
