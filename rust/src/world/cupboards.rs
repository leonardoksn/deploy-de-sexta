//! Os armários e as gavetas do cenário, que abrem e fecham com `E`: os arquivos de aço, a gaveta de cima de
//! cada mesa e os armários baixos de duas portas. A maioria está vazia; alguns guardam uma coisa de
//! arremessar, pilhas ou um papel. Acham-se pelo tato, como uma porta: abrem sem lanterna. Os emperrados e
//! a gaveta da chave continuam em `locks.rs`.

use crate::prelude::*;

/// Perto de um esconderijo fechado nada abre: `E` ali é para se esconder.
pub const CLEAR_OF_HIDEOUTS: f32 = 2.0;
/// Quanto dura o movimento, e em quantas poses: curto e duro.
const SWING_SECONDS: f32 = 0.2;
const SWING_POSES: f32 = 3.0;
/// Quanto a mão fica no puxador enquanto ele anda.
pub const PULL_HOLD: f32 = 0.22;
/// Diante de um aberto, a esta distância, o plano próximo entra; além desta, sai.
pub const PEER_NEAR: f32 = 0.9;
pub const PEER_FAR: f32 = 1.5;

/// Quanto sai a gaveta de um arquivo e a de uma mesa, e quanto giram as folhas de um armário baixo.
const PEDESTAL_OUT: f32 = 0.3;
const LEAF_TURN: f32 = 104.0;
/// A gaveta de cima da mesa, a partir do meio dela.
const PEDESTAL_X: f32 = 0.44;
const PEDESTAL_Y: f32 = 0.5;
const PEDESTAL_FRONT: f32 = 0.238;
/// O armário baixo: largura, altura e fundo.
pub const LOW_CUPBOARD: Vec3 = v3(0.9, 0.9, 0.42);

/// O arquivo da TI, com a agenda, e o do RH, com o aviso.
pub const PLANNER_FILE: Stand = Stand { at: Vec3 { x: -24.85, y: 0.0, z: -29.84 }, yaw: 0.0 };
pub const NOTICE_FILE: Stand = Stand { at: Vec3 { x: 15.65, y: 0.0, z: -23.9 }, yaw: -90.0 };

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Case {
    /// Um arquivo de aço: abre a segunda gaveta de cima.
    File,
    /// A gaveta de cima de uma mesa.
    Pedestal,
    /// Um armário baixo, de duas folhas.
    Doors,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Holds {
    Nothing,
    /// Folhas que não dizem nada.
    Sheets,
    Thing(Thing),
    Batteries,
    Clue(Clue),
}

#[derive(Clone, Copy)]
pub struct Cupboard {
    /// O móvel inteiro: a mesa, o arquivo ou o armário.
    pub stand: Stand,
    pub case: Case,
    pub holds: Holds,
}

#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct Shut {
    pub is_open: bool,
    /// O que guardava já saiu para o andar.
    pub was_opened: bool,
    /// De 0, fechado, a 1.
    pub out: f32,
    /// Das pilhas que guarda, em `pickups`.
    pub pickup: Option<usize>,
}

impl Cupboard {
    /// A caixa que `E` pega, saindo da frente do móvel.
    pub fn front(&self) -> Solid {
        match self.case {
            Case::File => self.stand.case(v3(0.66, 0.4, 0.12), v3(0.0, DRAWER_HEIGHT, 0.32)),
            Case::Pedestal => self.stand.case(v3(0.4, 0.34, 0.14), v3(PEDESTAL_X, PEDESTAL_Y, 0.44)),
            Case::Doors => self.stand.case(v3(LOW_CUPBOARD.x, 0.8, 0.14), v3(0.0, 0.46, 0.27)),
        }
    }

