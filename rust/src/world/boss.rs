//! O fim do ato 1: quem tira o pendrive da máquina velha cai na armadilha, luta com ele na sala trancada (a cada terço ele
//! ajoelha e se arranca um cabo dela), e, com ele morto, foge dos Glitch Man até a saída. Morrer volta à porta da sala, ou,
//! na fuga, ao instante em que ele caiu. Depois de `Marco::Defeated`, nada o traz de volta nem fala dele.

use crate::prelude::*;

/// Quanto cada terço aguenta: duas sequências do pé de cabra (seis golpes), ou três tiros.
const THIRD: u32 = 18;
const CROWBAR_HARM: u32 = 3;
const SHOT_HARM: u32 = 6;
/// Na luta, quanto ele fica parado depois de acertar, e de um acerto até erguer a garra outra vez: ele insiste.
const LANDS_FOR: f32 = 0.8;
const RESTS_FOR: f32 = 1.0;
/// O que lhe volta se ele se levanta sem que se arranque o cabo: um golpe o põe de joelhos outra vez.
const GETS_BACK: u32 = 3;
/// Quanto fica de joelhos, à espera da mão no cabo.
/// Na sala dele, a garra que erra crava no chão: é a abertura para bater.
const MISSES_FOR: f32 = 1.7;
/// Castigado o erro da garra, quanto ele demora a erguer a outra: dá para recuar.
const STAGGERS_FOR: f32 = 1.6;
const KNEELS_FOR: f32 = 9.0;
/// O que o golpe dele tira na luta, em quartos de vida.
const HIS_DAMAGE: u8 = 1;
pub const CABLES_TO_PULL: u8 = 3;
/// Na sala, os avisos duram mais: dá para ler e sair andando.
const CLAW_WARNS: f32 = 0.8;
const SWEEP_WARNS: f32 = 0.55;
/// Desequilibrado, pelo terceiro golpe ou por um tiro, quanto tempo ele não cede a outro.
pub(crate) const FIGHT_POISE: f32 = 4.0;
/// Onde ele pode aparecer, dentro da sala.
const IN_THE_ROOM: [Vec3; 3] = [Vec3 { x: 56.0, y: 0.0, z: -46.0 }, Vec3 { x: 56.0, y: 0.0, z: -52.0 }, Vec3 { x: 49.0, y: 0.0, z: -45.5 }];
/// Quanto ele leva para acabar de cair.
const FALLS_FOR: f32 = 1.6;
/// Entre ele cair e os Glitch Man se mexerem.
const BEFORE_THE_CHASE: f32 = 2.5;
/// No salvamento aberto no meio da fuga, nenhum começa mais perto do que isto.
const FAIR_GAP: f32 = 9.0;

#[derive(Clone, Default)]
pub struct Finale {
    pub cables: u8,
    /// O que ele já levou neste terço.
    pub harm: u32,
    /// Há quanto tempo morreu.
    pub dead_for: f32,
    /// Para onde se volta ao morrer. Não se salva: é ele mesmo um salvamento.
    pub rewind: Option<Box<Snapshot>>,
    in_arena: bool,
}

impl Office {
    /// A luta: do pendrive tirado até o último cabo.
    pub fn is_fight(&self) -> bool {
        self.map == Map::Office && self.marcos.has(Marco::FirstDrive) && !self.marcos.has(Marco::Defeated)
    }

    /// Ele morreu: é fugir.
    pub fn is_escape(&self) -> bool {
        self.map == Map::Office && self.marcos.has(Marco::Defeated)
    }

    /// Ele tem de estar na sala: vindo de fora, ou de lugar nenhum, aparece no ponto mais longe de quem joga.
    pub(crate) fn bring_him_inside(&mut self) {
        self.visits.done = [true; VISITS];
        if self.villain.active && !self.is_reforming() && zone_of(self.villain.at) == Some(Z_OLD_DATA_CENTER) {
            return;
        }
        let from = self.player.at;
        let far = IN_THE_ROOM.into_iter().max_by(|a, b| flat_distance(*a, from).total_cmp(&flat_distance(*b, from)));
        let at = self.his_grid.nearest_point(far.unwrap_or(IN_THE_ROOM[0]));
        self.reform.now = None;
        self.summon(at, yaw_of(self.player.at.sub(at)))
    }

    /// A folha fechada e trancada, esteja como estiver.
    pub(crate) fn bring_the_door_back(&mut self, i: usize) {
        let d = &mut self.doors[i];
        (d.is_open, d.locked, d.his_lock, d.angle, d.close_left, d.held_left) = (false, true, false, 0.0, 0.0, 0.0);
        (d.fallen, d.fall_time, d.breaking) = (0.0, 0.0, 0.0);
        self.solids[d.solid].layer = ON_DOORS;
        self.refresh_his_way()
    }

