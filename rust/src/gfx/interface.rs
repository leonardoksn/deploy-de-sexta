//! Text and rectangles over the picture, in blocks of 320x240 whatever its size.

use std::borrow::Cow;
use super::discs_screen::DiscArt;
use super::machine_screen::MachineArt;
use super::rl::{self, Color, Image, Rect, Texture};
use crate::prelude::*;
use std::cell::RefCell;

pub struct Interface {
    pub(super) font: Font,
    letters: Texture,
    /// Pixels of the window for each one of the block.
    scale: i32,
    /// The letters of the last text, used again for the next.
    layout: RefCell<Layout>,
    /// The paper plan, as it was last painted.
    pub(super) sheet: RefCell<PaperSheet>,
    /// O painel em close, como foi pintado da última vez.
    pub(super) bench: RefCell<Bench>,
    pub(super) disc_art: RefCell<DiscArt>,
    pub(super) machine_art: RefCell<MachineArt>,
    /// As figurinhas do inventário e o item que se examina, como foram pintados por último.
    pub(super) exam: RefCell<ExamArt>,
    /// A tela do celular, como foi pintada das últimas vezes.
    pub(super) handset: RefCell<PhoneSheet>,
    /// The shape of the picture that is being drawn on.
    pub frame: Frame,
    /// Se os textos dizem os botões do controle, e não as teclas.
    pub pad: std::cell::Cell<bool>,
}

#[derive(Clone, Copy, PartialEq)]
pub enum Anchor {
    Left,
    Middle,
}

/// Where what E does ends: low, over the battery and out of the way of what is seen.
pub const PROMPT_BOTTOM: f32 = 216.0;
const PROMPT_WIDTH: f32 = 280.0;
const OBJECTIVE_TOP: f32 = 4.0;
const NOTICE_TOP: f32 = 16.0;

pub const SUBTITLE_WIDTH: f32 = 300.0;

/// From Cargo.toml, never written by hand.
pub const VERSION: &str = concat!("v", env!("CARGO_PKG_VERSION"));

/// The top left corner of a tag so wide, in the bottom right corner of the picture.
pub fn version_place(frame: Frame, width: f32) -> (f32, f32) {
    (frame.width - width - 4.0, frame.height - LINE_HEIGHT - 2.0)
}

/// Com um painel aberto, uma fala tem de caber numa linha: abaixo dela acaba a imagem.
pub const PANEL_SUBTITLE_WIDTH: f32 = 300.0;
/// Where the last line of a subtitle ends: over whatever is told at the bottom of the screen.
pub const SUBTITLE_BOTTOM: f32 = 194.0;

/// Where the prompt begins, which may take more than one line, and with it what goes over it.
pub fn prompt_top(font: &Font, prompt: &str, limit: f32) -> f32 {
    if prompt.is_empty() { PROMPT_BOTTOM } else { PROMPT_BOTTOM - font.layout(prompt, limit, true).height }
}

/// A barra da vida dele: largura, altura, o vão entre os pedaços, o alto, e o que o resto desce por causa dela.
const LIFE_WIDE: f32 = 150.0;
const LIFE_TALL: f32 = 6.0;
const LIFE_GAP: f32 = 4.0;
const LIFE_TOP: f32 = 8.0;
const LIFE_ROOM: f32 = 12.0;

/// Middle and widest line of what is told: in the middle of the picture or, with the phone in the hand, in the
/// column to the left of it. What is told never goes over the phone.
pub fn text_column(frame: Frame, phone: bool, wide: f32) -> (f32, f32) {
    if !phone {
        return (frame.width * 0.5, wide);
    }
    let end = phone_shell(frame).x - 4.0;
    (((end + 4.0) * 0.5).floor(), wide.min(end - 4.0))
}

pub(super) fn notice_ink(h: &Hud) -> Color {
    ink(0.7, 0.7, 0.66, 0.85 * h.notice_left.min(0.5) * 2.0)
}

/// A colour from 0 to 1.
pub fn ink(r: f32, g: f32, b: f32, a: f32) -> Color {
    let byte = |level: f32| (level * 255.0) as u8;
    Color { r: byte(r), g: byte(g), b: byte(b), a: byte(a) }
}

/// As letras como foram desenhadas, ponto a ponto: cada um é um quadrado na tela, como no celular.
fn letters_of(file: &[u8]) -> Option<Texture> {
    let image = Image::from_png(file)?;
    Some(rl::grid_texture_from(&mut image.pixels().to_vec(), image.width()))
}

