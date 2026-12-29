//! A partida e o que a faz andar. Aqui o tempo passa; o resto do programa só olha.

use crate::entrada::Entered;
use crate::estoque::Making;
use crate::som::Sound;
use bevy::app::AppExit;
use bevy::prelude::*;
use nucleo::prelude as jogo;
use nucleo::prelude::{Hush, Pilot, Screen, Session};
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// A partida como está. Só `play` a muda; os outros sistemas leem.
#[derive(Resource)]
pub struct Match {
    pub session: Session,
    pub camera: jogo::Camera,
    /// De 0 a 1: o quanto a imagem avermelha.
    pub danger: f32,
}

impl Match {
    pub fn new(session: Session) -> Match {
        let camera = jogo::Camera::of(&session);
        Match { session, camera, danger: 0.0 }
    }

    pub fn look(&mut self) {
        self.camera = jogo::Camera::of(&self.session);
        self.danger = jogo::danger_of(&self.session)
    }

    pub fn office(&self) -> &jogo::Office {
        &self.session.office
    }

    /// O que passa pelos efeitos: o relógio da partida.
    pub fn time(&self) -> f32 {
        self.session.office.elapsed
    }
}

/// Onde ficam as preferências. `None` nas fotos e medições, que não dependem de quem as faz.
#[derive(Resource, Default)]
pub struct Kept(pub Option<PathBuf>);

/// Quem joga no lugar de alguém no teclado, emprestado enquanto a janela está aberta.
pub struct Robot(*mut Pilot);

impl Robot {
    /// # Safety
    ///
    /// O piloto tem de existir, sem que mais ninguém mexa nele, enquanto o `App` que recebe isto existir.
    pub unsafe fn lent(pilot: &mut Pilot) -> Robot {
        Robot(pilot)
    }

    fn pilot(&mut self) -> &mut Pilot {
        // SAFETY: é o que `lent` pede a quem o chama, e `&mut self` impede dois usos ao mesmo tempo.
        unsafe { &mut *self.0 }
    }
}

/// A ordem de cada quadro.
#[derive(SystemSet, Clone, PartialEq, Eq, Hash, Debug)]
pub enum Turn {
    /// Teclas e mouse.
    Read,
    /// As regras.
    Play,
    /// O que aparece.
    Show,
}

/// Um quadro do jogo, sem a imagem.
pub fn play(
    mut now: ResMut<Match>,
    entered: Res<Entered>,
    time: Res<Time<Real>>,
    kept: Res<Kept>,
    making: Option<Res<Making>>,
    mut robot: Option<NonSendMut<Robot>>,
    mut sound: NonSendMut<Sound>,
    mut exit: MessageWriter<AppExit>,
    mut watched: Local<jogo::Pace>,
) {
    // Antes de tudo estar pronto não há o que jogar.
    if making.is_some() {
        return;
    }
    let delta = time.delta_secs();
    let now = &mut *now;
    let input = match &mut robot {
        Some(robot) => match robot.pilot().input(&mut now.session, delta) {
            Some(input) => input,
            None => {
                exit.write(AppExit::Success);
                return;
            }
        },
        None => entered.0,
    };
    let s = &mut now.session;
    let (before, attempts) = (s.screen, s.attempts);
    s.advance(delta, input);
    // Antes dos avisos: eles já são da nova tentativa.
    match s.hush(before, attempts) {
        Hush::Keep => {}
        Hush::Freeze => sound.audio.hold(true),
        Hush::Thaw => sound.audio.hold(false),
        Hush::Clear => sound.audio.clear(),
    }
    sound.pass_cues(s);
    if before == Screen::Playing && s.screen == Screen::Caught {
        sound.audio.sting(jogo::S_CAUGHT, 0.0)
    }
    if before == Screen::Playing && s.screen == Screen::Won {
        sound.audio.sting(jogo::S_VICTORY, -3.0)
    }
    // O primeiro quadro depois de um menu demorou tanto quanto ele.
    if before == Screen::Playing && s.screen == Screen::Playing && robot.is_none() {
        watch_pace(s, &mut watched, delta)
    }
    sound.set_volume(s.settings.volume);
    if s.must_save {
        s.must_save = false;
        save(&kept, s)
    }
    let to = kept.0.as_deref().map(jogo::save_path);
    s.write_pending_game(to.as_deref());
    if s.screen != Screen::Paused {
        sound.update(&s.office, delta)
    }
    if s.wants_to_quit {
        exit.write(AppExit::Success);
    }
    now.look();
    if let Some(robot) = &mut robot {
        robot.pilot().note(time.delta())
    }
}

/// A escolha automática desiste do que esta máquina não acompanha.
fn watch_pace(s: &mut Session, watched: &mut jogo::Pace, delta: f32) {
    let Some(speed) = watched.note(delta, s.settings.frame_limit) else { return };
    if s.has_card && s.settings.lighten(speed) {
        let now = s.settings.look(true).map_or("Leve".to_string(), |quality| format!("qualidade {}", quality.name()));
        s.must_save = true;
        s.hud.notice = format!("Gráficos: {now}. Muda em Opções.");
        s.hud.notice_left = 5.0;
        *watched = jogo::Pace::default()
    }
}

/// Espera a hora do próximo quadro, no ritmo escolhido nas opções. A tela já limita ao dela.
pub fn pace(now: Res<Match>, robot: Option<NonSend<Robot>>, mut next: Local<Option<Instant>>) {
    let limit = now.session.settings.frame_limit;
    if robot.is_some() || limit == 0 {
        return;
    }
    let step = Duration::from_secs_f64(1.0 / f64::from(limit));
    let clock = Instant::now();
    let due = next.unwrap_or(clock);
    // O sono do sistema passa um pouco da conta: o fim da espera é acordado.
    if let Some(rest) = due.checked_duration_since(clock) {
        std::thread::sleep(rest.saturating_sub(Duration::from_micros(800)));
        while Instant::now() < due {
            std::hint::spin_loop()
        }
    }
    // Quem se atrasou não corre atrás do tempo perdido.
    *next = Some((due + step).max(clock))
}

fn save(kept: &Kept, s: &Session) {
    if let Some(path) = &kept.0
        && let Err(why) = jogo::write_settings(path, &s.settings)
    {
        eprintln!("deploy: não consegui gravar {}: {why}", path.display())
    }
}

pub fn save_on_exit(mut leaving: MessageReader<AppExit>, kept: Res<Kept>, now: Res<Match>) {
    if leaving.read().next().is_some() {
        save(&kept, &now.session)
    }
}
