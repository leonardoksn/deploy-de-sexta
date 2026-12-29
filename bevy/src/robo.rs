//! Um robô no lugar do teclado, no jogo de verdade e em tempo real: `deploy-de-sexta-bevy robo`.
//!
//! Quem joga é o robô dos testes das regras, `rust/src/world/robot.rs`, que foi escrito para fazer o tempo passar
//! ele mesmo. Aqui ele corre em outra linha de execução e, a cada passo, devolve o andar com as teclas que
//! apertou e espera o passo seguinte. O andar está sempre com um dos dois, nunca com ambos.

use crate::estoque::Making;
use crate::partida::{Match, Turn};
use bevy::app::AppExit;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use bevy::winit::WinitSettings;
use nucleo::prelude as jogo;
use nucleo::prelude::{Controls, Input, Office, Plan, Screen};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::time::{Duration, Instant};

/// Com ela o robô costuma vencer em uns oito minutos. O tempo real muda um pouco a cada vez, e a noite também.
pub const SEED: usize = 20;
/// Quanto o título e a tela do fim ficam à vista.
const TITLE_SECONDS: f32 = 2.0;
const ENDING_SECONDS: f32 = 6.0;
/// Uma noite que passa disto não acaba mais.
const LONGEST_NIGHT: f32 = 3600.0;
/// Fora de um esconderijo, este tempo sem sair do lugar é estar preso.
const STUCK_SECONDS: f32 = 120.0;
const STUCK_REACH: f32 = 1.5;

/// Quanto o robô levou para decidir neste quadro: com alguém no teclado, este tempo não existe.
#[derive(Resource, Default)]
pub struct Thought(pub Duration);

pub struct Keys {
    floor: SyncSender<Office>,
    keys: Receiver<(Office, Controls)>,
    /// Fica no lugar do andar enquanto ele está com o robô.
    spare: Option<Office>,
    held: Controls,
    /// O relógio da partida quando ele decidiu pela última vez.
    decided: Option<f32>,
    /// Há quanto tempo se está nesta tela.
    shown: f32,
    screen: Screen,
    /// Onde está, e desde quando.
    stood: (jogo::Vec3, f32),
}

impl Keys {
    pub fn new(plan: &Plan, seed: usize) -> Keys {
        let (floor, to_play) = sync_channel::<Office>(1);
        let (played, keys) = sync_channel(1);
        let mut away = Some(Office::new(plan, seed));
        std::thread::spawn(move || {
            let Ok(mut o) = to_play.recv() else { return };
            let clock = move |o: &mut Office, c: Controls| {
                let Some(spare) = away.take() else { return };
                let gone = played.send((std::mem::replace(o, spare), c)).is_err();
                match to_play.recv() {
                    Ok(next) if !gone => away = Some(std::mem::replace(o, next)),
                    // A janela fechou: assim ele larga tudo.
                    _ => o.running = false,
                }
            };
            let mut robot = jogo::Robot {
                clock: Some(Box::new(clock)),
                third: true,
                seed,
                order: jogo::order_for(seed),
                ..Default::default()
            };
            robot.play(&mut o, LONGEST_NIGHT)
        });
        Keys {
            floor,
            keys,
            spare: Some(Office::new(plan, seed)),
            held: Controls::default(),
            decided: None,
            shown: 0.0,
            screen: Screen::Title,
            stood: (jogo::Vec3::default(), 0.0),
        }
    }

    /// Empresta o andar ao robô até ele dizer que teclas aperta. `None` se ele parou de jogar.
    fn ask(&mut self, office: &mut Office) -> Option<Controls> {
        let spare = self.spare.take()?;
        self.floor.send(std::mem::replace(office, spare)).ok()?;
        let (back, c) = self.keys.recv().ok()?;
        self.spare = Some(std::mem::replace(office, back));
        Some(c)
    }

    fn is_stuck(&mut self, o: &Office) -> bool {
        if o.player.spot.is_some() || jogo::flat_distance(o.player.at, self.stood.0) > STUCK_REACH {
            self.stood = (o.player.at, o.elapsed)
        }
        o.elapsed - self.stood.1 > STUCK_SECONDS
    }
}

/// Só o que segue apertado: os toques valem uma vez.
fn still_down(c: Controls) -> Controls {
    let Controls { right, ahead, run, crouch, aim, use_held, .. } = c;
    Controls { right, ahead, run, crouch, aim, use_held, ..Controls::default() }
}

/// Se há alguém no teclado. Uma condição pode ser lida em qualquer linha de execução, e por isso não olha `Keys`.
pub fn is_away(thought: Option<Res<Thought>>) -> bool {
    thought.is_none()
}

/// Põe o robô diante do jogo, em uma janela que não muda de tamanho nem prende o cursor.
pub fn sit_down(app: &mut App, keys: Keys) {
    let world = app.world_mut();
    for mut window in world.query_filtered::<&mut Window, With<PrimaryWindow>>().iter_mut(world) {
        window.resizable = false
    }
    // Quem assiste pode estar com o teclado em outra janela: o ritmo não muda por isso.
    app.insert_resource(WinitSettings::continuous())
        .init_resource::<Thought>()
        .insert_non_send(keys)
        .add_systems(Update, press.after(crate::terceira::steer).before(Turn::Play));
}

