//! The backpack: four things at most, one of them in the hand. What each one does only works from the
//! hand, and nothing in it is needed to get out of the building.

use crate::prelude::*;

pub const PACK_SLOTS: usize = 4;
/// Seconds to bring a thing up to the hand, and to put it down.
const RAISE_SECONDS: f32 = 0.3;
const LOWER_SECONDS: f32 = 0.2;
/// Parado, com as duas mãos, para enfaixar o ferimento.
pub const WRAP_SECONDS: f32 = 3.0;
/// How long the extinguisher sprays, and how long a piece of the floor takes of it.
pub const SPRAY_SECONDS: f32 = 6.0;
pub const SOAK_SECONDS: f32 = 1.4;
/// What was put out catches fire again.
pub const QUENCHED_SECONDS: f32 = 12.0;
/// How long the screen tells what is in the hand, after it changes.
pub const TOLD_SECONDS: f32 = 3.5;
/// With less than this in the extinguisher, the jet fails.
pub const LAST_OF_TANK: f32 = 0.25;
const SPRAY_REACH: f32 = 4.5;
/// How many small clouds there may be in the air.
const PUFFS: usize = 28;

/// The room that asks for the key: room 1. Nothing of the mission
/// is in it. By their places in `DOORS` and in `ZONES`.
#[cfg(test)]
pub const KEY_DOORS: [(usize, usize); 1] = [(D_ROOM_1, Z_ROOM_1)];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Carried {
    pub thing: Thing,
    /// Of the extinguisher, from 1 to 0.
    pub charge: f32,
}

/// Foam in the air.
#[derive(Clone, Copy)]
pub struct Puff {
    pub at: Vec3,
    velocity: Vec3,
    pub age: f32,
}

#[derive(Default)]
pub struct Pack {
    pub slots: [Option<Carried>; PACK_SLOTS],
    /// The slot whose thing is in the hand.
    pub hand: Option<usize>,
    pub is_open: bool,
    /// The slot chosen while it is open.
    pub cursor: usize,
    /// What the hand shows, and how far up, while it changes from one to the other.
    pub shown: Option<Thing>,
    pub raise: f32,
    /// Segundos que faltam para acabar de enfaixar. Largado, volta a zero, e o curativo continua na mão.
    pub wrapping: f32,
    pub is_spraying: bool,
    pub spray_clock: f32,
    pub foam: Vec<Puff>,
    /// What the hand and the bag had when that was last told on the screen, and for how much longer it is.
    pub told: (Option<usize>, [Option<Thing>; PACK_SLOTS]),
    pub told_left: f32,
    /// A fileira do inventário em que o cursor está, e a vaga dela quando não é a da mochila.
    pub row: Tier,
    pub column: usize,
    /// Onde o mouse está; `None` com quem usa só o teclado.
    pub pointer: Option<(f32, f32)>,
    /// O item diante dos olhos, e para que lado.
    pub exam: Option<Exam>,
    /// O mouse e as teclas deste quadro, para o inventário e o exame.
    pub touch: PackTouch,
    /// As pistas com algo escrito atrás que ainda não foram viradas. Não se salva: o que se carrega conta como
    /// visto dos dois lados.
    pub unturned: [bool; CLUES.len()],
}

impl Pack {
    pub fn count(&self) -> usize {
        self.slots.iter().flatten().count()
    }
}

impl Office {
    /// What is in the hand.
    pub fn held(&self) -> Option<Thing> {
        Some(self.pack.slots[self.pack.hand?]?.thing)
    }

    fn drop_from_slot(&mut self, slot: usize) -> Option<Carried> {
        let carried = self.pack.slots[slot].take()?;
        if self.pack.hand == Some(slot) {
            self.pack.hand = None;
            self.let_go_of_bandage()
        }
        Some(carried)
    }

    /// A bag with nothing else, for the tests and the pictures.
    pub fn hold_only(&mut self, thing: Thing) {
        self.pack = Pack { shown: Some(thing), raise: 1.0, ..Pack::default() };
        self.stow(Carried { thing, charge: 1.0 });
    }

    /// Takes the thing out of the hand for good.
    pub fn spend_held(&mut self) -> Option<Carried> {
        self.drop_from_slot(self.pack.hand?)
    }

    /// Puts it in the first free slot, and in the hand if it is empty. None when it does not fit.
    pub fn stow(&mut self, carried: Carried) -> Option<usize> {
        let slot = self.pack.slots.iter().position(Option::is_none)?;
        self.pack.slots[slot] = Some(carried);
        self.pack.hand = self.pack.hand.or(Some(slot));
        Some(slot)
    }

