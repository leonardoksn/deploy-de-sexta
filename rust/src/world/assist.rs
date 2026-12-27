//! O que muda na terceira pessoa, em que não dá para apontar com o centro da tela: `E` age no que estiver
//! mais perto, de frente ou de costas (o que leva tempo está em `acts.rs`); e, mirando, a arma trava no
//! gerente, de qualquer lado.

use crate::prelude::*;

/// Até onde a mão alcança, medido no chão até a caixa do que se usa.
const NEAR: f32 = 1.1;
/// O que se pega se alcança mais longe: o meio de uma mesa de dois metros fica a mais de `NEAR` de quem
/// encosta nela.
pub const ITEM_REACH: f32 = 1.4;
/// Dois armários a menos disto um do outro, medidos da mão, estão à mesma distância.
const SAME_REACH: f32 = 0.3;
/// Sem mirar, o tiro ainda o pega se ele está a até tantos graus de para onde o corpo está virado.
const TOLERANCE: f32 = 12.0;
/// Com que pressa o corpo vira para o alvo.
const TRACK: f32 = 14.0;

impl Office {
    /// Quanto falta andar no chão até a caixa, se não há parede no meio.
    fn near(&self, lo: Vec3, hi: Vec3, reach: f32) -> Option<f32> {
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

    /// O que `E` usa na terceira pessoa.
    pub fn near_target(&self) -> Option<Target> {
        let hand = self.within_hand();
        let nearest = hand.iter().min_by(|a, b| a.1.total_cmp(&b.1)).map(|(target, _)| *target)?;
        // Um papel por ler à mão vem antes de tudo: nem a gaveta da mesma mesa nem a planta ao lado o roubam.
        let unread = hand.iter().filter(|(target, _)| matches!(target, Target::Clue(clue) if !self.puzzles.has_read(*clue)));
        if let Some((clue, _)) = unread.min_by(|a, b| a.1.total_cmp(&b.1)) {
            return Some(*clue);
        }
        // O papel já lido não fica no caminho de fechar a gaveta em que está: relê-se pelo celular.
        if let Target::Clue(clue) = nearest
            && self.puzzles.has_read(clue)
            && let Some(i) = self.clue_cupboard(clue)
            && hand.iter().any(|(target, _)| *target == Target::Cupboard(i))
        {
            return Some(Target::Cupboard(i));
        }
        if let Target::Cupboard(first) = nearest {
            // Arquivos lado a lado, gavetas de mesas vizinhas: dos que estão quase à mesma distância, vale o
            // que está à frente.
            let least = hand.iter().map(|(_, gap)| *gap).fold(f32::MAX, f32::min);
            let turn = |i: usize| angle_difference(self.player.yaw, self.yaw_to(self.cupboards[i].before(0.0))).abs();
            let beside = hand.iter().filter_map(|(target, gap)| match target {
                Target::Cupboard(i) if *gap <= least + SAME_REACH => Some(*i),
                _ => None,
            });
            let i = beside.min_by(|a, b| turn(*a).total_cmp(&turn(*b))).unwrap_or(first);
            // Aberto, o que o armário guarda vem antes dele.
            if let Some(kept) = self.kept_in(i).filter(|kept| hand.iter().any(|(target, _)| target == kept)) {
                return Some(kept);
            }
            // O que está à vista e se pega, em cima da mesa ou ao lado, também vem antes da gaveta.
            let takes = |target: &Target| match *target {
                Target::Item(_) | Target::Find(_) => true,
                Target::Loose(k) => self.pack.count() < PACK_SLOTS || self.loose[k].thing == Thing::Key,
                _ => false,
            };
            let in_sight = hand.iter().filter(|(target, _)| takes(target)).min_by(|a, b| a.1.total_cmp(&b.1));
            return Some(in_sight.map_or(Target::Cupboard(i), |(target, _)| *target));
        }
        if !matches!(nearest, Target::Door(_)) {
            return Some(nearest);
        }
        // Duas portas no mesmo canto, como a do crachá e a do depósito: vale a que está à frente.
        let turn = |i: usize| angle_difference(self.player.yaw, self.yaw_to(self.doors[i].spot.at)).abs();
        let doors = hand.iter().filter_map(|(target, _)| if let Target::Door(i) = target { Some(*i) } else { None });
        doors.min_by(|a, b| turn(*a).total_cmp(&turn(*b))).map(Target::Door)
    }

    /// O que a mão alcança, e quanto falta andar até cada coisa.
    pub(crate) fn within_hand(&self) -> Vec<(Target, f32)> {
        let near = |(target, b): (Target, Solid)| {
            let reach = if matches!(target, Target::Item(_) | Target::Loose(_) | Target::Find(_)) { ITEM_REACH } else { NEAR };
            self.near(b.lo, b.hi, reach).filter(|_| self.is_unobstructed(target)).map(|gap| (target, gap))
        };
        self.usable().into_iter().filter_map(near).collect()
    }

    /// Tudo o que se usa ou se pega, com a caixa de cada coisa: o `E` e o olhar da cabeça tiram daqui.
    pub(crate) fn usable(&self) -> Vec<(Target, Solid)> {
        let mut found: Vec<(Target, Solid)> = self.fixtures_to_use();
        for i in 0..self.doors.len() {
            let d = self.doors[i].spot;
            found.push((Target::Door(i), Solid::centered(d.at.add(Vec3::Y), v3(0.4, 2.0, 0.4), 0)));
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
        if self.exit.lock == Lock::Locked {
            found.push((Target::Reader, EXIT.case(v3(1.8, 2.0, 0.3), v3(0.2, 1.0, 0.12))));
        }
        for (i, s) in SECTORS.iter().enumerate() {
            found.push((Target::Breaker(i), s.breaker.on_wall().case(v3(0.5, 0.75, 0.25), v3(0.0, 1.45, 0.1))));
        }
        found
    }

    /// Quem atira vira para o que o tiro vai pegar.
    pub fn face_the_locked(&mut self) {
        if let Some(chest) = self.shot_at() {
            self.player.yaw = self.yaw_to(chest)
        }
    }

    fn yaw_to(&self, at: Vec3) -> f32 {
        yaw_of(v3(at.x - self.player.at.x, 0.0, at.z - self.player.at.z))
    }

    /// Mirando, o corpo acompanha o alvo.
    pub fn track_the_locked(&mut self, delta: f32) {
        if let Some(chest) = self.locked_aim() {
            let gap = angle_difference(self.player.yaw, self.yaw_to(chest));
            self.player.yaw += gap * (1.0 - (-TRACK * delta).exp());
        }
    }

    /// O peito dele, se está ao alcance e sem parede no meio. Só inimigos: nunca coisas.
    fn within_shot(&self) -> Option<Vec3> {
        if !self.assisted || !self.daniel.active || self.showdown.has_fallen() {
            return None;
        }
        let chest = self.daniel.at.add(v3(0.0, 1.15, 0.0));
        let near = flat_distance(self.player.at, chest) < self.showdown.tuning.range;
        (near && line_clear(&self.solids, self.eye(), chest, BLOCKS_BODY)).then_some(chest)
    }

    /// Quem a arma trava: além do alcance, é preciso vê-lo. No escuro total não há trava.
    pub fn lockable(&self) -> Option<Vec3> {
        self.within_shot().filter(|chest| self.is_lit(*chest))
    }

    /// O alvo travado, enquanto se mira.
    pub fn locked_aim(&self) -> Option<Vec3> {
        self.player.aiming.then(|| self.lockable()).flatten()
    }

    /// Para onde sai o tiro que não vai reto: o alvo travado ou, sem mirar, ele quase à frente do corpo.
    pub fn shot_at(&self) -> Option<Vec3> {
        if self.player.aiming {
            return self.locked_aim();
        }
        let is_ahead = |chest: &Vec3| angle_difference(self.player.yaw, self.yaw_to(*chest)).abs() <= radians(TOLERANCE);
        self.within_shot().filter(is_ahead)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const STEP: f32 = 1.0 / 60.0;

    fn office() -> Office {
        let mut o = Office::new(empty_plan(), 3);
        o.assisted = true;
        o
    }

    fn press() -> Controls {
        Controls { use_pressed: true, ..Controls::default() }
    }

    fn before_the_machine() -> Office {
        let mut o = office();
        let at = BREWERS[0];
        o.player.at = o.grid.nearest_point(v3(at.x, 0.0, at.z - 0.9));
        // De costas para ela.
        o.player.yaw = yaw_of(o.player.at.sub(at));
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
        let mut o = before_the_machine();
        let stood = o.player.at;
        o.tick_player(STEP, press());
        for _ in 0..30 {
            o.tick_player(STEP, Controls { ahead: 1.0, ..Controls::default() });
        }
        let done = o.brewers.progress[0];
        assert!(done > 0.0 && o.player.at.distance(stood) < 0.01);
        o.tick_player(STEP, press());
        for _ in 0..30 {
            o.tick_player(STEP, Controls { ahead: 1.0, ..Controls::default() });
        }
        assert!(o.working.is_none() && o.player.at.distance(stood) > 0.2);
        assert_eq!(o.brewers.progress[0], done)
    }

    #[test]
    fn the_gun_locks_on_him_from_any_side_and_the_shot_turns_the_player() {
        let mut o = office();
        o.player.at = v3(7.4, 0.0, -18.0);
        o.daniel.at = v3(7.4, 0.0, -22.0);
        o.daniel.pose.at = o.daniel.at;
        o.daniel.active = true;
        // Virado um pouco para o lado e para o chão: sem travar, erraria.
        o.player.yaw = yaw_of(o.daniel.at.sub(o.player.at)) + 0.4;
        o.player.pitch = -0.5;
        // Sem mirar, esse tanto de lado já erra.
        assert!(!o.aim().1);
        o.player.aiming = true;
        o.sees_in_the_dark = true;
        assert!(o.aim().1);
        o.assisted = false;
        assert!(!o.aim().1);
        o.assisted = true;
        o.player.yaw += std::f32::consts::PI;
        assert!(o.aim().1);
        o.face_the_locked();
        let to = o.daniel.at.sub(o.player.at);
        assert!(angle_difference(o.player.yaw, yaw_of(to)).abs() < 0.01)
    }
}
