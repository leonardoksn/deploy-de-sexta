//! The gun beside the exit: when it shows, the shots, the blood, his end, and how often a robot with
//! human hands wins. `cargo test --locked showdown_ -- --nocapture` tells the numbers.

use crate::game::session_tests::{check_end_waits_for_the_keys, playing_session, run_for};
use crate::prelude::*;

/// Beside the gun, with everybody out of the building and the villain at a point.
fn before_the_gun(seed: usize, villain: Vec3) -> Office {
    let mut o = quiet_office(seed);
    ready(&mut o);
    o.summon(villain, 0.0);
    o
}

/// The case open, with nothing else about to happen.
pub fn ready(o: &mut Office) {
    sabotage_three(o);
    o.pending_noise = None;
    o.later.clear();
    o.cues.clear();
    let at = Errand::Gun.stand(o);
    put(o, at)
}

/// He falls right there, and his badge shows.
pub fn fell_him(o: &mut Office) {
    if !o.showdown.is_on() {
        o.take_gun()
    }
    o.showdown.hits = o.showdown.tuning.hits_to_fell - 1;
    let at = chest(o);
    o.hit_villain(at);
    stay(o, o.showdown.tuning.fall_seconds + 0.1);
}

fn gun_aim() -> Vec3 {
    GUN_CASE.point(v3(0.0, 1.35, 0.12))
}

pub fn armed(seed: usize, villain: Vec3) -> Office {
    let mut o = before_the_gun(seed, villain);
    use_at(&mut o, gun_aim());
    assert!(o.showdown.is_on());
    o
}

pub fn chest(o: &Office) -> Vec3 {
    o.villain.at.add(v3(0.0, 1.2, 0.0))
}

fn fire_at(o: &mut Office, point: Vec3) {
    let look = Bot::look_at(o, point);
    o.tick(STEP, Controls { fire_pressed: true, ..look })
}

pub fn has_won(o: &Office) -> bool {
    o.cues.iter().any(|cue| matches!(cue, Cue::Won))
}

const FAR: Vec3 = Vec3 { x: 7.4, y: 0.0, z: -36.0 };

#[test]
fn showdown_the_gun_only_shows_with_the_case_open_and_the_exit_stays_locked() {
    let mut o = quiet_office(3);
    assert!(!o.is_gun_offered());
    ready(&mut o);
    o.summon(v3(-9.0, 0.0, -14.1), 0.0);
    assert!(o.is_gun_offered() && o.objective().contains("arma"));
    o.tick(STEP, Bot::look_at(&o, gun_aim()));
    assert!(o.target() == Some(Target::Gun) && o.prompt().contains(&names().manager));
    let at = Errand::Reader.stand(&o);
    put(&mut o, at);
    let aim = Errand::Reader.aim(&o);
    use_at(&mut o, aim);
    assert!(o.exit.lock == Lock::Locked && notices(&o).contains("Só com crachá"));
}

#[test]
fn showdown_with_the_gun_he_comes_from_anywhere_after_a_head_start() {
    let mut o = armed(3, v3(-9.0, 0.0, -14.1));
    assert!(o.showdown.rounds == 4 && !o.is_gun_offered());
    let from = o.villain.at;
    stay(&mut o, 1.5);
    assert!(o.villain.at == from);
    stay(&mut o, 3.0);
    assert!(o.villain.at.distance(from) > 3.0 && o.villain.brain.mood == Mood::Chase);
}

#[test]
fn showdown_the_badge_is_in_his_pocket_opens_the_exit_and_going_out_is_the_victory() {
    let mut o = armed(3, FAR);
    assert!(o.badge_on_body().is_none());
    fell_him(&mut o);
    assert!(o.badge_on_body().is_some() && o.mission.step() == Goal::Badge && !o.mission.has_badge);
    assert!(do_it(&mut o, Errand::Badge, 40.0));
    assert!(o.badge_on_body().is_none() && o.mission.step() == Goal::Exit);
    assert!(do_it(&mut o, Errand::Reader, 40.0));
    assert!(do_it(&mut o, Errand::Leave, 40.0));
    assert!(has_won(&o) && !o.running);
}

