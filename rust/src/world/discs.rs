//! O arquivo de discos da sala de backups: uma gaveta por ano, um disco por mês. Leva-se um de cada vez, e o que se
//! troca volta para o lugar dele: não há como perder nenhum.

use crate::prelude::*;

/// O arquivo, na parede oeste da sala, virado para dentro dela.
pub const DISC_BANK: Stand = Stand { at: Vec3 { x: 60.38, y: 0.0, z: -47.6 }, yaw: 90.0 };
pub const DISC_BANK_SIZE: Vec3 = v3(1.3, 1.4, 0.56);
/// Quantos discos cabem numa gaveta.
pub const DISCS_IN_A_ROW: usize = 12;
/// Quanto a gaveta leva para sair, ao trocar de ano.
const SLIDE_SECONDS: f32 = 0.22;

/// O que se fez com os discos.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Discs {
    /// O que se leva: o ano vezes doze, mais o mês. Ver `disc_date`.
    pub carried: Option<u8>,
    /// Onde a mão está: a gaveta e o disco dela.
    pub row: usize,
    pub column: usize,
    /// O cursor, para quem usa o mouse.
    pub pointer: Option<(f32, f32)>,
    /// Quanto a gaveta deste ano já saiu, de 0 a 1.
    pub out: f32,
}

/// Uma peça que se toca, no bloco de 320 por 240.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum DiscPart {
    Year(usize),
    Disc(usize),
    Leave,
}

/// A frente da gaveta de um ano.
pub fn year_area(row: usize) -> Area {
    Area { x: 10.0, z: 14.0 + 38.0 * row as f32, width: 78.0, depth: 34.0 }
}

/// A lombada de um disco, na gaveta aberta.
pub fn disc_area(column: usize) -> Area {
    Area { x: 105.0 + 17.0 * column as f32, z: 54.0, width: 16.0, depth: 60.0 }
}

pub fn disc_part_at((x, y): (f32, f32)) -> Option<DiscPart> {
    let holds = |a: Area| x >= a.x - 0.5 && x < a.x + a.width + 0.5 && y >= a.z - 1.0 && y < a.z + a.depth + 1.0;
    let years = (0..DISC_YEARS.len()).map(|row| (DiscPart::Year(row), year_area(row)));
    let discs = (0..DISCS_IN_A_ROW).map(|column| (DiscPart::Disc(column), disc_area(column)));
    let all = [(DiscPart::Leave, LEAVE)].into_iter().chain(years).chain(discs);
    all.into_iter().find(|(_, a)| holds(*a)).map(|(part, _)| part)
}

/// "março de 2014".
pub fn disc_label(disc: u8) -> String {
    let (month, year) = disc_date(disc);
    format!("{} de {year}", MONTHS[month])
}

impl Discs {
    /// O disco debaixo da mão.
    pub fn chosen(&self) -> u8 {
        (self.row * DISCS_IN_A_ROW + self.column) as u8
    }
}

impl Office {
    /// A caixa que `E` pega.
    pub fn disc_box() -> Solid {
        DISC_BANK.case(v3(DISC_BANK_SIZE.x, 1.2, 0.2), v3(0.0, 0.75, DISC_BANK_SIZE.z * 0.5 + 0.02))
    }

    pub fn open_discs(&mut self) {
        self.panel = Some(Panel::Discs);
        (self.discs.pointer, self.discs.out) = (None, 0.0);
        self.drop_act();
        self.sound(S_DRAWER_OPEN, DISC_BANK.point(v3(0.0, 0.8, 0.3)), -4.0);
        self.miss_the_photo()
    }

    /// O toque que falta para levar este disco, para quem joga sozinho.
    pub fn disc_hands(&self, disc: u8) -> Controls {
        let (row, column) = (usize::from(disc) / DISCS_IN_A_ROW, usize::from(disc) % DISCS_IN_A_ROW);
        let toward = |from: usize, to: usize| (to as i32 - from as i32).signum();
        Controls {
            lift: toward(self.discs.row, row),
            step: if self.discs.row == row { toward(self.discs.column, column) } else { 0 },
            use_pressed: self.discs.chosen() == disc && self.discs.carried != Some(disc),
            ..Controls::default()
        }
    }

    pub fn tick_discs(&mut self, delta: f32) {
        self.discs.out = move_toward(self.discs.out, 1.0, delta / SLIDE_SECONDS)
    }

