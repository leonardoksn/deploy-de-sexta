//! O inventário aberto, como o de um jogo de terror de 1998: armas, itens de uso, itens-chave e documentos em
//! seções à esquerda, a ficha do escolhido à direita e o que está na mão embaixo, por cima do jogo, que continua.
//! Onde fica cada vaga está em `world/exam.rs`; o item examinado, em `exam_screen.rs`.

use super::exam_screen::{GREY, PALE, YELLOW};
use super::interface::{Anchor, Interface, SUBTITLE_WIDTH, ink, notice_ink};
use super::rl::Color;
use crate::prelude::*;

/// A faixa de baixo: o que está na mão e o resto dos bolsos, ou quem fala. Com muito a dizer, ela sobe.
const TOLD_TOP: f32 = 209.0;
const TOLD_FOOT: f32 = 239.0;

const GOLD_DARK: Color = Color { r: 140, g: 107, b: 33, a: 255 };
const GREEN: Color = Color { r: 115, g: 197, b: 123, a: 255 };
const DULL: Color = Color { r: 99, g: 107, b: 115, a: 255 };

/// O que a faixa de baixo tem para dizer, e o lugar que isso toma.
struct Told {
    urgent: Vec<(String, Color)>,
    top: f32,
    limit: f32,
    is_wide: bool,
}

/// A cor de cada seção, na barra do nome e no fundo das vagas dela.
fn accent(section: Section) -> Color {
    match section {
        Section::Weapons => ink(0.62, 0.2, 0.16, 1.0),
        Section::Items => ink(0.24, 0.48, 0.28, 1.0),
        Section::Keys => ink(0.66, 0.5, 0.14, 1.0),
        Section::Papers => ink(0.22, 0.42, 0.6, 1.0),
    }
}

/// O que se leva e não se examina: tem a tecla dele.
pub fn pockets(o: &Office) -> String {
    let mut all = vec!["lanterna", "celular"];
    if o.map == Map::Market {
        all.extend(o.quest.carried().map(MarketFind::name))
    }
    if o.pockets.has(Find::Plan) {
        all.push(Find::Plan.name())
    }
    format!("Também: {}.", all.join(", "))
}

/// With the hands in the bag the phone does not come up: the message is read there.
pub fn message_over_pack(h: &Hud) -> Option<String> {
    let waits = h.subtitle_left > 0.0 && !h.is_urgent;
    (h.message_left > 0.0 && !waits).then(|| format!("{}: {}", h.sender, h.message))
}

impl Interface {
    /// O inventário aberto, ou o item dele que se examina. O jogo continua atrás.
    pub fn draw_pack(&self, o: &Office, h: &Hud) {
        if let Some(exam) = o.exam() {
            return self.draw_exam(o, h, exam);
        }
        self.cover(ink(0.012, 0.02, 0.035, 0.93));
        self.in_middle(|| self.draw_inventory(o, h))
    }

    /// Uma vaga: afundada, com a figurinha do que tem; a livre é riscada. Debaixo do mouse, ganha uma moldura clara.
    fn draw_cell(&self, a: Area, item: Option<Kept>, hover: bool) {
        if hover {
            self.fill(a.x - 1.0, a.z - 1.0, a.width + 2.0, a.depth + 2.0, ink(0.62, 0.68, 0.7, 1.0))
        }
        self.bevel(a, ink(0.07, 0.1, 0.15, 1.0), false);
        match item {
            Some(item) => self.draw_icon(item, a.x + 1.0, a.z + 1.0, a.width - 2.0, 1.0),
            None => {
                let side = a.width as i32;
                for at in (6..side - 5).step_by(3) {
                    self.fill(a.x + at as f32, a.z + a.depth - 1.0 - at as f32, 2.0, 1.0, ink(0.17, 0.21, 0.27, 1.0))
                }
            }
        }
    }

