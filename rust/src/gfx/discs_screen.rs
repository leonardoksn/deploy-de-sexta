//! As gavetas de discos em close: à esquerda, a frente de cada ano; à direita, a do ano escolhido, aberta, com um disco
//! por mês. O arquivo se pinta uma vez, por trás; o resto são pedaços dele. Quem já viu a foto da máquina a tem ali,
//! debaixo da gaveta, e ao lado dela o que anotou da caixa em que a máquina veio.

use super::close_up::cut;
use super::coarse::figure;
use super::early::{Early, make_behind, with_letters};
use super::exam_screen::{GREY, bytes};
use super::interface::{Anchor, Interface, ink};
use super::objects::{FINGERTIP, HAND_SIZE, paint_hand};
use super::pen::{Face, Letters, tint};
use super::rl::{self, Owner, Rect, Texture};
use super::scrap::{Said, Scrap};
use super::sheets::Easel;
use crate::prelude::*;

/// Pontos da pintura para cada ponto do bloco.
const FINE: f32 = 3.0;
const BLOCK: (usize, usize) = (320, 240);
/// O vão da gaveta aberta, e a borda dela, que fica na frente dos discos.
const WELL: Area = Area { x: 98.0, z: 42.0, width: 214.0, depth: 74.0 };
const LIP: Area = Area { x: 98.0, z: 108.0, width: 214.0, depth: 22.0 };
/// A foto da máquina no primeiro dia, embaixo da gaveta aberta.
const PHOTO: Area = Area { x: 99.0, z: 136.0, width: 125.0, depth: 64.0 };
/// O que se anotou da caixa de madeira, ao lado da foto.
const NOTE: Area = Area { x: 228.0, z: 134.0, width: 85.0, depth: 72.0 };
/// Quanto o disco escolhido se levanta.
const LIFT: f32 = 9.0;

type Pixels = Vec<[u8; 4]>;

/// A foto que se desenha à parte, e o tamanho dela.
type PhotoInTheMaking = Early<Option<(Pixels, usize)>>;

#[derive(Default)]
pub struct DiscArt {
    painted: Option<Early<Option<(Pixels, Pixels)>>>,
    shown: Option<(Texture, Texture, Texture)>,
    /// A foto, que muda com o mês sorteado.
    photo: Option<(u8, PhotoInTheMaking)>,
    shown_photo: Option<Texture>,
}

/// O arquivo com a gaveta vazia e, à parte, as sessenta lombadas: um ano em cada fileira.
fn paint(letters: &Letters) -> (Pixels, Pixels) {
    let size = (BLOCK.0 * FINE as usize, BLOCK.1 * FINE as usize);
    let big = |a: Area| ((a.x + a.width * 0.5) * FINE, (a.z + a.depth * 0.5) * FINE, a.width * FINE, a.depth * FINE);
    let mut e = Easel::on(letters, size, 71);
    let slab = |e: &mut Easel, a: Area, round: f32, color: u32| {
        let (x, y, w, h) = big(a);
        e.slab((x, y), (w, h), round, 0.0, tint(color, 1.0))
    };
    let around = |a: Area, by: f32| Area { x: a.x - by, z: a.z - by, width: a.width + by * 2.0, depth: a.depth + by * 2.0 };
    slab(&mut e, Area { x: 2.0, z: 6.0, width: 316.0, depth: 202.0 }, 10.0, 0x4b4f4c);
    slab(&mut e, Area { x: 4.0, z: 8.0, width: 312.0, depth: 198.0 }, 8.0, 0x5c625e);
    for (row, year) in DISC_YEARS.into_iter().enumerate() {
        let a = year_area(row);
        slab(&mut e, around(a, 1.0), 3.0, 0x191b1a);
        slab(&mut e, a, 3.0, 0x6d736e);
        slab(&mut e, Area { depth: 1.0, ..a }, 0.0, 0x969c95);
        // O puxador, e a etiqueta escrita à máquina.
        slab(&mut e, Area { x: a.x + 24.0, z: a.z + 25.0, width: 30.0, depth: 4.0 }, 5.0, 0x1b1d1c);
        slab(&mut e, Area { x: a.x + 24.0, z: a.z + 24.0, width: 30.0, depth: 2.5 }, 4.0, 0xa4aaa3);
        slab(&mut e, Area { x: a.x + 14.0, z: a.z + 5.0, width: 50.0, depth: 16.0 }, 0.0, 0xcdc4a4);
        let (x, y, ..) = big(Area { x: a.x + 14.0, z: a.z + 5.5, width: 50.0, depth: 16.0 });
        e.center(Face::Type, &year.to_string(), (x, y), 48.0 * FINE, 42.0, tint(0x1a1815, 1.0))
    }
    slab(&mut e, around(WELL, 2.0), 4.0, 0x20221f);
    slab(&mut e, WELL, 2.0, 0x0b0c0b);
    slab(&mut e, LIP, 3.0, 0x7a807a);
    slab(&mut e, Area { depth: 1.5, ..LIP }, 0.0, 0xa9afa7);
    slab(&mut e, Area { x: 180.0, z: LIP.z + 12.0, width: 50.0, depth: 5.0 }, 6.0, 0x1b1d1c);
    slab(&mut e, Area { x: 180.0, z: LIP.z + 11.0, width: 50.0, depth: 3.0 }, 5.0, 0xa4aaa3);
    e.age(1.3);
    let bank = bytes(&e.leaf);

    // As lombadas, em pé: o mês, letra por letra, de cima para baixo.
    let mut e = Easel::on(letters, size, 72);
    for row in 0..DISC_YEARS.len() {
        for (column, month) in MONTHS.into_iter().enumerate() {
            let a = spine_of(row, column);
            slab(&mut e, a, 2.0, [0x2b2c2e, 0x323236, 0x28292a][(column + row) % 3]);
            slab(&mut e, Area { width: 0.8, ..a }, 0.0, 0x55575a);
            slab(&mut e, Area { x: a.x + 2.0, z: a.z + 3.0, width: a.width - 4.0, depth: 34.0 }, 0.0, 0xc9c2a8);
            let middle = (a.x + a.width * 0.5) * FINE;
            for (i, letter) in month.to_uppercase().chars().take(3).enumerate() {
                let y = (a.z + 8.5 + 9.5 * i as f32) * FINE;
                e.center(Face::Type, &letter.to_string(), (middle, y), 11.0 * FINE, 32.0, tint(0x1a1815, 1.0))
            }
        }
    }
    e.age(0.8);
    (bank, bytes(&e.leaf))
}

