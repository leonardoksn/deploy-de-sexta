//! Com a câmera longe não dá para apontar com o centro da tela: `E` age no que estiver mais perto, de frente ou de costas (o que leva tempo está em `acts.rs`); e, mirando, a arma trava no
//! gerente, de qualquer lado. Com a câmera na mão de quem joga não há trava: veja `ScreenLine`, em `arms.rs`.

use crate::prelude::*;

/// Até onde a mão alcança, medido no chão até a caixa do que se usa.
pub(crate) const NEAR: f32 = 1.1;
/// O que se pega se alcança mais longe: o meio de uma mesa de dois metros fica a mais de `NEAR` de quem
/// encosta nela.
pub const ITEM_REACH: f32 = 1.4;
/// Duas coisas a menos disto uma da outra, medidas da mão, estão à mesma distância.
pub(crate) const SAME_REACH: f32 = 0.3;
/// Até este ângulo da frente do corpo, em radianos, um papel por ler está à frente.
const AHEAD: f32 = 0.9;
/// Com que pressa o corpo vira para o alvo.
const TRACK: f32 = 14.0;

impl Office {
    /// Quanto falta andar no chão até a caixa, se não há parede no meio.
    pub(crate) fn near(&self, lo: Vec3, hi: Vec3, reach: f32) -> Option<f32> {
        self.near_from(self.player.at, self.eye(), lo, hi, reach)
    }

    /// O mesmo, de um lugar em que quem joga não está.
    pub(crate) fn near_from(&self, at: Vec3, eye: Vec3, lo: Vec3, hi: Vec3, reach: f32) -> Option<f32> {
        let edge = v3(at.x.clamp(lo.x, hi.x), (lo.y + hi.y) * 0.5, at.z.clamp(lo.z, hi.z));
        let gap = v3(edge.x - at.x, 0.0, edge.z - at.z).length();
        // Um pouco antes da caixa: ela encosta na própria parede, ou na própria folha da porta.
        let short = edge.lerp(eye, (0.3 / edge.distance(eye).max(0.3)).min(1.0));
        (gap < reach && line_clear(&self.solids, eye, short, BLOCKS_BODY)).then_some(gap)
    }

