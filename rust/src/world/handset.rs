//! The phone in the player's hand: comes out of the pocket, is looked at and goes back. The floor does
//! not wait, and meanwhile there is no running and no flashlight.

use crate::prelude::*;

/// Seconds from the pocket to the eyes, and back.
pub const TAKE_OUT_SECONDS: f32 = 0.65;
pub const PUT_AWAY_SECONDS: f32 = 0.45;
/// How fast somebody walks while reading.
pub const READING_PACE: f32 = 0.55;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum PhonePage {
    #[default]
    Objectives,
    Messages,
    /// O que os papéis lidos disseram.
    Clues,
}

/// Na ordem em que o Espaço passa, com o nome que vai no rodapé.
pub const PHONE_PAGES: [(PhonePage, &str); 3] =
    [(PhonePage::Objectives, "Fazer"), (PhonePage::Messages, "Msg"), (PhonePage::Clues, "Pistas")];

#[derive(Clone, Copy, Default)]
pub struct Handset {
    /// Where it is going: to the eyes or to the pocket.
    pub is_out: bool,
    /// 0 in the pocket, 1 in front of the eyes.
    pub raise: f32,
    pub page: PhonePage,
    /// A primeira entrada à vista numa página de texto.
    pub scroll: usize,
    /// Quantas mensagens já tinham sido vistas quando a página delas foi aberta: as outras vão marcadas.
    pub new_from: usize,
    /// The flashlight comes back on when the hand is free.
    pub relight: bool,
}

impl Handset {
    /// Out, and so far up.
    pub fn held(raise: f32) -> Handset {
        Handset { is_out: true, raise, ..Handset::default() }
    }

    pub fn is_in_hand(&self) -> bool {
        self.raise > 0.0
    }

    /// Slower, without the flashlight and without running.
    pub fn pace(&self) -> f32 {
        if self.is_in_hand() { READING_PACE } else { 1.0 }
    }
}

impl Office {
    /// Se o aparelho está à vista: na mão, e sem janela por cima.
    pub fn shows_phone(&self) -> bool {
        self.player.handset.is_in_hand()
            && !self.shows_plan()
            && self.panel.is_none()
            && !self.pack.is_open
            && !self.chest.is_open
    }

    pub fn take_phone_out(&mut self) {
        let hand = &mut self.player.handset;
        hand.is_out = true;
        hand.scroll = 0;
        self.turn_to_panel_clue();
        let hand = &mut self.player.handset;
        // Out again before it got to the pocket, it still remembers.
        hand.relight |= self.player.battery.is_on;
        self.player.battery.turn_off();
        self.sting(S_STEP_PLAYER, -16.0)
    }

    pub fn put_phone_away(&mut self) {
        if self.player.handset.is_out {
            self.player.handset.is_out = false;
            self.sting(S_STEP_PLAYER, -18.0)
        }
    }

    /// How loud the phone hisses, from 0 to 1: in the pocket or in the hand, through any wall. Silent in a safe room.
    pub fn static_level(&self) -> f32 {
        // Na sala segura não chia: ali ele não entra.
        if !self.daniel.active || self.showdown.has_fallen() || self.is_safe() {
            return 0.0;
        }
        static_level(StageTuning::default(), self.daniel.at.distance(self.player.at))
    }

    /// Whatever needs the hand puts the phone away. Returns what is left to do in this step.
    pub fn tick_handset(&mut self, delta: f32, mut c: Controls) -> Controls {
        if c.phone_pressed && self.player.passage.is_none() {
            if self.player.handset.is_out { self.put_phone_away() } else { self.take_phone_out() }
        }
        if self.player.handset.is_in_hand() {
            c.run = false;
            let shoots = c.fire_pressed && self.showdown.is_on();
            if c.fire_pressed && !shoots && self.player.handset.is_out {
                let hand = &mut self.player.handset;
                let now = PHONE_PAGES.iter().position(|(page, _)| *page == hand.page).unwrap_or(0);
                hand.page = PHONE_PAGES[(now + 1) % PHONE_PAGES.len()].0;
                hand.scroll = 0;
                self.sting(S_FLASHLIGHT, -14.0)
            }
            if self.player.handset.is_out {
                self.tick_screen(&c)
            }
            if c.light_pressed {
                self.player.handset.relight = true;
            }
            if c.light_pressed || c.throw_pressed || shoots {
                self.put_phone_away()
            }
            // The other hand does for a door.
            if c.use_pressed && !matches!(self.target(), None | Some(Target::Door(_))) {
                self.put_phone_away()
            }
            c.light_pressed = false;
            c.fire_pressed = shoots;
        }
        let hand = &mut self.player.handset;
        let was = hand.raise;
        hand.raise = if hand.is_out {
            move_toward(was, 1.0, delta / TAKE_OUT_SECONDS)
        } else {
            move_toward(was, 0.0, delta / PUT_AWAY_SECONDS)
        };
        if was > 0.0 && hand.raise <= 0.0 && std::mem::take(&mut hand.relight) && !self.player.battery.is_on {
            // Hidden, or getting there, the light would only give the player away.
            if self.player.spot.is_none() && self.player.passage.is_none() {
                self.press_flashlight()
            }
        }
        c
    }

    /// Rola a página e marca as mensagens vistas.
    fn tick_screen(&mut self, c: &Controls) {
        let last = self.page_entries(self.player.handset.page).len().saturating_sub(1);
        let hand = &mut self.player.handset;
        hand.scroll = hand.scroll.saturating_add_signed(c.list_step as isize).min(last);
        if self.player.handset.page == PhonePage::Messages {
            // Quem chega com a página aberta já vai marcado como visto na próxima vez.
            if self.speech.unread_read() > 0 {
                self.player.handset.new_from = self.speech.read.len() - self.speech.unread_read();
                self.speech.see()
            }
        }
    }
}