    /// A porta da sala, selada por ele enquanto dura a luta.
    pub fn is_sealed(&self, door: usize) -> bool {
        door == D_OLD_DATA_CENTER && self.is_fight() && self.reading != Reading::None
    }

    pub fn is_kneeling_for_a_cable(&self) -> bool {
        self.is_fight() && self.villain.active && self.arms.kneels && self.arms.his_stance() == Stance::Kneel
    }

    /// A luta em curso: ele à solta na sala, depois da cena da armadilha.
    pub fn is_dueling(&self) -> bool {
        self.is_fight() && self.reading == Reading::Over && self.villain.active
    }

    /// Quanto da vida dele resta, de 1 a 0: um terço por cabo.
    pub fn his_health(&self) -> f32 {
        let taken = u32::from(self.finale.cables) * THIRD + if self.arms.kneels { THIRD } else { self.finale.harm.min(THIRD) };
        1.0 - (taken as f32 / (u32::from(CABLES_TO_PULL) * THIRD) as f32).min(1.0)
    }

    /// Quanto do corpo já chegou ao chão, de 0 a 1.
    pub fn corpse(&self) -> Option<f32> {
        self.is_escape().then(|| (self.finale.dead_for / FALLS_FOR).min(1.0))
    }

    /// Quem cruza a porta da sala guarda o momento: é para lá que se volta.
    pub(crate) fn remember_the_door(&mut self) {
        if self.map != Map::Office || self.marcos.has(Marco::FirstDrive) {
            return;
        }
        let is_in = zone_of(self.player.at) == Some(Z_OLD_DATA_CENTER);
        if is_in && !self.finale.in_arena && self.downed.is_none() {
            self.finale.rewind = Some(Box::new(self.snapshot()))
        }
        self.finale.in_arena = is_in
    }

    pub(crate) fn tick_finale(&mut self, delta: f32) {
        if self.is_escape() {
            self.finale.dead_for += delta;
            return;
        }
        if !self.is_fight() || self.reading != Reading::Over {
            return;
        }
        // De pé sem que se arrancasse o cabo.
        if !self.arms.kneels && self.finale.harm >= THIRD {
            self.finale.harm = THIRD - GETS_BACK
        }
        let strike = &mut self.villain.strike.tuning;
        (strike.missed_seconds, strike.warning_seconds, strike.sweep.warning_seconds) = (MISSES_FOR, CLAW_WARNS, SWEEP_WARNS);
        (strike.landed_seconds, strike.rest_seconds) = (LANDS_FOR, RESTS_FOR);
        // Na sala não há onde se esconder dele, nem ele vai embora.
        (self.villain.strike.is_failing, self.villain.strike.falter_left, self.villain.strike.stall_clock) = (false, 0.0, 0.0);
        if !self.villain.active || self.arms.stun_left > 0.0 || self.downed.is_some() {
            return;
        }
        if self.villain.brain.mood != Mood::Chase {
            self.villain.brain.start_chase(Reason::Sight);
        }
        self.villain.brain.unseen_time = 0.0;
        self.villain.brain.target = self.player.at
    }

    /// Quanto o golpe dele tira agora.
    pub(crate) fn his_damage(&self, damage: u8) -> u8 {
        if self.is_fight() { HIS_DAMAGE } else { damage }
    }

    /// Um golpe ou um tiro nele, na luta. Devolve se este acerto o pôs de joelhos.
    pub(crate) fn harm_him(&mut self, with: Hit) -> bool {
        if self.arms.kneels {
            return false;
        }
        let amount = if with == Hit::Shot { SHOT_HARM } else { CROWBAR_HARM };
        self.finale.harm += amount;
        self.count_damage(amount as usize, THIRD as usize, with);
        if self.finale.harm < THIRD {
            let strike = &mut self.villain.strike;
            if strike.blow == Some(Blow::Missed) && !strike.second_waits {
                strike.rest_left = strike.rest_left.max(STAGGERS_FOR)
            }
            return false;
        }
        (self.arms.kneels, self.arms.stun_left, self.arms.kneel_for) = (true, KNEELS_FOR, KNEELS_FOR);
        self.villain.strike.blow = None;
        self.sound(S_BODY_FALL, self.villain.at, -2.0);
        true
    }

    /// `E` na máquina com ele de pé: eles não saem.
    pub(crate) fn try_the_cable(&mut self) {
        self.sound(S_DOOR_LOCKED, MACHINE.point(v3(0.0, 0.6, 0.4)), -4.0)
    }