    /// No chão, na frente da gaveta ou das portas, a `back` metros da face.
    pub fn before(&self, back: f32) -> Vec3 {
        match self.case {
            Case::File => self.stand.point(v3(0.0, 0.0, 0.3 + back)),
            Case::Pedestal => self.stand.point(v3(PEDESTAL_X, 0.0, DESK_DEPTH * 0.5 + back)),
            Case::Doors => self.stand.point(v3(0.0, 0.0, LOW_CUPBOARD.z * 0.5 + back)),
        }
    }

    /// O puxador, com o móvel `out` aberto, de 0 a 1.
    pub fn handle(&self, out: f32) -> Vec3 {
        match self.case {
            Case::File => self.stand.point(v3(0.0, DRAWER_HEIGHT + 0.06, 0.345 + DRAWER_OUT * out)),
            Case::Pedestal => self.stand.point(v3(PEDESTAL_X, PEDESTAL_Y + 0.03, PEDESTAL_FRONT + 0.02 + PEDESTAL_OUT * out)),
            Case::Doors => self.stand.point(v3(0.0, 0.56, 0.24 + 0.12 * out)),
        }
    }

    /// Onde fica o que ele guarda, com o móvel aberto: sempre um pouco para fora, ao alcance da mão.
    pub fn inside(&self) -> Vec3 {
        match self.case {
            Case::File => self.stand.point(v3(0.0, 0.695, 0.315 + DRAWER_OUT - 0.15)),
            Case::Pedestal => self.stand.point(v3(PEDESTAL_X, 0.455, PEDESTAL_FRONT + PEDESTAL_OUT - 0.14)),
            Case::Doors => self.stand.point(v3(0.0, 0.475, 0.13)),
        }
    }

    /// Se guarda algo que serve: pilhas, um fusível ou um papel. Caneca e grampeador há por todo lado.
    pub fn keeps_something(&self) -> bool {
        matches!(self.holds, Holds::Batteries | Holds::Clue(_) | Holds::Thing(Thing::Fuse))
    }

    pub fn is_wood(&self) -> bool {
        self.case == Case::Doors
    }

    /// Para o papel que ele guarda.
    pub fn clue_place(&self, turn: f32) -> CluePlace {
        CluePlace {
            at: self.inside().add(v3(0.0, 0.006, 0.0)),
            turn: self.stand.yaw + turn,
            flat: true,
            front: self.before(0.75),
        }
    }
}

/// Onde está o papel que fica num arquivo, que é o que `papers.rs` pergunta.
pub fn filed(stand: Stand, turn: f32) -> CluePlace {
    Cupboard { stand, case: Case::File, holds: Holds::Nothing }.clue_place(turn)
}

impl Plan {
    /// A gaveta de cima de uma mesa.
    pub fn pedestal(&mut self, stand: Stand) {
        let i = self.cupboards.len();
        // Poucas guardam alguma coisa, e sempre as mesmas.
        let holds = match i % 23 {
            4 => Holds::Thing(Thing::Stapler),
            11 => Holds::Thing(Thing::Mug),
            17 => Holds::Batteries,
            2 | 7 | 14 | 20 => Holds::Sheets,
            _ => Holds::Nothing,
        };
        self.cupboards.push(Cupboard { stand, case: Case::Pedestal, holds })
    }

    pub fn file_drawer(&mut self, stand: Stand, holds: Holds) {
        self.cupboards.push(Cupboard { stand, case: Case::File, holds })
    }

    /// Um armário baixo de madeira, encostado na parede.
    pub fn low_cupboard(&mut self, at: Vec3, yaw: f32, holds: Holds, layers: u32) {
        let stand = Stand { at, yaw };
        self.thing("armário baixo", 0, stand.place(), layers, Mesh::low_cupboard);
        self.solids.push(Solid::turned(at, radians(yaw), v3(0.0, LOW_CUPBOARD.y * 0.5, 0.0), LOW_CUPBOARD, ON_WORLD));
        self.cupboards.push(Cupboard { stand, case: Case::Doors, holds })
    }

