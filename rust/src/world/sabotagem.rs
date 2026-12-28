//! As quatro sabotagens contra o gerente: o que já foi feito, o que cada uma tira dele, a abertura do
//! estojo e o ponto de controle. Como se faz cada uma está em `puzzles.rs`. Só regras, sem desenho.

use crate::prelude::*;

/// Na ordem em que aparecem em toda parte.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Job {
    /// Quadro geral.
    Power,
    /// Sala de servidores.
    Network,
    /// Ponto e e-mail, no RH.
    Mail,
    /// Os três botões do painel do telão.
    Screen,
}

pub const JOBS: [Job; 4] = [Job::Power, Job::Network, Job::Mail, Job::Screen];
/// Na ordem em que o andar se abre: o crachá do ponto abre o centro, a rede abre o norte e lá está o quadro
/// geral. O telão é o que sobra.
pub const JOBS_IN_ORDER: [Job; 4] = [Job::Mail, Job::Network, Job::Power, Job::Screen];
/// Quantas destravam o estojo; o quadro geral tem de ser uma delas.
pub const JOBS_TO_ARM: usize = 3;

/// Na parede oeste da copa, no fim do andar.
pub const POWER_BOARD: Stand = Stand { at: Vec3 { x: -29.99, y: 0.0, z: -75.0 }, yaw: 90.0 };
/// Na parede oeste da sala dos servidores.
pub const NETWORK_RACK: Stand = Stand { at: Vec3 { x: -11.89, y: 0.0, z: -45.1 }, yaw: 90.0 };
/// O relógio de ponto, na parede leste do RH.
pub const MAIL_DESK: Stand = Stand { at: Vec3 { x: 15.89, y: 0.0, z: -19.6 }, yaw: -90.0 };
/// Para onde vai a atenção dele quando a rede cai, esteja quem estiver onde estiver: a encruzilhada do norte,
/// por onde passa quem vai ao quadro geral. No meio do andar ele deixava o último ato vazio.
const MIDDLE: Vec3 = Vec3 { x: -3.0, y: 0.0, z: -58.0 };

pub struct SabotageTuning {
    /// Sem o telão ele anda a esta fração.
    pub slow: f32,
    /// Sem o ponto ele descansa tantas vezes mais.
    pub rest: f32,
    /// A cada sabotagem, a chance e o raio de revistar um esconderijo.
    pub inspect_chance: f32,
    pub inspect_radius: f32,
}

pub const SABOTAGE: SabotageTuning = SabotageTuning { slow: 0.85, rest: 2.0, inspect_chance: 0.1, inspect_radius: 1.0 };

impl Job {
    pub fn index(self) -> usize {
        self as usize
    }

    pub fn stand(self) -> Stand {
        let drawn = match self {
            Job::Power => POWER_BOARD,
            Job::Network => NETWORK_RACK,
            Job::Mail => MAIL_DESK,
            Job::Screen => PANEL,
        };
        drawn.on_wall()
    }

    /// O que se faz, no texto do `E`.
    pub fn verb(self) -> &'static str {
        match self {
            Job::Power => "abrir o quadro geral",
            Job::Network => "abrir o painel de rede",
            Job::Mail => "usar o terminal do ponto",
            Job::Screen => "usar o teclado do telão",
        }
    }

    /// O nome e o lugar, nos objetivos.
    pub fn place(self) -> &'static str {
        match self {
            Job::Power => "quadro geral (copa)",
            Job::Network => "rede (servidores)",
            Job::Mail => "ponto (RH)",
            Job::Screen => "telão (auditório)",
        }
    }
}

/// A partida no momento da última sabotagem, ou da abertura do estojo.
#[derive(Clone)]
pub struct Checkpoint {
    done: [bool; 4],
    puzzles: Puzzles,
    at: Vec3,
    yaw: f32,
    elapsed: f32,
    battery: Battery,
    /// O que o gerente sabia.
    memory: Memory,
    pockets: Pockets,
    stashes: [bool; STASHES.len()],
    /// As trancas como estavam.
    locked: Vec<bool>,
}

