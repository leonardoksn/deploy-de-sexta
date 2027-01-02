//! From the night to the saved game and back. What is left out, and why, is listed by the test that
//! takes `Office` apart, in `snapshot_tests.rs`.

use crate::prelude::*;

const FALLEN_LONG_AGO: f32 = 60.0;

fn flags(into: &mut [bool], from: &[bool]) {
    for (into, from) in into.iter_mut().zip(from) {
        *into = *from
    }
}

impl Office {
    pub fn snapshot(&self) -> Snapshot {
        // No meio da luta não há atalho: quem salva ali volta à porta da sala.
        if self.is_fight()
            && let Some(door) = &self.finale.rewind
        {
            return (**door).clone();
        }
        let p = &self.player;
        let mut loose: Vec<SavedLoose> = self
            .loose
            .iter()
            .map(|l| SavedLoose { thing: l.thing, at: [l.at.x, l.at.y, l.at.z], yaw: l.yaw, thrown: l.thrown, count: l.count })
            .collect();
        // A stapler in the air is on the floor when the game comes back; a mug breaks either way.
        if let Some(flight) = self.flight
            && flight.thing == Thing::Stapler
        {
            let at = [flight.at.x, 0.0, flight.at.z];
            loose.push(SavedLoose { thing: flight.thing, at, yaw: 0.0, thrown: true, count: 1 })
        }
        let (marks, doors_seen, last_throw) = self.memory.saved();
        Snapshot {
            map: self.map,
            marks,
            doors_seen,
            last_throw,
            seed: self.seed as u64,
            // Who counts it is the session.
            play_time: 0.0,
            elapsed: self.elapsed,
            player: [p.at.x, p.at.z, p.yaw, p.pitch],
            crouching: p.crouching,
            crouch_latched: p.crouch_latched,
            battery_charge: p.battery.charge,
            battery_on: p.battery.is_on,
            life: self.life.quarters,
            life_chip: self.life.chipped,
            gun: self.has_gun(),
            rounds: self.arms.rounds,
            spare: 0,
            ammo_stacks: true,
            marcos: self.marcos.saved(),
            notes: self.notebook.saved(),
            looked: self.looked.seen.to_vec(),
            cloths: self.cloths.saved(),
            visits: std::array::from_fn(|i| self.visits.done[i]),
            later_visits: std::array::from_fn(|i| self.visits.done[i + 3]),
            stays: self.waves.stays.unwrap_or(0.0),
            truce_left: self.waves.truce_left,
            doors_fallen: self.doors.iter().map(|d| d.fallen).collect(),
            jobs_done: JOBS.map(|job| self.sabotage.is_done(job)),
            papers_read: self.puzzles.read.to_vec(),
            terminal: self.puzzles.terminal,
            typed: self.puzzles.typed,
            typed_len: self.puzzles.typed_len,
            cables: self.puzzles.cables,
            flipped: self.puzzles.flipped,
            doors_open: self.doors.iter().map(|d| d.is_open).collect(),
            doors_locked: self.doors.iter().map(|d| d.locked).collect(),
            doors_his: self.doors.iter().map(|d| d.his_lock).collect(),
            finds: self.pockets.finds,
            doors_tried: self.doors.iter().map(|d| d.tried).collect(),
            doors_crossed: self.doors.iter().map(|d| d.crossed).collect(),
            stashes: self.stashes,
            quest_marcos: self.quest.marcos.saved(),
            quest_taken: self.quest.taken,
            quest_spent: self.quest.spent,
            quest_levers: self.quest.levers,
            quest_lockers: self.quest.lockers,
            quest_printing: self.quest.printing,
            // O que ela ainda ia recusar volta para a mão.
            disc: self.discs.carried.or(self.machine.disc.filter(|_| self.machine.settling > 0.0)),
            machine: self.machine.saved(),
            cupboards_open: self.shuts.iter().map(|s| s.is_open).collect(),
            cupboards_opened: self.shuts.iter().map(|s| s.was_opened).collect(),
            pickups_taken: self.pickups.iter().map(|p| p.taken).collect(),
            loose,
            pack: self.pack.slots,
            pack_extra: self.pack.extra,
            hand: self.pack.hand,
            breakers: self
                .breakers
                .iter()
                .map(|b| SavedBreaker { dark_left: b.dark_left, rest_left: b.rest_left, is_powered: b.is_powered })
                .collect(),
            aid_taken: self.aid.taken,
            scare: match self.scare {
                Scare::Idle => 0,
                Scare::Coming(_) | Scare::Staring(_) => 1,
                Scare::Hunting => 2,
            },
            visited: self.visited.to_vec(),
            searched: self.searched.to_vec(),
            discovered: self.discovered,
            intro_sent: self.intro_sent,
            announced: self.announced,
            arrived: self.arrived,
            villain_active: self.villain.active || self.is_reforming(),
            villain: self.reform.now.map_or([self.villain.at.x, self.villain.at.z, self.villain.yaw], |now| [now.at.x, now.at.z, now.yaw]),
        }
    }