    /// O que `E` usa: o que a mão alcança, de frente ou de costas. Entre o que está quase à
    /// mesma distância vale o que está mais à frente do corpo; um papel por ler vem antes do resto, e um já lido
    /// nunca fica no caminho de outra coisa.
    pub fn near_target(&self) -> Option<Target> {
        let mut hand = self.in_hand();
        let is_read = |target: &Target| matches!(target, Target::Clue(clue) if self.puzzles.has_read(*clue));
        // O papel já lido só responde quando não há mais nada ali: relê-se pelo celular.
        if hand.iter().any(|(target, ..)| !is_read(target)) {
            hand.retain(|(target, ..)| !is_read(target))
        }
        let turn = |at: Vec3| angle_difference(self.player.yaw, self.yaw_to(at)).abs();
        // Um ponto do cenário só passa à frente de outra coisa uma vez, e nunca do que se usa com pressa.
        let points: Vec<_> = hand.iter().copied().filter(|(target, ..)| matches!(target, Target::Evidence(_))).collect();
        hand.retain(|(target, ..)| !matches!(target, Target::Evidence(_)));
        // Os por olhar, antes dos já olhados.
        let rank = |(target, _, at): &(Target, f32, Vec3)| {
            let is_old = matches!(target, Target::Evidence(evidence) if self.looked.has(*evidence));
            turn(*at) + if is_old { 10.0 } else { 0.0 }
        };
        let front = points.iter().min_by(|a, b| rank(a).total_cmp(&rank(b)));
        let is_first = |point, at| hand.is_empty() || turn(at) <= AHEAD && self.comes_first(point, &hand);
        if let Some((point, ..)) = front.copied().filter(|(point, _, at)| is_first(*point, *at)) {
            return Some(point);
        }
        // Dos que estão quase tão perto quanto o mais perto, o que está à frente.
        let ahead = |all: &[(Target, f32, Vec3)]| {
            let least = all.iter().map(|(_, gap, _)| *gap).fold(f32::MAX, f32::min);
            let beside = all.iter().filter(|(_, gap, at)| *gap <= least + SAME_REACH && turn(*at) <= AHEAD);
            let front = beside.min_by(|a, b| turn(a.2).total_cmp(&turn(b.2)));
            // De costas para tudo, o mais perto.
            front.or_else(|| all.iter().min_by(|a, b| a.1.total_cmp(&b.1))).map(|(target, _, at)| (*target, *at))
        };
        // Só entre o que se pega, se lê e se abre: um esconderijo, um painel ou o corpo dele valem pelo mais perto,
        // que quem corre para um armário não escolhe com o olhar.
        let is_small = |target: &Target| {
            matches!(
                target,
                Target::Clue(_) | Target::Item(_) | Target::Loose(_) | Target::Find(_) | Target::Cupboard(_) | Target::Market(_)
            )
        };
        let (closest, ..) = *hand.iter().min_by(|a, b| a.1.total_cmp(&b.1))?;
        let small: Vec<_> = hand.iter().copied().filter(|(target, ..)| is_small(target)).collect();
        let nearest = if is_small(&closest) { ahead(&small).map_or(closest, |(target, _)| target) } else { closest };
        // Um papel por ler à mão vem antes de tudo, de frente ou de lado: nem a gaveta da mesma mesa nem a planta
        // ao lado o roubam. Entre dois por ler, o que está à frente.
        let unread: Vec<_> = hand.iter().copied().filter(|(target, ..)| matches!(target, Target::Clue(_))).collect();
        if let Some((clue, _)) = ahead(&unread) {
            return Some(clue);
        }
        // Duas portas no mesmo canto, como a do crachá e a do depósito: vale a que está à frente, a qualquer
        // distância da mão.
        if let Target::Door(_) = nearest {
            let doors = hand.iter().filter(|(target, ..)| matches!(target, Target::Door(_)));
            return doors.min_by(|a, b| turn(a.2).total_cmp(&turn(b.2))).map(|(target, ..)| *target);
        }
        let Target::Cupboard(i) = nearest else { return Some(nearest) };
        // Aberto, o que o armário guarda vem antes dele.
        let has = |wanted: &Target| hand.iter().any(|(target, ..)| target == wanted);
        if let Some(kept) = self.kept_in(i).filter(has) {
            return Some(kept);
        }
        // O que está à vista e se pega, em cima da mesa ou ao lado, também vem antes da gaveta.
        let takes = |target: &Target| match *target {
            Target::Item(_) | Target::Find(_) => true,
            Target::Loose(i) => self.fits_loose(i),
            _ => false,
        };
        let in_sight: Vec<_> = hand.iter().copied().filter(|(target, ..)| takes(target)).collect();
        Some(ahead(&in_sight).map_or(Target::Cupboard(i), |(target, _)| target))
    }

    /// Se um ponto por olhar vem antes do que mais a mão alcança. Um papel por ler, uma porta e um esconderijo vêm antes
    /// dele; a saída também, para quem já tem o que a abre.
    fn comes_first(&self, point: Target, others: &[(Target, f32, Vec3)]) -> bool {
        let Target::Evidence(evidence) = point else { return false };
        let yields = |target: &Target| match target {
            Target::Cupboard(_) | Target::Loose(_) | Target::Item(_) => true,
            // Por fora, antes de abrir.
            Target::Task(Job::Power) => matches!(evidence, Evidence::MainBoard | Evidence::WallClock),
            Target::Stash(ST_WATCH) => evidence == Evidence::ScratchedLocker && self.held() != Some(Thing::Crowbar),
            Target::Door(D_ENGINE_SIDE) => evidence == Evidence::BlockedDoor,
            Target::Reader => evidence == Evidence::HandMarks && !self.pockets.has(Find::Card),
            _ => false,
        };
        !self.looked.has(evidence) && !self.villain.active && others.iter().all(|(target, ..)| yields(target))
    }

    /// O que a mão alcança, e quanto falta andar até cada coisa.
    #[cfg(test)]
    pub(crate) fn within_hand(&self) -> Vec<(Target, f32)> {
        self.in_hand().into_iter().map(|(target, gap, _)| (target, gap)).collect()
    }