#[test]
fn showdown_whoever_stands_there_is_caught_and_no_hiding_place_helps() {
    let mut o = armed(4, FAR);
    assert!(wait_for(&mut o, 20.0, |x| !x.running));
    assert!(caught_by(&o) == Some(Reason::Showdown));
    let mut o = armed(4, v3(7.4, 0.0, -30.0));
    o.enter_hiding(3);
    assert!(wait_for(&mut o, 30.0, |x| !x.running));
    assert!(caught_by(&o).is_some());
}

#[test]
fn showdown_six_hits_with_one_reload_fell_him_and_that_is_the_victory() {
    let mut o = armed(5, FAR);
    let mut speeds = vec![o.showdown.rush()];
    for hit in 1..=6 {
        if o.showdown.rounds == 0 {
            // Nothing comes out of an empty gun.
            let shots = o.showdown.shots;
            let at = chest(&o);
            fire_at(&mut o, at);
            assert!(o.showdown.shots == shots && o.ammo_hint().starts_with("Munição: "));
            put(&mut o, AMMO_BOXES[0]);
            assert!(o.showdown.rounds == 4 && !o.is_box_there(0) && o.ammo_hint().is_empty());
            put(&mut o, v3(7.4, 0.0, -46.0));
        }
        // What is left of the head start is as long as being on his knees.
        o.showdown.stun_left = 0.0;
        o.villain.at = FAR;
        o.villain.pose.at = FAR;
        let at = chest(&o);
        fire_at(&mut o, at);
        assert!(o.showdown.hits == hit, "o tiro {hit} errou");
        assert!(o.showdown.specks.iter().any(|s| s.stuff == Stuff::Blood));
        speeds.push(o.showdown.rush());
        // The next one has to wait.
        fire_at(&mut o, at);
        assert!(o.showdown.shots == hit);
        assert!(o.showdown.kneels == (hit == 3));
        stay(&mut o, 0.75);
        // Long enough to run for the ammunition, but not for ever.
        assert!((o.showdown.stun_left > 1.0) == (hit == 3), "tiro {hit}: {}", o.showdown.stun_left);
        if hit == 3 {
            assert!(wait_for(&mut o, 5.0, |x| x.showdown.stun_left == 0.0));
        }
    }
    assert!(speeds[1] > speeds[0] && speeds[4] > speeds[3]);
    assert!(o.showdown.has_fallen() && !o.villain.active && o.villain.pose.stance == Stance::Fallen && o.running);
    stay(&mut o, 6.0);
    assert!(o.running && !has_won(&o) && caught_by(&o).is_none());
    let (at, spread) = o.blood_pool().unwrap();
    assert!(spread == 1.0 && flat_distance(at, o.villain.pose.at) < 1.5);
}

#[test]
fn showdown_walls_doors_and_bad_aim_waste_the_shot() {
    let mut o = armed(6, FAR);
    let at = chest(&o).add(v3(1.2, 0.0, 0.0));
    fire_at(&mut o, at);
    assert!(o.showdown.shots == 1 && o.showdown.hits == 0 && o.showdown.specks[0].stuff == Stuff::Hole);
    stay(&mut o, 0.75);
    o.villain.at = v3(12.4, 0.0, -18.0);
    o.villain.pose.at = o.villain.at;
    let at = chest(&o);
    fire_at(&mut o, at);
    assert!(o.showdown.shots == 2 && o.showdown.hits == 0);
}

#[test]
fn showdown_the_boxes_come_back_so_missing_everything_is_not_the_end() {
    let mut o = armed(6, v3(-9.0, 0.0, -14.1));
    for i in 0..AMMO_BOXES.len() {
        assert!(!o.grid.path(Errand::Reader.stand(&o), AMMO_BOXES[i]).is_empty());
        let near = o.grid.nearest_point(AMMO_BOXES[i]);
        assert!(flat_distance(near, AMMO_BOXES[i]) < 0.3, "caixa {i} dentro de algo");
        // With a full gun it stays there for later.
        o.showdown.rounds = 4;
        put(&mut o, AMMO_BOXES[i]);
        assert!(o.is_box_there(i));
        o.showdown.rounds = 1;
        stay(&mut o, 0.03);
        assert!(!o.is_box_there(i) && o.showdown.rounds == 4);
    }
    o.showdown.boxes[0] = 0.02;
    o.showdown.stun_left = 9.0;
    stay(&mut o, 0.1);
    assert!(o.is_box_there(0));
}

