//! Where the phone is on the screen. In the axes of the eyes: X to the right, Y up and Z towards the face, in
//! metres.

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