    pub fn pick_up(&mut self, i: usize) {
        if self.loose[i].thing == Thing::Key {
            self.loose.remove(i);
            self.take_find(Find::OfficeKey);
            return;
        }
        let LooseSpot { thing, charge, .. } = self.loose[i];
        // When it does not fit, what the key does already says so.
        if self.stow(Carried { thing, charge }).is_some() {
            self.loose.remove(i);
            self.sting(S_PICKUP, -4.0)
        }
    }

    /// The slot goes to the hand; the one that is already there goes back to the bag.
    pub fn choose_slot(&mut self, slot: usize) {
        self.let_go_of_bandage();
        self.pack.hand = if self.pack.hand == Some(slot) || self.pack.slots[slot].is_none() { None } else { Some(slot) };
        self.put_phone_away();
        self.sting(S_PICKUP, -12.0)
    }

    /// On the floor beside the player, where it can be taken again.
    pub fn put_down(&mut self, slot: usize) {
        let ahead = forward_of(self.player.yaw);
        let Some(Carried { thing, charge }) = self.drop_from_slot(slot) else { return };
        let from = self.player.at.add(v3(0.0, 0.3, 0.0));
        let to = from.add(ahead.scale(0.55));
        let at = if line_clear(&self.solids, from, to, BLOCKS_BODY) { to } else { from };
        let at = self.within_reach(v3(at.x, 0.0, at.z));
        self.loose.push(LooseSpot { thing, at, yaw: degrees_of(self.player.yaw), thrown: false, charge });
        self.sting(S_PICKUP, -10.0)
    }

    /// What the click does with the thing in the hand, once.
    fn use_held(&mut self, stands: bool) {
        match self.held() {
            Some(Thing::Mug | Thing::Stapler) => self.throw_carried(),
            Some(Thing::Bandage) if self.pack.wrapping <= 0.0 && stands => {
                if self.life.is_hurt() {
                    self.pack.wrapping = WRAP_SECONDS
                } else {
                    self.notice("Nenhum ferimento para enfaixar.")
                }
            }
            _ => {}
        }
    }

    /// Before everything else the player does. With the bag open the hands are busy and the feet stand
    /// still, but the floor does not wait. Returns what is left to do.
    pub fn tick_pack(&mut self, delta: f32, mut c: Controls) -> Controls {
        if c.pack_pressed && self.player.passage.is_none() {
            self.pack.is_open ^= true;
            self.pack.cursor = self.pack.hand.unwrap_or(0);
            (self.pack.row, self.pack.pointer, self.pack.exam) = (Tier::Pack, None, None);
            self.pack.touch = PackTouch::default();
            self.put_phone_away();
            self.sting(S_STEP_PLAYER, -14.0)
        }
        // Fechada por quem a fechou, ela não deixa nada diante dos olhos.
        if !self.wants_cursor() {
            self.pack.exam = None
        }
        if self.pack.is_open {
            self.browse_pack(delta, c);
            c = Controls { crouch: c.crouch, ..Controls::default() }
        } else if let Some(slot) = c.slot_pressed {
            self.choose_slot(slot.min(PACK_SLOTS - 1))
        }
        let is_free = self.player.spot.is_none()
            && self.player.passage.is_none()
            && !self.player.handset.is_in_hand()
            && !self.player.paper.is_in_hand()
            && !self.showdown.holds_gun();
        if is_free && c.fire_pressed {
            self.use_held(c.ahead == 0.0 && c.right == 0.0)
        }
        if self.pack.wrapping > 0.0 {
            c = self.tick_wrapping(delta, is_free, c)
        }
        let sprays = is_free && c.fire_held && self.held() == Some(Thing::Extinguisher) && self.pack.raise > 0.7;
        self.tick_spray(delta, sprays);
        let wanted = if is_free { self.held() } else { None };
        let pack = &mut self.pack;
        if pack.shown != wanted {
            pack.raise = move_toward(pack.raise, 0.0, delta / LOWER_SECONDS);
            if pack.raise <= 0.0 {
                pack.shown = wanted
            }
        } else if wanted.is_some() {
            pack.raise = move_toward(pack.raise, 1.0, delta / RAISE_SECONDS)
        }
        let now = (pack.hand, pack.slots.map(|slot| slot.map(|carried| carried.thing)));
        if pack.told != now {
            (pack.told, pack.told_left) = (now, TOLD_SECONDS)
        } else if !pack.is_open {
            pack.told_left = (pack.told_left - delta).max(0.0)
        }
        c
    }