impl Interface {
    /// None when a picture cannot be read.
    pub fn new(font: Font) -> Option<Interface> {
        super::close_up::paint_ahead();
        Some(Interface {
            font,
            letters: letters_of(include_bytes!("../../../assets/fonts/deploy_pixel.png"))?,
            scale: 1,
            layout: RefCell::default(),
            sheet: RefCell::default(),
            bench: RefCell::default(),
            disc_art: RefCell::default(),
            machine_art: RefCell::default(),
            exam: RefCell::default(),
            handset: RefCell::default(),
            frame: Frame::default(),
            pad: Default::default(),
        })
    }

    /// Gets ready for a window with so many pixels for each one of the block.
    pub fn fit(&mut self, scale: i32) {
        self.scale = scale.max(1)
    }

    /// Pixels of the window for each one of the block.
    pub(super) fn sharpness(&self) -> f32 {
        self.scale as f32
    }

    pub fn fill(&self, x: f32, y: f32, width: f32, height: f32, color: Color) {
        let place = snapped(Rect { x, y, width, height }, self.scale as f32);
        rl::rectangle(place, color);
    }

    /// Uma letra só, sem sombra, no canto dado.
    pub(super) fn symbol(&self, letter: char, x: f32, y: f32, color: Color) {
        let mut layout = self.layout.borrow_mut();
        self.font.layout_into(letter.encode_utf8(&mut [0; 4]), 0.0, false, &mut layout);
        for l in &layout.letters {
            let g = l.glyph;
            let to = Rect { x: x.round() + l.x, y: y.round() + l.y, width: g.width, height: g.height };
            rl::draw_texture(self.letters, Rect { x: g.x, y: g.y, width: g.width, height: g.height }, to, color)
        }
    }