#[derive(Clone, Default)]
pub struct Sabotage {
    done: [bool; 4],
    pub checkpoint: Option<Checkpoint>,
}

impl Sabotage {
    pub fn is_done(&self, job: Job) -> bool {
        self.done[job.index()]
    }

    pub fn count(&self) -> usize {
        self.done.iter().filter(|done| **done).count()
    }

    /// Se o que foi feito abre o estojo.
    pub fn opens_case(&self) -> bool {
        self.is_done(Job::Power) && self.count() >= JOBS_TO_ARM
    }

    /// A que o andar pede agora.
    pub fn next(&self) -> Option<Job> {
        JOBS_IN_ORDER.into_iter().take(JOBS_TO_ARM).find(|job| !self.is_done(*job))
    }

    /// Quantas ainda faltam para isso.
    pub fn still_needed(&self) -> usize {
        JOBS_TO_ARM.saturating_sub(self.count()).max(usize::from(!self.is_done(Job::Power)))
    }
}

impl Office {
    /// Feita: o efeito, o barulho que o traz e o ponto de controle.
    pub fn finish_job(&mut self, job: Job) {
        if self.sabotage.is_done(job) {
            return;
        }
        let stage = self.stage();
        self.sabotage.done[job.index()] = true;
        let sound = if job == Job::Screen { S_MEETING_OFF } else { S_ROLLBACK_DONE };
        self.sound(sound, job.stand().point(v3(0.0, 1.4, 0.0)), 6.0);
        self.apply_sabotage();
        match job {
            Job::Mail => self.notice("O relógio de ponto imprimiu um crachá provisório."),
            Job::Network => self.drop_the_network_locks(),
            _ => {}
        }
        self.loud_noise(job.stand().at);
        // A new stage is announced; otherwise he only complains.
        let next = if self.stage() > stage && self.stage() <= 2 { Later::Lesson(self.stage()) } else { Later::Vent };
        self.after(EscalationTuning::default().vent_delay, next);
        if self.sabotage.opens_case() && self.mission.open_case() {
            self.notice("Algo destravou no corredor principal.")
        }
        self.keep_checkpoint()
    }

    /// O que um salvamento guarda delas, de volta, sem os efeitos de terem acabado de acontecer.
    pub fn restore_jobs(&mut self, done: [bool; 4]) {
        self.sabotage = Sabotage { done, checkpoint: None };
        self.apply_sabotage()
    }

    /// Os números dele, pelo que já foi feito.
    fn apply_sabotage(&mut self) {
        let level = self.sabotage.count();
        let (mut him, mut director) = (ManagerTuning::default(), DirectorTuning::default());
        let most = EscalationTuning::default().max_inspect_chance;
        him.inspect_chance = (him.inspect_chance + SABOTAGE.inspect_chance * level as f32).min(most);
        him.inspect_radius += SABOTAGE.inspect_radius * level as f32;
        if self.sabotage.is_done(Job::Screen) {
            for speed in [
                &mut him.patrol_speed,
                &mut him.investigate_speed,
                &mut him.chase_speed,
                &mut him.search_speed,
                &mut him.inspect_speed,
            ] {
                *speed *= SABOTAGE.slow
            }
        }
        if self.sabotage.is_done(Job::Mail) {
            director.relief_seconds *= SABOTAGE.rest;
        }
        self.director.retune(director);
        self.villain.tuning = him;
        self.villain.anger = level;
        self.villain.brain.retune(him, director)
    }

    /// O que o diretor pede da ronda. Sem a rede ele não sabe para onde chamar, mas o descanso continua.
    pub fn his_pull(&self) -> Pull {
        // Whoever is in a safe room is not waited for at the door.
        if self.is_safe() {
            return Pull::Away;
        }
        let pull = self.director.pull();
        if self.sabotage.is_done(Job::Network) && pull == Pull::Closer { Pull::Free } else { pull }
    }