#[test]
fn showdown_the_blood_is_few_squares_that_settle() {
    let mut o = armed(7, FAR);
    for _ in 0..12 {
        o.showdown.cooldown = 0.0;
        o.showdown.rounds = 4;
        o.showdown.hits = 0;
        o.villain.at = FAR;
        o.villain.pose.at = FAR;
        let at = chest(&o);
        fire_at(&mut o, at);
    }
    assert!(o.showdown.shots == 12 && o.showdown.specks.len() == MAX_SPECKS);
    o.showdown.stun_left = 9.0;
    stay(&mut o, 2.0);
    assert!(o.showdown.specks.iter().all(|s| s.rests && s.at.y >= 0.0));
    let still = o.showdown.specks[0].at;
    stay(&mut o, 1.0);
    assert!(o.showdown.specks[0].at == still);
}

/// Against a wall, in a corridor or in the open, his body does not end inside anything.
#[test]
fn showdown_he_falls_where_there_is_room() {
    for villain in [v3(7.4, 0.0, -45.8), v3(6.2, 0.0, -40.0), v3(13.2, 0.0, -39.0), v3(-9.0, 0.0, -36.0)] {
        for turn in 0..8 {
            let mut o = armed(8, villain);
            let away = turn_y(v3(0.0, 0.0, -1.0), turn as f32 * TAU / 8.0);
            o.showdown.hits = o.showdown.tuning.hits_to_fell - 1;
            o.player.at = villain.sub(away.scale(1.2));
            let at = chest(&o);
            o.hit_villain(at);
            assert!(o.showdown.has_fallen());
            let pose = o.villain.pose;
            let head = pose.at.sub(forward_of(pose.yaw).scale(1.9));
            let is_clear = line_clear(&o.solids, pose.at.add(v3(0.0, 0.3, 0.0)), head.add(v3(0.0, 0.3, 0.0)), BLOCKS_BODY);
            assert!(is_clear, "{villain:?} {turn}: {:?} {}", pose.at, pose.yaw);
        }
    }
}

/// Whether a player standing at one of these places, or at any near the badge, gets it with E.
fn can_take_badge(o: &mut Office, reached: &[bool], first: Vec3) -> bool {
    let badge = o.badge_on_body().unwrap();
    let mut stands: Vec<Vec3> = o.grid.cells_around(badge, 1.6).filter(|c| reached[*c]).map(|c| o.grid.center(c)).collect();
    stands.push(first);
    stands.into_iter().rev().any(|at| {
        o.player.at = at;
        let look = Bot::look_at(o, badge);
        o.player.yaw += look.turn;
        o.player.pitch += look.tilt;
        o.target() == Some(Target::Body)
    })
}

