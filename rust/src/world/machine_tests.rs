use crate::prelude::*;

/// Diante dela, com o painel aberto, o disco certo na mão e o pendrive no bolso.
fn before_it(seed: usize) -> Office {
    let mut o = quiet_office(seed);
    o.pockets.take(Find::Drive);
    o.discs.carried = Some(o.puzzles.solutions.first_night);
    o.mark(Marco::Crowbar);
    assert!(o.stow(Carried { thing: Thing::Crowbar }).is_some());
    let at = Errand::Machine.stand(&o);
    put(&mut o, at);
    o.open_machine();
    o
}

fn touch(o: &mut Office) {
    o.tick(STEP, Controls { use_pressed: true, ..Controls::default() })
}

/// Com o disco e o pendrive no lugar.
fn playing(seed: usize) -> Office {
    let mut o = before_it(seed);
    touch(&mut o);
    stay(&mut o, 2.0);
    touch(&mut o);
    assert!(o.machine.is_playing());
    o
}

#[test]
fn machine_moments_come_in_the_order_of_the_paper_and_never_touch() {
    let (tuning, mut middles) = (MachineTuning::default(), 0);
    let window = tuning.early_seconds + tuning.late_seconds;
    for seed in 0..500 {
        let s = Solutions::draw(seed);
        let at = BEATS.map(|beat| s.beat_at(beat));
        assert!(at[0] < at[1] && at[1] < at[2], "{at:?}");
        assert!(at[0] < at[3] && at[0] < at[4], "nada acontece antes de darem força: {at:?}");
        let mut all = at;
        all.sort_by(f32::total_cmp);
        assert!(all[0] >= 5.0 && all[4] + tuning.late_seconds < tuning.night_seconds, "{all:?}");
        assert!(all.windows(2).all(|two| two[1] - two[0] > window + 1.0), "{all:?}");
        middles += usize::from(at[3] < at[2] || at[4] < at[2]);
    }
    assert!(middles > 200, "quase sempre um falso no meio do caminho: {middles}");
}

#[test]
fn machine_what_is_missing_is_said_and_nothing_is_lost() {
    let mut o = before_it(3);
    (o.discs.carried, o.pockets) = (None, Pockets::default());
    touch(&mut o);
    assert_eq!(o.machine.disc, None);
    assert!(subtitles(&o).contains("disco"));
    o.discs.carried = Some(o.puzzles.solutions.first_night);
    touch(&mut o);
    stay(&mut o, 2.0);
    touch(&mut o);
    assert!(o.machine.disc.is_some() && o.machine.plug == Plug::Away, "sem onde gravar, não anda");
    assert!(!o.machine.is_playing());
}

#[test]
fn machine_throws_the_wrong_disc_back_and_he_hears_it() {
    let mut o = before_it(4);
    let wrong = o.puzzles.solutions.first_night ^ 1;
    o.discs.carried = Some(wrong);
    touch(&mut o);
    assert_eq!((o.machine.disc, o.discs.carried), (Some(wrong), None));
    o.cues.clear();
    stay(&mut o, 2.0);
    assert_eq!((o.machine.disc, o.discs.carried), (None, Some(wrong)));
    assert!(o.cues.iter().any(|cue| matches!(cue, Cue::Sound { id: S_MACHINE_THROW, .. })));
}

