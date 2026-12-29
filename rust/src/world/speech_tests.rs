//! The script, who speaks and when.

use crate::prelude::*;

/// Every moment the game takes lines from.
pub fn every_pool() -> Vec<Pool> {
    let all = vec![
        PLAYER_START,
        PLAYER_READS_THE_PLAN,
        PLAYER_FINDS_NOTHING,
        PLAYER_READS,
        PLAYER_FINDS_IT_LOCKED,
        PLAYER_IN_THE_DARK,
        PLAYER_AFRAID,
        PLAYER_HIDDEN,
        PLAYER_ESCAPED,
        PLAYER_FIGHT,
        PLAYER_UNDERSTANDS,
        PLAYER_LACKS,
        PLAYER_AT_THE_EXIT,
        PLAYER_ROLLS_BACK,
        HE_ARRIVES,
        HE_ROAMS,
        HE_SPOTS,
        HE_CHASES,
        HE_SEARCHES,
        HE_KNOCKS,
        HE_CATCHES,
        HE_FIGHTS,
        HE_FALLS,
        FROM_THE_SYSTEM,
        FROM_THE_DOORMAN,
        FROM_THE_TASK,
        OBJECTIVES,
        ENDINGS,
    ];
    all
}

#[test]
fn script_every_moment_is_in_the_file_with_all_its_lines() {
    let pools = every_pool();
    assert!(pools.iter().all(|pool| !lines_of(*pool).is_empty() && !name_of(*pool).is_empty()));
    assert!(line_of(PLAYER_START, 0).starts_with("A porta bateu."));
}

#[test]
fn script_every_line_fits_in_two_rows_and_has_every_letter() {
    let font = Font::parse(include_str!("../../../assets/fonts/deploy_pixel.fnt"));
    let one = font.layout("A", 0.0, false).height;
    let speakers = [Speaker::Player.name(), Speaker::Villain.name()];
    for pool in every_pool().into_iter().filter(|pool| pool.0 < speakers.len()) {
        for line in lines_of(pool) {
            let text = format!("{}: {line}", speakers[pool.0]);
            let height = font.layout(&text, SUBTITLE_WIDTH, true).height;
            assert!(height <= one * 2.0 + 0.1, "{text}");
            let known = font.layout(&text, 0.0, false).letters.len();
            assert!(known == text.chars().count(), "{text}");
            assert!((1.8..=5.0).contains(&reading_seconds(&text)));
        }
    }
}

/// What was cut is still in the file, and what is said is there.
#[test]
fn lines_each_one_is_said_once_in_a_match() {
    for pool in every_pool() {
        let lines = spoken(pool);
        assert!(!lines.is_empty() && lines.iter().all(|i| !line_of(pool, *i).is_empty()), "{pool:?}");
        let mut s = Speech::new(3);
        let mut said: Vec<usize> = (0..lines.len() + 3).filter_map(|_| s.pick(pool, lines)).collect();
        said.sort_unstable();
        assert!(said == lines, "{pool:?}: {said:?}");
    }
}

/// A whole match: nobody repeats a line.
#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn lines_in_a_whole_match_nobody_talks_too_much() {
    for seed in 1..=4 {
        let mut o = Office::new(empty_plan(), seed);
        o.begin();
        let mut r = Robot { seed, order: order_for(seed), ..Default::default() };
        r.play(&mut o, 600.0);
        let mut said: Vec<(&str, &String)> = Vec::new();
        for cue in &o.cues {
            if let Cue::Line { who, text, subtitle: true, .. } = cue {
                assert!(said.iter().all(|(_, before)| *before != text), "{seed}: {text}");
                said.push((who.name(), text));
                eprintln!("  {}: {text}", who.name())
            } else if let Cue::Notice(text) = cue {
                eprintln!("  * {text}")
            } else if let Cue::Message { sender, text, .. } = cue {
                eprintln!("  > {sender}: {text}")
            }
        }
        eprintln!("{seed}: {} falas e {} avisos em {:.0} s", said.len(), notices(&o).matches('|').count(), o.elapsed);
    }
}

#[test]
fn phone_waits_for_whoever_is_speaking_and_never_comes_up_by_itself() {
    let mut o = quiet_office(5);
    o.intro_sent = 2;
    o.take_phone_out();
    o.chat(Speaker::Player, PLAYER_UNDERSTANDS, 1);
    o.send("Portaria", "Teste");
    stay(&mut o, 0.5);
    assert!(messages(&o).is_empty() && !subtitles(&o).is_empty());
    stay(&mut o, 5.0);
    assert!(messages(&o).contains("Portaria: Teste"));
    let mut h = Hud::default();
    h.take(&Cue::Message { sender: "a".to_string(), text: "b".to_string(), urgent: false }, 5.0);
    for _ in 0..60 {
        h.update(TICK)
    }
    assert!(h.message_left > 0.0);
    h.take(&Cue::Line { who: Speaker::Player, text: "x".to_string(), seconds: 2.0, subtitle: true }, 5.0);
    let left = h.message_left;
    for _ in 0..60 {
        h.update(TICK)
    }
    assert!(h.message_left == left);
}