    /// A região do andar de que a ronda se aproxima, ou se afasta no descanso.
    pub fn his_region(&self) -> Vec3 {
        if self.sabotage.is_done(Job::Network) && self.director.pull() != Pull::Away && !self.is_safe() {
            MIDDLE
        } else {
            self.director.region_of(self.player.at)
        }
    }

    pub fn keep_checkpoint(&mut self) {
        self.sabotage.checkpoint = Some(Checkpoint {
            done: self.sabotage.done,
            puzzles: self.puzzles,
            at: self.player.at,
            yaw: self.player.yaw,
            elapsed: self.elapsed,
            battery: self.player.battery,
            memory: self.memory.clone(),
            pockets: self.pockets,
            stashes: self.stashes,
            locked: self.doors.iter().map(|d| d.locked).collect(),
        })
    }

    /// A mesma partida, de volta ao ponto de controle, com o gerente longe.
    pub fn resume(plan: &Plan, seed: usize, point: Checkpoint, with_villain: bool) -> Office {
        let mut o = Office::new(plan, seed);
        o.with_villain = with_villain;
        o.memory = point.memory.clone();
        let (at, yaw, battery, elapsed) = (point.at, point.yaw, point.battery, point.elapsed);
        o.puzzles = point.puzzles;
        o.pockets = point.pockets;
        o.stashes = point.stashes;
        for (door, locked) in o.doors.iter_mut().zip(&point.locked) {
            door.locked = *locked;
        }
        o.refresh_his_way();
        o.sabotage = Sabotage { done: point.done, checkpoint: Some(point) };
        o.apply_sabotage();
        if o.sabotage.opens_case() {
            o.mission.open_case();
        }
        (o.player.at, o.player.yaw, o.player.battery) = (at, yaw, battery);
        o.elapsed = elapsed;
        // As mensagens do começo já foram lidas.
        o.intro_sent = 2;
        o.skip_news();
        o.begin();
        if with_villain {
            let gap = |p: &Vec3| flat_distance(*p, at);
            let far = patrol_points().into_iter().max_by(|a, b| gap(a).total_cmp(&gap(b))).unwrap_or(MANAGER_ENTRY);
            o.director.begin_relief();
            o.summon(far, 0.0)
        }
        o
    }

    // --- O que a tela conta
    pub fn objective(&self) -> String {
        let line = |i| line_of(OBJECTIVES, i).to_string();
        match self.mission.step() {
            Goal::Sabotage => {
                let left: Vec<&str> =
                    JOBS_IN_ORDER.into_iter().filter(|job| !self.sabotage.is_done(*job)).map(Job::place).collect();
                let must = if self.sabotage.is_done(Job::Power) { "" } else { "o quadro geral é obrigatório; " };
                format!("Sabote o {} ({must}faltam {}): {}.", names().manager, self.sabotage.still_needed(), left.join(", "))
            }
            Goal::Fight if self.showdown.is_on() => format!("Derrube {}.", names().manager),
            Goal::Fight => line(0),
            Goal::Badge => line(1),
            Goal::Exit | Goal::Done => line(2),
        }
    }

    /// Uma linha por sabotagem, na pausa.
    pub fn job_status(&self, job: Job) -> String {
        let name = capital(job.place());
        let p = &self.puzzles;
        match job {
            _ if self.sabotage.is_done(job) => format!("{name}: feito."),
            Job::Power => format!("{name}: {} de {LEVERS} alavancas.", p.flipped),
            Job::Network => format!("{name}: {} de {CABLES} cabos.", p.cables.iter().flatten().count()),
            Job::Mail | Job::Screen => format!("{name}: pede uma senha."),
        }
    }
}
