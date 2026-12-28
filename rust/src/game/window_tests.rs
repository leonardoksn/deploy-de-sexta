//! What of the window can be checked without one. The keys are checked where they are read, in `bevy/src/entrada.rs`.

use super::session_tests::fresh_session;
use crate::prelude::*;

/// In every shape of window, the mouse on the middle of a row chooses that row, and beside the menu none.
#[test]
fn window_the_mouse_points_at_the_row_under_it_in_any_shape() {
    for (width, height) in SHAPES {
        let frame = Frame::of(width, height);
        let mut s = fresh_session();
        let rows = s.rows().len();
        for i in (0..rows).rev() {
            // Where the row is drawn, in pixels of the window.
            let row_middle = s.rows()[i].y + 6.0;
            let drawn = |x: f32, y: f32| {
                let (right, down) = frame.middle();
                (frame.left + (x + right) * frame.scale, frame.top + (y + down) * frame.scale)
            };
            let point = |s: &mut Session, at: (f32, f32)| {
                let (pointer_x, pointer_y) = frame.in_block(at);
                s.advance(TICK, Input { pointer_x, pointer_y, pointer_moved: true, ..Default::default() })
            };
            point(&mut s, drawn(160.0, row_middle));
            assert_eq!(s.cursor, i, "{width}x{height}");
            let other = s.rows()[(i + 1) % rows].y + 6.0;
            point(&mut s, drawn(60.0, other));
            assert_eq!(s.cursor, i, "{width}x{height}");
        }
    }
}