pub fn press(
    mut keys: NonSendMut<Keys>,
    mut now: ResMut<Match>,
    mut entered: ResMut<crate::entrada::Entered>,
    mut thought: ResMut<Thought>,
    making: Option<Res<Making>>,
    time: Res<Time<Real>>,
    mut exit: MessageWriter<AppExit>,
) {
    entered.0 = Input::default();
    thought.0 = Duration::ZERO;
    if making.is_some() {
        return;
    }
    let s = &mut now.session;
    if keys.screen != s.screen {
        (keys.screen, keys.shown) = (s.screen, 0.0)
    }
    keys.shown += time.delta_secs();
    match s.screen {
        Screen::Title => entered.0.confirm = keys.shown > TITLE_SECONDS,
        Screen::Playing => {
            // Um quadro sem passo do jogo: nada mudou para ele decidir de novo.
            if keys.decided == Some(s.office.elapsed) {
                entered.0.controls = keys.held;
                return;
            }
            keys.decided = Some(s.office.elapsed);
            let began = Instant::now();
            let Some(c) = keys.ask(&mut s.office) else {
                eprintln!("robô: parou de jogar aos {:.0} s", s.play_time);
                exit.write(AppExit::error());
                return;
            };
            thought.0 = began.elapsed();
            keys.held = still_down(c);
            // Ele segura a tecla para andar agachado; onde um toque abaixa e outro levanta, dá o toque.
            let toggles = s.settings.crouch_toggle;
            let crouch_pressed = if toggles { c.crouch != s.office.player.crouching } else { c.crouch_pressed };
            // A sensibilidade é do mouse, e ele diz o ângulo.
            let slope = s.settings.mouse_sensitivity;
            entered.0.controls = Controls { turn: c.turn / slope, tilt: c.tilt / slope, crouch_pressed, ..c };
            if keys.is_stuck(&s.office) {
                eprintln!("robô: preso\n{}", jogo::state_report(s, 0.0));
                exit.write(AppExit::error());
            }
        }
        Screen::Paused => entered.0.escape = true,
        Screen::Caught | Screen::Won => {
            if keys.shown > ENDING_SECONDS {
                eprintln!("robô: {}\n{}", ending(s), jogo::state_report(s, 0.0));
                exit.write(AppExit::Success);
            }
        }
    }
}

fn ending(s: &jogo::Session) -> String {
    match s.screen {
        Screen::Won => format!("venceu em {:.0} s", s.play_time),
        _ => format!("pego ({:?}) aos {:.0} s", s.reason, s.play_time),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::partida::{Kept, play};
    use crate::som::Sound;
    use nucleo::prelude::Session;

    /// A noite inteira sem imagem, com quadros de `step(i)` segundos. Como acabou.
    fn night(seed: usize, step: impl Fn(usize) -> f32) -> String {
        let plan = Plan::build(jogo::Font { glyphs: Vec::new() });
        let mut app = App::new();
        app.add_message::<AppExit>()
            .insert_resource(Match::new(Session::new(&plan, seed - 1)))
            .insert_resource(Time::<Real>::default())
            .init_resource::<crate::entrada::Entered>()
            .init_resource::<Kept>()
            .init_resource::<Thought>()
            .insert_non_send(Sound::new(false))
            .insert_non_send(Keys::new(&plan, seed))
            .add_systems(Update, (press, play).chain());
        for i in 0..400_000 {
            // Quem liga a terceira pessoa é a câmera, que aqui não há.
            app.world_mut().resource_mut::<Match>().session.office.assisted = true;
            app.world_mut().resource_mut::<Time<Real>>().update_with_duration(Duration::from_secs_f32(step(i)));
            app.update();
            let s = &app.world().resource::<Match>().session;
            if matches!(s.screen, Screen::Won | Screen::Caught) {
                return format!("{} em {:?}", ending(s), s.office.goal());
            }
            if app.should_exit().is_some() {
                return format!("parou\n{}", jogo::state_report(s, 0.0));
            }
        }
        format!("não acabou\n{}", jogo::state_report(&app.world().resource::<Match>().session, 0.0))
    }

    #[test]
    fn the_robot_plays_a_whole_night_through_the_doors_of_the_game() {
        let end = night(SEED, |_| 1.0 / 60.0);
        assert!(end.starts_with("venceu") && end.contains("Done"), "{end}")
    }

    #[test]
    #[ignore = "medida: cargo test --release medida_ -- --ignored --nocapture"]
    fn medida_de_como_acabam_as_noites_do_robo() {
        std::thread::scope(|all| {
            for part in 0..4 {
                all.spawn(move || {
                    for seed in (1 + part..=24).step_by(4) {
                        let ends = [
                            night(seed, |_| 1.0 / 60.0),
                            night(seed, |_| 1.0 / 45.0),
                            night(seed, |i| 0.012 + (i % 7) as f32 * 0.002),
                        ];
                        eprintln!("{seed}: {}", ends.join(" | "))
                    }
                });
            }
        });
    }
}