/// Wherever he fits on the floor, 20 cm apart, and wherever the shot comes from: with the badge out of
/// reach the match would have no end.
#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn showdown_the_badge_can_be_taken_wherever_he_falls() {
    let mut o = armed(8, FAR);
    // The doors of the rooms open: shut, only what lies before the first of them would be sampled.
    for i in ROOM_DOORS.start..o.doors.len() {
        o.set_door(i, true)
    }
    let reached = o.grid.reached(MANAGER_ENTRY);
    let on_steps = |x: f32| ((x / 0.2).round() * 0.2 - x).abs() < 0.03;
    let mut places = places_for_the_player(&o);
    places.retain(|at| on_steps(at.x) && on_steps(at.z));
    // Those of the review; the last one is the south-east corner of the floor.
    let known = [v3(0.7, 0.0, -19.9), v3(0.7, 0.0, -31.9), v3(-6.7, 0.0, -22.1), v3(-8.1, 0.0, -18.1), v3(15.5, 0.0, -8.0)];
    places.extend(known);
    o.showdown.stage = Stage::Fallen(9.0);
    o.villain.active = false;
    let (mut falls, mut cramped, mut inside, mut worst) = (0, 0, 0, 0.0_f32);
    let solids: Vec<Solid> =
        o.solids.iter().filter(|s| s.layer & BLOCKS_BODY != 0 && s.lo.y < 0.45 && s.hi.y > 0.2).copied().collect();
    let near = |at: Vec3| -> Vec<Solid> {
        let far = |s: &&Solid| (at.x - at.x.clamp(s.lo.x, s.hi.x)).hypot(at.z - at.z.clamp(s.lo.z, s.hi.z)) < 3.0;
        solids.iter().filter(far).copied().collect()
    };
    let count = places.len();
    for (n, at) in places.into_iter().enumerate() {
        let turns = if n + known.len() >= count { 0..16 } else { n % 16..n % 16 + 1 };
        // On the smaller floor there are fewer places: more directions for each.
        for turn in turns.flat_map(|turn| [turn, turn + 3, turn + 7]) {
            let away = turn_y(v3(0.0, 0.0, -1.0), turn as f32 * TAU / 16.0);
            let rest = o.rest_for(at, away, &reached);
            falls += 1;
            let buried = Office::buried(&near(at), rest.at, rest.yaw);
            inside += usize::from(buried > 0.041);
            worst = worst.max(buried);
            cramped += usize::from(flat_distance(rest.badge, rest.at.sub(forward_of(rest.yaw).scale(1.05))) > 0.01);
            o.showdown.badge = rest.badge;
            assert!(flat_distance(rest.badge, at) < 1.6, "longe dele: {at:?} {:?}", rest.badge);
            assert!(can_take_badge(&mut o, &reached, rest.stand), "caiu em {}, {} e o crachá em {:?}", at.x, at.z, rest.badge);
        }
    }
    eprintln!("{falls} quedas; em {cramped} o crachá saiu do bolso; em {inside} parte dele entrou em algo, até {worst:.2} m");
    assert!(falls > 60000);
}

/// With no side long enough for him, the badge slips out to where it can be taken.
#[test]
fn showdown_without_room_to_fall_the_badge_slips_out_of_the_pocket() {
    let mut o = armed(8, FAR);
    let reached = o.grid.reached(MANAGER_ENTRY);
    for side in [Vec3::X, Vec3::Z, Vec3::X.scale(-1.0), Vec3::Z.scale(-1.0)] {
        let across = v3(side.z.abs(), 0.0, side.x.abs());
        let size = v3(1.0, 0.8, 1.0).add(across.scale(3.0));
        o.solids.push(Solid::centered(FAR.add(side.scale(1.1)).add(v3(0.0, 0.4, 0.0)), size, ON_WORLD))
    }
    o.showdown.stage = Stage::Fallen(9.0);
    o.villain.active = false;
    for turn in 0..16 {
        let rest = o.rest_for(FAR, turn_y(Vec3::Z, turn as f32 * TAU / 16.0), &reached);
        assert!(flat_distance(rest.badge, FAR) < 0.8);
        o.showdown.badge = rest.badge;
        assert!(can_take_badge(&mut o, &reached, rest.stand), "{turn}: {:?}", rest.badge);
    }
}

/// The same with real shots, in the places where the review could not get it.
#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn showdown_between_chairs_and_desks_the_fire_still_begins() {
    for at in [v3(0.7, 0.0, -19.9), v3(0.7, 0.0, -31.9), v3(-6.7, 0.0, -22.1), v3(-8.1, 0.0, -18.1), v3(15.5, 0.0, -8.0)] {
        for turn in 0..8 {
            let mut o = armed(8, at);
            let away = turn_y(v3(0.0, 0.0, -1.0), turn as f32 * TAU / 8.0);
            o.showdown.hits = o.showdown.tuning.hits_to_fell - 1;
            o.player.at = at.sub(away.scale(1.2));
            let point = chest(&o);
            o.hit_villain(point);
            let from = o.grid.nearest_point(v3(7.4, 0.0, -25.0));
            put(&mut o, from);
            assert!(do_it(&mut o, Errand::Badge, 60.0), "{at:?} {turn}: {:?}", o.badge_on_body());
            assert!(o.fire.is_some());
        }
    }
}