    /// O cursor de quem escolhe: quatro cantoneiras que piscam.
    fn draw_cursor(&self, a: Area, blink: bool) {
        let color = if blink { YELLOW } else { GOLD_DARK };
        let arm = (a.width * 0.3).floor();
        let (left, right) = (a.x - 2.0, a.x + a.width + 2.0);
        let (top, foot) = (a.z - 2.0, a.z + a.depth + 2.0);
        for (x, z) in [(left, top), (right - arm, top), (left, foot - 2.0), (right - arm, foot - 2.0)] {
            self.fill(x, z, arm, 2.0, color)
        }
        for (x, z) in [(left, top), (right - 2.0, top), (left, foot - arm), (right - 2.0, foot - arm)] {
            self.fill(x, z, 2.0, arm, color)
        }
    }

    /// A barra com o nome de uma seção, na cor dela, e uma linha até a ficha.
    fn draw_head(&self, section: Section) {
        let (name, top) = (section.title(), section.top());
        let wide = self.width_of(name) + 10.0;
        self.fill(6.0, top, wide, 10.0, accent(section));
        self.fill(6.0, top + 10.0, CARD.x - 12.0, 1.0, accent(section));
        self.text(name, 11.0, top, 0.0, Anchor::Left, 1.0, PALE);
    }

    fn draw_inventory(&self, o: &Office, h: &Hud) {
        let pack = &o.pack;
        let chosen = o.chosen_cell();
        let under = pack.pointer.and_then(|at| o.spot_at(at));
        // A barra do título, com quanto da mochila está tomado.
        self.bevel(Area { x: 2.0, z: 1.0, width: 316.0, depth: 15.0 }, ink(0.12, 0.16, 0.25, 1.0), true);
        self.text("INVENTÁRIO", 8.0, 2.0, 0.0, Anchor::Left, 1.0, YELLOW);
        let room = format!("Mochila {}/{}", pack.count(), o.pack_slots());
        let full = if o.is_pack_full() { YELLOW } else { PALE };
        self.text(&room, PACK_LEAVE.x - 8.0 - self.width_of(&room), 2.0, 0.0, Anchor::Left, 1.0, full);
        let leave = if under == Some(Spot::Leave) { YELLOW } else { GREY };
        self.text("Esc", PACK_LEAVE.x + PACK_LEAVE.width * 0.5, PACK_LEAVE.z, 0.0, Anchor::Middle, 1.0, leave);

        // Até onde as seções vão: com muito a dizer, a faixa de baixo sobe e o que ficaria debaixo dela espera.
        let told = self.told(h);
        let floor = told.top;
        for section in SECTIONS.into_iter().filter(|section| section.top() + SECTION_HEAD < floor) {
            self.draw_head(section);
            if o.section_cells(section).is_empty() {
                let none = match section {
                    Section::Weapons => "nenhuma arma",
                    Section::Items => "nada para usar",
                    Section::Keys => "nenhum ainda",
                    Section::Papers => "nada lido",
                };
                self.text(none, 10.0, section.top() + SECTION_HEAD + 3.0, 0.0, Anchor::Left, 1.0, DULL);
            }
        }
        let cells = o.cells();
        for ((row, i), a) in cells.iter().filter(|(_, a)| a.z + a.depth < floor) {
            let (row, i) = (*row, *i);
            let item = o.row_items(row).get(i).copied().flatten();
            self.draw_cell(*a, item, under == Some(Spot::Cell(row, i)));
            if row != Tier::Pack {
                continue;
            }
            // O número da tecla que a põe na mão.
            self.text(&(i + 1).to_string(), a.x + 1.0, a.z - 1.0, 0.0, Anchor::Left, 1.0, DULL);
            // Dos cartuchos, a quantidade fica escrita mesmo quando é um.
            if pack.amount(i) > 1 || item == Some(Kept::Carried(Thing::Rounds)) {
                let amount = format!("x{}", pack.amount(i));
                let x = a.x + a.width - 1.0 - self.width_of(&amount);
                self.text(&amount, x, a.z + a.depth - 10.0, 0.0, Anchor::Left, 1.0, YELLOW);
            }
            if pack.hand == Some(i) {
                // A tarja verde: é o que está na mão.
                self.fill(a.x + 1.0, a.z + a.depth - 3.0, a.width - 2.0, 2.0, GREEN)
            }
        }
        if let Some((_, a)) = cells.iter().find(|(cell, a)| *cell == chosen && a.z + a.depth < floor) {
            self.draw_cursor(*a, (o.elapsed * 2.0).fract() < 0.6)
        }
        self.draw_card(o, under);
        self.draw_told(o, told);
        self.draw_glove(pack.pointer)
    }