    /// Whether the screen shows the slots and what the thing in the hand does: for a while after it
    /// changes, and never with the hands busy.
    pub fn tells_hand(&self) -> bool {
        self.pack.told_left > 0.0 && self.doing().is_none()
    }

    /// Um passo do curativo. Andar, `E` ou qualquer coisa que tire as mãos dele o larga.
    fn tick_wrapping(&mut self, delta: f32, is_free: bool, mut c: Controls) -> Controls {
        let is_still = c.ahead == 0.0 && c.right == 0.0 && !c.use_pressed && !self.player.aiming;
        // O toque que larga não faz mais nada.
        c.use_pressed = false;
        if !is_free || !is_still || self.held() != Some(Thing::Bandage) {
            self.let_go_of_bandage();
            return c;
        }
        self.pack.wrapping -= delta;
        self.player.velocity = Vec3::ZERO;
        if self.pack.wrapping > 0.0 {
            self.cues.push(Cue::Keep { id: S_GAUZE, at: self.player.at.add(v3(0.0, 1.1, 0.0)), db: 0.0 })
        } else {
            // Gasto antes de largar: some da mão.
            self.spend_held();
            self.life.heal(self.life.tuning.bandage_heal)
        }
        Controls { crouch: c.crouch, turn: c.turn, tilt: c.tilt, ..Controls::default() }
    }

    /// Larga o curativo no meio: o som para, e nada se perde.
    pub fn let_go_of_bandage(&mut self) {
        if self.pack.wrapping != 0.0 {
            self.pack.wrapping = 0.0;
            self.cues.push(Cue::Stop(S_GAUZE))
        }
    }

    fn tick_spray(&mut self, delta: f32, sprays: bool) {
        for p in &mut self.pack.foam {
            p.age += delta;
            p.velocity = p.velocity.scale(1.0 - 1.8 * delta).add(v3(0.0, -1.2 * delta, 0.0));
            p.at = p.at.add(p.velocity.scale(delta));
            p.at.y = p.at.y.max(0.05)
        }
        self.pack.foam.retain(|p| p.age < 0.9);
        let Some(slot) = self.pack.hand.filter(|_| sprays) else {
            if std::mem::replace(&mut self.pack.is_spraying, false) {
                self.hush_spray()
            }
            return;
        };
        let Some(Some(held)) = self.pack.slots.get_mut(slot) else { return };
        if held.charge <= 0.0 {
            if !std::mem::replace(&mut self.pack.is_spraying, true) {
                self.sting(S_DENIED, -14.0)
            }
            return;
        }
        held.charge = (held.charge - delta / SPRAY_SECONDS).max(0.0);
        let is_last = held.charge <= 0.0;
        let gap = if held.charge < LAST_OF_TANK { 0.16 } else { 0.05 };
        if !self.pack.is_spraying {
            self.pack.is_spraying = true;
            self.pack.spray_clock = 0.0
        }
        let before = self.pack.spray_clock;
        self.pack.spray_clock += delta;
        let every = |seconds: f32| before == 0.0 || (before / seconds) as usize != ((before + delta) / seconds) as usize;
        let gaze = self.player.gaze();
        if every(0.4) {
            self.make_noise(self.player.at, 5.0)
        }
        self.cues.push(Cue::Keep { id: S_SPRAY, at: self.eye().add(gaze.scale(0.5)), db: 0.0 });
        if is_last {
            self.hush_spray()
        }
        if every(gap) && self.pack.foam.len() < PUFFS {
            let right = v3(-forward_of(self.player.yaw).z, 0.0, forward_of(self.player.yaw).x);
            let mut stray = || self.rng.range_f32(-0.6, 0.6);
            let stray = v3(stray(), stray(), stray());
            let at = if self.assisted {
                // Do bico, na mão esquerda.
                self.player.at.add(forward_of(self.player.yaw).scale(0.72)).sub(right.scale(0.15)).add(v3(0.0, 1.06, 0.0))
            } else {
                self.eye().add(gaze.scale(0.6)).add(right.scale(0.14)).sub(v3(0.0, 0.14, 0.0))
            };
            // At the foot of the flames, when there are any.
            let way = self.burning_ahead().map_or(gaze, |(_, foot)| foot.add(v3(0.0, 0.4, 0.0)).sub(at).normalize_or_zero());
            let velocity = way.scale(6.5).add(stray);
            self.pack.foam.push(Puff { at, velocity, age: 0.0 })
        }
        self.soak_fire(delta)
    }

    /// O jato para e a válvula estala.
    fn hush_spray(&mut self) {
        self.cues.push(Cue::Stop(S_SPRAY));
        self.sting(S_SWITCH, -8.0)
    }

