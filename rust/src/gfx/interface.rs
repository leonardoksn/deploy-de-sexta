//! Text and rectangles over the picture, in blocks of 320x240 whatever its size.

use super::rl::{self, Color, Image, Owner, Rect, Texture};
use crate::prelude::*;
use std::cell::RefCell;

pub struct Interface {
    pub(super) font: Font,
    letters: Texture,
    /// The same as sharp as the picture, in the high graphics.
    fine: Option<Fine>,
    /// The letters of the last text, used again for the next.
    layout: RefCell<Layout>,
    /// The paper plan, as it was last painted.
    pub(super) sheet: RefCell<PaperSheet>,
    /// O painel em close, como foi pintado da última vez.
    pub(super) bench: RefCell<Bench>,
    /// As figurinhas do inventário e o item que se examina, como foram pintados por último.
    pub(super) exam: RefCell<ExamArt>,
    /// A tela do celular, como foi pintada das últimas vezes.
    pub(super) handset: RefCell<PhoneSheet>,
    /// The shape of the picture that is being drawn on.
    pub frame: Frame,
}

/// The letters for a picture with `scale` pixels for each one of the 320 by 240.
struct Fine {
    scale: i32,
    /// For the texts of size 1 and 2.
    letters: [Texture; 2],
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

/// Where the last line of a subtitle ends: over whatever is told at the bottom of the screen.
pub fn subtitle_bottom(fights: bool) -> f32 {
    if fights { AMMO_TOP - 1.0 } else { 194.0 }
}

/// Where the prompt begins, which may take more than one line, and with it what goes over it.
pub fn prompt_top(font: &Font, prompt: &str, limit: f32) -> f32 {
    if prompt.is_empty() { PROMPT_BOTTOM } else { PROMPT_BOTTOM - font.layout(prompt, limit, true).height }
}

/// Where the ammunition left are told: in the column of the battery, where the phone never gets.
pub const AMMO_LEFT: f32 = 8.0;
pub const AMMO_TOP: f32 = 183.0;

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

fn texture_of(file: &[u8]) -> Option<Texture> {
    Some(Image::from_png(file)?.texture())
}

/// Para letras e ícones da interface, lisos. O que é pintado vai por `coarse::figure`.
fn smooth(pixels: &mut [[u8; 4]], width: usize) -> Texture {
    let texture = rl::texture_from(pixels, width);
    crate::high::gl::filter(texture.id, true);
    texture
}

impl Interface {
    /// None when a picture cannot be read.
    pub fn new(font: Font) -> Option<Interface> {
        macro_rules! texture {
            ($path:literal) => {
                texture_of(include_bytes!(concat!("../../../assets/", $path, ".png")))?
            };
        }
        super::close_up::paint_ahead();
        Some(Interface {
            font,
            letters: texture!("fonts/deploy_pixel"),
            fine: None,
            layout: RefCell::default(),
            sheet: RefCell::default(),
            bench: RefCell::default(),
            exam: RefCell::default(),
            handset: RefCell::default(),
            frame: Frame::default(),
        })
    }

    /// Gets ready for a picture of this scale; 1 is the one of the light graphics, with the letters in pixels.
    pub fn fit(&mut self, scale: i32) {
        if self.fine.as_ref().map_or(1, |fine| fine.scale) == scale.max(1) {
            return;
        }
        self.fine = None;
        rl::release(Owner::Letters);
        if scale > 1 {
            self.fine = rl::owned_by(Owner::Letters, || self.fine_of(scale))
        }
    }

    /// Pixels of the window for each one of the block.
    pub(super) fn sharpness(&self) -> f32 {
        self.fine.as_ref().map_or(1.0, |fine| fine.scale as f32)
    }

    fn fine_of(&self, scale: i32) -> Option<Fine> {
        let sheet = |size: i32| {
            let inside = fine_letters(&self.font, size as usize)?;
            // From full to nothing in the pixel where the ink ends.
            let part = |inside: f32| (inside * size as f32 + 0.5).clamp(0.0, 1.0);
            let mut pixels: Vec<[u8; 4]> = inside.into_iter().map(|i| [255, 255, 255, (part(i) * 255.0) as u8]).collect();
            Some(smooth(&mut pixels, FONT_WIDTH as usize * size as usize))
        };
        let letters = [sheet(scale)?, sheet(scale * 2)?];
        Some(Fine { scale, letters })
    }

    /// Draws a block straight on the window, in the place where the menus go.
    pub fn on_window(&self, frame: Frame, draw: impl FnOnce()) {
        let ((right, down), scale) = (frame.middle(), frame.scale);
        let (left, top) = (frame.left + right * scale, frame.top + down * scale);
        rl::flush();
        rl::enter_place();
        rl::move_drawing(left, top, 0.0);
        rl::scale_drawing(scale, scale, 1.0);
        draw();
        rl::flush();
        rl::leave_place()
    }

    pub fn fill(&self, x: f32, y: f32, width: f32, height: f32, color: Color) {
        let place = match &self.fine {
            Some(fine) => snapped(Rect { x, y, width, height }, fine.scale as f32),
            // As the pixels are, whole.
            None => Rect { x: x.trunc(), y: y.trunc(), width: width.trunc(), height: height.trunc() },
        };
        rl::rectangle(place, color);
    }