#[test]
fn machine_only_the_next_moment_of_the_paper_is_copied() {
    let mut o = playing(6);
    let s = o.puzzles.solutions;
    // Nada, um falso e um certo fora da ordem.
    for at in [0.0, s.beat_at(Beat::Outage) + 1.0, s.beat_at(Beat::Restart) + 1.0, s.beat_at(Beat::Call) + 1.0] {
        o.machine.at = at;
        o.cues.clear();
        touch(&mut o);
        assert_eq!(o.machine.pieces, 0, "{at}");
        assert!(o.panel_alarm > 0.0 && o.cues.iter().any(|cue| matches!(cue, Cue::Sound { id: S_MACHINE_THROW, .. })));
        assert!(o.machine.refused > 0.9 && o.machine_night().glow < 0.1, "o erro se vê");
        stay(&mut o, 4.0);
        assert!(o.panel == Some(Panel::Machine) && o.machine.refused == 0.0)
    }
    assert!(subtitles(&o).contains("vem depois"), "o terceiro momento antes do primeiro: {}", subtitles(&o));
    let marks = [Marco::FirstPiece, Marco::SecondPiece, Marco::ThirdPiece];
    for (i, mark) in marks.into_iter().enumerate() {
        assert!(!o.marcos.has(mark));
        o.machine.at = s.beat_at(BEATS[i]) + 1.0;
        touch(&mut o);
        assert!(o.marcos.has(mark) && usize::from(o.machine.pieces) == i + 1);
        assert!(o.machine.kept_rows() == 4 * (i + 1));
        assert!(o.cues.iter().any(|cue| matches!(cue, Cue::Sound { id: S_MACHINE_COPY, .. })));
        // Sai da sala no meio: o pedaço fica.
        o.close_panel();
        stay(&mut o, 2.0);
        o.open_machine()
    }
    assert_eq!(o.exit.lock, Lock::Locked);
    touch(&mut o);
    assert!(o.machine.plug == Plug::Away && o.marcos.has(Marco::FirstDrive));
    assert_eq!(o.exit.lock, Lock::Locked);
    stay(&mut o, 14.0);
    assert!(o.panel.is_none() && o.pocket_items().contains(&Kept::Pocket(Find::Drive)));
}

/// Quem chega sem ter lido o papel sabe onde ele está; quem leu não ouve nada.
#[test]
fn machine_who_did_not_read_the_paper_does_not_know_what_to_look_for() {
    for has_read in [false, true] {
        let mut o = quiet_office(9);
        if has_read {
            o.puzzles.read_clue(Clue::Install);
        }
        o.open_machine();
        touch(&mut o);
        stay(&mut o, 5.0);
        assert!(subtitles(&o).contains("disco"));
        assert_eq!(subtitles(&o).contains(line_of(PLAYER_AT_THE_MACHINE, 9)), !has_read);
        assert!(!subtitles(&o).contains("servidores"), "a fala não diz onde está o papel");
    }
    let (_, paper) = clue_text(Clue::Install, &quiet_office(9).puzzles.solutions);
    assert!(MOMENTS.iter().all(|moment| paper.join(" ").contains(moment)), "a tira é um pedaço do papel");
}

/// Com o painel aberto só há uma linha para a fala.
#[test]
fn machine_every_answer_fits_in_the_line_under_the_keys() {
    let font = Font::parse(include_str!("../../../assets/fonts/deploy_pixel.fnt"));
    for line in [0, 1, 4, 5, 6, 7, 8, 9] {
        let said = format!("{}: {}", Speaker::Player.name(), line_of(PLAYER_AT_THE_MACHINE, line));
        let wide = font.layout(&said, 0.0, false).width;
        assert!(wide < 296.0, "{said}: {wide}")
    }
}

/// Depressa anda mais e se ouve mais longe.
#[test]
fn machine_fast_is_faster_and_louder() {
    let run = |fast: bool| {
        let mut o = playing(7);
        let mut loudest = 0.0_f32;
        for _ in 0..60 {
            o.tick(STEP, Controls { right: 1.0, run: fast, ..Controls::default() });
            for cue in o.cues.drain(..) {
                if let Cue::Keep { id: S_MACHINE_RUN, db, .. } = cue {
                    loudest = loudest.max(db + 100.0)
                }
            }
        }
        (o.machine.at, loudest)
    };
    let ((slow, _), (fast, _)) = (run(false), run(true));
    assert!(fast > slow * 2.5 && slow > 1.0, "{slow} {fast}");
    let t = MachineTuning::default();
    assert!(t.fast_noise > t.slow_noise * 4.0);
}