    /// The same night, as it was saved. The villain comes back patrolling, resting and not too near.
    pub fn restore(plan: &Plan, s: &Snapshot, with_villain: bool) -> Office {
        let mut o = Office::new(plan, s.seed as usize);
        // No mercado ele ainda não anda.
        o.with_villain = with_villain && plan.map == Map::Office;
        // Um arquivo mexido à mão não pode levar os painéis para fora deles.
        let q = &mut o.puzzles;
        flags(&mut q.read, &s.papers_read);
        q.terminal = s.terminal.map(|digit| digit % 10);
        q.typed = s.typed.map(|digit| digit % 10);
        q.typed_len = s.typed_len.min(CODE - 1);
        q.cables = s.cables.map(|port| port.filter(|port| usize::from(*port) < CABLES));
        q.flipped = s.flipped.min(LEVERS);
        o.restore_jobs(s.jobs_done);
        o.arms.rounds = s.rounds.min(o.arms.tuning.magazine);
        o.marcos = Marcos::restored(&s.marcos);
        o.notebook = Notebook::restored(&s.notes);
        flags(&mut o.looked.seen, &s.looked);
        o.cloths = Cloths::restored(&s.cloths);
        o.visits.done = std::array::from_fn(|i| if i < 3 { s.visits[i] } else { s.later_visits[i - 3] });
        o.elapsed = s.elapsed;
        let p = &mut o.player;
        (p.at, p.yaw, p.pitch) = (v3(s.player[0], 0.0, s.player[1]), s.player[2], s.player[3]);
        (p.crouching, p.crouch_latched) = (s.crouching, s.crouch_latched);
        if p.crouching {
            p.height = p.tuning.crouch_height
        }
        (p.battery.charge, p.battery.is_on) = (s.battery_charge.clamp(0.0, p.tuning.battery_seconds), s.battery_on);
        o.life.quarters = s.life.clamp(1, o.life.tuning.full);
        o.life.chipped = s.life_chip;
        for (i, door) in o.doors.iter_mut().enumerate() {
            // Um arquivo de antes das trancas abre as que são novas; a divisa segue a corta-fogo de rede de baixo.
            let is_shut = i == D_DIVIDE && s.doors_locked.get(D_FIRE_NORTH) == Some(&true);
            door.locked = s.doors_locked.get(i).copied().unwrap_or(is_shut);
            door.his_lock = s.doors_his.get(i).copied().unwrap_or(false);
            door.tried = s.doors_tried.get(i).copied().unwrap_or(false);
            door.crossed = s.doors_crossed.get(i).copied().unwrap_or(false);
            door.is_open = s.doors_open.get(i).copied().unwrap_or(door.is_open);
            door.angle = if door.is_open { door.spot.open_degrees } else { 0.0 };
            o.solids[door.solid].layer = if door.is_open { 0 } else { ON_DOORS };
        }
        o.stashes = s.stashes;
        // Os cartões e o armário saem da semente.
        let q = &mut o.quest;
        q.marcos = MarketMarcos::restored(&s.quest_marcos);
        (q.taken, q.spent, q.levers, q.lockers) = (s.quest_taken, s.quest_spent, s.quest_levers, s.quest_lockers);
        q.printing = s.quest_printing.max(0.0);
        o.discs.carried = s.disc.filter(|disc| usize::from(*disc) < DISCS);
        o.machine = Machine::restored(s.machine, o.puzzles.solutions.first_night, o.marcos.has(Marco::FirstDrive));
        for (i, shut) in o.shuts.iter_mut().enumerate() {
            shut.is_open = s.cupboards_open.get(i).copied().unwrap_or(false);
            shut.was_opened = s.cupboards_opened.get(i).copied().unwrap_or(false);
            shut.out = if shut.is_open { 1.0 } else { 0.0 }
        }
        flags(&mut o.pockets.finds, &s.finds);
        for (i, side) in s.doors_fallen.iter().enumerate().take(o.doors.len()).filter(|(_, side)| **side != 0.0) {
            o.bring_down(i, *side)
        }
        o.refresh_his_way();
        for (pickup, taken) in o.pickups.iter_mut().zip(&s.pickups_taken) {
            pickup.taken = *taken
        }
        o.loose = s
            .loose
            .iter()
            .map(|l| LooseSpot { thing: l.thing, at: v3(l.at[0], l.at[1], l.at[2]), yaw: l.yaw, thrown: l.thrown, count: l.count })
            .collect();
        o.pack.slots = s.pack;
        // Numa vaga vazia não sobra pilha.
        o.pack.extra = std::array::from_fn(|i| if s.pack[i].is_some() { s.pack_extra[i] } else { 0 });
        o.pack.hand = s.hand.filter(|slot| s.pack.get(*slot).is_some_and(Option::is_some));
        // Um arquivo de antes, em que a arma não era item: ela ganha uma vaga, ou fica no chão, ao lado.
        if s.gun && !o.has_gun() && o.stow(Carried { thing: Thing::Gun }).is_none() {
            o.loose.push(LooseSpot { thing: Thing::Gun, at: o.player.at, yaw: 0.0, thrown: false, count: 1 })
        }
        if !s.ammo_stacks {
            o.stack_old_rounds(s.spare)
        }
        for (breaker, saved) in o.breakers.iter_mut().zip(&s.breakers) {
            (breaker.dark_left, breaker.rest_left, breaker.is_powered) = (saved.dark_left, saved.rest_left, saved.is_powered)
        }
        o.aid = AidBoxes::restored(s.aid_taken);
        flags(&mut o.visited, &s.visited);
        flags(&mut o.searched, &s.searched);
        o.discovered = s.discovered;
        (o.intro_sent, o.announced, o.arrived) = (s.intro_sent, s.announced, s.arrived);
        o.waves.hold_left = o.waves.tuning.hold_seconds;
        o.memory = Memory::restore(&s.marks, &s.doors_seen, s.last_throw);
        // What has happened is not told again.
        o.begin();
        if with_villain && s.arrived && s.villain_active && !o.marcos.has(Marco::FirstDrive) {
            o.bring_him_back(v3(s.villain[0], 0.0, s.villain[1]), s.villain[2]);
            o.waves.stays = Some(s.stays)
        }
        o.waves.truce_left = s.truce_left;
        // O susto do RH no meio: quem ainda esperava o vê entrar de novo; na caçada, ele volta atrás de quem joga.
        match s.scare {
            1 if o.with_villain => o.scare = Scare::Coming(0.0),
            2 if o.villain.active => {
                o.villain.brain.start_chase(Reason::Sight);
                o.villain.brain.target = o.player.at;
                o.scare = Scare::Hunting
            }
            _ => {}
        }
        // Depois do pendrive só se salva com ele morto: um arquivo de antes, feito ali, também conta como vencido.
        if o.map == Map::Office && o.marcos.has(Marco::FirstDrive) {
            if !o.marcos.has(Marco::Defeated) {
                o.mark(Marco::Defeated)
            }
            o.settle_victory();
            (o.villain.at, o.villain.yaw) = (v3(s.villain[0], 0.0, s.villain[1]), s.villain[2]);
            o.villain.pose.at = o.villain.at;
            o.villain.pose.yaw = o.villain.yaw;
            o.finale.dead_for = FALLEN_LONG_AGO;
            o.give_room_to_run();
            o.finale.rewind = Some(Box::new(s.clone()))
        }
        o
    }

