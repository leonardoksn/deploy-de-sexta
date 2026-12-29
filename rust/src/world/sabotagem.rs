//! O que se religa no andar: a rede, a energia, o crachá e, para quem quiser, a versão do rollback. O que já foi
//! feito, o que cada um traz de volta e o ponto de controle. Como se faz cada um está em `puzzles.rs`. Só regras,
//! sem desenho.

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
    /// Os três botões do painel do telão. Fora desta fase: volta na fase 4, com a câmera.
    Screen,
    /// O notebook da TI: a versão para onde voltar. Opcional.
    Version,
}

/// O que falta para um painel acender.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lack {
    Power,
    Badge,
}

pub const JOBS: [Job; 5] = [Job::Power, Job::Network, Job::Mail, Job::Screen, Job::Version];
/// O que a saída exige, na ordem em que o andar se abre: a rede solta a porta do norte, lá está o quadro geral, e
/// com energia o ponto imprime o crachá.
pub const JOBS_IN_ORDER: [Job; 3] = [Job::Network, Job::Power, Job::Mail];
/// O que dá para fazer nesta fase.
pub const JOBS_ON_THE_FLOOR: [Job; 4] = [Job::Network, Job::Power, Job::Mail, Job::Version];
/// De um serviço de volta até o que ele diz.
const REMARK_AFTER: f32 = 2.5;

/// Na parede oeste da copa, no fim do andar.
pub const POWER_BOARD: Stand = Stand { at: Vec3 { x: -29.99, y: 0.0, z: -75.0 }, yaw: 90.0 };
/// Na parede oeste da sala dos servidores.
pub const NETWORK_RACK: Stand = Stand { at: Vec3 { x: -11.89, y: 0.0, z: -45.1 }, yaw: 90.0 };
/// O relógio de ponto, na parede leste do RH.
pub const MAIL_DESK: Stand = Stand { at: Vec3 { x: 15.89, y: 0.0, z: -19.6 }, yaw: -90.0 };
/// O notebook do rollback, na mesa de quem joga, na TI.
pub const NOTEBOOK: Stand = TERMINAL;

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
            // O tampo da mesa não encosta na parede.
            Job::Version => return NOTEBOOK,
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
            Job::Version => "usar o notebook",
        }
    }

    /// O nome e o lugar, nos objetivos.
    pub fn place(self) -> &'static str {
        match self {
            Job::Power => "quadro geral (copa)",
            Job::Network => "rede (servidores)",
            Job::Mail => "ponto (RH)",
            Job::Screen => "telão (auditório)",
            Job::Version => "versão anterior (notebook, na TI)",
        }
    }
}

/// A partida no momento do último serviço religado.
#[derive(Clone)]
pub struct Checkpoint {
    done: [bool; JOBS.len()],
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
    rollback: Rollback,
    rollback_confirmed: bool,
    latch: (Lock, u8),
}

#[derive(Clone, Default)]
pub struct Sabotage {
    done: [bool; JOBS.len()],
    pub checkpoint: Option<Checkpoint>,
}

impl Sabotage {
    pub fn is_done(&self, job: Job) -> bool {
        self.done[job.index()]
    }

    /// O que o andar pede agora.
    pub fn next(&self) -> Option<Job> {
        JOBS_IN_ORDER.into_iter().find(|job| !self.is_done(*job))
    }
}

impl Office {
    /// Se há energia no andar.
    pub fn has_power(&self) -> bool {
        #[cfg(test)]
        if self.powered {
            return true;
        }
        self.sabotage.is_done(Job::Power)
    }

    /// O que a noite pede agora.
    pub fn goal(&self) -> Goal {
        let done = |job| self.sabotage.is_done(job);
        Goal::of(done(Job::Network), done(Job::Power), self.pockets.has(Find::Card), self.mission.won)
    }

    /// Por que um painel não acende, se não acende. O ponto e o notebook são de tomada; o notebook ainda pede o
    /// crachá de quem o usa.
    pub fn lacks(&self, job: Job) -> Option<Lack> {
        match job {
            Job::Mail | Job::Version if !self.sabotage.is_done(Job::Power) => Some(Lack::Power),
            Job::Version if !self.pockets.has(Find::Card) => Some(Lack::Badge),
            _ => None,
        }
    }

    /// O que ele diz diante do que não liga, uma vez.
    pub fn player_lacks(&mut self, lack: Lack) {
        self.chat(Speaker::Player, PLAYER_LACKS, lack as usize)
    }

    /// Feito: o serviço volta, com o barulho dele, e a partida guarda o ponto.
    pub fn finish_job(&mut self, job: Job) {
        if self.sabotage.is_done(job) {
            return;
        }
        self.sabotage.done[job.index()] = true;
        let at = job.stand().point(v3(0.0, 1.4, 0.0));
        match job {
            Job::Network => {
                self.sound(S_NETWORK_BACK, at, 4.0);
                self.drop_the_network_locks();
                self.answer()
            }
            Job::Power => {
                self.sound(S_POWER_BACK, at, 6.0);
                self.after(REMARK_AFTER, Later::Say(Speaker::Player, PLAYER_UNDERSTANDS, 2))
            }
            Job::Mail => self.sound(S_PRINT_DONE, at, 4.0),
            Job::Version => self.sound(S_PANEL_RIGHT, at, 2.0),
            Job::Screen => self.sound(S_MEETING_OFF, at, 6.0),
        }
        // A rede e a energia se ouvem de longe; o papel que sai do ponto e o notebook, não.
        if matches!(job, Job::Network | Job::Power) {
            self.loud_noise(job.stand().at)
        }
        self.keep_checkpoint()
    }

    /// O que um salvamento guarda deles, de volta, sem os efeitos de terem acabado de acontecer.
    pub fn restore_jobs(&mut self, done: [bool; JOBS.len()]) {
        self.sabotage = Sabotage { done, checkpoint: None }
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
            rollback: self.rollback,
            rollback_confirmed: self.rollback_confirmed,
            latch: (self.exit.lock, self.exit.tugs),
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
        o.rollback = point.rollback;
        o.rollback_confirmed = point.rollback_confirmed;
        o.latch_again(point.latch);
        o.sabotage = Sabotage { done: point.done, checkpoint: Some(point) };
        (o.player.at, o.player.yaw, o.player.battery) = (at, yaw, battery);
        o.elapsed = elapsed;
        // As mensagens do começo já foram lidas.
        o.intro_sent = 2;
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
    /// Como está cada coisa, sem contar quanto falta.
    pub fn job_status(&self, job: Job) -> String {
        let done = self.sabotage.is_done(job);
        let say = |name: &str, on: &str, off: &str| format!("{name}: {}.", if done { on } else { off });
        match job {
            Job::Network => say("Rede", "no ar", "fora do ar"),
            Job::Power => say("Energia", "ligada", "desligada"),
            Job::Mail if done && !self.pockets.has(Find::Card) => "Crachá: na bandeja do ponto.".to_string(),
            Job::Mail => say("Crachá", "segunda via no bolso", "ficou em casa"),
            Job::Screen => say("Telão", "desligado", "ligado"),
            Job::Version => say("Rollback", "versão escolhida", "falta escolher a versão"),
        }
    }

    pub fn objective(&self) -> String {
        let i = match self.goal() {
            Goal::Network => 0,
            Goal::Power => 1,
            Goal::Badge => 2,
            Goal::Exit | Goal::Done => 3,
        };
        line_of(OBJECTIVES, i).to_string()
    }
}
