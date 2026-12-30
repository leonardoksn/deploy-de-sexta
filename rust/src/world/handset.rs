//! The phone in the player's hand: comes out of the pocket, is looked at and goes back. The floor does
//! not wait, and meanwhile there is no running and no flashlight.
//!
//! A tela dele é a de um smartphone: uma tela inicial com três ícones, e cada aplicativo numa janela com o
//! botão de voltar. Aqui fica o que se escolhe e o que um toque faz; o desenho está em `gfx/phone.rs`.

use crate::prelude::*;

/// Seconds from the pocket to the eyes, and back.
pub const TAKE_OUT_SECONDS: f32 = 0.65;
pub const PUT_AWAY_SECONDS: f32 = 0.45;
/// How fast somebody walks while reading.
pub const READING_PACE: f32 = 0.55;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum PhonePage {
    /// A tela inicial, com o relógio e os ícones.
    #[default]
    Home,
    Objectives,
    Messages,
    /// O botão que acende e apaga a lanterna.
    Lamp,
    /// O mapa do mercado: só lá ele existe.
    Map,
}

/// Os aplicativos da tela inicial, na ordem dos ícones, com o nome que vai embaixo de cada um.
pub const PHONE_PAGES: [(PhonePage, &str); 3] =
    [(PhonePage::Objectives, "Fazer"), (PhonePage::Messages, "Mensagens"), (PhonePage::Lamp, "Lanterna")];

/// Os do mercado: os mesmos, e o mapa.
pub const MARKET_PAGES: [(PhonePage, &str); 4] = [PHONE_PAGES[0], PHONE_PAGES[1], PHONE_PAGES[2], (PhonePage::Map, "Mapa")];

/// Os aplicativos do aparelho, com o mapa ou sem ele.
pub fn phone_apps(has_map: bool) -> &'static [(PhonePage, &'static str)] {
    if has_map { &MARKET_PAGES } else { &PHONE_PAGES }
}

/// O que se toca na tela.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PhoneSpot {
    /// Um ícone da tela inicial, pela ordem de `PHONE_PAGES`.
    App(usize),
    Back,
    /// O botão da lanterna.
    Lamp,
    /// As setas que rolam uma lista, para quem usa o mouse.
    Up,
    Down,
}

const fn spot(x: f32, z: f32, width: f32, depth: f32) -> Area {
    Area { x, z, width, depth }
}

/// A moldura de um ícone da tela inicial, nos pontos da tela do aparelho.
pub fn app_area(app: usize, has_map: bool) -> Area {
    // Com quatro, duas linhas de dois.
    if has_map {
        return spot(40.0 + 60.0 * (app % 2) as f32, 78.0 + 60.0 * (app / 2) as f32, 40.0, 40.0);
    }
    spot(10.0 + 60.0 * app as f32, 142.0, 40.0, 40.0)
}

/// A linha de baixo de um aplicativo: voltar, e as duas setas.
pub const PHONE_BACK: Area = spot(4.0, 198.0, 110.0, 18.0);
pub const PHONE_UP: Area = spot(118.0, 198.0, 27.0, 18.0);
pub const PHONE_DOWN: Area = spot(149.0, 198.0, 27.0, 18.0);
pub const PHONE_LAMP: Area = spot(4.0, 40.0, 172.0, 44.0);

/// O que há para tocar numa página, e onde. Primeiro o que as setas do teclado escolhem, na ordem delas.
pub fn phone_spots(page: PhonePage, has_map: bool) -> Vec<(PhoneSpot, Area)> {
    match page {
        PhonePage::Home => (0..phone_apps(has_map).len()).map(|app| (PhoneSpot::App(app), app_area(app, has_map))).collect(),
        PhonePage::Lamp => vec![(PhoneSpot::Lamp, PHONE_LAMP), (PhoneSpot::Back, PHONE_BACK)],
        PhonePage::Objectives | PhonePage::Messages | PhonePage::Map => {
            vec![(PhoneSpot::Back, PHONE_BACK), (PhoneSpot::Up, PHONE_UP), (PhoneSpot::Down, PHONE_DOWN)]
        }
    }
}

/// O que as setas e o `E` alcançam: tudo menos as setas de rolar, que são do mouse.
pub fn phone_choices(page: PhonePage, has_map: bool) -> Vec<PhoneSpot> {
    let all = phone_spots(page, has_map).into_iter().map(|(spot, _)| spot);
    all.filter(|spot| !matches!(spot, PhoneSpot::Up | PhoneSpot::Down)).collect()
}