/// Onde a lombada de um disco foi pintada: as sessenta cabem numa folha.
fn spine_of(row: usize, column: usize) -> Area {
    Area { x: 4.0 + 18.0 * column as f32, z: 2.0 + 47.0 * row as f32, width: 16.0, depth: 45.0 }
}

impl DiscArt {
    /// Pinta por trás assim que se chega ao andar de cima; quem abrir antes só espera o resto.
    pub(super) fn prepare(&mut self, o: &Office) {
        if self.painted.is_none() && (o.player.at.x > UPSTAIRS_FROM || o.panel == Some(Panel::Discs)) {
            let art = Early::new(|| with_letters(paint));
            make_behind([art.clone()]);
            self.painted = Some(art)
        }
        let date = o.puzzles.solutions.first_night;
        if o.puzzles.has_read(Clue::Photo) && self.photo.as_ref().is_none_or(|(of, _)| *of != date) {
            let photo = Early::new(move || with_letters(|letters| Easel::top_of_the_photo(letters, date)));
            make_behind([photo.clone()]);
            rl::release(Owner::Panel(5));
            (self.photo, self.shown_photo) = (Some((date, photo)), None)
        }
    }

    /// A foto, para quem já a viu.
    fn photo(&mut self, o: &Office) -> Option<Texture> {
        if !o.puzzles.has_read(Clue::Photo) {
            return None;
        }
        if self.shown_photo.is_none() {
            let (pixels, width) = self.photo.as_ref()?.1.get().as_ref()?;
            self.shown_photo = Some(rl::owned_by(Owner::Panel(5), || figure(pixels, *width)))
        }
        self.shown_photo
    }

    fn textures(&mut self) -> Option<(Texture, Texture, Texture)> {
        if self.shown.is_none() {
            let (bank, spines) = self.painted.as_ref()?.get().as_ref()?;
            let width = BLOCK.0 * FINE as usize;
            let (hand, hand_width) = paint_hand();
            self.shown = Some(rl::owned_by(Owner::Panel(3), || (figure(bank, width), figure(spines, width), figure(&hand, hand_width))))
        }
        self.shown
    }
}

/// Dali para a frente, em X, é o andar de cima.
const UPSTAIRS_FROM: f32 = 29.0;