    /// Tira os que ficaram perto demais de um esconderijo ou de um armário emperrado.
    pub fn clear_cupboards(&mut self) {
        let places: Vec<Vec3> = self.places.iter().map(|p| p.entrance).chain(STASHES.iter().map(|s| s.stand.at)).collect();
        self.cupboards.retain(|c| {
            let front = c.before(0.0);
            places.iter().all(|at| flat_distance(*at, front) >= CLEAR_OF_HIDEOUTS)
        })
    }
}

impl Office {
    /// As pilhas guardadas entram no fim de `pickups`, já pegas: aparecem quando o móvel abre.
    pub fn stock_cupboards(&mut self) {
        self.shuts = vec![Shut::default(); self.cupboards.len()];
        for (i, c) in self.cupboards.iter().enumerate() {
            if c.holds == Holds::Batteries {
                self.shuts[i].pickup = Some(self.pickups.len());
                let spot = ItemSpot { item: Item::Batteries, at: c.inside(), yaw: c.stand.yaw + 20.0 };
                self.pickups.push(Pickup { spot, taken: true })
            }
        }
    }

    /// Com quem joga agachado, uma mesa é lugar de se esconder, e a gaveta dela fica quieta.
    pub fn is_cupboard_for_use(&self, i: usize) -> bool {
        self.cupboards[i].case != Case::Pedestal || !self.player.crouching
    }

    /// O que ele guarda e ainda está lá para pegar ou ler, aberto: vem antes de fechá-lo.
    pub fn kept_in(&self, i: usize) -> Option<Target> {
        if self.shuts[i].out < 1.0 {
            return None;
        }
        let inside = self.cupboards[i].inside();
        if let Some(k) = self.loose.iter().position(|l| l.at.distance(inside) < 0.05) {
            return Some(Target::Loose(k));
        }
        if let Some(k) = self.shuts[i].pickup.filter(|k| !self.pickups[*k].taken) {
            return Some(Target::Item(k));
        }
        match self.cupboards[i].holds {
            Holds::Clue(clue) if !self.puzzles.has_read(clue) => Some(Target::Clue(clue)),
            _ => None,
        }
    }

    pub fn cupboard_prompt(&self, i: usize) -> String {
        let what = if self.cupboards[i].case == Case::Doors { "o armário" } else { "a gaveta" };
        format!("[E] {} {what}", if self.shuts[i].is_open { "Fechar" } else { "Abrir" })
    }

    /// Do corpo até a frente do móvel, no chão.
    pub fn gap_to_cupboard(&self, i: usize) -> f32 {
        let (b, at) = (self.cupboards[i].front(), self.player.at);
        flat_distance(at, v3(at.x.clamp(b.lo.x, b.hi.x), 0.0, at.z.clamp(b.lo.z, b.hi.z)))
    }

    /// O armário ou a gaveta em que o papel está, fechado ou não.
    pub fn clue_cupboard(&self, clue: Clue) -> Option<usize> {
        self.cupboards.iter().position(|c| c.holds == Holds::Clue(clue))
    }

    /// O que ele guarda e ainda está lá, se o olhar passa por isso.
    pub fn kept_in_sight(&self, i: usize, from: Vec3, to: Vec3) -> Option<Target> {
        if self.shuts[i].out < 1.0 {
            return None;
        }
        let b = match self.kept_in(i) {
            Some(Target::Loose(k)) => Solid::centered(self.loose[k].at.add(v3(0.0, 0.08, 0.0)), v3(0.3, 0.26, 0.3), 0),
            Some(Target::Item(k)) => Solid::centered(self.pickups[k].spot.at.add(v3(0.0, 0.12, 0.0)), v3(0.55, 0.4, 0.55), 0),
            // Lido ou não, o papel se lê olhando para ele.
            _ => match self.cupboards[i].holds {
                Holds::Clue(clue) => return self.clue_box(clue).hit(from, to).map(|_| Target::Clue(clue)),
                _ => return None,
            },
        };
        b.hit(from, to).and(self.kept_in(i))
    }