/// O que se toca num ponto da tela.
pub fn phone_spot_at(page: PhonePage, has_map: bool, (x, y): (f32, f32)) -> Option<PhoneSpot> {
    // O nome embaixo do ícone também é ele, e um pouco além da beirada ainda vale.
    let holds = |spot: PhoneSpot, a: Area| {
        let below = if matches!(spot, PhoneSpot::App(_)) { 16.0 } else { 1.0 };
        x >= a.x - 1.0 && x < a.x + a.width + 1.0 && y >= a.z - 1.0 && y < a.z + a.depth + below
    };
    phone_spots(page, has_map).into_iter().find(|(spot, a)| holds(*spot, *a)).map(|(spot, _)| spot)
}

/// In whole pixels, with the steps.
pub fn phone_sway(p: &Player) -> (f32, f32) {
    let pace = (p.velocity.length() / p.tuning.walk_speed).min(1.0);
    ((p.bob.sin() * 2.0 * pace).round(), (-(p.bob.sin().abs()) * 2.0 * pace).round())
}

/// O ponteiro do mouse num quadro, no bloco de 320 por 240, e quanto de imagem sobra em volta do bloco.
#[derive(Clone, Copy, Default)]
pub struct PhoneTouch {
    pub at: (f32, f32),
    pub moved: bool,
    pub click: bool,
    pub margin: (f32, f32),
}

#[derive(Clone, Copy, Default)]
pub struct Handset {
    /// Where it is going: to the eyes or to the pocket.
    pub is_out: bool,
    /// 0 in the pocket, 1 in front of the eyes.
    pub raise: f32,
    pub page: PhonePage,
    /// Se há o aplicativo do mapa: no mercado.
    pub has_map: bool,
    /// O que está escolhido na página de agora, pela ordem de `phone_choices`.
    pub choice: usize,
    /// A primeira entrada à vista numa página de texto.
    pub scroll: usize,
    /// Quantas mensagens já tinham sido vistas quando a página delas foi aberta: as outras vão marcadas.
    pub new_from: usize,
    /// The flashlight comes back on when the hand is free.
    pub relight: bool,
    /// Onde o cursor do mouse está, no bloco; `None` com quem usa só o teclado.
    pub pointer: Option<(f32, f32)>,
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

    /// O que está escolhido agora.
    pub fn chosen(&self) -> Option<PhoneSpot> {
        let all = phone_choices(self.page, self.has_map);
        all.get(self.choice.min(all.len().saturating_sub(1))).copied()
    }

    fn open(&mut self, page: PhonePage) {
        // De volta à tela inicial, o ícone de onde se veio continua escolhido.
        let from = phone_apps(self.has_map).iter().position(|(app, _)| *app == self.page);
        self.choice = if page == PhonePage::Home { from.unwrap_or(0) } else { 0 };
        self.page = page;
        self.scroll = 0
    }
}

impl Office {
    /// Se o aparelho está à vista: na mão, e sem janela por cima.
    pub fn shows_phone(&self) -> bool {
        self.player.handset.is_in_hand()
            && !self.shows_plan()
            && self.panel.is_none()
            && !self.pack.is_open
    }

    /// Se o mouse é do aparelho, e não de quem olha em volta.
    pub fn phone_takes_pointer(&self) -> bool {
        self.shows_phone() && self.player.handset.is_out
    }

    pub fn take_phone_out(&mut self) {
        let unread = self.unread_messages() > 0;
        let hand = &mut self.player.handset;
        hand.is_out = true;
        // Sempre na tela inicial, já com o ícone do que chegou escolhido.
        hand.open(PhonePage::Home);
        hand.choice = usize::from(unread);
        hand.pointer = None;
        // Out again before it got to the pocket, it still remembers.
        hand.relight |= self.player.battery.is_on;
        self.player.battery.turn_off();
        self.sting(S_STEP_PLAYER, -16.0)
    }

    /// A tecla do mapa, no mercado: mostra-o, ou guarda o aparelho que já o mostra.
    pub(crate) fn press_market_map(&mut self) {
        let hand = &self.player.handset;
        if hand.is_out && hand.page == PhonePage::Map {
            self.put_phone_away();
            return;
        }
        if !hand.is_out {
            self.take_phone_out()
        }
        self.player.handset.open(PhonePage::Map)
    }

    pub fn put_phone_away(&mut self) {
        if self.player.handset.is_out {
            self.player.handset.is_out = false;
            self.player.handset.pointer = None;
            self.sting(S_STEP_PLAYER, -18.0)
        }
    }

    /// How loud the phone hisses, from 0 to 1: in the pocket or in the hand, through any wall.
    pub fn static_level(&self) -> f32 {
        if !self.villain.active || self.showdown.has_fallen() {
            return 0.0;
        }
        static_level(StageTuning::default(), self.gap_to_him())
    }

