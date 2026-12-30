//! As máquinas do rollback como se veem: a porta de baixo, o cabo grosso e os sinais de por onde ele se alimenta. Os
//! três sinais andam sempre juntos, e só nas certas: o chão soprado diante dela, com os papéis encostados longe; quatro
//! sulcos no alto da frente; e um fiapo do manto preso na quina. Nas comuns os papéis estão por toda parte.

use crate::prelude::*;

/// Entre os racks o chão de cada uma é uma faixa; fora dali há espaço para a volta inteira.
fn is_tight(i: usize) -> bool {
    i < SERVER_MACHINES
}

/// A folha da porta de baixo: a dobradiça à esquerda de quem olha, e onde o meio dela fica.
const HINGE: Vec3 = v3(-0.325, 0.55, 0.392);
const LEAF: Vec3 = v3(0.65, 0.84, 0.02);
/// O encaixe do cabo, atrás dela.
const SOCKET: Vec3 = v3(0.07, 0.62, 0.38);
/// Aberta enquanto se puxa, e largada depois.
const WIDE: f32 = -112.0;
const LEFT_AJAR: f32 = -74.0;

impl Office {
    pub fn machine_parts(&self) -> Vec<(LockPart, Transform, f32)> {
        let mut all = Vec::new();
        for i in 0..MACHINES {
            let front = machine_stand(i).place();
            let is_out = self.rollback.pulled[i];
            let now = self.doing_at(Target::Machine(i));
            let done = now.map_or(0.0, |now| now.done);
            let turn = match now.map(|now| now.act) {
                Some(Act::Unplug) => WIDE * eased(done, 0.02, 0.2),
                Some(Act::Plug) => LEFT_AJAR * (1.0 - eased(done, 0.75, 1.0)),
                _ if is_out => LEFT_AJAR,
                _ => 0.0,
            };
            all.push((LockPart::MachineDoor, front.mul(placed(HINGE, v3(0.0, turn, 0.0))), 1.0));
            if is_out {
                all.push((LockPart::FallenCable, front, 1.0))
            } else {
                // Cede aos trancos, e volta quase tudo a cada um.
                let heave = (done * 4.0).fract();
                let give = 0.03 * done + 0.05 * eased(heave, 0.2, 0.55) * (1.0 - eased(heave, 0.65, 0.95));
                let out = if now.is_some() && done > 0.2 { give + 0.12 * eased(done, 0.9, 1.0) } else { 0.0 };
                all.push((LockPart::PowerCable, front.mul(placed_yaw(SOCKET.add(v3(0.0, 0.0, out)), 0.0)), 1.0))
            }
            let is_right = self.rollback.is_right(i);
            let floor = match (is_right, is_tight(i)) {
                (true, true) => LockPart::SweptLane,
                (true, false) => LockPart::SweptFloor,
                (false, true) => LockPart::StrewnLane,
                (false, false) => LockPart::StrewnFloor,
            };
            all.push((floor, front, 1.0));
            if is_right {
                all.push((LockPart::Gouges, front, 1.0));
                all.push((LockPart::Shred, front, 1.0))
            }
        }
        all
    }
}

const DOOR_STEEL: Look = stuff(T_METAL, v3(0.42, 0.43, 0.46), 1.1);
const RUBBER: Look = stuff(T_PLASTIC, v3(0.12, 0.12, 0.13), 1.6);
/// O metal vivo de um risco recente.
const BARE: Look = Look { tint: v3(1.2, 1.23, 1.28), glow: WHITE, energy: 0.03, ..PAINT };
const DUST: Look = stuff(T_CONCRETE, v3(0.62, 0.6, 0.56), 1.4);

impl Mesh {
    /// A folha, com a dobradiça na origem.
    pub fn machine_door(&mut self) {
        let middle = v3(LEAF.x * 0.5, 0.0, 0.0);
        self.box_of(HERE, LEAF, middle, DOOR_STEEL);
        self.border(at_point(HERE, middle.x, 0.0, 0.011), (0.61, 0.8), 0.014, IRON);
        for i in 0..6 {
            self.box_of(HERE, v3(0.4, 0.014, 0.006), v3(middle.x, 0.3 - 0.04 * i as f32, 0.012), HOLE)
        }
        self.box_of(HERE, v3(0.03, 0.14, 0.03), v3(0.59, -0.02, 0.024), METAL);
        // O aviso amarelo de tensão.
        self.box_of(HERE, v3(0.13, 0.1, 0.004), v3(middle.x, -0.22, 0.012), Look { tint: v3(0.95, 0.72, 0.1), ..PAINT });
        self.box_of(HERE, v3(0.02, 0.055, 0.004), v3(middle.x, -0.22, 0.0135), PLASTIC_DARK)
    }

