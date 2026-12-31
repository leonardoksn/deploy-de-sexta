//! The things there are to do on the floor, for the players that play by themselves: the robots of
//! the tests, the screenshots and the measurements.

use crate::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Errand {
    Task(Job),
    /// Ir até um papel e lê-lo.
    Read(Clue),
    /// Olhar de perto um ponto do cenário.
    Examine(Evidence),
    /// Abrir a gaveta ou forçar o armário.
    Open(usize),
    /// Pegar para os bolsos.
    Take(Find),
    Crowbar,
    Gun,
    /// Tirar da gaveta o disco da primeira noite.
    Disc,
    /// Fazer tudo o que a máquina velha pede, até ligar o pendrive.
    Machine,
    Reader,
    /// Os trancos na porta da escada.
    Force,
    Leave,
}

fn loose_crowbar(o: &Office) -> Vec3 {
    o.loose.iter().find(|l| l.thing == Thing::Crowbar).map_or(o.player.at, |l| l.at.add(v3(0.0, 0.05, 0.0)))
}

/// The nearest place around the thing from which it is in sight and can be taken.
fn beside(o: &Office, badge: Vec3) -> Vec3 {
    let around = (0..48).map(|k| {
        let away = v3(0.0, 0.0, 0.7 + 0.3 * (k / 16) as f32);
        o.grid.nearest_point(v3(badge.x, 0.0, badge.z).add(turn_y(away, k as f32 * TAU / 16.0)))
    });
    let serves = |at: &Vec3| {
        let eye = at.add(v3(0.0, 1.58, 0.0));
        flat_distance(*at, badge) < 1.5 && line_clear(&o.solids, eye, badge, BLOCKS_BODY)
    };
    let cost = |at: &Vec3| flat_distance(*at, o.player.at);
    around.filter(serves).min_by(|a, b| cost(a).total_cmp(&cost(b))).unwrap_or(o.grid.nearest_point(badge))
}

impl Errand {
    pub fn is_done(&self, o: &Office) -> bool {
        match *self {
            Errand::Task(job) => o.sabotage.is_done(job),
            Errand::Read(clue) => o.puzzles.has_read(clue),
            Errand::Examine(evidence) => o.looked.has(evidence),
            Errand::Open(i) => o.stashes[i],
            Errand::Take(find) => o.pockets.has(find),
            Errand::Crowbar => o.pack.slots.iter().flatten().any(|c| c.thing == Thing::Crowbar),
            Errand::Disc => {
                let right = Some(o.puzzles.solutions.first_night);
                o.discs.carried == right || o.machine.disc == right
            }
            Errand::Machine => o.marcos.has(Marco::FirstDrive) && o.machine.plug == Plug::Away,
            Errand::Reader => o.exit.lock != Lock::Locked || o.is_exit_held(),
            Errand::Force => o.exit.lock == Lock::Open,
            Errand::Leave => o.mission.won,
            Errand::Gun => o.showdown.stage != Stage::Peace,
        }
    }

    /// Where to stand for it.
    pub fn stand(&self, o: &Office) -> Vec3 {
        let at = match *self {
            Errand::Gun => GUN_CASE.point(v3(0.1, 0.0, 1.1)),
            Errand::Take(find) => return beside(o, o.find_at(find).unwrap_or(o.player.at)),
            Errand::Crowbar => return beside(o, loose_crowbar(o)),
            Errand::Open(i) => STASHES[i].stand.point(v3(0.0, 0.0, 0.9)),
            Errand::Task(job) => job.stand().point(v3(0.0, 0.0, if job == Job::Mail { 1.1 } else { 0.9 })),
            Errand::Read(clue) => o.clue_place(clue).front,
            Errand::Examine(evidence) => {
                let spot = evidence.spot(o);
                let away = v3(spot.eye.x - spot.at.x, 0.0, spot.eye.z - spot.at.z).normalize_or_zero();
                v3(spot.at.x, 0.0, spot.at.z).add(away.scale(1.1))
            }
            Errand::Disc => DISC_BANK.point(v3(0.0, 0.0, 0.95)),
            Errand::Machine => MACHINE.point(v3(0.0, 0.0, 1.0)),
            Errand::Reader | Errand::Force => EXIT.point(v3(0.4, 0.0, 0.9)),
            Errand::Leave => EXIT.point(v3(0.0, 0.0, 0.7)),
        };
        o.grid.nearest_point(at)
    }