    /// Whatever needs the hand puts the phone away. Returns what is left to do in this step.
    pub fn tick_handset(&mut self, delta: f32, mut c: Controls) -> Controls {
        if c.phone_pressed && self.player.passage.is_none() {
            if self.player.handset.is_out { self.put_phone_away() } else { self.take_phone_out() }
        }
        if self.player.handset.is_in_hand() {
            c.run = false;
            let shoots = c.fire_pressed && self.showdown.is_on();
            if self.player.handset.is_out {
                self.tick_screen(&c);
                // Com ele diante dos olhos, o `E` é da tela.
                c.use_pressed = false;
                c.use_held = false
            }
            if c.light_pressed {
                self.player.handset.relight = true;
            }
            if c.light_pressed || c.throw_pressed || shoots {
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

    /// As setas escolhem ou rolam, o `E` abre, e as mensagens à vista ficam vistas.
    fn tick_screen(&mut self, c: &Controls) {
        let page = self.player.handset.page;
        if c.list_step != 0 {
            let choices = phone_choices(page, self.player.handset.has_map).len();
            if choices > 1 {
                let hand = &mut self.player.handset;
                hand.choice = (hand.choice.min(choices - 1) as i32 + c.list_step).rem_euclid(choices as i32) as usize;
                self.sting(S_FLASHLIGHT, -24.0)
            } else {
                self.scroll_phone(c.list_step)
            }
        }
        if c.use_pressed
            && let Some(spot) = self.player.handset.chosen()
        {
            self.press_phone(spot)
        }
        if self.player.handset.page == PhonePage::Messages {
            // Quem chega com a página aberta já vai marcado como visto na próxima vez.
            if self.speech.unread_read() > 0 {
                self.player.handset.new_from = self.speech.read.len() - self.speech.unread_read();
                self.speech.see()
            }
        }
    }

    fn scroll_phone(&mut self, by: i32) {
        let last = self.page_entries(self.player.handset.page).len().saturating_sub(1);
        let hand = &mut self.player.handset;
        hand.scroll = hand.scroll.saturating_add_signed(by as isize).min(last)
    }

    /// Um toque num lugar da tela, venha do mouse ou do teclado.
    pub fn press_phone(&mut self, spot: PhoneSpot) {
        match spot {
            PhoneSpot::App(app) => {
                let apps = phone_apps(self.player.handset.has_map);
                self.player.handset.open(apps[app % apps.len()].0)
            }
            PhoneSpot::Back => self.player.handset.open(PhonePage::Home),
            PhoneSpot::Up => self.scroll_phone(-1),
            PhoneSpot::Down => self.scroll_phone(1),
            // O mesmo que a tecla dela: a luz acende quando a mão fica livre. Já marcada para acender, desmarca.
            PhoneSpot::Lamp if self.player.handset.relight => self.player.handset.relight = false,
            PhoneSpot::Lamp => {
                self.player.handset.relight = true;
                self.put_phone_away()
            }
        }
        self.sting(S_FLASHLIGHT, -14.0)
    }

    /// O Esc: de um aplicativo para a tela inicial, e dela para o bolso.
    pub fn back_on_phone(&mut self) {
        if self.player.handset.page == PhonePage::Home {
            self.put_phone_away()
        } else {
            self.press_phone(PhoneSpot::Back)
        }
    }

    /// Um ponto do bloco nos pontos da tela do aparelho. `None` enquanto ele não está parado diante dos olhos.
    pub fn phone_point(&self, at: (f32, f32), margin: (f32, f32)) -> Option<(f32, f32)> {
        let hand = &self.player.handset;
        if !self.shows_phone() || hand.raise < 1.0 {
            return None;
        }
        let (corner, sway) = (phone_corner_in_block(margin), phone_sway(&self.player));
        Some(((at.0 - corner.0 - sway.0) / PHONE_ZOOM, (at.1 - corner.1 + sway.1) / PHONE_ZOOM))
    }

    /// O que está debaixo do cursor do mouse.
    pub fn phone_hover(&self, margin: (f32, f32)) -> Option<PhoneSpot> {
        let at = self.phone_point(self.player.handset.pointer?, margin)?;
        phone_spot_at(self.player.handset.page, self.player.handset.has_map, at)
    }

    /// O mouse sobre o aparelho: o que está debaixo dele fica escolhido, e o clique abre.
    pub fn touch_phone(&mut self, t: PhoneTouch) {
        if !self.phone_takes_pointer() {
            return;
        }
        if t.moved || t.click {
            self.player.handset.pointer = Some(t.at)
        }
        if !(t.moved || t.click) {
            return;
        }
        let Some(spot) = self.phone_hover(t.margin) else { return };
        if let Some(choice) = phone_choices(self.player.handset.page, self.player.handset.has_map).iter().position(|of| *of == spot) {
            self.player.handset.choice = choice
        }
        if t.click {
            self.press_phone(spot)
        }
    }
}
