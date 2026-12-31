//! The sounds between the file and the ear.

use crate::prelude::*;
use std::f32::consts::TAU;

/// A file with this many samples of a pure tone, going around or not.
fn tone(hertz: f32, seconds: f32, loops: bool) -> Vec<u8> {
    let samples = (0..(seconds * SAMPLE_RATE as f32) as usize)
        .flat_map(|i| (((TAU * hertz * i as f32 / SAMPLE_RATE as f32).sin() * 16384.0) as i16).to_le_bytes());
    let mut file = b"RIFF\0\0\0\0WAVE".to_vec();
    let mut part = |name: &[u8; 4], body: Vec<u8>| {
        file.extend_from_slice(name);
        file.extend((body.len() as u32).to_le_bytes());
        file.extend(body);
    };
    let mut format = vec![1, 0, 1, 0];
    format.extend((SAMPLE_RATE as u32).to_le_bytes());
    format.extend((SAMPLE_RATE as u32 * 2).to_le_bytes());
    format.extend([2, 0, 16, 0]);
    part(b"fmt ", format);
    part(b"data", samples.collect());
    if loops {
        let mut rest = vec![0; 60];
        rest[28] = 1;
        part(b"smpl", rest);
    }
    file
}

fn clip(hertz: f32, seconds: f32, loops: bool) -> Clip {
    Clip::parse(tone(hertz, seconds, loops).leak()).unwrap()
}

const CLOSE: Reaching = Reaching { left: 0.5, right: 0.5, dull: 0.0, walled: false };

/// What the left ear gets, in rounds as those of a sound card.
fn heard(m: &mut Mixer, seconds: f32) -> Vec<f32> {
    let mut all = Vec::new();
    while all.len() < (seconds * SAMPLE_RATE as f32) as usize {
        let mut out = [0; 512];
        m.render(&mut out);
        all.extend(out.as_chunks::<2>().0.iter().map(|pair| f32::from(pair[0]) / 32768.0));
    }
    all
}

/// Mean square, in decibels.
fn level_db(samples: &[f32]) -> f32 {
    10.0 * (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32 + 1e-12).log10()
}

fn playing(clip: Clip, in_room: bool, how: Reaching) -> Mixer {
    let mut m = Mixer::new([(clip, in_room)].into_iter(), 900.0);
    m.start(0, 1.0, how);
    m
}

#[test]
fn sounds_a_file_is_read_as_it_is_and_a_broken_one_refused() {
    let file = tone(440.0, 0.1, false);
    let read = Clip::parse(file.clone().leak()).unwrap();
    assert!(read.len() == 2205 && !read.loops);
    assert!((read.sample(12) - (TAU * 440.0 * 12.0 / 22050.0).sin() * 0.5).abs() < 0.0001);
    assert!(read.sample(2205) == 0.0);
    assert!(Clip::parse(file[..file.len() / 2].to_vec().leak()).is_none());
    assert!(Clip::parse(&[1, 2, 3]).is_none() && Clip::parse(b"").is_none());
    // Another rate would play at another speed.
    let mut fast = file;
    fast[24] = 0;
    assert!(Clip::parse(fast.leak()).is_none());
}

#[test]
fn sounds_all_the_files_are_there_and_the_loops_are_known() {
    for spec in SOUNDS {
        let clip = Clip::parse(sound_file(spec.file).unwrap()).unwrap();
        let should = ["ambient", "chase_loop", "phone_static", "machine_run"].contains(&spec.file)
            || spec.file.ends_with("_hum")
            || spec.file.starts_with("floor_hum");
        assert!(clip.loops == should && clip.len() > 100, "{}", spec.file);
        // Lines of the same file give the same folder: `sound_file` answers with the first.
        assert!(sound_file(spec.file) == Some(spec.data), "{}", spec.file);
    }
    assert!(sound_file("nenhum").is_none());
}