impl Interface {
    /// As gavetas, por cima do jogo, que continua.
    pub(super) fn draw_discs(&self, o: &Office) {
        if o.panel != Some(Panel::Discs) {
            return;
        }
        self.cover(ink(0.0, 0.0, 0.0, 0.72));
        let Some((bank, spines, hand)) = self.disc_art.borrow_mut().textures() else { return };
        let photo = self.disc_art.borrow_mut().photo(o);
        let delivery = Jot::Seen(Evidence::Crate);
        let note = o.notebook.has(delivery).then(|| {
            let said = vec![Said::Text(o.jot_text(delivery))];
            self.bench.borrow_mut().paper(Scrap { width: NOTE.width, height: NOTE.depth, yellow: false, said })
        });
        // Sem a lanterna sobra a luz que houver.
        let light = if o.player.battery.is_on { 1.0 } else { 0.62 };
        let lit = |by: f32| ink(light * by, light * by, light * by, 1.0);
        let to = |a: Area| Rect { x: a.x, y: a.z, width: a.width, height: a.depth };
        let discs = &o.discs;
        self.in_middle(|| {
            let whole = Area { x: 0.0, z: 0.0, width: BLOCK.0 as f32, depth: BLOCK.1 as f32 };
            rl::draw_texture(bank, cut(whole, FINE), to(whole), lit(0.86));
            // A do ano escolhido saiu: as outras ficam atrás, no escuro.
            for row in (0..DISC_YEARS.len()).filter(|row| *row != discs.row) {
                let a = year_area(row);
                self.fill(a.x, a.z, a.width, a.depth, ink(0.0, 0.0, 0.0, 0.42))
            }
            let slide = ((1.0 - discs.out) * 26.0).round();
            for column in 0..DISCS_IN_A_ROW {
                let disc = (discs.row * DISCS_IN_A_ROW + column) as u8;
                if discs.carried == Some(disc) {
                    continue;
                }
                let (from, a) = (spine_of(discs.row, column), disc_area(column));
                let up = if column == discs.column { LIFT } else { 0.0 };
                let high = (LIP.z - a.z + up - slide).min(from.depth * 2.0);
                if high <= 2.0 {
                    continue;
                }
                // A lombada em cima, e o corpo do estojo descendo para dentro da gaveta.
                let top = Area { z: a.z - up + slide, depth: from.depth.min(high), ..a };
                let shade = if column == discs.column { 1.0 } else { 0.62 };
                rl::draw_texture(spines, cut(Area { depth: top.depth, ..from }, FINE), to(top), lit(shade));
                let rest = high - top.depth;
                if rest > 0.0 {
                    let plain = Area { z: from.z + 38.0, depth: 6.0, ..from };
                    rl::draw_texture(spines, cut(plain, FINE), to(Area { z: top.z + top.depth, depth: rest, ..a }), lit(shade * 0.7))
                }
            }
            rl::draw_texture(bank, cut(LIP, FINE), to(LIP), lit(1.0));
            if let Some(photo) = photo {
                self.fill(PHOTO.x + 2.0, PHOTO.z + 2.0, PHOTO.width, PHOTO.depth, ink(0.0, 0.0, 0.0, 0.5));
                let whole = Rect { x: 0.0, y: 0.0, width: photo.width as f32, height: photo.height as f32 };
                rl::draw_texture(photo, whole, to(PHOTO), lit(1.0))
            }
            if let Some(Some(note)) = note {
                let whole = Rect { x: 0.0, y: 0.0, width: note.width as f32, height: note.height as f32 };
                rl::draw_texture(note, whole, to(NOTE), lit(1.0))
            }
            let chosen = discs.chosen();
            let said = if discs.carried == Some(chosen) { "O lugar do que eu levo".to_string() } else { capital(&disc_label(chosen)) };
            self.text(&said, WELL.x + WELL.width * 0.5, 13.0, 0.0, Anchor::Middle, 1.0, ink(0.86, 0.84, 0.74, 1.0));
            if let Some(carried) = discs.carried {
                let text = format!("Na mão: {}", disc_label(carried));
                self.text(&text, WELL.x + WELL.width * 0.5, 26.0, 0.0, Anchor::Middle, 1.0, GREY);
            }
            self.text("Mouse, ou setas e [Enter]", 146.0, LEAVE.z + 1.0, 0.0, Anchor::Middle, 1.0, GREY);
            self.text("[Esc] sai", LEAVE.x + LEAVE.width * 0.5, LEAVE.z + 1.0, 0.0, Anchor::Middle, 1.0, GREY);
            if let Some((x, y)) = discs.pointer {
                let whole = Rect { x: 0.0, y: 0.0, width: hand.width as f32, height: hand.height as f32 };
                let at = Rect { x: x - FINGERTIP.0, y: y - FINGERTIP.1, width: HAND_SIZE.0, height: HAND_SIZE.1 };
                rl::draw_texture(hand, whole, at, ink(1.0, 1.0, 1.0, 1.0))
            }
        })
    }
}