    /// O plugue na origem, virado para dentro, e o cabo que desce até a base.
    pub fn power_cable(&mut self) {
        self.soft(HERE, v3(0.085, 0.085, 0.05), v3(0.0, 0.0, -0.01), 0.012, RUBBER);
        self.wire(HERE, &[(0.0, 0.0, 0.0), (0.0, -0.1, 0.02), (0.05, -0.3, 0.0), (0.02, -0.56, -0.02)], 0.022, 7, RUBBER)
    }

    /// O mesmo cabo no chão, diante da porta aberta.
    pub fn fallen_cable(&mut self) {
        let lies = [
            (0.09, 0.08, 0.35),
            (0.12, 0.05, 0.42),
            (0.24, 0.026, 0.52),
            (0.2, 0.026, 0.68),
            (0.02, 0.026, 0.72),
            (-0.1, 0.026, 0.62),
            (-0.02, 0.03, 0.54),
        ];
        self.wire(HERE, &lies, 0.022, 7, RUBBER);
        self.soft(HERE, v3(0.08, 0.08, 0.1), v3(0.01, 0.045, 0.52), 0.012, RUBBER);
        for x in [-0.015_f32, 0.015] {
            self.box_of(HERE, v3(0.008, 0.02, 0.03), v3(0.01 + x, 0.05, 0.455), METAL)
        }
    }

    /// Quatro sulcos no alto da frente, de cima para baixo e para fora: a chapa amassada em volta, o fundo preto e, no
    /// meio, o metal vivo. Passam por cima dos módulos, e a luz deles não os corta.
    pub fn gouges(&mut self) {
        let mut rng = Rng::seeded(4409);
        for (i, (long, turn)) in [(0.6_f32, 15.0_f32), (0.76, 13.0), (0.7, 11.0), (0.46, 8.0)].into_iter().enumerate() {
            let top = v3(-0.215 + 0.13 * i as f32 - 0.5 * long * radians(turn).sin(), 1.6 + 0.5 * long, 0.388);
            let tilt = v3(0.0, 0.0, turn);
            // Desce aos pedaços: entra fundo, treme e se afina até escapar da chapa.
            const PARTS: usize = 9;
            for k in 0..PARTS {
                let part = (k as f32 + 0.5) / PARTS as f32;
                let (across, down) = turn_out(turn, long * part);
                let wide = (part * 9.0).min(1.0) * (1.0 - 0.72 * part * part);
                let at = top.add(v3(across + rng.range_f32(-0.004, 0.004), -down, 0.0));
                let piece = long / PARTS as f32 + 0.012;
                self.block(HERE, v3(0.045 + 0.06 * wide, piece, 0.02), at, WHITE, Look { tint: grey(0.03), ..PAINT }, tilt);
                let bright = BARE.tint.scale(rng.range_f32(0.55, 1.0));
                let edge = v3((0.03 * wide).max(0.006), piece, 0.012);
                self.block(HERE, edge, at.add(v3(0.012 * wide, 0.0, 0.012)), WHITE, Look { tint: bright, ..BARE }, tilt)
            }
            // A lasca que ficou dobrada para fora, embaixo.
            let (across, down) = turn_out(turn, long);
            self.block(HERE, v3(0.06, 0.05, 0.02), top.add(v3(across, -down, 0.02)), WHITE, IRON, v3(-40.0, 0.0, turn))
        }
    }

    /// O fiapo do manto, preso na quina de cima: preto, com o avesso vermelho que se mostra onde ele torce.
    pub fn cloak_shred(&mut self) {
        const LONG: f32 = 0.78;
        const CUTS: usize = 12;
        for (side, tint) in [(-1.0_f32, v3(0.1, 0.08, 0.08)), (1.0, v3(2.6, 0.22, 0.26))] {
            let (first, begin) = (self.vertices.len(), self.indices.len());
            let look = Look { tint, ..stuff(T_TROUSERS, WHITE, 1.5) };
            self.sheet(v3(-0.5 * side, 0.0, 0.0), v3(side, 0.0, 0.0), v3(0.0, -LONG, 0.0), (3, CUTS), Vec2::new(0.0, 0.0), Vec2::new(0.2, 1.0), look);
            for c in &mut self.vertices[first..] {
                let far = -c.at.y / LONG;
                let torn = 1.0 + 0.35 * (far * 19.0 + c.at.x.signum() * 1.9).sin();
                let across = c.at.x * (0.17 - 0.13 * far.powf(1.6)) * torn;
                // O pano se dobra por cima da quina e cai torcendo.
                let twist = 4.2 * (far - 0.35).max(0.0);
                let out = 0.4 + 0.05 * (far * 5.0).sin() - 0.0012 * side;
                c.at = v3(0.265 + across * twist.cos() + 0.03 * (far * 6.0).sin(), 2.015 + c.at.y, out + across * twist.sin())
            }
            self.smooth(first, begin)
        }
        // O nó em cima da chapa.
        self.block(HERE, v3(0.14, 0.02, 0.26), v3(0.265, 2.012, 0.27), WHITE, Look { tint: v3(0.1, 0.08, 0.08), ..stuff(T_TROUSERS, WHITE, 1.5) }, v3(0.0, 9.0, 0.0))
    }