    /// O mesmo, com o meio de cada coisa.
    fn in_hand(&self) -> Vec<(Target, f32, Vec3)> {
        let near = |(target, b): (Target, Solid)| {
            let reach = if matches!(target, Target::Item(_) | Target::Loose(_) | Target::Find(_) | Target::Market(Station::Take(_))) { ITEM_REACH } else { NEAR };
            let found = self.near(b.lo, b.hi, reach).filter(|_| self.is_unobstructed(target));
            found.map(|gap| (target, gap, b.lo.add(b.hi).scale(0.5)))
        };
        self.usable().into_iter().filter_map(near).collect()
    }

    /// Tudo o que se usa ou se pega, com a caixa de cada coisa: o `E` e o olhar da cabeça tiram daqui.
    pub(crate) fn usable(&self) -> Vec<(Target, Solid)> {
        let mut found: Vec<(Target, Solid)> = self.fixtures_to_use();
        for (i, door) in self.doors.iter().enumerate().filter(|(i, door)| !door.is_down() && self.is_door_for_hand(*i)) {
            // Por dentro, a porta tapada se usa pelo armário.
            let is_behind = i == D_ENGINE_SIDE && self.map == Map::Office && door.locked && !self.is_locked_to_player(i);
            let front = if is_behind { WARDROBE.case(WARDROBE_SIZE, v3(0.0, WARDROBE_SIZE.y * 0.5, 0.0)) } else { door.box_to_use() };
            found.push((Target::Door(i), front));
        }
        for i in 0..self.closed_hideouts {
            found.push((Target::Place(i), self.closed_hideout_box(i)));
        }
        if self.player.crouching {
            for i in self.closed_hideouts..self.hideouts.len() {
                found.push((Target::Place(i), self.open_desk_box(i)));
            }
        }
        for (i, p) in self.pickups.iter().enumerate().filter(|(_, p)| !p.taken) {
            found.push((Target::Item(i), Solid::centered(p.spot.at.add(v3(0.0, 0.12, 0.0)), v3(0.55, 0.4, 0.55), 0)));
        }
        for (i, l) in self.loose.iter().enumerate() {
            found.push((Target::Loose(i), Solid::centered(l.at.add(v3(0.0, 0.08, 0.0)), v3(0.3, 0.26, 0.3), 0)));
        }
        if self.exit.lock != Lock::Open {
            found.push((Target::Reader, Office::exit_box()));
        }
        for (i, s) in SECTORS.iter().enumerate() {
            found.push((Target::Breaker(i), s.breaker.on_wall().case(v3(0.5, 0.75, 0.25), v3(0.0, 1.45, 0.1))));
        }
        found
    }

    /// Quem atira vira para o que o tiro vai pegar.
    pub fn face_the_locked(&mut self) {
        if let Some(chest) = self.locked_aim() {
            self.player.yaw = self.yaw_to(chest)
        }
    }

    pub(crate) fn yaw_to(&self, at: Vec3) -> f32 {
        yaw_of(v3(at.x - self.player.at.x, 0.0, at.z - self.player.at.z))
    }

    /// Mirando, o corpo acompanha o alvo.
    pub fn track_the_locked(&mut self, delta: f32) {
        if let Some(chest) = self.locked_aim() {
            let gap = angle_difference(self.player.yaw, self.yaw_to(chest));
            self.player.yaw += gap * (1.0 - (-TRACK * delta).exp());
        }
    }

    /// O peito de cada inimigo ao alcance e sem parede no meio, na luz. Só inimigos: nunca coisas.
    fn within_shot(&self) -> Vec<Vec3> {
        let him = self.villain.active.then(|| seen_from(self.player.at, lifted(self.villain.at)).add(v3(0.0, 1.15, 0.0)));
        let cloths = self.cloths.all.iter().filter(|c| c.is_up()).map(|c| c.at.add(v3(0.0, 1.05, 0.0)));
        let can = |chest: &Vec3| {
            flat_distance(self.player.at, *chest) < self.arms.tuning.range
                && line_clear(&self.solids, self.eye(), *chest, BLOCKS_BODY)
                && self.is_lit(*chest)
        };
        him.into_iter().chain(cloths).filter(can).collect()
    }

    /// Quem a arma trava: além do alcance, é preciso vê-lo. No escuro total não há trava, nem com a câmera na mão
    /// de quem joga, que aponta sozinho.
    pub fn lockable(&self) -> Option<Vec3> {
        if self.sight.is_some() {
            return None;
        }
        // O mais perto; entre quase iguais, o que já está à frente, para a trava não pular de um para o outro.
        let cost = |chest: &Vec3| {
            flat_distance(self.player.at, *chest) + 2.0 * angle_difference(self.player.yaw, self.yaw_to(*chest)).abs()
        };
        self.within_shot().into_iter().min_by(|a, b| cost(a).total_cmp(&cost(b)))
    }

