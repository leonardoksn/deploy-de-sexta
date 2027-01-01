//! The backpack: four things at most, six with the shoulder bag, one of them in the hand. What each one does only works from the
//! hand, and nothing in it is needed to get out of the building.

use crate::prelude::*;

/// Todas as vagas, e as que há sem a bolsa de ombro.
pub const PACK_SLOTS: usize = 6;
pub const BARE_SLOTS: usize = 4;
/// Seconds to bring a thing up to the hand, and to put it down.
const RAISE_SECONDS: f32 = 0.3;
const LOWER_SECONDS: f32 = 0.2;
/// Parado, com as duas mãos, para enfaixar o ferimento.
pub const WRAP_SECONDS: f32 = 3.0;
/// How long the screen tells what is in the hand, after it changes.
pub const TOLD_SECONDS: f32 = 3.5;

/// As salas de uma porta só, à chave ou de crachá: a porta e a sala de cada uma.
pub const KEY_ROOMS: [(usize, usize); 5] = [
    (D_STORAGE, Z_STORAGE),
    (D_PANTRY, Z_PANTRY),
    (D_HR, Z_HR),
    (D_AUDITORIUM, Z_AUDITORIUM),
    (D_OLD_DATA_CENTER, Z_OLD_DATA_CENTER),
];

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Carried {
    pub thing: Thing,
}

#[derive(Default)]
pub struct Pack {
    pub slots: [Option<Carried>; PACK_SLOTS],
    /// Quantos a mais há em cada vaga, além do primeiro: só os curativos e os cartuchos se empilham.
    pub extra: [u8; PACK_SLOTS],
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
    pub fn has(&self, thing: Thing) -> bool {
        self.slot_of(thing).is_some()
    }

    pub fn slot_of(&self, thing: Thing) -> Option<usize> {
        self.slots.iter().position(|c| c.is_some_and(|c| c.thing == thing))
    }

    /// As vagas ocupadas.
    pub fn count(&self) -> usize {
        self.slots.iter().flatten().count()
    }

    /// Tudo o que se carrega, contando as pilhas.
    pub fn items(&self) -> usize {
        self.count() + self.extra.iter().map(|n| usize::from(*n)).sum::<usize>()
    }

    /// Quantos há numa vaga.
    pub fn amount(&self, slot: usize) -> usize {
        self.slots[slot].map_or(0, |_| 1 + usize::from(self.extra[slot]))
    }

    /// Os cartuchos que se levam, somadas as pilhas.
    pub fn cartridges(&self) -> usize {
        (0..PACK_SLOTS).filter(|i| self.slots[*i].is_some_and(|c| c.thing == Thing::Rounds)).map(|i| self.amount(i)).sum()
    }
}

impl Office {
    /// Quantas vagas a mochila tem: mais, com a bolsa de ombro.
    pub fn pack_slots(&self) -> usize {
        if self.pockets.has(Find::Bag) { PACK_SLOTS } else { BARE_SLOTS }
    }

    pub fn is_pack_full(&self) -> bool {
        self.pack.count() >= self.pack_slots()
    }

    /// Se há lugar para ela; dos cartuchos, para uma caixa.
    pub fn fits(&self, thing: Thing) -> bool {
        match thing {
            Thing::Rounds => self.fits_rounds(self.arms.tuning.box_rounds),
            _ => self.stack_of(thing).is_some() || !self.is_pack_full(),
        }
    }

    /// Se o que está largado cabe: um monte de cartuchos, só inteiro.
    pub fn fits_loose(&self, i: usize) -> bool {
        match self.loose[i] {
            LooseSpot { thing: Thing::Rounds, count, .. } => self.fits_rounds(usize::from(count)),
            LooseSpot { thing, .. } => self.fits(thing),
        }
    }

