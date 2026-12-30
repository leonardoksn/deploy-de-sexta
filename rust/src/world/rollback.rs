//! O rollback, que ninguém é obrigado a fazer: três máquinas mantêm o monstro de pé, e a velha só volta a chamar
//! quando as três param. Uma é sempre da sala dos servidores; as outras duas, a noite sorteia entre a TI, a Sala 5, a
//! copa e o auditório. Qual é qual se descobre olhando: os sinais estão em `machine_parts.rs`.
//!
//! Errar faz barulho e tira algo que se devolve ligando o cabo de novo. O que muda no monstro no fim é com ele: aqui
//! só se diz `rollback_confirmed`.

use crate::prelude::*;

/// As cinco com luz da sala dos servidores vêm primeiro.
pub const SERVER_MACHINES: usize = RACKS.len();
pub const MACHINES: usize = SERVER_MACHINES + ELSEWHERE.len();
/// Quantas o mantêm de pé.
pub const PILLARS: usize = 3;

/// As de fora: a que já ficava na TI, a da Sala 5, a da copa e a do auditório.
pub const ELSEWHERE: [(f32, f32, f32); 4] =
    [(-29.5, -20.5, 90.0), (-19.0, -67.95, 0.0), (-11.2, -69.05, 180.0), (9.55, -41.2, 90.0)];

/// Entre dois barulhos do cabo que não quer sair.
const GROANS_EVERY: f32 = 0.9;
/// Do cabo arrancado até o que ele diz.
const REMARK_AFTER: f32 = 2.2;
/// As frases de `PLAYER_ROLLS_BACK`.
const SAYS_OLD_RHYTHM: usize = 0;
const SAYS_ON_BATTERY: usize = 1;
const SAYS_MORE: usize = 2;
const SAYS_DOOR: usize = 3;

pub fn machine_stand(i: usize) -> Stand {
    let (x, z, yaw) = if i < SERVER_MACHINES { RACKS[i] } else { ELSEWHERE[i - SERVER_MACHINES] };
    Stand { at: v3(x, 0.0, z), yaw }
}

/// A frente dela, da porta de baixo ao alto: é por ali que se mexe nela.
pub fn machine_box(i: usize) -> Solid {
    machine_stand(i).case(v3(0.62, 1.3, 0.24), v3(0.0, 0.85, 0.42))
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rollback {
    /// As que o mantêm de pé. A primeira é a dos servidores.
    pub right: [usize; PILLARS],
    /// A dos servidores de que o leitor da escada depende: nunca uma das três.
    pub reader: usize,
    /// Os cabos arrancados.
    pub pulled: [bool; MACHINES],
    /// A hora da noite em que a máquina velha recomeçou.
    pub since: f32,
}

impl Rollback {
    /// Um sorteio à parte: o resto da noite continua igual para a mesma semente.
    pub fn draw(seed: usize) -> Rollback {
        let mut rng = Rng::seeded(seed as u64 * 97 + 3301);
        let mut servers: [usize; SERVER_MACHINES] = std::array::from_fn(|i| i);
        rng.shuffle(&mut servers);
        let mut outside: [usize; ELSEWHERE.len()] = std::array::from_fn(|i| SERVER_MACHINES + i);
        rng.shuffle(&mut outside);
        Rollback { right: [servers[0], outside[0], outside[1]], reader: servers[1], pulled: [false; MACHINES], since: 0.0 }
    }

    pub fn is_right(&self, i: usize) -> bool {
        self.right.contains(&i)
    }

    /// As que ainda o sustentam.
    pub fn standing(&self) -> impl Iterator<Item = usize> + '_ {
        self.right.into_iter().filter(|i| !self.pulled[*i])
    }

    /// Há quantos segundos a tarefa voltou ao ritmo antigo.
    pub fn running_for(&self, now: f32) -> Option<f32> {
        (self.since > 0.0).then(|| (now - self.since).max(0.0))
    }
}

impl Office {
    /// O que as mãos fazem nela agora. O cabo certo não volta, e no nobreak nenhum adianta.
    pub fn machine_act(&self, i: usize) -> Option<Act> {
        let r = &self.rollback;
        match r.pulled[i] {
            _ if !self.has_power() => None,
            true => (!r.is_right(i)).then_some(Act::Plug),
            false => (!self.rollback_confirmed).then_some(Act::Unplug),
        }
    }

