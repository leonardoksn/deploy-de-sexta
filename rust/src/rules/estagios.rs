//! What the villain learns as the sabotages pile up, and what he remembers for it. Pure rules: it knows
//! neither the floor nor the screen.

use crate::prelude::*;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Habit {
    /// Looks again where he found the player.
    Hideouts,
    /// Checks a door that was shut and is open.
    Doors,
    /// Goes to the breaker of a sector that goes dark.
    Breakers,
    /// Does not fall for two things thrown in a row.
    Tricks,
}

/// Whether he has the habit after so many sabotages. None is ever lost.
pub fn knows(stage: usize, habit: Habit) -> bool {
    stage >= match habit {
        Habit::Hideouts | Habit::Doors => 1,
        Habit::Breakers | Habit::Tricks => 2,
    }
}

/// Quanto um esconderijo já serviu a quem joga. Cada um vale uma vez.
#[derive(Clone, Copy, PartialEq, PartialOrd, Debug, Default)]
pub enum Wear {
    /// Nunca serviu: o que há nele é só o que o vilão viu.
    #[default]
    None,
    /// Serve agora, e ele ainda não passou por ali.
    Once,
    /// Ele já passou uma vez: quando voltar, confere.
    Passed,
    /// Quem joga voltou a ele.
    Again,
}

/// `seen` de um esconderijo em que ele nunca viu ninguém.
const NEVER: f32 = -1.0e6;

#[derive(Clone, Copy)]
struct Mark {
    spot: usize,
    /// He was away since the last time, so the next pass counts.
    armed: bool,
    /// When he last found the player there, or saw them going in or out.
    seen: f32,
    wear: Wear,
}

/// Kept from the start of the night, whether or not he already acts on it.
#[derive(Clone, Default)]
pub struct Memory {
    tuning: StageTuning,
    marks: Vec<Mark>,
    /// How each door was the last time he saw it: open or not.
    doors: Vec<Option<bool>>,
    /// When the last thing was thrown.
    thrown: Option<f32>,
}

impl Memory {
    pub fn mark(&mut self, spot: usize, he_is_near: bool, now: f32) {
        match self.marks.iter_mut().find(|m| m.spot == spot) {
            Some(mark) => mark.seen = now,
            None => self.marks.push(Mark { spot, armed: !he_is_near, seen: now, wear: Wear::None }),
        }
    }

    /// Quem joga acaba de se esconder ali. Da segunda vez em diante, ele vai conferir assim que puder.
    pub fn wear_out(&mut self, spot: usize) {
        match self.marks.iter_mut().find(|m| m.spot == spot) {
            Some(mark) if mark.wear == Wear::None => mark.wear = Wear::Once,
            Some(mark) => (mark.wear, mark.armed) = (Wear::Again, true),
            None => self.marks.push(Mark { spot, armed: false, seen: NEVER, wear: Wear::Once }),
        }
    }

    /// Se ele já serviu, e não vale mais.
    pub fn is_worn(&self, spot: usize) -> bool {
        self.marks.iter().any(|m| m.spot == spot && m.wear != Wear::None)
    }

    /// What a saved game keeps: the marks, the doors as he saw them and the last throw.
    pub fn saved(&self) -> (Vec<SavedMark>, Vec<Option<bool>>, Option<f32>) {
        let marks = self.marks.iter().map(|m| SavedMark { spot: m.spot, armed: m.armed, seen: m.seen, wear: m.wear }).collect();
        (marks, self.doors.clone(), self.thrown)
    }

    pub fn restore(marks: &[SavedMark], doors: &[Option<bool>], thrown: Option<f32>) -> Memory {
        let marks = marks.iter().map(|m| Mark { spot: m.spot, armed: m.armed, seen: m.seen, wear: m.wear }).collect();
        Memory { marks, doors: doors.to_vec(), thrown, ..Memory::default() }
    }

    #[cfg(test)]
    pub fn is_marked(&self, spot: usize) -> bool {
        self.marks.iter().any(|m| m.spot == spot)
    }

    /// The marked place he is passing by, if he is free to look. `gap` tells how far each one is; `inside`, where the
    /// player is hidden: a worn place only calls him with somebody in it. `learned`, whether what he saw counts too.
    pub fn pass_by(&mut self, now: f32, gap: impl Fn(usize) -> f32, free: bool, inside: Option<usize>, learned: bool) -> Option<usize> {
        let t = self.tuning;
        self.marks.retain(|m| m.wear != Wear::None || now - m.seen < t.mark_seconds);
        let mut found = None;
        for mark in &mut self.marks {
            let gap = gap(mark.spot);
            let was_seen = now - mark.seen < t.mark_seconds;
            let calls = was_seen && learned || mark.wear >= Wear::Passed && inside == Some(mark.spot);
            let radius = if mark.wear == Wear::Again { t.worn_radius } else { t.revisit_radius };
            if gap > radius + t.rearm_margin {
                mark.armed |= was_seen || mark.wear >= Wear::Passed;
            } else if gap <= t.revisit_radius && mark.wear == Wear::Once && inside == Some(mark.spot) {
                mark.wear = Wear::Passed;
            } else if gap <= radius && mark.armed && calls && free && found.is_none() {
                mark.armed = false;
                found = Some(mark.spot);
            }
        }
        found
    }

    /// Takes note of how the door is. True when he had seen it shut and finds it open.
    pub fn see_door(&mut self, door: usize, open: bool) -> bool {
        let was = self.doors.get(door).copied().flatten();
        self.knows_door(door, open);
        open && was == Some(false)
    }

    /// What he did to it himself.
    pub fn knows_door(&mut self, door: usize, open: bool) {
        if door >= self.doors.len() {
            self.doors.resize(door + 1, None);
        }
        self.doors[door] = Some(open);
    }

    /// Takes note of something thrown. True when the last one was too recent for this one to fool him.
    pub fn is_old_trick(&mut self, now: f32) -> bool {
        let old = self.thrown.is_some_and(|last| now - last < self.tuning.trick_window);
        self.thrown = Some(now);
        old
    }
}

/// How loud the phone hisses, from 0 to 1, with him at this distance.
pub fn static_level(tuning: StageTuning, gap: f32) -> f32 {
    ((tuning.static_begins - gap) / (tuning.static_begins - tuning.static_full)).clamp(0.0, 1.0)
}
