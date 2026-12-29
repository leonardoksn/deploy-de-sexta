//! What the player sees of their own hands. In the axes of the eyes: X to the right, Y up and Z
//! towards the face, in metres.

use crate::prelude::*;

/// At arm's length of a phone: this many metres are one pixel of the picture.
pub const PHONE_AWAY: f32 = 0.15;
pub const PHONE_PIXEL: f32 = PHONE_AWAY * HALF_VIEW / 120.0;
/// A tela do aparelho nos pontos dela: os mesmos da imagem, como os painéis, para a grade ser uma só.
pub const PHONE_SCREEN: (f32, f32) = (180.0, 220.0);
/// Each of those points in pixels of the picture.
pub const PHONE_ZOOM: f32 = 1.0;
/// Of the screen, in pixels of the picture.
pub const PHONE_SHOWN: (f32, f32) = (PHONE_SCREEN.0 * PHONE_ZOOM, PHONE_SCREEN.1 * PHONE_ZOOM);
/// The corner of that screen once it is in front of the eyes, in the block of 320 by 240.
const PHONE_CORNER: (f32, f32) = (132.0, 10.0);
/// Farther to the side than this, the phone would be seen askew and the hand would leave it.
const PHONE_ASIDE: f32 = 40.0;
/// A borda do aparelho em volta da tela: fina, como a de um smartphone.
pub const PHONE_BEZEL: f32 = 6.0;

/// The left sleeve of who is always cold in the server room.
const SLEEVE: Look = stuff(T_WEAVE, v3(0.42, 0.5, 0.62), 3.0);

/// The phone with its shell, once it is in front of the eyes, in pixels of the picture.
pub fn phone_shell(frame: Frame) -> Area {
    let (x, y) = phone_corner(frame);
    let edge = PHONE_BEZEL;
    Area { x: x - edge, z: y - edge, width: PHONE_SHOWN.0 + edge * 2.0, depth: PHONE_SHOWN.1 + edge * 2.0 }
}

/// The corner of the screen of the phone in this picture: as far from its bottom as the hand is, and a little more
/// to the right where there is room.
pub fn phone_corner(frame: Frame) -> (f32, f32) {
    let (middle, corner) = (frame.middle(), phone_corner_in_block(frame.middle()));
    (corner.0 + middle.0, corner.1 + middle.1)
}

/// O mesmo canto, contado do bloco de 320 por 240 no meio da imagem, como o mouse conta. `margin` é o quanto de
/// imagem sobra de cada lado do bloco.
pub fn phone_corner_in_block(margin: (f32, f32)) -> (f32, f32) {
    (PHONE_CORNER.0 + margin.0.min(PHONE_ASIDE), PHONE_CORNER.1 + margin.1)
}

/// Where a point in front of the eyes falls in the picture. None behind them.
pub fn on_picture(frame: Frame, p: Vec3) -> Option<(f32, f32)> {
    let scale = frame.height * 0.5 / (frame.lens().1 * -p.z);
    (p.z < -0.02).then_some((frame.width * 0.5 + p.x * scale, frame.height * 0.5 - p.y * scale))
}

/// The middle of the screen of the phone, from the pocket to the eyes. `sway` is in whole pixels, so
/// that the letters stay sharp while walking.
pub fn phone_pose(frame: Frame, raise: f32, sway: (f32, f32)) -> Transform {
    let (width, height) = PHONE_SHOWN;
    let corner = phone_corner(frame);
    let rest = v3(
        (corner.0 + (width - frame.width) * 0.5 + sway.0) * PHONE_PIXEL,
        ((frame.height - height) * 0.5 - corner.1 + sway.1) * PHONE_PIXEL,
        // Where one of its pixels is one of the picture.
        -PHONE_PIXEL * frame.height * 0.5 / frame.lens().1,
    );
    let pocket = v3(0.13, -0.3, -0.1);
    // It swings out to the side and forward before it comes to the face.
    let bend = v3(0.21, -0.03, -0.27);
    let t = ease(raise);
    let at = pocket.lerp(bend, t).lerp(bend.lerp(rest, t), t);
    // The wrist turns later than the arm goes up, and settles a little after it.
    let turn = 1.0 - ease((raise - 0.25) / 0.75);
    let settle = (raise * PI).sin() * raise * (1.0 - raise);
    placed(at, v3(-62.0 * turn + 10.0 * settle, -48.0 * turn, -38.0 * turn - 14.0 * settle))
}