#[test]
fn showdown_without_the_gun_a_click_throws_and_with_it_r_still_does() {
    let mut o = quiet_office(3);
    o.pick_up(0);
    o.tick(STEP, Controls { fire_pressed: true, ..Controls::default() });
    assert!(o.held().is_none() && o.showdown.shots == 0);
    let mut o = armed(3, v3(-9.0, 0.0, -14.1));
    o.pick_up(0);
    o.tick(STEP, Controls { fire_pressed: true, ..Controls::default() });
    assert!(o.held().is_some() && o.showdown.shots == 1);
    o.tick(STEP, Controls { throw_pressed: true, ..Controls::default() });
    assert!(o.held().is_none() && o.showdown.shots == 1);
}

#[test]
fn showdown_the_session_tells_the_choice_and_ends_in_a_screen_of_its_own() {
    let mut s = playing_session();
    ready(&mut s.office);
    s.advance(TICK, Input::default());
    assert!(s.hud.objective.ends_with(line_of(OBJECTIVES, 4)));
    s.office.take_gun();
    s.advance(TICK, Input::default());
    assert!(s.hud.objective.contains("Derrube"));
    // One shot for one click, however many steps the frame has.
    let shots = Input { controls: Controls { fire_pressed: true, ..Default::default() }, ..Default::default() };
    s.advance(TICK * 2.0, shots);
    assert!(s.office.showdown.shots == 1 && !s.pending.fire_pressed);
    s.office.showdown.hits = 5;
    s.office.showdown.cooldown = 0.0;
    s.office.villain.at = v3(7.4, 0.0, -37.0);
    s.office.villain.pose.at = s.office.villain.at;
    let look = Bot::look_at(&s.office, chest(&s.office));
    s.advance(TICK, Input { controls: Controls { fire_pressed: true, ..look }, ..Default::default() });
    assert!(s.office.showdown.has_fallen() && s.screen == Screen::Playing);
    run_for(&mut s, 2.0);
    assert!(s.hud.objective.contains("crachá"));
    leave_now(&mut s.office);
    s.advance(TICK, Input::default());
    assert!(s.screen == Screen::Won);
    check_end_waits_for_the_keys(&mut s);
    assert!(s.rows()[0].action == Action::Again);
    s.advance(TICK, Input { confirm: true, ..Default::default() });
    assert!(s.screen == Screen::Title);
    // Another match, from zero.
    s.start_attempt();
    let fight = &s.office.showdown;
    assert!(fight.stage == Stage::Peace && fight.hits == 0 && fight.specks.is_empty() && !s.office.mission.won);
}

/// The corners of the stairs were out of the navigation: he stopped in the doorway, being shot at.
#[test]
fn showdown_the_stairs_have_no_corner_out_of_his_reach() {
    for corner in [v3(-17.9, 0.0, -39.9), v3(-17.9, 0.0, -34.1), v3(-15.6, 0.0, -39.9), v3(-15.6, 0.0, -34.1), STAIRS_AT] {
        let mut o = armed(4, FAR);
        o.life.hurt(o.life.tuning.grab_damage);
        o.solids[o.exit.solid].layer = 0;
        put(&mut o, corner);
        assert!(wait_for(&mut o, 20.0, |x| !x.running), "não pegou em {corner:?}: parou em {:?}", o.villain.at);
        assert!(caught_by(&o) == Some(Reason::Showdown));
    }
}