    /// `E` num deles: abre, ou fecha.
    pub fn use_cupboard(&mut self, i: usize) {
        let c = self.cupboards[i];
        let open = !self.shuts[i].is_open;
        self.shuts[i].is_open = open;
        let b = c.front();
        let at = b.lo.add(b.hi).scale(0.5);
        let (sound, noise) = match (c.is_wood(), open) {
            (false, true) => (S_DRAWER_OPEN, self.tuning.cupboard_open_noise),
            (false, false) => (S_DRAWER_SHUT, self.tuning.cupboard_shut_noise),
            (true, true) => (S_CUPBOARD_OPEN, self.tuning.cupboard_open_noise),
            (true, false) => (S_CUPBOARD_SHUT, self.tuning.cupboard_shut_noise),
        };
        self.sound(sound, at, 0.0);
        self.make_noise(at, noise);
        if !open || self.shuts[i].was_opened {
            return;
        }
        self.shuts[i].was_opened = true;
        match c.holds {
            Holds::Thing(thing) => {
                self.loose.push(LooseSpot { thing, at: c.inside(), yaw: c.stand.yaw + 35.0, thrown: false, charge: 1.0 })
            }
            Holds::Batteries => {
                if let Some(pickup) = self.shuts[i].pickup {
                    self.pickups[pickup].taken = false
                }
            }
            Holds::Nothing | Holds::Sheets | Holds::Clue(_) => {}
        }
    }

    /// Com a ação que leva tempo acabada, já está no lugar.
    pub fn finish_cupboard(&mut self, i: usize) {
        self.use_cupboard(i);
        self.shuts[i].out = if self.shuts[i].is_open { 1.0 } else { 0.0 }
    }

    pub fn tick_cupboards(&mut self, delta: f32) {
        for shut in &mut self.shuts {
            let goal = if shut.is_open { 1.0 } else { 0.0 };
            if shut.out != goal {
                let step = delta / SWING_SECONDS;
                shut.out = if shut.out < goal { (shut.out + step).min(goal) } else { (shut.out - step).max(goal) }
            }
        }
        if self.reaching.is_none() {
            self.pulling = None
        }
        self.peering = self.peered()
    }

    /// Onde a mão pega nele agora.
    pub fn cupboard_handle(&self, i: usize) -> Vec3 {
        self.cupboards[i].handle(self.shuts[i].out)
    }

    /// O aberto diante do qual quem joga está: o mesmo de antes enquanto não fecha nem fica longe.
    fn peered(&self) -> Option<usize> {
        let p = &self.player;
        if p.spot.is_some() || p.passage.is_some() || p.aiming || self.grabbed_left > 0.0 || self.is_hunted() {
            return None;
        }
        let is_before = |i: usize, reach: f32| {
            let c = &self.cupboards[i];
            let local = turn_y(p.at.sub(c.before(0.0)), -radians(c.stand.yaw));
            self.shuts[i].is_open && local.z > 0.0 && self.gap_to_cupboard(i) <= reach
        };
        if let Some(i) = self.peering.filter(|i| is_before(*i, PEER_FAR)) {
            return Some(i);
        }
        let near = (0..self.cupboards.len()).filter(|i| is_before(*i, PEER_NEAR));
        near.min_by(|a, b| self.gap_to_cupboard(*a).total_cmp(&self.gap_to_cupboard(*b)))
    }

    /// A luz de dentro do aberto que se olha: fraca, só para o que ele guarda.
    pub fn cupboard_light(&self) -> Option<Light> {
        let c = self.cupboards[self.peering?];
        let up = if c.case == Case::Doors { v3(0.0, 0.2, 0.0) } else { v3(0.0, 0.3, 0.0) };
        Some(Light {
            at: c.inside().add(up).lerp(c.before(0.0).add(v3(0.0, c.inside().y + up.y, 0.0)), 0.5),
            color: to_linear(v3(0.95, 0.86, 0.66)).scale(self.tuning.cupboard_glow),
            reach: 1.1,
            layers: L_ALL,
            decay: 1.0,
        })
    }

