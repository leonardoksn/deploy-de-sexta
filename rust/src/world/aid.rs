//! As duas caixas de primeiros socorros, na parede: uma na recepção e uma na cozinha. Cada uma guarda um
//! curativo e não se enche de novo. As cafeteiras são só cenário.

use crate::prelude::*;

pub const AID_BOXES: [Stand; 2] =
    [Stand { at: v3(5.9, AID_HEIGHT, -38.0), yaw: -90.0 }, Stand { at: v3(6.2, AID_HEIGHT, -68.6), yaw: 180.0 }];
/// O meio da caixa: ao alcance da mão, sem se esticar.
const AID_HEIGHT: f32 = 1.4;
const SIZE: Vec3 = v3(0.36, 0.3, 0.13);
/// Quanto a tampa abre, em graus, e em quantos segundos.
const LID_OPEN: f32 = 118.0;
const LID_SECONDS: f32 = 0.35;

#[derive(Clone, Copy, Default)]
pub struct AidBoxes {
    pub taken: [bool; 2],
    /// Quanto a tampa já abriu, de 0 a 1.
    pub lid: [f32; 2],
}

impl AidBoxes {
    /// Como ficam ao voltar de um salvamento: a que já se esvaziou está aberta.
    pub fn restored(taken: [bool; 2]) -> AidBoxes {
        AidBoxes { taken, lid: taken.map(|t| if t { 1.0 } else { 0.0 }) }
    }
}

impl Office {
    /// Abre a caixa e leva o curativo. Sem lugar na mochila, ele fica onde está.
    pub fn take_aid(&mut self, i: usize) {
        if self.aid.taken[i] || self.stow(Carried { thing: Thing::Bandage, charge: 1.0 }).is_none() {
            return;
        }
        self.aid.taken[i] = true;
        self.sound(S_AID_OPEN, AID_BOXES[i].at, 0.0);
        self.sting(S_PICKUP, -4.0)
    }

    pub fn tick_aid(&mut self, delta: f32) {
        for (lid, taken) in self.aid.lid.iter_mut().zip(self.aid.taken) {
            *lid = move_toward(*lid, if taken { 1.0 } else { 0.0 }, delta / LID_SECONDS)
        }
    }

    pub fn aid_prompt(&self) -> String {
        let name = Thing::Bandage.name();
        if self.pack.count() == PACK_SLOTS { format!("Mochila cheia: {name}") } else { format!("[E] Pegar {name}") }
    }

    pub fn aid_box(i: usize) -> Solid {
        AID_BOXES[i].case(SIZE.add(v3(0.0, 0.0, 0.1)), v3(0.0, 0.0, 0.1))
    }

    /// A tampa de cada uma, com a dobradiça à esquerda de quem olha.
    pub fn aid_parts(&self) -> [(LockPart, Transform, f32); 2] {
        std::array::from_fn(|i| {
            let hinge = placed(v3(-SIZE.x * 0.5, 0.0, SIZE.z), v3(0.0, -LID_OPEN * eased(self.aid.lid[i], 0.0, 1.0), 0.0));
            (LockPart::AidLid, AID_BOXES[i].on_wall().place().mul(hinge), 1.0)
        })
    }
}

/// Esmalte branco, já amarelado, e a faixa.
const ENAMEL: Look = Look { tint: v3(0.86, 0.86, 0.78), glow: WHITE, energy: 0.03, ..PAINT };
const BAND: Look = Look { tint: v3(0.5, 0.1, 0.08), glow: WHITE, energy: 0.02, ..PAINT };

impl Mesh {
    /// A caixa sem a tampa, com as costas na origem e a frente para +Z.
    pub fn aid_case(&mut self, _: u64) {
        let (w, h, d, thin) = (SIZE.x, SIZE.y, SIZE.z, 0.012);
        self.box_of(HERE, v3(w, h, thin), v3(0.0, 0.0, thin * 0.5), ENAMEL);
        for side in [-1.0_f32, 1.0] {
            self.box_of(HERE, v3(thin, h, d), v3((w - thin) * 0.5 * side, 0.0, d * 0.5), ENAMEL);
            self.box_of(HERE, v3(w, thin, d), v3(0.0, (h - thin) * 0.5 * side, d * 0.5), ENAMEL)
        }
        // A prateleira, e o pouco que sobrou nela: um frasco vazio e uma cartela.
        self.box_of(HERE, v3(w - thin, 0.008, d - 0.02), v3(0.0, 0.0, d * 0.5), METAL);
        let brown = Look { tint: v3(0.3, 0.14, 0.05), ..PAINT };
        self.turned(placed(v3(0.1, 0.004, 0.06), NO_TURN), &[(0.02, 0.0), (0.02, 0.055), (0.009, 0.066), (0.009, 0.082), (0.001, 0.083)], 8, brown);
        self.block(HERE, v3(0.09, 0.004, 0.05), v3(-0.07, -0.134, 0.07), WHITE, SHEET, v3(0.0, 24.0, 0.0))
    }

    /// A tampa, com a dobradiça na origem.
    pub fn aid_lid(&mut self) {
        let (w, h) = (SIZE.x, SIZE.y);
        self.box_of(HERE, v3(w, h, 0.014), v3(w * 0.5, 0.0, 0.007), ENAMEL);
        self.box_of(HERE, v3(w + 0.001, 0.07, 0.0155), v3(w * 0.5, 0.02, 0.0075), BAND);
        self.box_of(HERE, v3(0.02, 0.05, 0.016), v3(w - 0.025, -0.07, 0.018), METAL);
        for y in [-0.1_f32, 0.1] {
            self.box_of(HERE, v3(0.02, 0.035, 0.006), v3(0.008, y, 0.015), IRON)
        }
    }
}
