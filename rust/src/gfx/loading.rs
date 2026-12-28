//! How much of the graphics is made, for the bar that fills meanwhile.

use super::rl::Rect;
use crate::prelude::*;
use std::time::{Duration, Instant};

/// Between two pictures of the bar.
const PACE: Duration = Duration::from_millis(90);

/// How much is done, for whoever watches.
pub struct Loading<'a> {
    show: &'a mut dyn FnMut(f32),
    done: f32,
    shown_at: Option<Instant>,
}

impl Loading<'_> {
    pub fn new(show: &mut dyn FnMut(f32)) -> Loading<'_> {
        Loading { show, done: 0.0, shown_at: None }
    }

    fn tell(&mut self, part: f32) {
        if self.shown_at.is_none_or(|at| at.elapsed() >= PACE) {
            (self.show)(part.min(1.0));
            self.shown_at = Some(Instant::now())
        }
    }

    /// So much of the whole is done, from 0 to 1.
    pub fn step(&mut self, share: f32) {
        self.done += share;
        self.tell(self.done)
    }

    /// Makes `count` things with all the processors, which are `share` of the whole; `take` gets each one
    /// on this thread, in any order.
    pub fn each<T: Send>(&mut self, share: f32, count: usize, make: impl Fn(usize) -> T + Sync, mut take: impl FnMut(usize, T)) {
        in_parallel_into(count, make, |i, made| {
            take(i, made);
            self.step(share / count as f32)
        })
    }
}

/// A rectangle in the picture, with the sides on whole pixels of the screen.
pub fn snapped(place: Rect, scale: f32) -> Rect {
    let snap = |v: f32| (v * scale).round() / scale;
    let (x, y) = (snap(place.x), snap(place.y));
    Rect { x, y, width: snap(place.x + place.width) - x, height: snap(place.y + place.height) - y }
}