impl Mesh {
    /// In the high graphics, the hands of the player are of who is alive.
    fn come_alive(&mut self) {
        if self.is_rich() {
            for c in self.vertices.iter_mut().filter(|c| c.kind == T_SKIN as f32) {
                c.kind = T_ALIVE as f32
            }
        }
    }

    /// The phone and the right hand around it, with the screen in the plane of Z = 0.
    pub fn phone_in_hand(&mut self) {
        let u = PHONE_PIXEL;
        let (width, height) = ((PHONE_SHOWN.0 + PHONE_BEZEL * 2.0) * u, (PHONE_SHOWN.1 + PHONE_BEZEL * 2.0) * u);
        let shell = Look { tint: v3(0.75, 0.8, 0.9), ..PLASTIC_DARK };
        self.soft(HERE, v3(width, height, 0.009), v3(0.0, 0.0, -0.005), 0.0042, shell);
        let glass = Look { tint: v3(0.04, 0.05, 0.06), ..PLASTIC_DARK };
        self.box_of(HERE, v3(PHONE_SHOWN.0 * u, PHONE_SHOWN.1 * u, 0.0006), v3(0.0, 0.0, -0.0003), glass);
        self.box_of(HERE, v3(0.002, 0.018, 0.004), v3(width * 0.5, 0.045, -0.005), IRON);

        let side = width * 0.5;
        // The palm behind it and the wrist below.
        let palm = [
            (v3(0.058, -0.158, -0.038), 0.03, 0.022),
            (v3(0.045, -0.115, -0.038), 0.036, 0.02),
            (v3(0.03, -0.07, -0.034), 0.044, 0.018),
            (v3(0.018, -0.02, -0.03), 0.042, 0.015),
            (v3(0.012, 0.012, -0.027), 0.034, 0.011),
        ];
        self.limb(&palm, Vec3::X, round(10), 1.0, SKIN);
        for (i, y) in [-0.058, -0.032, -0.006, 0.019].into_iter().enumerate() {
            let thin = [0.0068, 0.0078, 0.0082, 0.0076][i];
            let reach = [0.004, 0.001, 0.0, 0.002][i];
            let finger = [
                (v3(0.0, y - 0.006, -0.026), thin * 1.1, thin * 1.1),
                (v3(-side * 0.62, y, -0.022), thin * 1.08, thin),
                (v3(-side - 0.006 + reach, y + 0.004, -0.013), thin, thin),
                (v3(-side - 0.007 + reach, y + 0.006, -0.003), thin * 0.95, thin * 0.9),
                (v3(-side + 0.001 + reach, y + 0.007, 0.0045), thin * 0.7, thin * 0.55),
            ];
            self.limb(&finger, Vec3::Y, round(8), 1.0, SKIN);
        }
        // Along the edge, off the screen.
        let thumb = [
            (v3(0.05, -0.115, -0.026), 0.017, 0.016),
            (v3(side + 0.008, -0.08, -0.012), 0.0125, 0.013),
            (v3(side + 0.011, -0.045, 0.0), 0.0105, 0.0105),
            (v3(side + 0.008, -0.014, 0.0055), 0.0098, 0.0085),
            (v3(side + 0.003, 0.012, 0.0065), 0.0075, 0.0055),
            (v3(side + 0.001, 0.02, 0.006), 0.003, 0.0025),
        ];
        self.limb(&thumb, Vec3::X, round(9), 1.0, SKIN);
        let sleeve = [
            (v3(0.055, -0.145, -0.038), 0.036, 0.03),
            (v3(0.062, -0.165, -0.038), 0.042, 0.036),
            (v3(0.09, -0.26, -0.03), 0.05, 0.045),
            (v3(0.13, -0.38, -0.015), 0.058, 0.054),
        ];
        self.limb(&sleeve, Vec3::X, round(10), 1.0, SLEEVE);
        self.come_alive()
    }
}