    /// Uma folha de papel deitada; `lift` levanta uma ponta.
    fn lying_sheet(&mut self, at: Vec3, turn: f32, lift: f32, shade: f32) {
        self.panel(placed(at, v3(-90.0 + lift, turn, 0.0)), 0.21, 0.297, Look { tint: grey(shade), ..SHEET })
    }

    /// O chão de uma máquina comum: papéis por toda parte, até encostar nela.
    pub fn strewn_floor(&mut self, tight: bool) {
        let mut rng = Rng::seeded(if tight { 5113 } else { 5101 });
        let (many, wide, deep) = if tight { (11, 0.27, 0.72) } else { (19, 1.05, 1.25) };
        for i in 0..many {
            let along = (i as f32 + rng.unit_f32()) / many as f32;
            let at = v3(rng.range_f32(-wide, wide), 0.013 + 0.0012 * i as f32, 0.43 + deep * along);
            self.lying_sheet(at, rng.range_f32(0.0, 360.0), 0.0, rng.range_f32(0.62, 0.95))
        }
    }

    /// O de uma certa: nu e varrido em riscos que saem dela, e os papéis amontoados onde o sopro acabou.
    pub fn swept_floor(&mut self, tight: bool) {
        let mut rng = Rng::seeded(if tight { 6211 } else { 6203 });
        let from = v3(0.0, 0.0, 0.3);
        let (streaks, spread, reach) = if tight { (12, 15.0, 0.84) } else { (34, 78.0, 1.3) };
        for i in 0..streaks {
            let turn = -spread + 2.0 * spread * (i as f32 + rng.unit_f32()) / streaks as f32;
            let (near, far) = (0.22 + rng.range_f32(0.0, 0.25), reach * rng.range_f32(0.72, 1.0));
            let way = turn_y(v3(0.0, 0.0, 1.0), radians(turn));
            let middle = from.add(way.scale((near + far) * 0.5)).add(v3(0.0, 0.0105 + 0.0002 * i as f32, 0.0));
            // Um risco de poeira, mais fino do que largo.
            let look = Look { tint: DUST.tint.scale(rng.range_f32(0.6, 1.15)), ..DUST };
            self.panel(placed(middle, v3(-90.0, turn, 0.0)), rng.range_f32(0.008, 0.026), far - near, look)
        }
        let (many, lane) = if tight { (7, 0.27) } else { (22, 0.0) };
        for i in 0..many {
            let part = (i as f32 + 0.5) / many as f32;
            let turn = -spread + 2.0 * spread * part + rng.range_f32(-3.0, 3.0);
            let far = reach + rng.range_f32(0.0, if tight { 0.12 } else { 0.24 });
            let mut at = from.add(turn_y(v3(0.0, 0.0, far), radians(turn)));
            if tight {
                at.x = -lane + 2.0 * lane * part
            }
            // Umas sobre as outras, de pé na que veio antes.
            let lift = if i % 3 == 0 { rng.range_f32(18.0, 42.0) } else { rng.range_f32(0.0, 7.0) };
            at.y = 0.02 + 0.0015 * i as f32 + 0.13 * radians(lift).sin();
            self.lying_sheet(at, turn + rng.range_f32(-24.0, 24.0) + 180.0, lift, rng.range_f32(0.7, 1.0))
        }
    }
}

/// De um risco inclinado, quanto a ponta de baixo sai para o lado e desce.
fn turn_out(degrees: f32, half: f32) -> (f32, f32) {
    (half * radians(degrees).sin(), half * radians(degrees).cos())
}

/// Se um papel solto do cenário cairia no chão de uma delas, que tem os seus.
pub fn is_by_a_machine(at: Vec3) -> bool {
    (0..MACHINES).any(|i| flat_distance(at, machine_stand(i).point(v3(0.0, 0.0, 0.9))) < 1.25)
}