    /// What to look at while doing it.
    pub fn aim(&self, o: &Office) -> Vec3 {
        match *self {
            Errand::Read(clue) => o.clue_place(clue).at,
            Errand::Examine(evidence) => evidence.spot(o).at,
            Errand::Open(i) => {
                let b = stash_box(i);
                b.lo.add(b.hi).scale(0.5)
            }
            Errand::Take(find) => o.find_at(find).unwrap_or(o.player.at),
            Errand::Crowbar => loose_crowbar(o),
            Errand::Gun => GUN_CASE.point(v3(0.0, 1.35, 0.12)),
            Errand::Disc => DISC_BANK.point(v3(0.0, 1.0, 0.25)),
            Errand::Machine => MACHINE.point(v3(0.0, 1.2, 0.3)),
            Errand::Task(Job::Mail) => MAIL_DESK.point(v3(0.0, 1.0, 0.0)),
            Errand::Task(job) => job.stand().point(v3(0.0, if job == Job::Screen { 1.45 } else { 1.4 }, 0.1)),
            Errand::Leave => EXIT.point(v3(0.0, 1.5, -4.0)),
            Errand::Reader | Errand::Force => EXIT.point(v3(0.9, 1.2, 0.1)),
        }
    }
}

/// Entre um toque e outro no painel, como quem lê o que está fazendo.
pub const PRESS_PACE: f32 = 0.3;

impl Bot {
    /// The controls that get it done: goes there, looks and uses, or keeps the key down.
    pub fn run_errand(&mut self, o: &Office, e: Errand, run: bool, delta: f32) -> Controls {
        // Com um painel aberto, as teclas são dele: resolve o que sabe, ou fecha o que não é o pedido.
        match o.panel {
            Some(Panel::Job(job)) if e == Errand::Task(job) => {
                self.press_left -= delta;
                if self.press_left > 0.0 {
                    return Controls::default();
                }
                self.press_left = PRESS_PACE;
                return o.known_press().map_or(Controls::default(), controls_of);
            }
            Some(Panel::Discs) if e == Errand::Disc => {
                self.press_left -= delta;
                if self.press_left > 0.0 {
                    return Controls::default();
                }
                self.press_left = PRESS_PACE;
                return o.disc_hands(o.puzzles.solutions.first_night);
            }
            Some(Panel::Machine) if e == Errand::Machine => return o.machine_hands(true),
            Some(_) => return Controls { use_pressed: true, ..Controls::default() },
            None => {}
        }
        if o.descent.is_some() {
            return o.descent_hands();
        }
        let goal = e.stand(o);
        // Once there, a small push does not count.
        let near = flat_distance(o.player.at, goal) < (if self.working { 0.6 } else { 0.25 });
        if !near {
            self.working = false;
            return self.walk_to(o, goal, run, delta);
        }
        self.working = true;
        let look = Bot::look_at(o, e.aim(o));
        if e == Errand::Leave {
            return Controls { ahead: 1.0, run, ..look };
        }
        // Looks first, then presses and keeps the key down.
        if look.turn.abs() > 0.02 || look.tilt.abs() > 0.02 {
            return look;
        }
        // A mão alcança menos do que o olhar: chega junto, até não ser mais a porta do lado.
        if o.working.is_none() && o.reaching.is_none() && matches!(o.target(), None | Some(Target::Door(_))) {
            return Controls { ahead: 0.6, ..look };
        }
        self.press_left -= delta;
        if self.press_left > 0.0 {
            return Controls { use_held: true, ..look };
        }
        self.press_left = 0.5;
        // Nas esperas, um toque a mais larga o que se segurava.
        let holds = e == Errand::Force;
        Controls { use_pressed: !holds || o.working.is_none(), use_held: true, ..look }
    }
}

/// The closest closed hiding place, in a straight line.
pub fn nearest_hideout(o: &Office, at: Vec3) -> usize {
    let gap = |i: &usize| flat_distance(o.hideouts[*i].place.entrance, at);
    (0..o.closed_hideouts).min_by(|a, b| gap(a).total_cmp(&gap(b))).unwrap()
}