#[test]
fn sounds_the_second_players_point_to_the_right_files() {
    // The runs that the code walks by number (`S_VOICE + n`, `S_CHARGE_UP..=S_REFORM`): the lines stay together.
    let run = |from: usize, to: usize| SOUNDS[from..=to].iter().map(|spec| spec.file).collect::<Vec<_>>();
    assert_eq!(run(S_STEP_PLAYER, S_STEP_PLAYER + 2), ["step_player_1", "step_player_2", "step_player_3"]);
    assert_eq!(run(S_STEP_MANAGER, S_STEP_MANAGER + 2), ["step_manager_1", "step_manager_2", "step_manager_3"]);
    assert_eq!(run(S_VOICE, S_VOICE + MURMURS - 1), ["murmur_1a", "murmur_1b", "murmur_1c"]);
    assert_eq!(run(S_CLAW_UP, S_CLAW_BACK), ["claw_up", "claw_down", "claw_back"]);
    let blows = ["charge_up", "charge", "charge_wall", "sweep_up", "sweep", "shard_up", "shard", "shard_hit", "reform"];
    assert_eq!(run(S_CHARGE_UP, S_REFORM), blows);
    assert_eq!(run(S_HOOF, S_SCREECH_LOW), ["hoof_1", "hoof_2", "hoof_3", "screech_low"]);
    assert!(SOUNDS[S_SERVER_EAST].file == "server_hum" && SOUNDS[S_VENDING].file == "lamp_hum");
    assert!(SOUNDS[S_DENIED_NEAR].file == "reader_denied" && SOUNDS[S_LAMP_HUM_3].file == "lamp_hum");
    assert!(SOUNDS[S_MUG].file == "mug_break" && SOUNDS[S_STAPLER].file == "stapler_drop");
    assert!(SOUNDS[S_CLAW_UP].file == "claw_up" && SOUNDS[S_CLAW_BACK].file == "claw_back" && SOUNDS[S_VOICE].file == "murmur_1a");
    assert!(SOUNDS[S_CHARGE_UP].file == "charge_up" && SOUNDS[S_REFORM].file == "reform" && SOUNDS[S_OUT_OF_BREATH].file == "out_of_breath");
    assert!(SOUNDS[S_SHOT].file == "gun_shot" && SOUNDS[S_VICTORY].file == "victory");
    assert!(SOUNDS[S_STATIC].file == "phone_static" && SOUNDS[S_STATIC].reach == 0.0);
    assert!(SOUNDS[S_PANEL_KEY].file == "panel_key" && SOUNDS[S_PANEL_WRONG].file == "panel_wrong");
    assert!(SOUNDS[S_HURT_GASP].file == "hurt_gasp");
    for (turn, id) in HURT_BREATHS.into_iter().enumerate() {
        assert_eq!(SOUNDS[id].file, format!("hurt_breath_{}", turn + 1));
    }
    assert!(SOUNDS[S_SCREECH].file == "screech" && SOUNDS[S_HOOF].file == "hoof_1" && SOUNDS[S_SCREECH_LOW].file == "screech_low" && SOUNDS[S_CLOAK_FALLS].file == "cloak_falls");
    for (turn, id) in GROWLS.into_iter().chain(BROKEN_GROWLS).enumerate() {
        assert_eq!(SOUNDS[id].file, format!("glitch_{}", turn + 1));
    }
    for id in CRACKLES {
        assert!(SOUNDS[id].file == "lamp_flicker" && SOUNDS[id].reach == SOUNDS[S_CRACKLE].reach);
    }
}

#[test]
fn mixer_behind_a_wall_the_treble_goes_and_the_bass_stays() {
    let through = |hertz, dull| {
        let mut m = playing(clip(hertz, 1.0, false), false, Reaching { dull, walled: true, ..CLOSE });
        level_db(&heard(&mut m, 0.5)[4000..])
    };
    assert!((through(150.0, 1.0) - through(150.0, 0.0)).abs() < 1.5);
    assert!(through(5000.0, 1.0) - through(5000.0, 0.0) < -22.0);
    // Far away without a wall, the treble starts to go much higher up.
    let mut open = playing(clip(1500.0, 1.0, false), false, Reaching { dull: 1.0, ..CLOSE });
    assert!(level_db(&heard(&mut open, 0.5)[4000..]) - through(1500.0, 1.0) > 6.0);
    assert!(dullness(1.41) == 0.0 && dullness(1.0) == 0.0 && dullness(0.0) > 0.999 && dullness(0.3) > dullness(0.7));
}