/// Leaning on a slammed door, the box that takes the shots comes out of the other side of it.
#[test]
fn showdown_no_shot_goes_through_a_shut_door_he_leans_on() {
    let mut pokes = 0;
    for i in 0..empty_plan().doors.len() {
        let mut o = armed(6, FAR);
        o.showdown.stun_left = 9.0;
        let leaf = o.solids[o.doors[i].solid];
        // Some start the night open.
        if leaf.layer == 0 {
            continue;
        }
        let middle = leaf.lo.add(leaf.hi).scale(0.5);
        let across = if leaf.hi.x - leaf.lo.x < leaf.hi.z - leaf.lo.z { Vec3::X } else { Vec3::Z };
        for side in [-1.0, 1.0] {
            let at = |gap: f32| v3(middle.x, 0.0, middle.z).add(across.scale(side * gap));
            o.villain.at = at(0.025 + 0.281);
            o.villain.pose.at = o.villain.at;
            o.player.at = at(-1.2);
            let point = chest(&o);
            let look = Bot::look_at(&o, point);
            o.player.yaw += look.turn;
            o.player.pitch += look.tilt;
            assert!(!o.aim().1, "porta {i}, lado {side}");
            // The same shot with the door out of the way.
            let layer = std::mem::replace(&mut o.solids[o.doors[i].solid].layer, 0);
            pokes += usize::from(o.aim().1);
            o.solids[o.doors[i].solid].layer = layer;
        }
    }
    assert!(pokes > 20, "{pokes}");
}

#[test]
fn showdown_a_click_inside_a_hiding_place_says_why_nothing_comes_out() {
    let mut o = armed(4, v3(-9.0, 0.0, -14.1));
    o.enter_hiding(3);
    o.cues.clear();
    o.tick(STEP, Controls { fire_pressed: true, ..Controls::default() });
    let told = |o: &Office| o.cues.iter().any(|c| matches!(c, Cue::Notice(text) if text.contains("para atirar")));
    assert!(told(&o) && o.showdown.shots == 0 && o.showdown.rounds == 4);
    // Without the gun there is nothing to say.
    let mut o = before_the_gun(4, v3(-9.0, 0.0, -14.1));
    o.enter_hiding(3);
    o.tick(STEP, Controls { fire_pressed: true, ..Controls::default() });
    assert!(!told(&o));
}

// --- The robot
/// Of 48 fights with him in different places, how many are won; and the shots and the time they took, until
/// one of them falls.
fn fights(kind: Fighter) -> f32 {
    let starts = [v3(7.4, 0.0, -43.6), v3(7.4, 0.0, -40.0), FAR, v3(7.4, 0.0, -28.0), v3(1.5, 0.0, -45.6), v3(-9.0, 0.0, -30.9)];
    let plan = empty_plan();
    let (mut won, mut caught, mut shots, mut times) = (0, 0, 0, Vec::new());
    for i in 0..48 {
        let mut o = Office::new(plan, 700 + i);
        o.without_villain();
        o.begin();
        ready(&mut o);
        o.summon(starts[i % starts.len()], PI);
        use_at(&mut o, gun_aim());
        assert!(o.showdown.is_on());
        let began = o.elapsed;
        Gunslinger::new(kind, i).fight(&mut o, 180.0);
        won += usize::from(o.showdown.has_fallen());
        caught += usize::from(caught_by(&o).is_some());
        shots += o.showdown.shots;
        times.push(o.elapsed - began);
    }
    times.sort_by(f32::total_cmp);
    let rate = won as f32 / 48.0;
    eprintln!(
        "{kind:?}: vence {:.0}% de 48 ({caught} pegos), {:.1} tiros; dura {:.1} s em média, {:.1} s de mediana e {:.1} s no máximo",
        rate * 100.0,
        shots as f32 / 48.0,
        times.iter().sum::<f32>() / 48.0,
        (times[23] + times[24]) * 0.5,
        times[47]
    );
    // Neither over at once nor a chore. The longest ones are of whoever was grabbed once and got loose.
    // One fight in 48 may run to the limit: the robot circles him without ever stopping to shoot.
    // Corridors with walls are a narrower place to fight: the median limit went from 30 to 32 s.
    assert!(times[24] < 32.0 && times[46] < 125.0);
    rate
}

#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn showdown_whoever_shoots_and_runs_usually_wins_but_not_always() {
    let rate = fights(Fighter::Moves);
    // On the second drawing of the floor none of the 48 was caught.
    assert!(rate >= 0.7, "{rate}");
}

#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn showdown_clumsy_hands_still_have_a_chance() {
    let rate = fights(Fighter::Clumsy);
    assert!((0.35..0.75).contains(&rate), "{rate}");
}