    /// O alvo travado, enquanto se mira.
    pub fn locked_aim(&self) -> Option<Vec3> {
        self.player.aiming.then(|| self.lockable()).flatten()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: f32 = 1.0 / 60.0;

    fn office() -> Office {
        Office::new(empty_plan(), 3)
    }

    fn press() -> Controls {
        Controls { use_pressed: true, ..Controls::default() }
    }

    /// De costas para uma porta que ele trancou, com o crachá.
    fn before_his_lock() -> Office {
        let mut o = office();
        o.pockets.take(Find::Card);
        let d = o.doors[D_FIRE_SOUTH].spot;
        (o.doors[D_FIRE_SOUTH].his_lock, o.doors[D_FIRE_SOUTH].tried) = (true, true);
        o.player.at = placed_yaw(d.at, d.yaw).transform_point3(v3(-0.75, 0.0, 0.55));
        o.player.yaw = yaw_of(o.player.at.sub(d.at));
        o
    }

    #[test]
    fn an_item_is_taken_with_the_key_from_any_side_and_not_by_passing() {
        let mut o = office();
        let spot = o.pickups[0].spot.at;
        o.player.at = v3(spot.x + 0.6, 0.0, spot.z);
        o.player.yaw = yaw_of(v3(1.0, 0.0, 0.0));
        o.tick_player(STEP, Controls::default());
        assert!(!o.pickups[0].taken);
        o.tick_player(STEP, press());
        // A mão ainda vai até ele: veja `reaching.rs`.
        for _ in 0..60 {
            o.tick_player(STEP, Controls::default())
        }
        assert!(o.pickups[0].taken)
    }

    #[test]
    fn of_two_doors_in_a_corner_the_one_ahead_is_used() {
        let mut o = office();
        o.sees_in_the_dark = true;
        o.player.at = v3(8.2, 0.0, -29.5);
        for i in [D_STORAGE, crate::world::locks::D_FIRE_SOUTH] {
            o.player.yaw = o.yaw_to(o.doors[i].spot.at);
            assert_eq!(o.near_target(), Some(Target::Door(i)));
        }
    }

    #[test]
    fn one_press_starts_the_work_and_holds_the_player_and_another_lets_go() {
        let mut o = before_his_lock();
        o.tick_player(STEP, press());
        // Até chegar ao lugar dela.
        while o.unlocking == 0.0 && o.working.is_some() {
            o.tick_player(STEP, Controls::default())
        }
        let stood = o.player.at;
        for _ in 0..30 {
            o.tick_player(STEP, Controls { ahead: 1.0, ..Controls::default() });
        }
        let done = o.unlocking;
        assert!(done > 0.0 && o.player.at.distance(stood) < 0.01);
        o.tick_player(STEP, press());
        for _ in 0..30 {
            o.tick_player(STEP, Controls { ahead: 1.0, ..Controls::default() });
        }
        assert!(o.working.is_none() && o.player.at.distance(stood) > 0.2);
        assert_eq!(o.unlocking, done)
    }

    #[test]
    fn the_gun_locks_on_him_from_any_side_and_the_shot_turns_the_player() {
        let mut o = office();
        o.player.at = v3(7.4, 0.0, -18.0);
        o.villain.at = v3(7.4, 0.0, -22.0);
        o.villain.pose.at = o.villain.at;
        o.villain.active = true;
        // Virado um pouco para o lado e para o chão: sem travar, erraria.
        o.player.yaw = yaw_of(o.villain.at.sub(o.player.at)) + 0.4;
        o.player.pitch = -0.5;
        // Sem a trava, esse tanto de lado já erra.
        assert_eq!(o.aim().1, None);
        o.player.aiming = true;
        o.sees_in_the_dark = true;
        assert_eq!(o.aim().1, Some(Struck::Him));
        o.player.yaw += std::f32::consts::PI;
        assert_eq!(o.aim().1, Some(Struck::Him));
        o.face_the_locked();
        let to = o.villain.at.sub(o.player.at);
        assert!(angle_difference(o.player.yaw, yaw_of(to)).abs() < 0.01)
    }
}
