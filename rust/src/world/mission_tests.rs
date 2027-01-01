//! The whole night on foot, and what the other tests share.

use crate::prelude::*;

pub fn quiet_office(seed: usize) -> Office {
    let mut o = new_office(seed);
    o.without_villain();
    o
}

/// Does it, or gives up after so many seconds.
pub fn do_it(o: &mut Office, e: Errand, seconds: f32) -> bool {
    let mut bot = Bot::default();
    for _ in 0..((seconds / STEP) as usize) {
        if e.is_done(o) {
            if o.panel == Some(Panel::Discs) {
                o.close_panel()
            }
            return true;
        }
        if !o.running {
            return false;
        }
        o.tick(STEP, bot.run_errand(o, e, true, STEP))
    }
    e.is_done(o)
}

pub fn has_won(o: &Office) -> bool {
    o.cues.iter().any(|cue| matches!(cue, Cue::Won))
}

pub fn notices(o: &Office) -> String {
    let mut all = String::new();
    for cue in &o.cues {
        if let Cue::Notice(text) = cue {
            all = format!("{all}{text}|");
        }
    }
    all
}

pub fn messages(o: &Office) -> String {
    let mut all = String::new();
    for cue in &o.cues {
        if let Cue::Message { sender, text, .. } = cue {
            all = format!("{all}{sender}: {text}|");
        }
    }
    all
}

/// Os três cabos, sem a luta: posto de joelhos à mão. Os Glitch Man soltos ficam de fora.
pub fn win_the_fight(o: &mut Office) {
    assert!(wait_for(o, 20.0, |o| o.reading == Reading::Over));
    for _ in 0..CABLES_TO_PULL {
        (o.arms.kneels, o.arms.stun_left, o.grace) = (true, 5.0, 5.0);
        o.pull_cable()
    }
    o.cloths.all.iter_mut().for_each(|c| (c.state, c.waking) = (ClothState::Away, 600.0));
}

/// Stands somewhere at once.
pub fn put(o: &mut Office, at: Vec3) {
    o.player.at = at;
    o.player.velocity = Vec3::ZERO;
    stay(o, 0.05)
}

/// Until the player is in or out of the hiding place.
pub fn finish_passage(o: &mut Office) {
    while o.running && o.player.passage.is_some() {
        o.tick(STEP, Controls { crouch: true, ..Default::default() })
    }
}

pub fn wait_for(o: &mut Office, seconds: f32, done: impl Fn(&Office) -> bool) -> bool {
    for _ in 0..((seconds / STEP) as usize) {
        if done(o) {
            return true;
        }
        o.tick(STEP, Controls::default())
    }
    done(o)
}

#[test]
fn servers_the_racks_drown_the_warning_of_the_heartbeat() {
    let mut tension: Vec<f32> = Vec::new();
    for at in [v3(-6.0, 0.0, -45.5), v3(0.0, 0.0, -37.5)] {
        let mut o = new_office(6);
        put(&mut o, at);
        o.summon(at.add(v3(-3.2, 0.0, 0.0)), 90.0);
        for _ in 0..90 {
            o.tick_tension(STEP)
        }
        tension.push(o.tension)
    }
    assert!(tension[0] < tension[1]);
}

/// On his way to a loud noise, with the player between.
#[test]
fn capture_a_real_one_stops_everything() {
    let mut o = new_office(6);
    o.player.at = v3(7.4, 0.0, -25.5);
    o.summon(v3(7.4, 0.0, -27.8), PI);
    assert!(wait_for(&mut o, 20.0, |x| !x.running));
    assert!(caught_by(&o).is_some());
    let (clock, at) = (o.elapsed, o.villain.at);
    stay(&mut o, 1.0);
    assert!(o.elapsed == clock && o.villain.at == at && !has_won(&o));
}

#[test]
fn region_villain_cannot_tell_where_in_it_the_player_is_on_arrival_or_while_he_patrols() {
    let mut o = new_office(6);
    o.villain.tuning.vision_range = 0.0;
    o.villain.tuning.proximity_range = 0.0;
    let mut centers: Vec<Vec3> = Vec::new();
    for at in [v3(1.0, 0.0, -30.9), v3(7.4, 0.0, -25.5), v3(7.4, 0.0, -34.5)] {
        put(&mut o, at);
        o.summon(v3(-9.0, 0.0, -10.0), 0.0);
        centers.push(o.villain.region_center);
        stay(&mut o, 0.05);
        centers.push(o.villain.region_center)
    }
    for c in &centers {
        assert!(*c == centers[0]);
    }
    put(&mut o, v3(7.4, 0.0, -8.0));
    assert!(o.villain.region_center != centers[0]);
}