    /// Se `E` tem o que fazer nela, nem que seja ele dizer por que ainda não.
    pub fn is_machine_for_use(&self, i: usize) -> bool {
        self.machine_act(i).is_some() || !self.has_power()
    }

    /// `E` numa máquina ainda no nobreak.
    pub fn touch_machine(&mut self, i: usize) {
        if !self.has_power() {
            self.sound(S_SWITCH, machine_stand(i).point(v3(0.0, 0.7, 0.4)), -8.0);
            self.chat(Speaker::Player, PLAYER_ROLLS_BACK, SAYS_ON_BATTERY)
        }
    }

    /// O cabo que range e cede enquanto se puxa: ele ouve de perto.
    pub(crate) fn strain_machine(&mut self, i: usize, before: f32, now: f32) {
        if (before / GROANS_EVERY).floor() != (now / GROANS_EVERY).floor() {
            self.make_noise(machine_stand(i).at, self.tuning.cable_creak_noise)
        }
    }

    /// O cabo saiu, ou voltou.
    pub fn turn_machine(&mut self, i: usize) {
        let at = machine_stand(i).point(v3(0.0, 0.7, 0.4));
        let is_out = !self.rollback.pulled[i];
        self.rollback.pulled[i] = is_out;
        if !is_out {
            self.sound(S_PANEL_PLUG, at, 4.0);
            return;
        }
        self.sound(S_CABLE_OUT, at, 4.0);
        // Ouve de longe e vem ver.
        if self.villain.active {
            self.make_noise(machine_stand(i).at, self.tuning.cable_noise)
        } else {
            self.loud_noise(machine_stand(i).at)
        }
        if self.rollback.is_right(i) {
            self.lose_a_pillar();
        } else if self.rollback.reader == i {
            self.sound(S_DENIED, EXIT.point(v3(0.9, 1.2, 0.2)), 0.0);
            self.after(REMARK_AFTER * 0.5, Later::Say(Speaker::Player, PLAYER_ROLLS_BACK, SAYS_DOOR))
        }
    }

    fn lose_a_pillar(&mut self) {
        self.lean_his_round();
        if self.rollback.standing().next().is_none() {
            self.confirm_rollback();
            return;
        }
        self.villain.strike.falters += 1;
        self.after(REMARK_AFTER, Later::Say(Speaker::Player, PLAYER_ROLLS_BACK, SAYS_MORE));
        self.keep_checkpoint()
    }

    /// Perdida a primeira, ele passa mais vezes perto das que sobram.
    pub(crate) fn lean_his_round(&mut self) {
        let is_warned = self.rollback.standing().count() < PILLARS;
        self.villain.brain.planner.drawn_to =
            if is_warned { self.rollback.standing().map(|i| machine_stand(i).at).collect() } else { Vec::new() }
    }

    /// Paradas as três, a máquina velha volta sozinha a chamar uma vez por segundo.
    pub fn confirm_rollback(&mut self) {
        if self.rollback_confirmed {
            return;
        }
        for i in self.rollback.right {
            self.rollback.pulled[i] = true
        }
        self.lean_his_round();
        self.rollback_confirmed = true;
        self.rollback.since = self.elapsed.max(0.01);
        // Longe dali, e é a única coisa que se ouve.
        self.sting(S_OLD_SERVER, -3.0);
        self.after(REMARK_AFTER * 2.0, Later::Say(Speaker::Player, PLAYER_ROLLS_BACK, SAYS_OLD_RHYTHM));
        self.keep_checkpoint()
    }

    /// Uma comum daquele setor sem cabo: as luzes dele eram dela.
    pub fn is_starved(&self, sector: usize) -> bool {
        let r = &self.rollback;
        (0..MACHINES).any(|i| r.pulled[i] && !r.is_right(i) && r.reader != i && sector_of(machine_stand(i).at) == Some(sector))
    }

    /// As camadas do zumbido que ainda se ouvem no andar, uma por máquina que o sustenta.
    pub fn hum_layers(&self) -> [bool; PILLARS] {
        self.rollback.right.map(|i| self.sabotage.is_done(Job::Network) && !self.rollback.pulled[i])
    }
}