    /// O plano próximo do aberto que se olha, por cima do ombro: de onde, e para onde.
    // Só a câmera do Bevy usa.
    #[allow(dead_code)]
    pub fn cupboard_shot(&self) -> Option<(Vec3, Vec3)> {
        let c = self.cupboards[self.peering?];
        // Uma gaveta se vê de lado e de cima, com o corpo de perfil e a mão à vista; um armário baixo, de frente,
        // que as folhas abertas tapam os lados. Cada plano: para trás, para o lado e a altura.
        let (shots, look): ([(f32, f32, f32); 4], Vec3) = match c.case {
            Case::File => ([(0.5, 1.25, 1.8), (0.5, -1.25, 1.8), (1.2, 0.5, 1.85), (0.85, -0.5, 1.85)], c.inside()),
            Case::Pedestal => ([(0.45, 1.2, 1.7), (0.45, -1.2, 1.7), (1.15, 0.5, 1.8), (0.8, -0.5, 1.8)], c.inside()),
            Case::Doors => {
                ([(1.45, 0.5, 1.5), (1.45, -0.5, 1.5), (1.0, 0.5, 1.5), (1.0, -0.5, 1.5)], c.inside().sub(v3(0.0, 0.1, 0.0)))
            }
        };
        let across = turn_y(Vec3::X, radians(c.stand.yaw));
        // Do lado em que o corpo não está; e mais perto, se houver algo no meio.
        let local = turn_y(self.player.at.sub(c.before(0.0)), -radians(c.stand.yaw));
        let aside = if local.x > 0.0 { -1.0 } else { 1.0 };
        let eyes = shots.map(|(back, side, high)| {
            let at = c.before(back).add(across.scale(side * aside));
            v3(at.x, high, at.z)
        });
        let over = look.add(v3(0.0, 0.25, 0.0));
        let is_free = |eye: &Vec3| line_clear(&self.solids, *eye, over, ON_WORLD) && zone_of(*eye).is_some();
        Some((eyes.into_iter().find(is_free).unwrap_or(eyes[2]), look))
    }
    /// Quanto está aberto para quem desenha, em poucas poses.
    fn cupboard_out(&self, i: usize) -> f32 {
        let shut = self.shuts[i];
        let out = match self.doing_at(Target::Cupboard(i)) {
            Some(now) if shut.is_open => 1.0 - eased(now.done, 0.35, 0.9),
            Some(now) => eased(now.done, 0.35, 0.9),
            None => shut.out,
        };
        (out * SWING_POSES).round() / SWING_POSES
    }

    /// As gavetas puxadas e as folhas dos armários baixos. Uma gaveta fechada é a do próprio móvel.
    pub fn cupboard_parts(&self, all: &mut Vec<(LockPart, Transform, f32)>) {
        for (i, c) in self.cupboards.iter().enumerate() {
            let out = self.cupboard_out(i);
            if out <= 0.0 && c.case != Case::Doors {
                continue;
            }
            let place = c.stand.place();
            match c.case {
                Case::File => all.push((
                    LockPart::Drawer,
                    place.mul(placed_yaw(v3(0.0, DRAWER_HEIGHT, 0.315 + DRAWER_OUT * out), 0.0)),
                    1.0,
                )),
                Case::Pedestal => {
                    let at = v3(PEDESTAL_X, PEDESTAL_Y, PEDESTAL_FRONT + PEDESTAL_OUT * out);
                    all.push((LockPart::SmallDrawer, place.mul(placed_yaw(at, 0.0)), 1.0))
                }
                Case::Doors => {
                    let (x, z) = (LOW_CUPBOARD.x * 0.5 - 0.012, LOW_CUPBOARD.z * 0.5);
                    let turn = LEAF_TURN * out;
                    all.push((LockPart::CupboardLeaf, place.mul(placed_yaw(v3(-x, 0.0, z), -turn)), 1.0));
                    all.push((LockPart::CupboardLeaf, place.mul(placed_yaw(v3(x, 0.0, z), 180.0 + turn)), 1.0))
                }
            }
            if out >= 1.0 && c.holds == Holds::Sheets {
                for (k, turn) in [14.0_f32, -31.0, 52.0].into_iter().enumerate() {
                    let at = c.inside().add(v3(0.0, 0.004 * k as f32, 0.0));
                    all.push((LockPart::Sheet, placed(at, v3(0.0, c.stand.yaw + turn, 0.0)), 1.0))
                }
            }
        }
    }
}