    /// O que cabe nas pilhas começadas e nas vagas livres.
    fn fits_rounds(&self, count: usize) -> bool {
        let limit = self.arms.tuning.rounds_stack;
        let room: usize = self.pack.slots[..self.pack_slots()]
            .iter()
            .enumerate()
            .map(|(i, slot)| match slot {
                None => limit,
                Some(c) if c.thing == Thing::Rounds => limit.saturating_sub(self.pack.amount(i)),
                Some(_) => 0,
            })
            .sum();
        count <= room
    }

    /// Soma às pilhas, e o que sobra abre outra. Cartuchos não vão sozinhos para a mão. Devolve a primeira vaga que
    /// os recebeu; `None`, sem mexer em nada, quando não cabem todos.
    pub fn stow_rounds(&mut self, mut count: usize) -> Option<usize> {
        if count == 0 || !self.fits_rounds(count) {
            return None;
        }
        let limit = self.arms.tuning.rounds_stack;
        let mut first = None;
        while count > 0 {
            let slot = self.stack_of(Thing::Rounds).or_else(|| self.pack.slots.iter().position(Option::is_none))?;
            let has = self.pack.amount(slot);
            let goes = count.min(limit - has);
            self.pack.slots[slot] = Some(Carried { thing: Thing::Rounds });
            self.pack.extra[slot] = (has + goes - 1) as u8;
            count -= goes;
            first = first.or(Some(slot));
        }
        first
    }

    /// Tira um cartucho da mochila, para o tambor. Falso quando não há.
    pub fn take_cartridge(&mut self) -> bool {
        // Da última pilha, que é a que sobrou.
        let last = self.pack.slots.iter().rposition(|c| c.is_some_and(|c| c.thing == Thing::Rounds));
        last.and_then(|slot| self.drop_from_slot(slot)).is_some()
    }

    /// A vaga em que mais um se empilha.
    fn stack_of(&self, thing: Thing) -> Option<usize> {
        let limit = match thing {
            Thing::Bandage => usize::from(self.life.tuning.bandage_stack),
            Thing::Rounds => self.arms.tuning.rounds_stack,
            _ => return None,
        };
        (0..PACK_SLOTS).find(|i| self.pack.slots[*i].is_some_and(|c| c.thing == thing) && self.pack.amount(*i) < limit)
    }

    /// What is in the hand.
    pub fn held(&self) -> Option<Thing> {
        Some(self.pack.slots[self.pack.hand?]?.thing)
    }

    /// Tira um do que há na vaga.
    fn drop_from_slot(&mut self, slot: usize) -> Option<Carried> {
        if self.pack.extra[slot] > 0 {
            self.pack.extra[slot] -= 1;
            return self.pack.slots[slot];
        }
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
        self.stow(Carried { thing });
    }

    /// Takes the thing out of the hand for good.
    pub fn spend_held(&mut self) -> Option<Carried> {
        self.drop_from_slot(self.pack.hand?)
    }

    /// Puts it in the first free slot, and in the hand if it is empty. None when it does not fit. Cartuchos entram
    /// uma caixa de cada vez, por `stow_rounds`.
    pub fn stow(&mut self, carried: Carried) -> Option<usize> {
        if carried.thing == Thing::Rounds {
            return self.stow_rounds(self.arms.tuning.box_rounds);
        }
        if let Some(slot) = self.stack_of(carried.thing) {
            self.pack.extra[slot] += 1;
            self.pack.hand = self.pack.hand.or(Some(slot));
            return Some(slot);
        }
        let slot = self.pack.slots[..self.pack_slots()].iter().position(Option::is_none)?;
        self.pack.slots[slot] = Some(carried);
        self.pack.hand = self.pack.hand.or(Some(slot));
        Some(slot)
    }

