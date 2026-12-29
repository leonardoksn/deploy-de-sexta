//! The lines recorded in English, which `sounds/generate_voices.py` makes. The subtitle stays the one of the
//! script; a line without a recording is murmured.

use crate::prelude::*;

macro_rules! takes {
    ($moment:literal: $($i:literal)*) => {
        &[$(include_bytes!(concat!("../../sounds/voices/", $moment, "_", $i, ".wav")).as_slice()),*]
    };
}

/// Lines of the file that the game still does not use.
const PLAYER_ITEMS: Pool = Pool(0, "Itens");

/// The recordings of each moment, in the order of the lines in the file.
pub const TAKES: &[(Pool, &[&[u8]])] = &[
    (PLAYER_START, takes!("player_start": 0 1 2 3)),
    (PLAYER_EXPLORES, takes!("player_explores": 0 1 2 3 4)),
    (PLAYER_IN_THE_DARK, takes!("player_dark": 0 1 2)),
    (PLAYER_AFRAID, takes!("player_afraid": 0 1 2 3 4)),
    (PLAYER_HIDDEN, takes!("player_hidden": 0 1 2)),
    (PLAYER_ESCAPED, takes!("player_escaped": 0 1)),
    (PLAYER_ITEMS, takes!("player_items": 0 1 2 3 4)),
    (PLAYER_FIGHT, takes!("player_fight": 0 1 2 3 4 5)),
];

/// The recording of what somebody says, found by the words of the subtitle.
pub fn recording_of(who: Speaker, text: &str) -> Option<Clip> {
    let character = match who {
        Speaker::Player => 0,
    };
    let file = TAKES
        .iter()
        .filter(|(pool, _)| pool.0 == character)
        .find_map(|(pool, takes)| takes.get(lines_of(*pool).iter().position(|line| line == text)?))?;
    Clip::parse(file)
}

/// How long the subtitle stays: enough to read it, and never gone before the voice is.
pub fn line_seconds(who: Speaker, text: &str) -> f32 {
    let heard = recording_of(who, text).map_or(0.0, |clip| clip.len() as f32 / SAMPLE_RATE as f32 + 0.2);
    reading_seconds(text).max(heard)
}