const CUPBOARD_WOOD: Look = Look { tint: v3(0.78, 0.66, 0.56), ..WOOD_DARK };
const CUPBOARD_DARK: Look = Look { tint: v3(0.2, 0.17, 0.16), ..WOOD_DARK };

impl Mesh {
    /// O armário baixo sem as folhas: a frente é +Z, e dentro há uma prateleira.
    pub fn low_cupboard(&mut self, _: u64) {
        let (w, h, d) = (LOW_CUPBOARD.x, LOW_CUPBOARD.y, LOW_CUPBOARD.z);
        self.box_of(HERE, v3(w, 0.07, d - 0.04), v3(0.0, 0.035, -0.02), CUPBOARD_DARK);
        self.box_of(HERE, v3(w + 0.03, 0.035, d + 0.02), v3(0.0, h - 0.0175, 0.0), CUPBOARD_WOOD);
        self.box_of(HERE, v3(w, h - 0.1, 0.02), v3(0.0, h * 0.5 + 0.015, -d * 0.5 + 0.01), CUPBOARD_DARK);
        for x in [-1.0_f32, 1.0] {
            self.box_of(HERE, v3(0.024, h - 0.1, d), v3(x * (w * 0.5 - 0.012), h * 0.5 + 0.015, 0.0), CUPBOARD_WOOD)
        }
        for y in [0.08_f32, 0.46] {
            self.box_of(HERE, v3(w - 0.05, 0.02, d - 0.03), v3(0.0, y, -0.005), CUPBOARD_DARK)
        }
    }

    /// Uma folha dele, com a dobradiça na origem e os pés no chão; igual dos dois lados.
    pub fn cupboard_leaf(&mut self) {
        let (w, h) = (LOW_CUPBOARD.x * 0.5 - 0.016, LOW_CUPBOARD.y - 0.125);
        self.box_of(HERE, v3(w, h, 0.02), v3(w * 0.5, 0.075 + h * 0.5, 0.01), CUPBOARD_WOOD);
        for z in [-0.006_f32, 0.026] {
            self.box_of(HERE, v3(0.02, 0.11, 0.012), v3(w - 0.05, 0.56, z), IRON)
        }
    }

    /// A gaveta de cima de uma mesa, com a frente na origem e o resto para trás.
    pub fn small_drawer(&mut self) {
        self.box_of(HERE, v3(0.345, 0.16, 0.022), Vec3::ZERO, DRAWERS);
        for x in [-0.155_f32, 0.155] {
            self.box_of(HERE, v3(0.01, 0.11, 0.3), v3(x, -0.015, -0.16), METAL)
        }
        self.box_of(HERE, v3(0.31, 0.01, 0.3), v3(0.0, -0.065, -0.16), METAL);
        self.box_of(HERE, v3(0.31, 0.11, 0.01), v3(0.0, -0.015, -0.305), METAL);
        self.box_of(HERE, v3(0.12, 0.016, 0.02), v3(0.0, 0.03, 0.02), IRON)
    }
}
