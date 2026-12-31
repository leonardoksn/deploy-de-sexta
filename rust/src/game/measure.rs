//! Medições sem ninguém no teclado: o piloto que joga numa janela, as cenas dele e o percurso pelo andar.

use crate::prelude::*;
use std::time::{Duration, Instant};

/// Plays in the place of a person for a while, and takes note of every picture.
pub struct Pilot {
    scene: Scenario,
    left: f32,
    bot: Bot,
    goal: usize,
    /// How long each picture took to be made, without the wait for the next.
    times: Vec<Duration>,
    round: MarketRound,
}

#[derive(Clone, Copy, PartialEq)]
enum Scenario {
    Title,
    Pause,
    /// Standing at the desk where the game begins.
    Still,
    /// Around the floor with the flashlight on and the villain after them.
    Chased,
    /// The same with the gun in the hand and all the blood there can be.
    Fight,
    /// De um andar ao outro, sem parar, com ele atrás.
    Stairs,
    /// Por todas as salas do mercado, sozinho, com a lanterna acesa.
    Market,
}

const CLIMB: [Vec3; 5] =
    [v3(18.9, 0.0, -13.9), v3(74.0, 0.0, -14.5), v3(40.0, 0.0, -14.5), v3(74.0, 0.0, -14.5), v3(12.0, 0.0, -14.0)];

fn begin_climb(s: &mut Session) {
    begin_round(s);
    s.office.player.at = v3(12.0, 0.0, -14.0);
    s.office.summon(v3(7.5, 0.0, -20.0), 0.0);
}

const ROUND: [Vec3; 4] = [v3(4.5, 0.0, -25.5), v3(7.4, 0.0, -28.5), v3(7.4, 0.0, -10.0), v3(4.8, 0.0, -11.5)];

/// The same to the north: the glass rooms, the canteen and the corridors.
const NORTH_ROUND: [Vec3; 5] =
    [v3(-13.5, 0.0, -58.0), v3(-13.8, 0.0, -66.0), v3(-13.8, 0.0, -58.0), v3(7.5, 0.0, -58.0), v3(3.0, 0.0, -71.0)];

/// A new attempt with the flashlight on and the villain already on the floor.
fn begin_round(s: &mut Session) {
    s.start_attempt();
    s.office.player.battery.toggle();
    s.office.summon(v3(-9.0, 0.0, -21.8), 0.0);
}

fn begin_market(s: &mut Session) {
    s.start_attempt();
    s.office.player.battery.toggle()
}

fn begin_fight(s: &mut Session) {
    begin_round(s);
    let o = &mut s.office;
    o.take_gun();
    let near = o.player.at.add(v3(0.0, 1.2, 0.0));
    while o.arms.specks.len() < MAX_SPECKS {
        o.arms.streak = 0;
        o.shoot_him(near);
    }
}

impl Pilot {
    /// None when the time is over.
    pub fn input(&mut self, s: &mut Session, delta: f32) -> Option<Input> {
        self.left -= delta;
        if self.left <= 0.0 {
            return None;
        }
        if matches!(self.scene, Scenario::Chased | Scenario::Fight | Scenario::Stairs) {
            let round: &[Vec3] = if self.scene == Scenario::Stairs { &CLIMB } else { &ROUND };
            if s.screen != Screen::Playing {
                match self.scene {
                    Scenario::Fight => begin_fight(s),
                    Scenario::Stairs => begin_climb(s),
                    _ => begin_round(s),
                }
                self.goal = 0;
            }
            if Bot::is_at(&s.office, round[self.goal]) {
                self.goal = (self.goal + 1) % round.len();
            }
            let controls = self.bot.walk_to(&s.office, round[self.goal], false, delta);
            return Some(Input { controls, ..Input::default() });
        }
        if self.scene == Scenario::Market {
            if s.screen != Screen::Playing {
                begin_market(s)
            }
            // A medição é da imagem, e no escuro ela seria outra.
            s.office.player.battery.charge = s.office.player.tuning.battery_seconds;
            return Some(Input { controls: self.round.step(&s.office, delta), ..Input::default() });
        }
        Some(Input::default())
    }

    pub fn note(&mut self, took: Duration) {
        self.times.push(took);
    }
}