    /// O que não espera (o aviso, quem fala e a mensagem), e onde a faixa de baixo começa para caber tudo.
    fn told(&self, h: &Hud) -> Told {
        let mut urgent = Vec::new();
        if h.notice_left > 0.0 {
            urgent.push((h.notice.clone(), notice_ink(h)))
        }
        if h.subtitle_left > 0.0 {
            urgent.push((h.subtitle.clone(), ink(0.95, 0.72, 0.6, 1.0)))
        }
        if let Some(message) = message_over_pack(h) {
            urgent.push((message, ink(0.55, 0.85, 0.95, 1.0)))
        }
        let needed = |limit: f32| -> f32 {
            urgent.iter().map(|(text, _)| self.font.layout(&self.words(text), limit, true).height).sum()
        };
        // Cabendo na faixa, vai de ponta a ponta; se não, sobe pela coluna das seções, sem cobrir a ficha.
        let is_wide = needed(SUBTITLE_WIDTH) <= TOLD_FOOT - TOLD_TOP;
        let limit = if is_wide { SUBTITLE_WIDTH } else { CARD.x - 12.0 };
        let top = TOLD_TOP.min(TOLD_FOOT - needed(limit));
        Told { urgent, top, limit, is_wide }
    }

    /// A faixa de baixo. O que não espera toma o lugar do que está na mão e do que se leva.
    fn draw_told(&self, o: &Office, Told { urgent, top, limit, is_wide }: Told) {
        let (wide, middle) = if is_wide { (316.0, 160.0) } else { (CARD.x - 4.0, CARD.x * 0.5) };
        let frame = Area { x: 2.0, z: top - 1.0, width: wide, depth: TOLD_FOOT - top + 1.0 };
        self.bevel(frame, ink(0.035, 0.05, 0.085, 1.0), false);
        if urgent.is_empty() {
            let held = o.held().map_or_else(|| "nada".to_string(), |thing| capital(thing.name()));
            self.text(&format!("Na mão: {held}"), 8.0, top + 2.0, 0.0, Anchor::Left, 1.0, GREEN);
            self.text(&pockets(o), 8.0, top + 14.0, 306.0, Anchor::Left, 1.0, GREY);
        }
        let mut y = top;
        for (text, color) in urgent {
            y += self.text(&text, middle, y, limit, Anchor::Middle, 1.0, color)
        }
    }