    /// Where he was, or across the floor when that was too near.
    fn bring_him_back(&mut self, was: Vec3, yaw: f32) {
        let from = self.player.at;
        let gap = |p: &Vec3| flat_distance(*p, from);
        let at = if gap(&was) >= RELOAD.distance {
            was
        } else {
            let shut = self.villain.brain.planner.off_limits.clone();
            let allowed = patrol_points().into_iter().filter(|p| !shut.iter().any(|room| room.holds(*p)));
            allowed.max_by(|a, b| gap(a).total_cmp(&gap(b))).unwrap_or(MANAGER_ENTRY)
        };
        self.director.begin_relief();
        self.summon(at, yaw);
        self.grace = RELOAD.grace;
    }

    /// Um arquivo de antes: as caixas das vagas e os cartuchos que iam com a arma viram pilha. Sem vaga, o que era
    /// livre de peso fica no chão, ao lado.
    fn stack_old_rounds(&mut self, spare: usize) {
        let mut count = spare.min(self.arms.tuning.box_rounds * AMMO_AT.len());
        for (slot, extra) in self.pack.slots.iter_mut().zip(&mut self.pack.extra) {
            if slot.is_some_and(|c| c.thing == Thing::Rounds) {
                (*slot, *extra) = (None, 0);
                count += self.arms.tuning.box_rounds
            }
        }
        self.pack.hand = self.pack.hand.filter(|slot| self.pack.slots[*slot].is_some());
        if count > 0 && self.stow_rounds(count).is_none() {
            let (at, count) = (self.player.at, count as u8);
            self.loose.push(LooseSpot { thing: Thing::Rounds, at, yaw: 0.0, thrown: false, count })
        }
    }
}