    /// O texto como quem joga o lê: com as teclas ou com os botões.
    pub(super) fn words<'a>(&self, text: &'a str) -> Cow<'a, str> {
        if self.pad.get() { pad_words(text) } else { Cow::Borrowed(text) }
    }

    /// `x` is the left side or the middle of the text. Returns the height it took.
    #[allow(clippy::too_many_arguments)]
    pub fn text(&self, text: &str, x: f32, y: f32, limit: f32, anchor: Anchor, scale: f32, color: Color) -> f32 {
        let text = &*self.words(text);
        let mut layout = self.layout.borrow_mut();
        self.font.layout_into(text, limit / scale, anchor == Anchor::Middle, &mut layout);
        let left = if anchor == Anchor::Middle { (x - layout.width * scale * 0.5).floor() } else { x };
        // Sempre num ponto inteiro do bloco: todos os quadrados da letra saem do mesmo tamanho.
        let (left, y) = (left.round(), y.round());
        // A shadow keeps it readable over anything.
        for (shift, color) in [(scale, ink(0.0, 0.0, 0.0, 0.8)), (0.0, color)] {
            for l in &layout.letters {
                let g = l.glyph;
                let to = Rect {
                    x: left + l.x * scale + shift,
                    y: y + l.y * scale + shift,
                    width: g.width * scale,
                    height: g.height * scale,
                };
                let from = Rect { x: g.x, y: g.y, width: g.width, height: g.height };
                rl::draw_texture(self.letters, from, to, color);
            }
        }
        // Linha a linha: uma última linha curta deixa lugar ao lado dela.
        for (i, line) in text_lines(&layout, anchor == Anchor::Middle).enumerate() {
            let (x, width) = line;
            if width > 0.0 {
                let to = Rect {
                    x: left + x * scale,
                    y: y + LINE_HEIGHT * i as f32 * scale,
                    width: width * scale,
                    height: LINE_HEIGHT * scale,
                };
                rl::note_text(to, text);
            }
        }
        layout.height * scale
    }

    /// The version, discreet, in the corner of the title. `edition` tells one build from another.
    pub fn draw_version(&self, edition: &str) {
        let tag = format!("{VERSION}{edition}");
        let (x, y) = version_place(self.frame, self.width_of(&tag));
        self.text(&tag, x, y, 0.0, Anchor::Left, 1.0, ink(0.6, 0.6, 0.56, 1.0));
    }

    pub fn width_of(&self, text: &str) -> f32 {
        self.font.layout(&self.words(text), 0.0, false).width
    }

    /// A centred text of the usual size.
    fn line(&self, text: &str, x: f32, y: f32, limit: f32, color: Color) {
        self.text(text, x, y, limit, Anchor::Middle, 1.0, color);
    }

    /// The room behind gets darker around the phone; the game goes on.
    fn veil(&self, phone: Area, light: f32) {
        let color = ink(0.0, 0.0, 0.0, 0.45 * light);
        let (width, height) = (self.frame.width, self.frame.height);
        let (right, bottom) = (phone.x + phone.width, phone.z + phone.depth);
        self.fill(0.0, 0.0, phone.x, height, color);
        self.fill(right, 0.0, width - right, height, color);
        self.fill(phone.x, 0.0, phone.width, phone.z, color);
        self.fill(phone.x, bottom, phone.width, height - bottom, color);
    }

    /// Everything that is told while playing, in layers: see `docs/superpowers/specs/2026-12-27-celular-novo-design.md`.
    /// The pause covers it all, so none of it is drawn then; a panel and the backpack have their own
    /// places for what cannot wait; and with the phone in the hand everything keeps to the left of it.
    pub fn draw_hud(&self, h: &Hud, o: &Office, paused: bool) {
        self.exam.borrow_mut().prepare(&o.puzzles.solutions);
        self.disc_art.borrow_mut().prepare(o);
        self.machine_art.borrow_mut().prepare(o);
        self.sheet.borrow_mut().prepare(o);
        // No corte em que ele cresce não há o que apertar.
        if paused || o.his_moment().is_some() {
            return;
        }
        // Over the open backpack there is only what does not wait; the messages are in `draw_pack`.
        if o.pack.is_open {
            return;
        }
        // O papel recém-pego se examina na mesma tela dos itens do inventário, e ela é tudo o que há para ver.
        if let Some(exam) = o.exam() {
            self.draw_exam(o, h, exam);
            return;
        }
        if o.shows_plan() {
            self.draw_plan_words(h, o);
            return;
        }
        let sway = if h.shake_left > 0.0 { (h.shake_left * 62.8).sin().round() * (h.shake_left * 1.6).ceil() } else { 0.0 };
        let frame = self.frame;
        let low = frame.corner().1;
        let hand = o.player.handset.raise;
        let phone = o.shows_phone();
        if phone {
            self.veil(phone_shell(frame), ((hand - 0.5) * 2.0).clamp(0.0, 1.0))
        }
        let column = |wide: f32| text_column(frame, phone, wide);
        // Under all that is told: a panel that was just solved leaves while the game goes on.
        self.draw_close_up(o);
        self.draw_discs(o);
        self.draw_machine(o);
        // Num corte para longe, a mão de quem joga não está na tela.
        if !o.scene_shot.is_some_and(|shot| shot.is_apart) {
            self.moved((0.0, low), || self.draw_battery(&o.player.battery, sway))
        }
        if o.sight.is_some() && o.player.aiming && o.panel.is_none() {
            self.draw_sight()
        }
        // What is in the hand does nothing while the hand is on a panel.
        if hand <= 0.0 && o.panel.is_none() && o.tells_hand() {
            self.moved(frame.corner(), || self.draw_hand(o, sway))
        }
        // Nas gavetas, na máquina e diante de um ponto, a fala é a resposta ao que se fez: fica embaixo das teclas.
        if matches!(o.panel, Some(Panel::Discs | Panel::Machine | Panel::Evidence(_))) && h.subtitle_left > 0.0 {
            self.in_middle(|| {
                let top = 238.0 - self.font.layout(&self.words(&h.subtitle), PANEL_SUBTITLE_WIDTH, true).height;
                self.line(&h.subtitle, 160.0, top, PANEL_SUBTITLE_WIDTH, ink(0.95, 0.72, 0.6, 1.0))
            })
        }
        // Na luta, a vida dele, sempre à vista.
        if o.is_dueling() && o.panel.is_none() {
            self.draw_his_life(o)
        }
        if let Some(training) = &o.training {
            self.draw_training(training, if o.is_dueling() { OBJECTIVE_TOP + LIFE_ROOM } else { OBJECTIVE_TOP })
        }
        // A panel in close is all there is to read.
        if o.panel.is_some() {
            return;
        }
        let (middle, limit) = column(PROMPT_WIDTH);
        let tall = |text: &str| self.font.layout(&self.words(text), limit, true).height;
        // From the top down: the objective for a while, and the notice under it.
        let mut under = if o.is_dueling() { OBJECTIVE_TOP + LIFE_ROOM } else { OBJECTIVE_TOP };
        // With the phone in the hand the objective is one of its pages.
        if h.objective_left > 0.0 && !phone && o.training.is_none() {
            let color = ink(0.55, 0.7, 0.58, 0.85 * h.objective_left.min(0.5) * 2.0);
            under += self.text(&h.objective, middle + sway, under, limit, Anchor::Middle, 1.0, color) + 2.0;
        }
        // From the bottom up: the prompt, what else can be done, and what is being said.
        let prompt = o.shown_prompt();
        let bottom = PROMPT_BOTTOM + low;
        let mut top = prompt_top(&self.font, &self.words(&prompt), limit) - PROMPT_BOTTOM + bottom;
        self.line(&prompt, middle + sway, top, limit, ink(0.86, 0.86, 0.8, 0.8));
        let mut above = |text: &str, color: Color| {
            top -= tall(text) + 2.0;
            self.line(text, middle + sway, top, limit, color);
        };
        if o.can_slam_now() {
            above("[Q] Bater a porta", ink(1.0, 0.8, 0.4, 1.0));
        }
        if h.subtitle_left > 0.0 {
            let bottom = (SUBTITLE_BOTTOM + low).min(top - 2.0);
            let (middle, limit) = column(SUBTITLE_WIDTH);
            top = bottom - self.font.layout(&self.words(&h.subtitle), limit, true).height;
            self.line(&h.subtitle, middle + sway, top, limit, ink(0.95, 0.72, 0.6, 1.0));
        }
        // A notice that has no room for now waits.
        let y = under.max(NOTICE_TOP);
        if h.notice_left > 0.0 && y + tall(&h.notice) <= top {
            self.line(&h.notice, middle + sway, y, limit, notice_ink(h));
        }
        self.draw_phone_pointer(o)
    }

    /// O ponto de mira, no centro da tela: com a câmera na mão de quem joga, é para lá que o tiro vai.
    fn draw_sight(&self) {
        let (x, y) = (self.frame.width * 0.5, self.frame.height * 0.5);
        self.fill(x - 2.0, y - 2.0, 4.0, 4.0, ink(0.0, 0.0, 0.0, 0.7));
        self.fill(x - 1.0, y - 1.0, 2.0, 2.0, ink(0.95, 0.93, 0.85, 0.95))
    }

    /// O alvo, o que trocar e repor, e o dano do último acerto.
    fn draw_training(&self, training: &Training, top: f32) {
        let (middle, limit) = (self.frame.width * 0.5, 300.0);
        let mut y = top;
        let mut say = |text: &str, color: Color| y += self.text(text, middle, y, limit, Anchor::Middle, 1.0, color) + 1.0;
        say(&format!("Treino: {}", training.target.name()), ink(0.95, 0.85, 0.45, 1.0));
        let keys = ink(0.85, 0.85, 0.8, 0.95);
        say("T ou direcional cima: trocar alvo", keys);
        say("Y ou direcional baixo: repor tudo", keys);
        say("Segure [G] com o pé de cabra: bloquear", keys);
        if let Some(eighths) = training.parried {
            let text = format!("Aparado: tirou {} de 8 da vida, em vez de {eighths}.", eighths / 2);
            say(&text, ink(0.55, 0.85, 1.0, 1.0))
        }
        if let Some(hit) = training.last {
            let with = if hit.is_shot { "tiro" } else { "golpe" };
            let (amount, needed, total, hits) = (hit.amount, hit.needed, training.total, training.hits);
            let text = format!("Dano: {amount} de {needed} ({with}). Sequência: {total} em {hits}.");
            say(&text, ink(1.0, 0.55, 0.4, 1.0))
        }
    }

    /// Três pedaços, um por cabo, no alto do meio da tela. Acertado, o contorno clareia.
    fn draw_his_life(&self, o: &Office) {
        let parts = f32::from(CABLES_TO_PULL);
        let (left, top) = (self.frame.width * 0.5 - LIFE_WIDE * 0.5, LIFE_TOP);
        let hit = o.arms.flinch() > 0.5;
        let rim = if hit { ink(1.0, 0.95, 0.85, 1.0) } else { ink(0.35, 0.28, 0.26, 0.95) };
        let wide = (LIFE_WIDE - LIFE_GAP * (parts - 1.0)) / parts;
        for part in 0..CABLES_TO_PULL {
            let x = left + f32::from(part) * (wide + LIFE_GAP);
            self.fill(x - 1.0, top - 1.0, wide + 2.0, LIFE_TALL + 2.0, rim);
            self.fill(x, top, wide, LIFE_TALL, ink(0.08, 0.04, 0.04, 0.95));
            let full = (o.his_health() * parts - f32::from(part)).clamp(0.0, 1.0);
            self.fill(x, top, wide * full, LIFE_TALL, ink(0.82, 0.12, 0.08, 1.0));
        }
    }

    fn draw_battery(&self, b: &Battery, sway: f32) {
        let alpha = if b.is_on || b.is_low() { 0.9 } else { 0.45 };
        self.fill(8.0 + sway, 224.0, 24.0, 9.0, ink(0.05, 0.05, 0.05, 0.8 * alpha));
        self.fill(32.0 + sway, 227.0, 2.0, 3.0, ink(0.4, 0.4, 0.38, alpha));
        let lit = (b.ratio() * 4.0).ceil() as usize;
        for i in 0..4 {
            let color = if i >= lit {
                ink(0.2, 0.2, 0.2, alpha)
            } else if b.is_low() {
                ink(0.8, 0.2, 0.15, alpha)
            } else {
                ink(0.75, 0.74, 0.6, alpha)
            };
            self.fill(10.0 + 5.0 * i as f32 + sway, 226.0, 4.0, 5.0, color);
        }
    }
}