    /// A ficha do item escolhido: a figurinha grande, o nome, uma frase e o que se pode fazer com ele.
    fn draw_card(&self, o: &Office, under: Option<Spot>) {
        self.bevel(CARD, ink(0.06, 0.09, 0.14, 1.0), true);
        let (middle, limit) = (CARD.x + CARD.width * 0.5, CARD.width - 10.0);
        // A vitrine em que ele aparece, com o chão em faixas.
        let stand = Area { x: CARD.x + 6.0, z: CARD.z + 6.0, width: CARD.width - 12.0, depth: 60.0 };
        self.bevel(stand, ink(0.02, 0.03, 0.055, 1.0), false);
        for line in 0..6 {
            let shade = 0.04 + 0.012 * line as f32;
            self.fill(stand.x + 1.0, stand.z + 40.0 + 3.0 * line as f32, stand.width - 2.0, 2.0, ink(shade, shade * 1.4, shade * 2.2, 1.0))
        }
        let Some(item) = o.chosen_item() else {
            self.text("Vaga livre", middle, CARD.z + 76.0, limit, Anchor::Middle, 1.0, GREY);
            return;
        };
        self.draw_icon(item, middle - 28.0, stand.z + 2.0, 56.0, 1.0);
        let (row, i) = o.chosen_cell();
        if row == Tier::Pack {
            if o.pack.amount(i) > 1 {
                let amount = format!("x{}", o.pack.amount(i));
                self.text(&amount, stand.x + stand.width - 3.0 - self.width_of(&amount), stand.z + 47.0, 0.0, Anchor::Left, 1.0, YELLOW);
            }
            if o.pack.hand == Some(i) {
                self.text("na mão", stand.x + 3.0, stand.z + 47.0, 0.0, Anchor::Left, 1.0, GREEN);
            }
        }
        let mut y = CARD.z + 70.0;
        y += self.text(&item.name(&o.puzzles.solutions), middle, y, limit, Anchor::Middle, 1.0, YELLOW) + 2.0;
        self.text(&item.told(false), CARD.x + 6.0, y, limit, Anchor::Left, 1.0, PALE);
        for key in CARD_KEYS.into_iter().filter(|key| o.card_has(*key)) {
            let label = match key {
                CardKey::Examine => "[E] Examinar",
                CardKey::Hold => "[Espaço] Na mão",
                CardKey::Drop => "[R] Largar",
            };
            self.button(card_key_area(key), label, under == Some(Spot::Key(key)))
        }
    }

    /// At the bottom on the right: the slots, what is in the hand and what it does.
    pub fn draw_hand(&self, o: &Office, sway: f32) {
        let pack = &o.pack;
        if pack.count() == 0 {
            return;
        }
        let count = o.pack_slots();
        for (slot, carried) in pack.slots[..count].iter().enumerate() {
            let x = 312.0 - 9.0 * (count - slot) as f32 + sway;
            let color = match carried {
                _ if pack.hand == Some(slot) => ink(1.0, 0.88, 0.5, 1.0),
                Some(_) => ink(0.6, 0.6, 0.56, 1.0),
                None => ink(0.2, 0.2, 0.2, 0.9),
            };
            self.fill(x, 234.0, 7.0, 3.0, color)
        }
        let text = match pack.hand.and_then(|slot| pack.slots[slot]) {
            Some(Carried { thing: thing @ (Thing::Mug | Thing::Stapler), .. }) => {
                format!("{}: [R] arremessa", capital(thing.name()))
            }
            Some(Carried { thing: Thing::Bandage, .. }) => match pack.hand.map_or(1, |slot| pack.amount(slot)) {
                1 => "Curativo: Espaço enfaixa".to_string(),
                n => format!("Curativo ({n}): Espaço enfaixa"),
            },
            Some(Carried { thing: Thing::Fuse, .. }) => "Fusível: [E] no disjuntor".to_string(),
            Some(Carried { thing: Thing::Key, .. }) => "Chave: [E] na porta".to_string(),
            Some(Carried { thing: Thing::Crowbar, .. }) => "Pé de cabra: [E] força".to_string(),
            Some(Carried { thing: Thing::Gun, .. }) => "Revólver: [G] aponta".to_string(),
            Some(Carried { thing: Thing::Rounds, .. }) => {
                format!("Cartuchos ({})", pack.hand.map_or(0, |slot| pack.amount(slot)))
            }
            None => "[B] Mochila".to_string(),
        };
        let left = 312.0 - self.width_of(&text) + sway;
        self.text(&text, left, 220.0, 0.0, Anchor::Left, 1.0, ink(0.86, 0.86, 0.8, 1.0));
    }
}