    /// `E` na máquina, com ele de joelhos.
    pub fn pull_cable(&mut self) {
        if !self.is_kneeling_for_a_cable() {
            return;
        }
        self.finale.cables += 1;
        self.finale.harm = 0;
        // Cada cabo dá um respiro.
        self.life.heal(2);
        let mouth = MACHINE.point(v3(0.0, 0.6, 0.4));
        self.sound(S_PANEL_UNPLUG, mouth, 6.0);
        self.sound(S_RACKS_FALL, mouth, 0.0);
        if self.finale.cables >= CABLES_TO_PULL {
            self.defeat_him();
            return;
        }
        // Levanta-se já, sentido o puxão.
        self.arms.stun_left = self.arms.tuning.rise_seconds;
        self.grace = self.grace.max(self.arms.tuning.rise_seconds + 0.8);
        self.sound(self.his_screech(), self.villain.at.add(v3(0.0, 1.8, 0.0)), 2.0)
    }

    /// O terceiro cabo: ele cai de vez.
    fn defeat_him(&mut self) {
        self.mark(Marco::Defeated);
        self.finale.dead_for = 0.0;
        self.sound(self.his_screech(), self.villain.at.add(v3(0.0, 1.8, 0.0)), 4.0);
        self.sound(S_BODY_FALL, self.villain.at, 4.0);
        // Os sistemas voltam: as portas se soltam de uma vez, com o estalo nas três mais perto.
        let mut shut: Vec<Vec3> = self.doors.iter().filter(|door| door.locked || door.his_lock).map(|door| door.spot.at).collect();
        shut.sort_by(|a, b| flat_distance(*a, self.player.at).total_cmp(&flat_distance(*b, self.player.at)));
        for (id, at) in RELEASES.into_iter().zip(shut) {
            self.sound(id, at.add(Vec3::Y), 4.0)
        }
        self.settle_victory();
        self.life.quarters = self.life.tuning.full;
        self.raise_the_glitch_men();
        self.cut_in(Speaker::Player, PLAYER_AT_THE_MACHINE, &[11]);
        self.post(Mail::new(name_of(FROM_THE_TASK), line_of(FROM_THE_TASK, 2), About::Anything).urgent());
        self.finale.rewind = Some(Box::new(self.snapshot()))
    }

    /// O que a morte dele deixa: ele fora do jogo, tudo destrancado e a saída sem trava.
    pub(crate) fn settle_victory(&mut self) {
        self.villain.active = false;
        self.villain.strike.blow = None;
        self.villain.velocity = Vec3::ZERO;
        self.villain.body = SECOND_FORM;
        (self.arms.kneels, self.arms.stun_left, self.arms.wounds) = (false, 0.0, 0);
        self.finale.cables = CABLES_TO_PULL;
        self.reading = Reading::Over;
        (self.shard, self.glimpse, self.scene_shot) = (None, None, None);
        self.scare = Scare::Idle;
        self.reform.now = None;
        for i in 0..self.doors.len() {
            if self.doors[i].locked || self.doors[i].his_lock {
                self.unlock_door(i)
            }
        }
        self.release_exit();
        for i in 0..CLOTHS.len() {
            if CLOTHS[i].kind == ClothKind::SmallDaemon && self.cloths.all[i].state != ClothState::Away {
                self.cloths.all[i].state = ClothState::Fallen;
                self.cloths.all[i].time = self.cloths.tuning(i).fall_seconds
            }
        }
    }

    /// Todos os Glitch Man de pé outra vez, atrás de quem joga.
    fn raise_the_glitch_men(&mut self) {
        for i in 0..CLOTHS.len() {
            if CLOTHS[i].kind != ClothKind::GlitchMan {
                continue;
            }
            let c = &mut self.cloths.all[i];
            if c.state == ClothState::Away {
                (c.at, c.yaw) = (CLOTHS[i].at, radians(CLOTHS[i].yaw))
            }
            c.calm();
            (c.state, c.time, c.hits, c.reels) = (ClothState::Awake, 0.0, 0, 0.0);
            (c.blow, c.is_after, c.waking) = (None, true, BEFORE_THE_CHASE)
        }
    }

    /// De um salvamento no meio da fuga: ninguém começa em cima de quem joga.
    pub(crate) fn give_room_to_run(&mut self) {
        let from = self.player.at;
        let far = |at: Vec3| is_upstairs(at) != is_upstairs(from) || flat_distance(at, from) >= FAIR_GAP;
        for i in 0..CLOTHS.len() {
            let c = &mut self.cloths.all[i];
            if CLOTHS[i].kind != ClothKind::GlitchMan || !c.is_up() {
                continue;
            }
            if !far(c.at) {
                let posts = CLOTHS.iter().filter(|s| s.kind == ClothKind::GlitchMan && far(s.at));
                let near = posts.min_by(|a, b| flat_distance(a.at, c.at).total_cmp(&flat_distance(b.at, c.at)));
                c.at = near.map_or(c.at, |s| s.at)
            }
            (c.is_after, c.waking) = (true, 1.0)
        }
        self.grace = self.grace.max(1.5)
    }
}
