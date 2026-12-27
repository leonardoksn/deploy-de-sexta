//! O inventário aberto: a mochila, os bolsos e os papéis lidos à esquerda, a ficha do escolhido à direita, por cima
//! do jogo, que continua. Onde fica cada vaga está em `world/exam.rs`; o item examinado, em `exam_screen.rs`.

use super::exam_screen::{CYAN, GREY, PALE, YELLOW};
use super::interface::{Anchor, Interface, SUBTITLE_WIDTH, ink, notice_ink};
use crate::prelude::*;

/// Debaixo das vagas: quem fala, uma mensagem ou o que mais há nos bolsos.
const TOLD_TOP: f32 = 170.0;
const KEYS_TOP: f32 = 212.0;

/// O que se leva e não se examina: tem a tecla dele.
pub fn pockets(o: &Office) -> String {
    let mut all = vec!["lanterna", "celular"];
    if o.pockets.has(Find::Plan) {
        all.push(Find::Plan.name())
    }
    if o.showdown.stage != Stage::Peace {
        all.push("pistola")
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
        self.cover(ink(0.02, 0.03, 0.03, 0.86));
        self.in_middle(|| self.draw_inventory(o, h))
    }

    /// Uma vaga: afundada, com a figurinha do que tem. A escolhida ganha a moldura amarela; a que está debaixo do
    /// mouse, uma clara.
    fn draw_cell(&self, a: Area, item: Option<Kept>, chosen: bool, hover: bool) {
        if chosen || hover {
            let color = if chosen { YELLOW } else { ink(0.62, 0.68, 0.7, 1.0) };
            self.fill(a.x - 1.0, a.z - 1.0, a.width + 2.0, a.depth + 2.0, color)
        }
        self.bevel(a, if chosen { ink(0.13, 0.19, 0.23, 1.0) } else { ink(0.07, 0.1, 0.125, 1.0) }, false);
        if let Some(item) = item {
            self.draw_icon(item, a.x + 2.0, a.z + 2.0, a.width - 4.0, 1.0)
        }
    }

    fn draw_inventory(&self, o: &Office, h: &Hud) {
        let pack = &o.pack;
        let chosen = o.chosen_cell();
        let under = pack.pointer.and_then(|at| o.spot_at(at));
        self.text("Na mochila", 8.0, 7.0, 0.0, Anchor::Left, 1.0, CYAN);
        self.text("Nos bolsos", 8.0, 59.0, 0.0, Anchor::Left, 1.0, CYAN);
        self.text("Papéis e pistas", 8.0, 103.0, 0.0, Anchor::Left, 1.0, CYAN);
        for row in [Tier::Pack, Tier::Pockets, Tier::Papers] {
            let items = o.row_items(row);
            // As vagas dos papéis que faltam ficam à vista, vazias.
            let cells = if row == Tier::Papers { PAPER_COLUMNS * 2 } else { items.len() };
            for i in 0..cells {
                let a = cell_area(row, i);
                let item = items.get(i).copied().flatten();
                let is_real = i < items.len();
                self.draw_cell(a, item, is_real && chosen == (row, i), is_real && under == Some(Spot::Cell(row, i)));
                if row != Tier::Pack {
                    continue;
                }
                self.text(&(i + 1).to_string(), a.x + 2.0, a.z, 0.0, Anchor::Left, 1.0, GREY);
                if pack.hand == Some(i) {
                    // Um canto aceso: é o que está na mão.
                    self.fill(a.x + a.width - 7.0, a.z + 2.0, 5.0, 5.0, ink(0.45, 0.78, 0.5, 1.0))
                }
                if let Some(Carried { thing: Thing::Extinguisher, charge }) = pack.slots[i] {
                    self.fill(a.x + 3.0, a.z + a.depth - 5.0, (a.width - 6.0) * charge, 2.0, ink(0.9, 0.3, 0.2, 1.0))
                }
            }
            if row == Tier::Pockets && items.is_empty() {
                self.text("nada que se examine", 10.0, cell_area(row, 0).z + 8.0, 0.0, Anchor::Left, 1.0, ink(0.4, 0.42, 0.4, 1.0));
            }
        }
        self.draw_card(o, under);
        // Debaixo de tudo, o que não espera: o aviso, quem fala e a mensagem. Sem nada disso, o resto dos bolsos.
        let mut y = TOLD_TOP;
        if h.notice_left > 0.0 {
            y += self.text(&h.notice, 160.0, y, SUBTITLE_WIDTH, Anchor::Middle, 1.0, notice_ink(h));
        }
        if h.subtitle_left > 0.0 {
            y += self.text(&h.subtitle, 160.0, y, SUBTITLE_WIDTH, Anchor::Middle, 1.0, ink(0.95, 0.72, 0.6, 1.0));
        }
        if let Some(message) = message_over_pack(h) {
            y += self.text(&message, 160.0, y, SUBTITLE_WIDTH, Anchor::Middle, 1.0, ink(0.55, 0.85, 0.95, 1.0));
        } else if y == TOLD_TOP {
            y += self.text(&pockets(o), 8.0, y, 190.0, Anchor::Left, 1.0, GREY);
        }
        self.draw_glove(pack.pointer);
        if y > KEYS_TOP {
            return;
        }
        let keys = if pack.row == Tier::Pack {
            "Setas ou mouse   [E] examina   [Espaço] na mão\n[R] larga no chão   [B] fecha"
        } else {
            "Setas ou mouse   [E] examina\n[B] fecha"
        };
        self.text(keys, 160.0, KEYS_TOP, 0.0, Anchor::Middle, 1.0, GREY);
        // Por cima das teclas também.
        self.draw_glove(pack.pointer)
    }

    /// A ficha do item escolhido: a figurinha grande, o nome, uma frase e o que se pode fazer com ele.
    fn draw_card(&self, o: &Office, under: Option<Spot>) {
        self.bevel(CARD, ink(0.06, 0.085, 0.105, 1.0), true);
        let (middle, limit) = (CARD.x + CARD.width * 0.5, CARD.width - 10.0);
        let Some(item) = o.chosen_item() else {
            self.text("Vaga vazia", middle, CARD.z + 60.0, limit, Anchor::Middle, 1.0, GREY);
            return;
        };
        self.draw_icon(item, middle - 22.0, CARD.z + 4.0, 44.0, 1.0);
        let mut y = CARD.z + 50.0;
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

    /// The bag on the left, the chest on the right; the game goes on behind them.
    pub fn draw_chest(&self, o: &Office, h: &Hud) {
        self.cover(ink(0.02, 0.03, 0.03, 0.8));
        self.in_middle(|| self.draw_lists(o, h))
    }

    fn draw_lists(&self, o: &Office, h: &Hud) {
        let chest = &o.chest;
        let pale = ink(0.86, 0.86, 0.8, 1.0);
        let grey = ink(0.6, 0.6, 0.56, 1.0);
        let yellow = ink(1.0, 0.88, 0.5, 1.0);
        if h.notice_left <= 0.0 {
            self.text("BAÚ", 160.0, 18.0, 0.0, Anchor::Middle, 2.0, pale);
        }
        let lists: [(&str, f32, bool, &[Option<Carried>]); 2] =
            [("Mochila", 18.0, false, &o.pack.slots), ("Guardado", 166.0, true, &chest.slots)];
        for (name, left, is_chest, slots) in lists {
            let here = chest.on_chest == is_chest;
            self.text(name, left + 68.0, 44.0, 0.0, Anchor::Middle, 1.0, if here { yellow } else { grey });
            for (slot, carried) in slots.iter().enumerate() {
                let y = 58.0 + 13.0 * slot as f32;
                let chosen = here && slot == chest.cursor;
                self.fill(left, y, 136.0, 12.0, if chosen { ink(0.24, 0.25, 0.2, 1.0) } else { ink(0.09, 0.1, 0.1, 1.0) });
                let (text, color) = match carried {
                    Some(c) if c.thing == Thing::Extinguisher => {
                        (format!("Extintor {}", tank_left(c.charge)), if chosen { yellow } else { pale })
                    }
                    Some(c) => (capital(c.thing.name()), if chosen { yellow } else { pale }),
                    None => ("-".to_string(), ink(0.4, 0.4, 0.38, 1.0)),
                };
                self.text(&text, left + 68.0, y, 0.0, Anchor::Middle, 1.0, color);
            }
        }
        if h.subtitle_left > 0.0 {
            self.text(&h.subtitle, 160.0, 170.0, SUBTITLE_WIDTH, Anchor::Middle, 1.0, ink(0.95, 0.72, 0.6, 1.0));
        } else if let Some(message) = message_over_pack(h) {
            self.text(&message, 160.0, 170.0, SUBTITLE_WIDTH, Anchor::Middle, 1.0, ink(0.55, 0.85, 0.95, 1.0));
        }
        let keys = "[W] [S] escolhe   [A] [D] troca de lado\n[E] passa para o outro lado   [B] fecha";
        self.text(keys, 160.0, KEYS_TOP, 0.0, Anchor::Middle, 1.0, grey);
    }

    /// At the bottom on the right: the four slots, what is in the hand and what it does.
    pub fn draw_hand(&self, o: &Office, sway: f32) {
        let pack = &o.pack;
        if pack.count() == 0 {
            return;
        }
        for (slot, carried) in pack.slots.iter().enumerate() {
            let x = 312.0 - 9.0 * (PACK_SLOTS - slot) as f32 + sway;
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
            Some(Carried { thing: Thing::Extinguisher, charge }) => {
                format!("Extintor {}: Espaço apaga", tank_left(charge))
            }
            Some(Carried { thing: Thing::Coffee, .. }) => "Café: Espaço bebe".to_string(),
            Some(Carried { thing: Thing::Fuse, .. }) => "Fusível: [E] no disjuntor".to_string(),
            Some(Carried { thing: Thing::Key, .. }) => "Chave: [E] na porta".to_string(),
            Some(Carried { thing: Thing::Crowbar, .. }) => "Pé de cabra: [E] força".to_string(),
            None => "[B] Mochila".to_string(),
        };
        let left = 312.0 - self.width_of(&text) + sway;
        self.text(&text, left, 220.0, 0.0, Anchor::Left, 1.0, ink(0.86, 0.86, 0.8, 1.0));
    }
}

/// Quanto resta no extintor, como quem o balança: sem número.
fn tank_left(charge: f32) -> &'static str {
    match charge {
        c if c <= 0.0 => "vazio",
        c if c < 0.25 => "no fim",
        c if c < 0.7 => "pela metade",
        _ => "cheio",
    }
}