    /// The nearest burning piece of the floor in front, and where to aim: where it begins, but never at the player's own feet.
    fn burning_ahead(&self) -> Option<(usize, Vec3)> {
        let (from, ahead) = (self.player.at, forward_of(self.player.yaw));
        let is_clear = |at: Vec3| line_clear(&self.solids, from.add(Vec3::Y), at.add(Vec3::Y), BLOCKS_WALKER);
        let fire = self.fire.as_ref()?;
        let steps = (SPRAY_REACH / 0.4) as usize;
        let mut points = (0..=steps).map(|i| from.add(ahead.scale(i as f32 * 0.4)));
        let (i, at) =
            points.find_map(|at| fire.piece_at(at).filter(|i| fire.strength(*i) > 0.0 && is_clear(at)).map(|i| (i, at)))?;
        Some((i, from.add(ahead.scale(flat_distance(from, at).max(2.6)))))
    }

    fn soak_fire(&mut self, delta: f32) {
        let Some((i, _)) = self.burning_ahead() else { return };
        let Some(fire) = &mut self.fire else { return };
        fire.pieces[i].soaked += delta / SOAK_SECONDS;
        if fire.pieces[i].soaked < 1.0 {
            return;
        }
        fire.pieces[i].soaked = 0.0;
        fire.pieces[i].starts = fire.age + KINDLING + QUENCHED_SECONDS;
        if fire.blocked == Some(i) {
            fire.blocked = None
        }
    }

    // --- The keys
    /// Whether the point is in a room that the player cannot get into.
    pub fn is_shut_away(&self, at: Vec3) -> bool {
        const ROOMS: [(usize, usize); 3] = [(D_ROOM_1, Z_ROOM_1), (D_STORAGE, Z_STORAGE), (D_PANTRY, Z_PANTRY)];
        let zone = zone_of(at);
        ROOMS.iter().any(|(door, room)| {
            zone == Some(*room) && self.doors[*door].locked && !self.doors[*door].is_open && !self.pockets.opens(bolt_of(*door))
        })
    }

    /// Leaves only one key on the floor.
    pub fn keep_one_key(&mut self, seed: usize) {
        let keys = self.loose.iter().filter(|l| l.thing == Thing::Key).count();
        let chosen = Rng::seeded(seed as u64 * 7 + 91).below(keys.max(1));
        let mut seen = 0;
        self.loose.retain(|l| {
            let is_key = l.thing == Thing::Key;
            seen += usize::from(is_key);
            !is_key || seen == chosen + 1
        })
    }
}

pub fn degrees_of(yaw: f32) -> f32 {
    yaw * 180.0 / PI
}

impl Plan {
    /// The new things. The keys are places for the only one of each match.
    pub fn useful_things(&mut self) {
        for (thing, x, y, z) in [
            (Thing::Extinguisher, 6.4, 0.0, -52.0),
            (Thing::Extinguisher, -13.0, 0.0, -52.5),
            (Thing::Extinguisher, 15.5, 0.0, -12.4),
            (Thing::Fuse, 9.4, 0.87, -9.4),
            (Thing::Fuse, 0.5, 0.77, -50.6),
            (Thing::Bandage, -10.0, 0.77, -50.8),
            (Thing::Bandage, 0.9, 0.77, -52.2),
            (Thing::Bandage, -9.25, 0.77, -18.75),
            (Thing::Bandage, -8.5, 0.77, -74.9),
            (Thing::Key, -1.6, 0.77, -13.9),
            (Thing::Key, -6.6, 0.77, -12.4),
            (Thing::Key, 3.2, 0.77, -17.4),
            (Thing::Crowbar, 12.4, 0.0, -28.2),
        ] {
            self.loose.push(LooseSpot { thing, at: v3(x, y, z), yaw: x * 40.0, thrown: false, charge: 1.0 })
        }
    }
}

const GAUZE: Look = Look { tint: v3(0.84, 0.8, 0.68), glow: WHITE, energy: 0.03, ..stuff(T_WEAVE, WHITE, 6.0) };
const SAFETY_RED: Look = Look { tint: v3(0.85, 0.08, 0.06), glow: WHITE, energy: 0.05, ..PAINT };