#[test]
fn mixer_the_echo_comes_after_the_sound_far_below_it_and_dies() {
    let mut m = playing(clip(600.0, 0.3, false), true, CLOSE);
    let all = heard(&mut m, 3.0);
    let (dry, after, end) = (level_db(&all[..6615]), level_db(&all[6700..10700]), level_db(&all[40000..44000]));
    assert!(after < dry - 6.0 && after > dry - 50.0 && end < after - 15.0);
    assert!(all[60000..].iter().all(|s| *s == 0.0));
    // In the player's head there is none.
    let mut m = playing(clip(600.0, 0.3, false), false, CLOSE);
    assert!(heard(&mut m, 1.0)[6700..].iter().all(|s| *s == 0.0));
}

#[test]
fn mixer_a_loop_has_no_seam_and_what_does_not_loop_ends() {
    let mut m = playing(clip(100.0, 0.5, true), false, CLOSE);
    let all = heard(&mut m, 3.0);
    assert!(all.windows(2).all(|pair| (pair[1] - pair[0]).abs() < 0.01));
    assert!(m.is_playing(0) && level_db(&all[55000..]) > -20.0);
    let mut m = playing(clip(100.0, 0.5, false), false, CLOSE);
    heard(&mut m, 0.4);
    assert!(m.is_playing(0));
    heard(&mut m, 0.2);
    assert!(!m.is_playing(0));
}

#[test]
fn mixer_the_pitch_changes_how_fast_it_goes() {
    for (pitch, seconds) in [(2.0, 0.25), (0.5, 1.0)] {
        let mut m = playing(clip(100.0, 0.5, false), false, CLOSE);
        m.start(0, pitch, CLOSE);
        heard(&mut m, seconds - 0.05);
        assert!(m.is_playing(0));
        heard(&mut m, 0.1);
        assert!(!m.is_playing(0));
    }
}

#[test]
fn mixer_the_pause_is_silence_and_every_sound_goes_on_from_where_it_was() {
    let whole = heard(&mut playing(clip(300.0, 1.0, false), true, CLOSE), 0.8);
    let mut m = playing(clip(300.0, 1.0, false), true, CLOSE);
    let mut parts = heard(&mut m, 0.2);
    m.is_paused = true;
    assert!(heard(&mut m, 2.0).iter().all(|s| *s == 0.0) && m.is_playing(0));
    m.is_paused = false;
    parts.extend(heard(&mut m, 0.5));
    assert!(parts == whole[..parts.len()]);
}

#[test]
fn mixer_a_new_attempt_silences_everything_but_the_sting() {
    let both = [(clip(300.0, 1.0, false), true), (clip(500.0, 1.0, false), false)];
    let mut m = Mixer::new(both.into_iter(), 900.0);
    m.start(0, 1.0, CLOSE);
    m.start(1, 1.0, CLOSE);
    heard(&mut m, 0.2);
    m.clear(1);
    assert!(!m.is_playing(0) && m.is_playing(1));
    let mut alone = playing(clip(500.0, 1.0, false), false, CLOSE);
    let expected = heard(&mut alone, 0.6);
    let rest = heard(&mut m, 0.2);
    // Not even the echo of what was cut.
    let start = (0.2_f32 * 22050.0 / 256.0).ceil() as usize * 256;
    assert!(rest.iter().zip(&expected[start..]).all(|(a, b)| (a - b).abs() < 0.0001));
}

#[test]
fn mixer_too_loud_is_cut_and_each_side_and_the_volume_count() {
    let mut m = playing(clip(300.0, 1.0, false), false, Reaching { left: 40.0, right: 0.1, ..CLOSE });
    let mut out = [0; 2000];
    m.render(&mut out);
    let side = |out: &[i16], side: usize| out.iter().skip(side).step_by(2).map(|s| s.unsigned_abs()).max().unwrap();
    assert!(side(&out, 0) >= 32767 && (1500..1700).contains(&side(&out, 1)));
    m.volume = 0.5;
    m.render(&mut out);
    assert!((750..850).contains(&side(&out, 1)));
    m.volume = 0.0;
    assert!(heard(&mut m, 0.1).iter().all(|s| *s == 0.0));
}

#[test]
fn mixer_a_change_of_volume_slides_instead_of_clicking() {
    let mut m = playing(clip(100.0, 1.0, false), false, CLOSE);
    let mut all = heard(&mut m, 0.1);
    let before = all.len();
    m.adjust(0, Reaching { left: 0.0, right: 0.0, ..CLOSE });
    all.extend(heard(&mut m, 0.1));
    assert!(all.windows(2).all(|pair| (pair[1] - pair[0]).abs() < 0.01));
    assert!(all[before + 300..].iter().all(|s| *s == 0.0));
}