/// What is in the hand, from below the picture to its place, in the axes of the eyes. The origin is the
/// middle of the fist.
pub fn hand_pose(p: &Pack, sway: (f32, f32)) -> Transform {
    let t = ease(p.raise);
    let mut at = v3(0.1, -0.42, -0.3).lerp(v3(0.17, -0.165, -0.4), t).add(v3(sway.0 * 0.002, sway.1 * 0.002, 0.0));
    let mut turn = v3(-50.0 * (1.0 - t), 14.0, 0.0);
    if p.wrapping > 0.0 {
        // Diante do peito, dando voltas em torno do outro braço, e de volta.
        let done = 1.0 - p.wrapping / WRAP_SECONDS;
        let near = ease(done / 0.15) * (1.0 - ease((done - 0.88) / 0.12));
        let (sin, cos) = (done * 5.0 * TAU).sin_cos();
        at = at.lerp(v3(0.02 + 0.03 * cos, -0.19 + 0.045 * sin, -0.33 + 0.02 * cos), near);
        turn = turn.add(v3(16.0 * sin, 38.0 + 10.0 * cos, 0.0).scale(near))
    }
    if p.is_spraying {
        at = at.add(v3(-0.03, 0.03, 0.02));
        turn.y += 4.0
    }
    placed(at, turn)
}

/// Where each thing goes in the fist.
pub fn grip_of(thing: Thing) -> Transform {
    match thing {
        Thing::Mug => placed(v3(-0.082, -0.062, 0.0), NO_TURN),
        Thing::Bandage => placed(v3(-0.01, -0.03, -0.03), v3(6.0, 20.0, 0.0)),
        Thing::Stapler => placed(v3(0.0, -0.02, -0.075), v3(8.0, 0.0, 0.0)),
        Thing::Extinguisher => placed(v3(0.0, -0.48, -0.06), v3(0.0, 0.0, 0.0)),
        Thing::Fuse => placed(v3(-0.004, 0.015, -0.012), v3(-12.0, 0.0, 6.0)),
        Thing::Key => placed(v3(-0.004, 0.04, -0.07), v3(14.0, 0.0, 0.0)),
        Thing::Crowbar => placed(v3(0.0, -0.02, -0.06), v3(62.0, 0.0, 0.0)),
    }
}

impl Mesh {
    /// The right hand closed around something upright at the origin, and its arm.
    pub fn hand_that_holds(&mut self) {
        let palm = [
            (v3(0.052, -0.045, 0.045), 0.026, 0.022),
            (v3(0.045, -0.02, 0.03), 0.034, 0.024),
            (v3(0.036, 0.008, 0.018), 0.036, 0.02),
            (v3(0.028, 0.032, 0.01), 0.026, 0.014),
        ];
        self.limb(&palm, v3(0.35, 0.0, -0.94).normalize_or_zero(), round(9), 1.0, SKIN);
        for (i, y) in [0.032, 0.011, -0.01, -0.03].into_iter().enumerate() {
            let thick = [0.0098, 0.0105, 0.0102, 0.0088][i];
            let finger = [
                (v3(0.044, y, 0.004), thick * 1.1, thick * 1.1),
                (v3(0.03, y, -0.026), thick * 1.05, thick),
                (v3(0.002, y - 0.001, -0.034), thick, thick * 0.95),
                (v3(-0.022, y - 0.002, -0.02), thick * 0.95, thick * 0.9),
                (v3(-0.021, y - 0.002, 0.002), thick * 0.7, thick * 0.65),
            ];
            self.limb(&finger, Vec3::Y, round(7), 1.0, SKIN);
        }
        let thumb = [
            (v3(0.042, 0.0, 0.036), 0.014, 0.014),
            (v3(0.022, 0.03, 0.036), 0.0125, 0.0125),
            (v3(-0.002, 0.045, 0.022), 0.0108, 0.0105),
            (v3(-0.018, 0.047, 0.004), 0.008, 0.0075),
        ];
        self.limb(&thumb, Vec3::Y, round(8), 1.0, SKIN);
        let wrist = [
            (v3(0.05, -0.04, 0.04), 0.024, 0.02),
            (v3(0.062, -0.07, 0.075), 0.025, 0.021),
            (v3(0.075, -0.1, 0.12), 0.027, 0.024),
        ];
        self.limb(&wrist, Vec3::X, round(9), 1.0, SKIN);
        let sleeve = [
            (v3(0.065, -0.082, 0.09), 0.034, 0.031),
            (v3(0.074, -0.1, 0.115), 0.038, 0.035),
            (v3(0.11, -0.18, 0.23), 0.046, 0.043),
            (v3(0.16, -0.29, 0.38), 0.055, 0.052),
        ];
        self.limb(&sleeve, Vec3::X, round(10), 1.0, SLEEVE);
        self.come_alive()
    }
}