impl Mesh {
    /// Resting where it stands, around the origin.
    pub fn thing_of(&mut self, thing: Thing) {
        match thing {
            Thing::Mug => self.mug(HERE),
            Thing::Stapler => self.stapler(HERE),
            Thing::Bandage => {
                // O pacote da gaze, com a tarja, e o rolo da faixa deitado em cima, com a ponta solta.
                let wrap = Look { tint: v3(0.72, 0.76, 0.7), glow: WHITE, energy: 0.03, ..PAINT };
                self.box_of(HERE, v3(0.13, 0.018, 0.1), v3(0.0, 0.009, 0.0), wrap);
                self.box_of(HERE, v3(0.131, 0.019, 0.02), v3(0.0, 0.009, 0.03), stuff(T_PLAIN, v3(0.16, 0.3, 0.24), 1.0));
                let lying = placed(v3(0.042, 0.05, -0.008), v3(0.0, 0.0, 90.0));
                self.turned(lying, &[(0.001, 0.0), (0.01, 0.0), (0.032, 0.001), (0.032, 0.083), (0.01, 0.084), (0.001, 0.084)], 12, GAUZE);
                let core = Look { tint: v3(0.35, 0.32, 0.26), ..PAINT };
                self.turned(lying, &[(0.001, -0.001), (0.009, -0.001), (0.009, 0.085), (0.001, 0.085)], 8, core);
                self.block(HERE, v3(0.08, 0.003, 0.05), v3(0.0, 0.022, 0.034), WHITE, GAUZE, v3(12.0, 0.0, 0.0))
            }
            Thing::Extinguisher => {
                let body = [(0.066, 0.0), (0.072, 0.02), (0.072, 0.33), (0.055, 0.385), (0.024, 0.41), (0.02, 0.44)];
                self.turned(HERE, &body, 14, SAFETY_RED);
                self.turned(HERE, &[(0.0735, 0.13), (0.0735, 0.25)], 14, stuff(T_PLAIN, v3(0.95, 0.92, 0.8), 2.0));
                self.box_of(HERE, v3(0.03, 0.03, 0.05), v3(0.0, 0.45, 0.0), IRON);
                self.block(HERE, v3(0.022, 0.012, 0.15), v3(0.0, 0.462, 0.05), WHITE, IRON, v3(-6.0, 0.0, 0.0));
                self.block(HERE, v3(0.022, 0.01, 0.15), v3(0.0, 0.5, 0.05), v3(0.9, 0.1, 0.08), PAINT, v3(-18.0, 0.0, 0.0));
                let hose = [(0.0, 0.45, -0.02), (-0.05, 0.44, -0.07), (-0.095, 0.34, -0.05), (-0.1, 0.2, -0.02)];
                self.wire(HERE, &hose, 0.011, 6, PLASTIC_DARK);
                let horn = placed(v3(-0.1, 0.1, -0.02), NO_TURN);
                self.turned(horn, &[(0.026, 0.0), (0.012, 0.1), (0.001, 0.101)], 10, PLASTIC_DARK)
            }
            Thing::Fuse => {
                let glass = Look { tint: v3(0.95, 0.85, 0.6), glow: WHITE, energy: 0.12, ..PAINT };
                self.turned(HERE, &[(0.017, 0.02), (0.017, 0.085)], 10, glass);
                for y in [0.0, 0.08] {
                    self.turned(HERE, &[(0.001, y), (0.021, y), (0.021, y + 0.027), (0.001, y + 0.027)], 10, METAL)
                }
            }
            Thing::Crowbar => self.crowbar(),
            Thing::Key => {
                let brass = Look { tint: v3(1.0, 0.72, 0.25), glow: WHITE, energy: 0.08, ..METAL };
                self.wire(
                    HERE,
                    &[(0.0, 0.006, 0.03), (0.026, 0.006, 0.055), (0.0, 0.006, 0.08), (-0.026, 0.006, 0.055), (0.0, 0.006, 0.03)],
                    0.006,
                    6,
                    brass,
                );
                self.box_of(HERE, v3(0.011, 0.009, 0.1), v3(0.0, 0.006, -0.02), brass);
                self.box_of(HERE, v3(0.024, 0.008, 0.012), v3(0.012, 0.006, -0.06), brass);
                self.box_of(HERE, v3(0.018, 0.008, 0.01), v3(0.01, 0.006, -0.04), brass);
                self.block(HERE, v3(0.05, 0.004, 0.075), v3(-0.03, 0.003, 0.12), v3(0.9, 0.2, 0.15), PAINT, v3(0.0, 25.0, 0.0))
            }
        }
    }

    /// One unit across, to be stretched.
    pub fn puff(&mut self) {
        self.ball(HERE, v3(0.5, 0.5, 0.5), 7, Look { tint: v3(1.0, 1.0, 1.0), glow: WHITE, energy: 0.1, ..PAINT })
    }
}