/// Out of the window there is no place for both a long line and what the bottom of the screen tells.
#[test]
fn subtitles_stay_clear_of_the_prompt_and_of_the_corner() {
    let font = Font::parse(include_str!("../../../assets/fonts/deploy_pixel.fnt"));
    let one = font.layout("A", 0.0, false).height;
    // The prompt is at the bottom, under the subtitles and over the battery and what is carried.
    let top = prompt_top(&font, "A", 280.0);
    assert!(top + one <= PROMPT_BOTTOM && top >= 190.0 && prompt_top(&font, "", 280.0) == PROMPT_BOTTOM);
    assert!(subtitle_bottom(false) <= 195.0 && subtitle_bottom(true) <= AMMO_TOP);
}

// --- What does not wait, and what does
/// No meio de uma fala longa, a resposta chega na hora: antes dele, e à vista.
#[test]
fn phone_what_is_urgent_comes_at_once_even_over_a_line() {
    let mut o = new_office(5);
    o.take_phone_out();
    o.speech.busy = 30.0;
    assert!(wait_for(&mut o, 15.0, |o| messages(o).contains("Portaria: ")), "{}", messages(&o));
    // Outra, quando a rede volta.
    stay(&mut o, 8.5);
    o.speech.busy = 30.0;
    o.finish_job(Job::Network);
    assert!(wait_for(&mut o, 1.0, |o| messages(o).contains(line_of(FROM_THE_TASK, 0))), "{}", messages(&o));
    let told = o.elapsed;
    assert!(!o.villain.active && wait_for(&mut o, 40.0, |o| o.villain.active));
    assert!(o.elapsed - told > o.tuning.answer_slack - 2.0);
    // It stays up with a subtitle, which goes aside.
    let mut h = Hud::default();
    h.take(&Cue::Message { sender: "a".to_string(), text: "b".to_string(), urgent: true }, 5.0);
    h.take(&Cue::Line { who: Speaker::Player, text: "x".to_string(), seconds: 3.0, subtitle: true }, 5.0);
    for _ in 0..60 {
        h.update(TICK)
    }
    assert!(h.message_left < 4.1);
}

/// Hardly begun, it comes again after the urgent one.
#[test]
fn phone_what_an_urgent_message_covers_comes_back() {
    let mut o = quiet_office(5);
    o.intro_sent = 2;
    o.take_phone_out();
    o.send("a", "primeira");
    stay(&mut o, 1.0);
    o.post(Mail::new("b", "urgente", About::Anything).urgent());
    stay(&mut o, 12.0);
    let all = messages(&o);
    assert!(all.starts_with("a: primeira|b: urgente|a: primeira|"), "{all}");
}

#[test]
fn villain_asks_for_his_agent_only_once() {
    let mut o = quiet_office(5);
    o.villain.active = true;
    o.villain.anger = 2;
    for _ in 0..4 {
        o.vent();
        stay(&mut o, 6.0)
    }
    let said = subtitles(&o);
    assert!((4..=5).all(|i| said.matches(line_of(HE_ROAMS, i)).count() == 1), "{said}");
}

/// Quem tem gravação é ouvido até o fim; a fala que ainda é só texto fica o tempo de ler.
#[test]
fn voices_each_recording_has_its_line_and_the_subtitle_outlasts_it() {
    for (pool, takes) in TAKES {
        let lines = lines_of(*pool);
        assert!(takes.len() <= lines.len(), "{pool:?}: gravação sem fala");
        let who = [Speaker::Player, Speaker::Villain][pool.0];
        for line in &lines[..takes.len()] {
            let clip = recording_of(who, line).unwrap_or_else(|| panic!("{line}"));
            let heard = clip.len() as f32 / SAMPLE_RATE as f32;
            assert!(heard > 1.0 && line_seconds(who, line) > heard, "{line}: {heard}");
        }
        for line in &lines[takes.len()..] {
            assert!(recording_of(who, line).is_none() && line_seconds(who, line) >= 1.8, "{line}")
        }
    }
}

/// In the pocket the phone only buzzes, once for each message; they are read with it in the hand.
#[test]
fn phone_in_the_pocket_it_only_buzzes_and_the_message_waits_for_the_hand() {
    let mut o = quiet_office(5);
    o.intro_sent = 2;
    o.send("Portaria", "Teste");
    stay(&mut o, 20.0);
    assert!(messages(&o).is_empty());
    assert_eq!(vibrations(&o), 1);
    o.send("Portaria", "Outro");
    stay(&mut o, 1.0);
    assert_eq!(vibrations(&o), 2);
    o.take_phone_out();
    stay(&mut o, 1.0);
    assert!(messages(&o).contains("Portaria: Teste"));
    stay(&mut o, 30.0);
    assert!(messages(&o).contains("Portaria: Outro"));
    assert_eq!(vibrations(&o), 2);
    // Read, they stay in the phone.
    let kept = |text: &str| ("Portaria".to_string(), text.to_string());
    assert_eq!(o.speech.read, vec![kept("Teste"), kept("Outro")])
}