/// Quem sabe faz em pouco tempo; quem procura devagar, em um ou dois minutos.
#[test]
fn machine_takes_seconds_for_who_knows_and_a_minute_for_who_looks() {
    let time = |knows: bool| {
        let all: Vec<f32> = (0..12)
            .map(|seed| {
                let mut o = before_it(seed);
                let began = o.elapsed;
                while !o.marcos.has(Marco::FirstDrive) {
                    let c = o.machine_hands(knows);
                    o.tick(STEP, c);
                    assert!(o.elapsed - began < 200.0 && o.panel == Some(Panel::Machine), "{seed}")
                }
                o.elapsed - began
            })
            .collect();
        eprintln!("máquina velha, {}: {all:.0?}", if knows { "sabe" } else { "procura" });
        all.iter().sum::<f32>() / all.len() as f32
    };
    let (knows, looks) = (time(true), time(false));
    assert!(knows < 30.0 && looks > 25.0 && looks < 120.0, "{knows} {looks}")
}

/// A tela treme até ela ter o disco daquela noite; o errado não a acalma.
#[test]
fn machine_the_right_disc_is_pulled_in_and_the_symbols_stop() {
    let moves = |o: &Office| (0..ROWS).flat_map(|r| (0..COLUMNS).map(move |c| (r, c))).any(|(r, c)| cell_of(o, r, c).is_some_and(|cell| cell.off != (0.0, 0.0)));
    let mut o = before_it(4);
    assert!(moves(&o));
    o.discs.carried = Some(o.puzzles.solutions.first_night ^ 1);
    touch(&mut o);
    stay(&mut o, 3.0);
    assert!(moves(&o) && o.machine.pulled == 0.0);
    o.discs.carried = Some(o.puzzles.solutions.first_night);
    touch(&mut o);
    stay(&mut o, 3.0);
    assert!(!moves(&o) && o.machine.pulled == 1.0);
    let back = Office::restore(empty_plan(), &o.snapshot(), false);
    assert_eq!(back.machine.pulled, 1.0)
}

/// O ano não está em papel nenhum: só o da entrega, e às vezes não é o mesmo.
#[test]
fn machine_no_paper_tells_the_year_of_the_disc() {
    let mut turned = 0;
    for seed in 0..60 {
        let s = Solutions::draw(seed);
        let year = disc_date(s.first_night).1.to_string();
        for clue in CLUES {
            let (_, lines) = clue_text(clue, &s);
            assert!(!lines.join(" ").contains(&year), "{clue:?} semente {seed}")
        }
        turned += usize::from(disc_date(s.delivered).1 != disc_date(s.first_night).1)
    }
    assert!(turned > 3, "o ano nunca vira no meio: {turned}")
}

/// O que a tela diz em cada passo, para quem não sabe se o disco foi aceito nem o que fazer com ele.
#[test]
fn machine_screen_says_what_happened_to_the_disc_and_what_is_left() {
    let mut o = quiet_office(5);
    let right = o.puzzles.solutions.first_night;
    assert_eq!(o.machine_status(), "SEM DISCO.");
    let insert = |o: &mut Office, disc: u8| {
        o.discs.carried = Some(disc);
        o.use_machine();
        assert_eq!(o.machine_status(), "LENDO O DISCO...");
        let t = o.tuning.machine.settle_seconds + 0.1;
        o.tick_machine(t)
    };
    insert(&mut o, (right + 1) % DISCS_IN_A_ROW as u8);
    assert_eq!(o.machine_status(), "DISCO RECUSADO. DEVOLVIDO.");
    insert(&mut o, right);
    assert_eq!(o.machine_status(), "DISCO ACEITO. SEM UNIDADE.");
    o.machine.plug = Plug::Slot;
    assert!(o.machine_status() == "DISCO ACEITO. COPIA" && o.is_machine_waiting());
    assert_eq!(o.machine_tape(), (0.0, vec![]), "o que falta não se marca");
    // D anda, a régua acompanha e a fita se ouve antes de haver o que ver.
    o.cues.clear();
    o.panel = Some(Panel::Machine);
    for _ in 0..120 {
        o.tick_machine_panel(1.0 / 60.0, Controls { right: 1.0, ..Controls::default() })
    }
    assert!(o.machine_tape().0 > 0.0);
    assert!(o.cues.iter().any(|c| matches!(c, Cue::Sound { id: S_SWITCH, .. })));
    o.machine.pieces = 1;
    assert!(o.machine_tape().1.len() == 1 && !o.is_machine_waiting());
    o.machine.pieces = PIECES;
    assert_eq!(o.machine_status(), "COPIA COMPLETA.");
}