    pub fn press_discs(&mut self, press: Press) {
        let turn = |at: usize, by: usize, many: usize| (at + by) % many;
        match press {
            Press::Up => self.pull_year(turn(self.discs.row, DISC_YEARS.len() - 1, DISC_YEARS.len())),
            Press::Down => self.pull_year(turn(self.discs.row, 1, DISC_YEARS.len())),
            Press::Left => self.discs.column = turn(self.discs.column, DISCS_IN_A_ROW - 1, DISCS_IN_A_ROW),
            Press::Right => self.discs.column = turn(self.discs.column, 1, DISCS_IN_A_ROW),
            Press::Use => self.take_disc(),
        }
    }

    fn pull_year(&mut self, row: usize) {
        if self.discs.row == row {
            return;
        }
        (self.discs.row, self.discs.out) = (row, 0.0);
        self.sound(S_DRAWER_OPEN, DISC_BANK.point(v3(0.0, 0.8, 0.3)), -4.0)
    }

    /// Tira o disco da mão, ou o põe de volta. O que já se levava volta sozinho para o lugar dele.
    fn take_disc(&mut self) {
        let chosen = self.discs.chosen();
        self.discs.carried = (self.discs.carried != Some(chosen)).then_some(chosen);
        self.sting(S_PICKUP, -6.0)
    }

    /// O mouse sobre as gavetas.
    pub fn touch_discs(&mut self, t: Touch) {
        if t.moved || t.click {
            self.discs.pointer = Some(t.at)
        }
        let under = disc_part_at(t.at);
        if t.moved && let Some(DiscPart::Disc(column)) = under {
            self.discs.column = column
        }
        if t.click {
            match under {
                Some(DiscPart::Year(row)) => self.pull_year(row),
                Some(DiscPart::Disc(column)) => {
                    self.discs.column = column;
                    self.take_disc()
                }
                Some(DiscPart::Leave) => self.close_panel(),
                None => {}
            }
        }
    }
}

const TRAY: Look = Look { tint: v3(0.44, 0.46, 0.44), ..METAL };

impl Mesh {
    /// O arquivo: cinco gavetas largas e rasas, cada uma com a etiqueta do ano. A frente é +Z.
    pub fn disc_bank(&mut self, _: u64) {
        let size = DISC_BANK_SIZE;
        self.soft(HERE, size, v3(0.0, size.y * 0.5, 0.0), 0.012, TRAY);
        let front = size.z * 0.5;
        for row in 0..DISC_YEARS.len() {
            let y = size.y - 0.17 - 0.255 * row as f32;
            self.box_of(HERE, v3(size.x - 0.08, 0.225, 0.02), v3(0.0, y, front + 0.008), Look { tint: grey(0.62), ..METAL });
            let face = at_point(HERE, 0.0, y, front + 0.02);
            self.box_of(face, v3(0.2, 0.07, 0.004), v3(-0.38, 0.03, 0.0), SHEET);
            self.box_of(face, v3(0.1, 0.02, 0.002), v3(-0.38, 0.03, 0.003), Look { tint: grey(0.12), ..SHEET });
            self.wire(face, &[(-0.09, -0.02, 0.0), (-0.08, -0.02, 0.028), (0.08, -0.02, 0.028), (0.09, -0.02, 0.0)], 0.009, 5, IRON)
        }
    }

    /// Um disco de backup, no estojo dele: a etiqueta em cima e a boca dos contatos embaixo.
    pub fn backup_disc(&mut self) {
        self.soft(HERE, v3(0.11, 0.16, 0.028), v3(0.0, 0.08, 0.0), 0.003, Look { tint: v3(0.2, 0.2, 0.21), ..stuff(T_PLASTIC, WHITE, 3.0) });
        self.box_of(HERE, v3(0.084, 0.05, 0.001), v3(0.0, 0.122, 0.0145), SHEET);
        for (y, w) in [(0.133, 0.06), (0.118, 0.044)] {
            self.box_of(HERE, v3(w, 0.005, 0.0006), v3(-0.006, y, 0.0153), Look { tint: grey(0.12), ..SHEET })
        }
        self.box_of(HERE, v3(0.07, 0.06, 0.001), v3(0.0, 0.05, 0.0145), METAL);
        self.box_of(HERE, v3(0.06, 0.01, 0.018), v3(0.0, -0.002, 0.0), HOLE)
    }
}