    /// `x` is the left side or the middle of the text. Returns the height it took.
    #[allow(clippy::too_many_arguments)]
    pub fn text(&self, text: &str, x: f32, y: f32, limit: f32, anchor: Anchor, scale: f32, color: Color) -> f32 {
        let mut layout = self.layout.borrow_mut();
        self.font.layout_into(text, limit / scale, anchor == Anchor::Middle, &mut layout);
        let left = if anchor == Anchor::Middle { (x - layout.width * scale * 0.5).floor() } else { x };
        let (sheet, size, drop) = match &self.fine {
            Some(fine) if scale > 1.0 => (fine.letters[1], fine.scale as f32 * 2.0, 0.6),
            Some(fine) => (fine.letters[0], fine.scale as f32, 0.7),
            None => (self.letters, 1.0, 1.0),
        };
        // A shadow keeps it readable over anything.
        for (shift, color) in [(scale * drop, ink(0.0, 0.0, 0.0, 0.8)), (0.0, color)] {
            for l in &layout.letters {
                let g = l.glyph;
                let to = Rect {
                    x: left + l.x * scale + shift,
                    y: y + l.y * scale + shift,
                    width: g.width * scale,
                    height: g.height * scale,
                };
                let from = Rect { x: g.x * size, y: g.y * size, width: g.width * size, height: g.height * size };
                rl::draw_texture(sheet, from, to, color);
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
        self.font.layout(text, 0.0, false).width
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
    /// The pause covers it all, so none of it is drawn then; a panel, the backpack and the chest have their own
    /// places for what cannot wait; and with the phone in the hand everything keeps to the left of it.
    pub fn draw_hud(&self, h: &Hud, o: &Office, paused: bool) {
        self.exam.borrow_mut().prepare(&o.puzzles.solutions);
        self.bench.borrow_mut().prepare(o);
        self.sheet.borrow_mut().prepare(o);
        if paused {
            return;
        }
        // Over the open backpack there is only what does not wait; the messages are in `draw_pack`.
        if o.pack.is_open || o.chest.is_open {
            self.in_middle(|| {
                // O inventário e o exame de um item têm o lugar deles para o aviso.
                if h.notice_left > 0.0 && o.chest.is_open {
                    self.text(&h.notice, 160.0, NOTICE_TOP, PROMPT_WIDTH, Anchor::Middle, 1.0, notice_ink(h));
                }
            });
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
        // In third person nothing stays in the middle of the picture.
        if !o.assisted && !phone && o.player.spot.is_none() && o.player.passage.is_none() && o.panel.is_none() {
            self.in_middle(|| {
                if !o.showdown.is_on() {
                    self.fill(159.0 + sway, 119.0, 2.0, 2.0, ink(0.8, 0.8, 0.75, 0.45));
                }
            })
        }
        self.moved((0.0, low), || self.draw_battery(&o.player.battery, sway));
        // What is in the hand does nothing while the hand is on a panel.
        if hand <= 0.0 && o.panel.is_none() && o.tells_hand() {
            self.moved(frame.corner(), || self.draw_hand(o, sway))
        }
        if o.showdown.is_on() {
            self.draw_fight(o, sway)
        }
        // A panel in close is all there is to read.
        if o.panel.is_some() {
            return;
        }
        let (middle, limit) = column(PROMPT_WIDTH);
        let tall = |text: &str| self.font.layout(text, limit, true).height;
        // From the top down: the objective for a while, and the notice under it.
        let mut under = OBJECTIVE_TOP;
        // With the phone in the hand the objective is one of its pages.
        if h.objective_left > 0.0 && !phone {
            let color = ink(0.55, 0.7, 0.58, 0.85 * h.objective_left.min(0.5) * 2.0);
            under += self.text(&h.objective, middle + sway, under, limit, Anchor::Middle, 1.0, color) + 2.0;
        }
        // From the bottom up: the prompt, what else can be done, and what is being said.
        let prompt = o.shown_prompt();
        let bottom = if phone && o.showdown.is_on() { AMMO_TOP - 2.0 + low } else { PROMPT_BOTTOM + low };
        let mut top = prompt_top(&self.font, &prompt, limit) - PROMPT_BOTTOM + bottom;
        self.line(&prompt, middle + sway, top, limit, ink(0.86, 0.86, 0.8, 0.8));
        let mut above = |text: &str, color: Color| {
            top -= tall(text) + 2.0;
            self.line(text, middle + sway, top, limit, color);
        };
        if o.can_slam_now() {
            above("[Q] Bater a porta", ink(1.0, 0.8, 0.4, 1.0));
        }
        if o.showdown.is_on() {
            above(&o.ammo_hint(), ink(0.8, 0.72, 0.5, 1.0));
        }
        if h.subtitle_left > 0.0 {
            let bottom = (subtitle_bottom(o.showdown.is_on()) + low).min(top - 2.0);
            let (middle, limit) = column(SUBTITLE_WIDTH);
            top = bottom - self.font.layout(&h.subtitle, limit, true).height;
            self.line(&h.subtitle, middle + sway, top, limit, ink(0.95, 0.72, 0.6, 1.0));
        }
        // A notice that has no room for now waits.
        let y = under.max(NOTICE_TOP);
        if h.notice_left > 0.0 && y + tall(&h.notice) <= top {
            self.line(&h.notice, middle + sway, y, limit, notice_ink(h));
        }
        self.draw_phone_pointer(o)
    }

    /// What is left in the gun and, when it is empty, where there is more. How much he still takes shows only
    /// on him.
    fn draw_fight(&self, o: &Office, sway: f32) {
        let s = &o.showdown;
        let color = ink(0.8, 0.72, 0.5, 1.0);
        let label = "Munição";
        let width = self.font.layout(label, 0.0, false).width;
        let low = self.frame.corner().1;
        self.text(label, AMMO_LEFT + sway, AMMO_TOP + low, 0.0, Anchor::Left, 1.0, color);
        for i in 0..s.tuning.magazine {
            let shade = if i < s.rounds { color } else { ink(0.2, 0.2, 0.2, 0.9) };
            self.fill(AMMO_LEFT + width + 5.0 + 6.0 * i as f32 + sway, AMMO_TOP + low + 2.0, 3.0, 7.0, shade);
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