fn milliseconds(time: Duration) -> f64 {
    time.as_secs_f64() * 1000.0
}

impl Game {
    /// Plays a scene in the same loop as the real game. False when there is no such scene.
    pub fn measure(&mut self, name: &str, frame_limit: u32, seconds: f32) -> bool {
        let scene = match name {
            "titulo" => Scenario::Title,
            "pausa" => Scenario::Pause,
            "parado" => Scenario::Still,
            "celular" | "mochila" => Scenario::Still,
            "vilao" => Scenario::Chased,
            "confronto" => Scenario::Fight,
            "escada" => Scenario::Stairs,
            "mercado" if self.session.first == Map::Market => Scenario::Market,
            _ => {
                eprintln!("deploy: as cenas são titulo, pausa, parado, celular, mochila, vilao, confronto, escada e, com DEPLOY_ATO=2, mercado");
                return false;
            }
        };
        if frame_limit == 0 || !(seconds > 0.0 && seconds.is_finite()) {
            eprintln!("deploy: os quadros por segundo e a duração precisam ser maiores que zero");
            return false;
        }
        self.session.settings.frame_limit = frame_limit;
        match scene {
            Scenario::Title => {}
            Scenario::Pause | Scenario::Still => self.session.start_attempt(),
            Scenario::Chased => begin_round(&mut self.session),
            Scenario::Fight => begin_fight(&mut self.session),
            Scenario::Stairs => begin_climb(&mut self.session),
            Scenario::Market => {
                begin_market(&mut self.session);
                self.session.office.open_market()
            }
        }
        if scene == Scenario::Pause {
            self.session.go(Screen::Paused);
        }
        let o = &mut self.session.office;
        if name == "celular" {
            o.take_phone_out()
        }
        if name == "mochila" {
            o.pack.is_open = true;
            for thing in [Thing::Crowbar, Thing::Gun, Thing::Bandage, Thing::Rounds] {
                o.stow(Carried { thing });
            }
        }
        let mut pilot = Pilot { scene, left: seconds, bot: Bot::default(), round: MarketRound::default(), goal: 0, times: Vec::with_capacity(8192) };
        self.run(Some(&mut pilot));
        let mut times = pilot.times;
        times.sort();
        if times.is_empty() {
            eprintln!("0 quadros: a duração é curta demais para medir");
            return true;
        }
        let at = |part: f64| milliseconds(times[((times.len() - 1) as f64 * part) as usize]);
        eprintln!("{} quadros: mediana {:.1} ms, 99% {:.1} ms, pior {:.1} ms", times.len(), at(0.5), at(0.99), at(1.0));
        true
    }

    /// Walks through both halves of the floor with the simulation running, as fast as the machine can.
    pub fn bench(&mut self) {
        self.bench_round("mesas", &ROUND);
        self.bench_round("norte", &NORTH_ROUND)
    }

    fn bench_round(&mut self, name: &str, round: &[Vec3]) {
        begin_round(&mut self.session);
        if name == "norte" {
            self.session.office.player.at = round[round.len() - 1];
            self.session.office.summon(v3(-13.5, 0.0, -66.0), PI);
        }
        let mut bot = Bot::default();
        let mut slowest = Duration::ZERO;
        let mut thinking = Duration::ZERO;
        let (mut frames, mut meshes) = (0, 0);
        let began = Instant::now();
        for &goal in round {
            for _ in 0..1500 {
                let o = &mut self.session.office;
                if Bot::is_at(o, goal) || !o.running {
                    break;
                }
                let start = Instant::now();
                let controls = bot.walk_to(o, goal, false, TICK);
                o.tick(TICK, controls);
                thinking += start.elapsed();
                o.cues.clear();
                self.draw();
                self.present();
                slowest = slowest.max(start.elapsed());
                meshes += self.renderer.drawn;
                frames += 1;
            }
        }
        let seconds = began.elapsed().as_secs_f64();
        eprintln!(
            "{name}: {frames} quadros em {seconds:.2} s: média {:.1} FPS, pior quadro {:.1} ms, {} malhas por quadro, simulação {:.0} µs por passo",
            f64::from(frames) / seconds,
            milliseconds(slowest),
            meshes / frames.max(1) as usize,
            milliseconds(thinking) * 1000.0 / f64::from(frames.max(1))
        );
    }
}