/// The gun has fewer rounds than he takes.
#[test]
fn showdown_standing_and_shooting_never_wins() {
    assert!(fights(Fighter::Stands) == 0.0);
}

/// He may fall behind a door that asks for the key, with the badge.
#[test]
fn showdown_with_the_gun_taken_no_badge_ends_up_behind_a_locked_door() {
    for (door, room) in KEY_DOORS {
        let a = ZONES[room].area;
        let mut o = before_the_gun(3, FAR);
        o.set_locks();
        assert!(o.doors[door].locked);
        o.take_gun();
        let inside = o.grid.nearest_point(v3(a.x + a.width * 0.5, 0.0, a.z + a.depth * 0.5));
        o.villain.at = inside;
        o.villain.pose.at = inside;
        o.set_door(door, false);
        fell_him(&mut o);
        assert!(!o.is_shut_away(o.showdown.badge) && !o.doors[door].locked);
        let spot = o.doors[door].spot;
        let outside = placed_yaw(spot.at, spot.yaw).transform_point3(v3(0.0, 0.0, -0.8 * o.doors[door].inside.signum()));
        put(&mut o, outside);
        assert!(o.held().is_none() && !o.is_locked_to_player(door));
        assert!(do_it(&mut o, Errand::Badge, 30.0), "{door}");
    }
}

#[test]
fn showdown_the_click_after_the_last_shot_spends_nothing() {
    let mut o = armed(3, FAR);
    o.hold_only(Thing::Coffee);
    o.showdown.hits = o.showdown.tuning.hits_to_fell - 1;
    let at = chest(&o);
    o.hit_villain(at);
    let click = Controls { fire_pressed: true, ..Default::default() };
    for _ in 0..60 {
        o.tick(STEP, click)
    }
    assert!(o.showdown.has_fallen() && o.pack.drinking == 0.0 && o.held() == Some(Thing::Coffee));
    stay(&mut o, 1.0);
    o.tick(STEP, click);
    assert!(o.pack.drinking > 0.0);
}

/// His lines of the fight have each its moment, and none comes back.
#[test]
fn showdown_he_does_not_say_the_same_again() {
    for seed in 0..12 {
        let mut o = armed(seed, FAR);
        o.cues.clear();
        o.villain.tuning.chase_speed = 0.0;
        o.showdown.tuning.rush_per_hit = 0.0;
        let mut said: Vec<(String, f32)> = Vec::new();
        for i in 0..5400 {
            if i % 900 == 899 && o.showdown.hits_left() > 1 {
                let at = chest(&o);
                o.hit_villain(at)
            }
            // Never within his reach.
            o.player.at = GUN_CASE.point(v3(0.1, 0.0, 1.1));
            o.cues.clear();
            o.tick(STEP, Controls::default());
            for cue in &o.cues {
                if let Cue::Line { who: Speaker::Villain, text, subtitle: true, .. } = cue {
                    assert!(said.iter().all(|(line, _)| line != text), "{seed}: {text}");
                    assert!(*text != line_of(HE_FIGHTS, 2) || o.showdown.hits >= 5, "{seed}: {text}");
                    said.push((text.clone(), o.elapsed))
                }
            }
        }
        assert!(said.len() >= 4, "{seed}: {said:?}");
    }
}

/// What he still takes shows on him and nowhere else, and the ammunition is only seen in the light of others.
#[test]
fn showdown_nothing_tells_how_much_he_still_takes_and_the_ammunition_does_not_shine() {
    let mut o = armed(5, FAR);
    let lights = |o: &Office| {
        let mut all = Vec::new();
        o.lights(&mut all);
        all
    };
    for at in AMMO_BOXES {
        assert!(lights(&o).iter().all(|l| flat_distance(l.at, at) > 0.05), "{at:?}");
    }
    let mut mesh = Mesh::default();
    mesh.ammo_box(HERE);
    assert!(mesh.vertices.iter().all(|c| c.glow == Vec3::ZERO));
    for _ in 0..5 {
        let at = chest(&o);
        o.hit_villain(at);
        assert!(o.objective().starts_with("Derrube"));
    }
    let told = notices(&o);
    assert!(told == "Espaço atira.|", "{told}");
}