#[test]
fn omens_lamps_and_balloons_answer_to_his_steps_and_the_balloons_settle() {
    let mut o = new_office(6);
    o.enter_hiding(4);
    assert!(o.lamps[0].interference == 0.0 && o.balloons[1].disturbance == 0.0);
    o.villain.at = o.lamps[0].spot.at.add(v3(1.0, -HEIGHT, 0.0));
    o.on_villain_step();
    assert!(o.lamps[0].interference > 0.8);
    o.villain.at = o.balloons[1].at.add(v3(2.0, -HEIGHT, 0.0));
    o.on_villain_step();
    assert!(o.balloons[1].disturbance > 0.5);
    let mut swing: f32 = 0.0;
    for _ in 0..90 {
        o.tick(STEP, Controls::default());
        swing = swing.max(o.balloons[1].tilt_x.abs());
    }
    assert!(swing > 10.0);
    assert!(wait_for(&mut o, 6.0, |x| x.balloons[1].disturbance == 0.0));
}

/// After a chase he leaves the player's region for a while, then comes back.
#[test]
fn rhythm_after_a_hunt_he_keeps_away_and_then_he_comes_back() {
    for seed in [31_usize, 32, 33, 34] {
        let mut o = new_office(seed);
        o.enter_hiding(1);
        o.summon(v3(1.0, 0.0, -30.9), 0.0);
        stay(&mut o, 0.03);
        o.villain.brain.start_chase(Reason::Sight);
        o.villain.brain.target = v3(7.4, 0.0, -40.0);
        o.villain.brain.unseen_time = 2.0;
        assert!(wait_for(&mut o, 60.0, |x| !x.villain.brain.is_hunting()));
        stay(&mut o, 19.0);
        assert!(o.director.phase == Phase::Relief && o.villain.at.distance(o.player.at) > 11.0);
        assert!(wait_for(&mut o, 50.0, |x| x.villain.at.distance(x.player.at) < 14.0));
    }
}

/// The systems back, with the first one on his way out.
pub fn joined_office(seed: usize, with_villain: bool) -> Office {
    let mut o = new_office(seed);
    if !with_villain {
        o.without_villain()
    }
    put(&mut o, v3(1.0, 0.0, -30.9));
    stay(&mut o, 0.1);
    o.cues.clear();
    o
}

/// Everything that was said near enough to be read.
pub fn subtitles(o: &Office) -> String {
    let said = o.cues.iter().filter_map(|cue| match cue {
        Cue::Line { who, text, subtitle: true, .. } => Some(format!("{}: {text}|", who.name())),
        _ => None,
    });
    said.collect()
}

/// O que a saída exige, sem o crachá na mão: rede, energia e o ponto.
pub fn sabotage_three(o: &mut Office) {
    for job in JOBS_IN_ORDER {
        o.finish_job(job)
    }
}

/// Com tudo religado e o crachá no bolso, encosta no leitor, e a porta se abre sem a trava.
pub fn force_the_exit(o: &mut Office) {
    sabotage_three(o);
    o.pockets.take(Find::Card);
    let at = Errand::Reader.stand(o);
    put(o, at);
    o.use_reader();
    assert!(o.is_exit_held());
    o.release_exit();
    o.open_exit();
    assert!(o.exit.lock == Lock::Open);
}

/// E sai por ela.
pub fn leave_now(o: &mut Office) {
    step_out(o);
    for _ in 0..(90.0 / STEP) as usize {
        let c = o.descent_hands();
        o.tick(STEP, c)
    }
}

/// Só até o outro lado da porta da saída.
pub fn step_out(o: &mut Office) {
    force_the_exit(o);
    put(o, EXIT.point(v3(0.0, 0.0, -1.1)));
    stay(o, 0.1)
}

/// A noite toda com as teclas, na ordem das portas, sem ele.
#[test]
fn mission_the_network_the_power_the_badge_and_the_stairs() {
    let mut o = quiet_office(3);
    for (goal, job) in [(Goal::Network, Job::Network), (Goal::Power, Job::Power), (Goal::Badge, Job::Mail)] {
        assert_eq!(o.goal(), goal);
        read_for(&mut o, job);
        assert!(do_it(&mut o, Errand::Task(job), 240.0), "{job:?}");
    }
    assert_eq!(o.goal(), Goal::Badge, "impresso, mas ainda na bandeja");
    for e in [Errand::Take(Find::Card), Errand::Reader] {
        assert!(do_it(&mut o, e, 120.0), "{e:?}");
    }
    assert_eq!(o.goal(), Goal::Machine);
    let steel = if o.puzzles.solutions.drive_in_supplies { ST_SUPPLIES } else { ST_FILES };
    o.stashes[steel] = true;
    o.mark(Marco::Crowbar);
    assert!(o.stow(Carried { thing: Thing::Crowbar }).is_some());
    for e in [Errand::Take(Find::Drive), Errand::Disc, Errand::Machine] {
        assert!(do_it(&mut o, e, 240.0), "{e:?}");
    }
    win_the_fight(&mut o);
    assert_eq!(o.goal(), Goal::Exit);
    for e in [Errand::Reader, Errand::Leave] {
        assert!(do_it(&mut o, e, 120.0), "{e:?}");
    }
    assert!(has_won(&o) && o.goal() == Goal::Done);
}