    pub fn pick_up(&mut self, i: usize) {
        let LooseSpot { thing, count, .. } = self.loose[i];
        // When it does not fit, what the key does already says so.
        let stowed = match thing {
            Thing::Rounds => self.stow_rounds(usize::from(count)),
            _ => self.stow(Carried { thing }),
        };
        if stowed.is_some() {
            self.loose.remove(i);
            if thing == Thing::Crowbar {
                self.mark(Marco::Crowbar)
            }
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
        // Os cartuchos vão ao chão com a pilha inteira; do resto, um por vez.
        let count = match self.pack.slots[slot] {
            Some(Carried { thing: Thing::Rounds }) => self.pack.amount(slot) as u8,
            _ => 1,
        };
        if count > 1 {
            self.pack.extra[slot] = 0
        }
        let Some(Carried { thing }) = self.drop_from_slot(slot) else { return };
        let from = self.player.at.add(v3(0.0, 0.3, 0.0));
        let to = from.add(ahead.scale(0.55));
        let at = if line_clear(&self.solids, from, to, BLOCKS_BODY) { to } else { from };
        let at = self.within_reach(v3(at.x, 0.0, at.z));
        self.loose.push(LooseSpot { thing, at, yaw: degrees_of(self.player.yaw), thrown: false, count });
        self.sting(S_PICKUP, -10.0)
    }

    /// What the click does with the thing in the hand, once.
    fn use_held(&mut self, stands: bool) {
        match self.held() {
            Some(Thing::Mug | Thing::Stapler) => self.throw_carried(),
            Some(Thing::Crowbar) => self.start_swing(),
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
            self.choose_slot(slot.min(self.pack_slots() - 1))
        }
        let is_free = self.player.spot.is_none()
            && self.player.passage.is_none()
            && !self.player.handset.is_in_hand()
            && !self.player.paper.is_in_hand()
            && !self.wants_to_aim(&c);
        if is_free && c.fire_pressed {
            self.use_held(c.ahead == 0.0 && c.right == 0.0)
        }
        if self.pack.wrapping > 0.0 {
            c = self.tick_wrapping(delta, is_free, c)
        }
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
            self.let_go_of_bandage();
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

    // --- The keys
    /// Whether the point is in a room that the player cannot get into.
    pub fn is_shut_away(&self, at: Vec3) -> bool {
        let zone = zone_of(at);
        KEY_ROOMS.iter().any(|(door, room)| {
            zone == Some(*room) && self.doors[*door].locked && !self.doors[*door].is_open && !self.can_unlock(*door)
        })
    }
}

pub fn degrees_of(yaw: f32) -> f32 {
    yaw * 180.0 / PI
}

impl Plan {
    /// The new things.
    pub fn useful_things(&mut self) {
        for (thing, x, y, z) in [
            (Thing::Bandage, -10.0, 0.77, -50.8),
            // Na pia do banheiro e na sala 1. Os outros dois estão nas caixas da parede.
            (Thing::Bandage, 9.4, 0.87, -9.4),
            // Em cima de um caixote do depósito.
            (Thing::Crowbar, CROWBAR_AT.x, CROWBAR_AT.y, CROWBAR_AT.z),
        ] {
            self.loose.push(LooseSpot { thing, at: v3(x, y, z), yaw: x * 40.0, thrown: false, count: 1 })
        }
    }
}

const GAUZE: Look = Look { tint: v3(0.84, 0.8, 0.68), glow: WHITE, energy: 0.03, ..stuff(T_WEAVE, WHITE, 6.0) };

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
            Thing::Fuse => {
                let glass = Look { tint: v3(0.95, 0.85, 0.6), glow: WHITE, energy: 0.12, ..PAINT };
                self.turned(HERE, &[(0.017, 0.02), (0.017, 0.085)], 10, glass);
                for y in [0.0, 0.08] {
                    self.turned(HERE, &[(0.001, y), (0.021, y), (0.021, y + 0.027), (0.001, y + 0.027)], 10, METAL)
                }
            }
            Thing::Crowbar => self.crowbar(),
            // Deitada de lado.
            Thing::Gun => self.gun(placed(v3(0.0, 0.021, 0.0), v3(0.0, 0.0, 90.0)), 6, false),
            Thing::Rounds => self.ammo_box(stretched(Vec3::ZERO, v3(0.5, 0.5, 0.5))),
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
}
