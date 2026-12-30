//! O golpe: avisa antes, acerta uma vez, erra quem sai da frente. O primeiro custa metade da vida, o segundo a noite.

use crate::prelude::*;

/// Quanto quem está atento demora para sair da frente.
const DELAY: f32 = 0.3;

pub fn strikes(o: &Office) -> usize {
    o.cues.iter().filter(|c| matches!(c, Cue::Struck)).count()
}

fn sounds_of(o: &Office, wanted: usize) -> usize {
    o.cues.iter().filter(|c| matches!(c, Cue::Sound { id, .. } if *id == wanted)).count()
}

/// Os golpes de longe têm os testes deles, em `blows_tests.rs`.
pub fn only_claws(o: &mut Office) {
    (o.villain.strike.charge_rest, o.villain.strike.shard_rest) = (f32::MAX, f32::MAX)
}

/// Passa o tempo até o começo do próximo aviso, sem ninguém nos controles.
fn until_warned(o: &mut Office) {
    assert!(wait_for(o, 20.0, |o| o.villain.strike.is_warning()), "não avisou")
}

/// Diante dele, parado, com a perseguição já começada.
fn faced(seed: usize) -> Office {
    let mut o = new_office(seed);
    o.player.at = v3(7.4, 0.0, -20.0);
    o.summon(v3(7.4, 0.0, -14.0), 0.0);
    o.villain.brain.start_chase(Reason::Sight);
    only_claws(&mut o);
    o
}

/// Parado até o primeiro golpe acertar.
fn struck(seed: usize) -> Office {
    let mut o = faced(seed);
    assert!(wait_for(&mut o, 20.0, |o| strikes(o) > 0));
    o
}

#[test]
fn strike_he_warns_first_and_the_claw_comes_down_when_the_warning_is_over() {
    let mut o = faced(5);
    until_warned(&mut o);
    let t = o.villain.strike.tuning;
    assert!(flat_distance(o.villain.at, o.player.at) <= t.start_distance && sounds_of(&o, S_CLAW_UP) == 1);
    let (at, was) = (o.villain.at, o.elapsed);
    stay(&mut o, t.warning_seconds - t.lock_seconds - 0.05);
    // Plantado, com a garra à vista, e nada ainda.
    assert!(flat_distance(at, o.villain.at) < 0.01);
    stay(&mut o, t.lock_seconds);
    assert!(o.life.is_full() && o.villain.pose.stance == Stance::Raise && sounds_of(&o, S_CLAW_DOWN) == 0);
    assert!(wait_for(&mut o, 0.2, |o| strikes(o) == 1));
    // Foi o corpo que levou a garra até lá: ela alcança o peito de quem joga, e não mais do que isso.
    let (gap, walked) = (flat_distance(o.villain.at, o.player.at), flat_distance(at, o.villain.at));
    assert!(gap <= t.arm + o.player.tuning.radius && walked > 0.3 && walked <= t.step + 0.01, "{gap} {walked}");
    assert!(o.elapsed - was >= t.warning_seconds - STEP && sounds_of(&o, S_CLAW_DOWN) == 1);
    assert_eq!(o.life.quarters, o.life.tuning.full - t.damage);
    assert!(o.running && caught_by(&o).is_none() && o.villain.pose.stance == Stance::Strike)
}

#[test]
fn strike_only_in_a_chase_and_never_over_the_look_that_comes_before_it() {
    let mut o = quiet_office(5);
    o.player.at = v3(7.4, 0.0, -20.0);
    o.summon(v3(7.4, 0.0, -18.8), 0.0);
    for mood in [Mood::Patrol, Mood::Investigate, Mood::Search, Mood::Inspect] {
        o.villain.brain.mood = mood;
        o.villain.brain.state_time = 5.0;
        assert!(!o.may_warn(), "{mood:?}");
    }
    o.villain.brain.start_chase(Reason::Sight);
    assert!(!o.may_warn(), "ainda encarando");
    o.villain.brain.state_time = o.villain.tuning.chase_warning + 0.01;
    assert!(o.may_warn())
}

#[test]
fn strike_hits_once_then_he_stands_and_only_warns_again_after_the_rest() {
    let mut o = struck(5);
    let t = o.villain.strike.tuning;
    let he_was = o.villain.at;
    stay(&mut o, t.landed_seconds - 0.1);
    assert!(flat_distance(o.villain.at, he_was) < 0.01 && strikes(&o) == 1);
    // Ele volta a andar antes, e mesmo ao lado não avisa antes da hora.
    stay(&mut o, t.rest_seconds - t.landed_seconds - 0.05);
    assert!(o.running && strikes(&o) == 1 && sounds_of(&o, S_CLAW_UP) == 1);
    until_warned(&mut o)
}

/// Quem anda para trás assim que vê o aviso sai do alcance, e ele se desequilibra.
#[test]
fn strike_misses_whoever_backs_off_and_loses_his_balance() {
    let mut o = faced(5);
    o.player.yaw = PI;
    until_warned(&mut o);
    let t = o.villain.strike.tuning;
    stay(&mut o, DELAY);
    for _ in 0..((t.warning_seconds - DELAY) / STEP) as usize + 2 {
        o.tick(STEP, Controls { ahead: -1.0, ..Default::default() })
    }
    assert!(o.life.is_full() && o.villain.strike.blow == Some(Blow::Missed), "{:?}", o.villain.strike.blow);
    let he_was = o.villain.at;
    stay(&mut o, 0.6);
    assert!(o.villain.pose.stance == Stance::Missed);
    stay(&mut o, t.missed_seconds - 0.7);
    assert!(flat_distance(o.villain.at, he_was) < 0.01 && o.villain.strike.blow.is_some());
    stay(&mut o, 0.2);
    assert!(o.villain.strike.blow.is_none() || o.villain.strike.is_warning());
    assert_eq!(sounds_of(&o, S_CLAW_BACK), 1)
}

/// Até os últimos instantes ele acompanha; depois, quem passa para o lado dele escapa.
#[test]
fn strike_follows_the_player_and_then_keeps_its_direction() {
    let around = |o: &Office, degrees: f32| {
        let to = turn_y(o.player.at.sub(o.villain.at), degrees.to_radians());
        o.villain.at.add(to)
    };
    let mut early = faced(5);
    until_warned(&mut early);
    let t = early.villain.strike.tuning;
    early.player.at = around(&early, 45.0);
    stay(&mut early, t.warning_seconds + 0.05);
    assert_eq!(strikes(&early), 1);
    let mut late = faced(5);
    until_warned(&mut late);
    stay(&mut late, t.warning_seconds - t.lock_seconds + 0.02);
    late.player.at = around(&late, 45.0);
    stay(&mut late, t.lock_seconds + 0.05);
    assert!(strikes(&late) == 0 && late.villain.strike.blow == Some(Blow::Missed))
}

/// Nem a luz apagada nem agachar tiram ninguém da frente.
#[test]
fn strike_the_dark_and_crouching_do_not_protect() {
    let mut o = faced(5);
    until_warned(&mut o);
    o.player.battery.is_on = false;
    for _ in 0..40 {
        o.tick(STEP, Controls { crouch: true, ..Default::default() })
    }
    assert_eq!(strikes(&o), 1)
}

#[test]
fn strike_a_shut_door_in_between_stops_it() {
    let door = ROOM_DOORS.start;
    let mut o = quiet_office(5);
    o.set_door(door, false);
    let spot = placed_yaw(o.doors[door].spot.at, o.doors[door].spot.yaw);
    let (a, b) = (spot.transform_point3(v3(0.0, 0.0, 0.7)), spot.transform_point3(v3(0.0, 0.0, -0.7)));
    let face = |o: &mut Office| {
        o.player.at = v3(a.x, 0.0, a.z);
        o.summon(v3(b.x, 0.0, b.z), yaw_of(a.sub(b)));
        o.villain.brain.start_chase(Reason::Sight);
        o.villain.brain.state_time = 1.0;
        o.grace = 0.0;
    };
    face(&mut o);
    assert!(!o.may_warn() && !o.claw_hits());
    o.set_door(door, true);
    face(&mut o);
    assert!(o.may_warn() && o.claw_hits());
    // Batida durante o aviso, é ela que leva o golpe.
    o.warn(BlowKind::Claw);
    o.set_door(door, false);
    stay(&mut o, StrikeTuning::default().warning_seconds + 0.05);
    assert!(o.life.is_full() && o.villain.strike.blow == Some(Blow::Missed))
}

/// O braço erguido não cabe no vão: ali, com o mesmo aviso, a garra vai para a frente. Longe das portas, desce do alto.
#[test]
fn strike_in_a_doorway_it_is_a_thrust_with_the_same_warning() {
    let door = ROOM_DOORS.start;
    for (from, to) in [(0.9, -0.8), (0.1, -1.5), (-0.7, 0.9)] {
        let mut o = quiet_office(5);
        o.set_door(door, true);
        let spot = placed_yaw(o.doors[door].spot.at, o.doors[door].spot.yaw);
        let [him, player] = [from, to].map(|z| spot.transform_point3(v3(0.0, 0.0, z)));
        o.player.at = v3(player.x, 0.0, player.z);
        o.summon(v3(him.x, 0.0, him.z), yaw_of(player.sub(him)));
        o.villain.brain.start_chase(Reason::Sight);
        o.villain.brain.state_time = 1.0;
        o.grace = 0.0;
        until_warned(&mut o);
        let was = o.elapsed;
        assert!(o.villain.strike.is_thrust, "{from}");
        stay(&mut o, 0.2);
        assert!(o.villain.pose.stance == Stance::Draw && o.blow_shown(Stance::Draw).is_some());
        assert!(wait_for(&mut o, 1.0, |o| strikes(o) == 1), "{from}");
        assert!((o.elapsed - was - o.villain.strike.tuning.warning_seconds).abs() < 0.03);
        stay(&mut o, STEP);
        assert!(o.villain.pose.stance == Stance::Thrust)
    }
    assert!(!struck(5).villain.strike.is_thrust)
}

/// Com um móvel no meio o passo não cabe: ele não golpeia o ar, dá a volta.
#[test]
fn strike_he_does_not_warn_over_furniture_he_cannot_step_through() {
    let mut o = quiet_office(5);
    o.player.at = v3(7.4, 0.0, -20.0);
    o.summon(v3(7.4, 0.0, -18.3), 0.0);
    o.villain.brain.start_chase(Reason::Sight);
    o.villain.brain.state_time = 1.0;
    o.grace = 0.0;
    assert!(o.may_warn());
    let table = Solid { lo: v3(6.0, 0.0, -19.2), hi: v3(9.0, 0.75, -18.65), layer: ON_WORLD };
    o.solids.push(table);
    assert!(!o.may_warn());
    // Ao alcance do braço, por cima dela, sim.
    o.player.at.z = -19.7;
    assert!(o.may_warn())
}

#[test]
fn strike_a_shot_that_hits_takes_the_claw_down() {
    let mut o = faced(5);
    until_warned(&mut o);
    o.showdown.stage = Stage::Fight;
    let at = o.villain.at.add(v3(0.0, 1.3, 0.0));
    o.hit_villain(at);
    assert!(!o.villain.strike.is_warning());
    stay(&mut o, 0.3);
    assert!(strikes(&o) == 0 && sounds_of(&o, S_CLAW_DOWN) == 0)
}

#[test]
fn strike_the_second_one_without_a_bandage_knocks_the_player_down_and_ends_the_night() {
    let mut o = struck(5);
    assert!(wait_for(&mut o, 20.0, |o| o.downed.is_some()));
    // Ainda cai, e ele se curva por cima: a noite acaba com os olhos lá embaixo, sem que nenhuma tecla valha.
    assert!(o.running && o.life.is_over() && !o.can_save());
    let eyes = o.eye().y;
    let run = Controls { ahead: 1.0, run: true, ..Default::default() };
    let mut bowed = false;
    let mut steps = 0;
    while o.running {
        o.tick(STEP, run);
        steps += 1;
        bowed |= o.villain.pose.stance == Stance::Defeat
    }
    assert!(bowed && (steps as f32 * STEP - o.villain.strike.tuning.defeat_seconds).abs() < 0.1);
    assert!(o.eye().y < 0.6 && eyes > 1.4 && strikes(&o) == 1);
    assert!(caught_by(&o) == Some(Reason::Sight));
    // De frente para ele.
    assert!(forward_of(o.player.yaw).dot(o.villain.at.sub(o.player.at).normalize_or_zero()) > 0.8)
}

#[test]
fn strike_with_a_bandage_in_between_the_second_one_is_survived_too() {
    let mut o = struck(5);
    o.life.heal(o.life.tuning.bandage_heal);
    assert!(wait_for(&mut o, 30.0, |o| strikes(o) > 1));
    assert!(o.running && o.life.quarters == 2)
}

#[test]
fn strike_throws_the_player_back_without_controls_for_a_moment_and_says_what_it_cost() {
    let mut o = struck(5);
    let t = o.villain.strike.tuning;
    let (at, gap) = (o.player.at, flat_distance(o.player.at, o.villain.at));
    let toward = Controls { ahead: 1.0, run: true, ..Bot::look_at(&o, o.villain.at) };
    for _ in 0..(t.helpless_seconds / STEP) as usize - 1 {
        o.tick(STEP, Controls { turn: 0.0, tilt: 0.0, ..toward })
    }
    assert!(flat_distance(o.player.at, o.villain.at) > gap + 0.5);
    assert!(o.cues.iter().any(|c| matches!(c, Cue::Notice(text) if text.contains("curativo"))));
    // As teclas voltam a valer.
    stay(&mut o, 0.1);
    let loose = o.player.at;
    for _ in 0..40 {
        o.tick(STEP, Controls { ahead: 1.0, run: true, ..Default::default() })
    }
    assert!(flat_distance(o.player.at, loose) > 0.8 && flat_distance(at, loose) > 0.5)
}

#[test]
fn strike_pulls_the_player_out_of_the_hiding_place_he_saw_them_get_into() {
    let mut o = new_office(5);
    o.player.at = v3(-28.7, 0.0, -58.0);
    o.summon(v3(-23.5, 0.0, -58.0), PI * 0.5);
    o.villain.brain.start_chase(Reason::Sight);
    only_claws(&mut o);
    stay(&mut o, 0.1);
    use_at(&mut o, v3(-29.6, 1.4, -58.0));
    finish_passage(&mut o);
    assert!(o.player.spot.is_some());
    until_warned(&mut o);
    assert!(o.player.spot.is_some() && o.life.is_full());
    stay(&mut o, 0.7);
    assert!(strikes(&o) == 1 && o.player.spot.is_none() && o.running);
    assert_eq!(o.life.quarters, 2)
}

/// Aberto por acaso, na revista, também: mas quem está lá dentro ainda ouve a garra subir.
#[test]
fn strike_in_a_hiding_place_he_opened_comes_after_the_warning_too() {
    let mut o = quiet_office(3);
    let place = o.hideouts[4].place;
    o.summon(place.entrance, 0.0);
    o.enter_hiding(4);
    assert!(!o.may_warn(), "ele não sabe");
    o.villain.brain.found_in_hiding = true;
    stay(&mut o, 0.1);
    assert!(o.villain.strike.is_warning() && o.player.spot.is_some());
    stay(&mut o, 0.7);
    assert!(strikes(&o) == 1 && o.player.spot.is_none())
}

/// Com o corpo falhando ele trava de tempos em tempos, até com a garra no alto: atrasa, e não perde o golpe.
#[test]
fn strike_failing_he_stalls_and_a_raised_claw_waits() {
    let mut o = faced(5);
    o.villain.strike.is_failing = true;
    until_warned(&mut o);
    let t = o.villain.strike.tuning;
    o.villain.strike.stall_clock = t.stall_every - t.stall_seconds - 0.05;
    let was = o.elapsed;
    assert!(wait_for(&mut o, 3.0, |o| strikes(o) == 1));
    let took = o.elapsed - was;
    assert!((took - t.warning_seconds - t.stall_seconds).abs() < 0.06, "{took}")
}

/// E a falha se vê: a fenda pisca, o corpo some por inteiro enquanto ele está travado e volta.
#[test]
fn strike_failing_shows() {
    let mut o = faced(5);
    assert!(o.villain.strike.has_slit());
    o.villain.strike.is_failing = true;
    let t = o.villain.strike.tuning;
    let (mut gone, mut dark) = (0.0, 0.0);
    for _ in 0..(t.stall_every / STEP) as usize {
        o.tick_stall(STEP);
        let strike = &o.villain.strike;
        assert!(!(strike.is_stalled() && strike.has_slit()));
        gone += if strike.is_stalled() { STEP } else { 0.0 };
        dark += if strike.has_slit() { 0.0 } else { STEP };
    }
    assert!((gone - t.stall_seconds).abs() < 0.05 && dark > gone + 0.1, "{gone} {dark}")
}

/// Travando, ele persegue em média a uns 3,5 m/s em vez de 3,9.
#[test]
fn strike_failing_the_chase_is_slower() {
    let run = |stalls: bool| {
        let mut o = quiet_office(5);
        o.villain.strike.is_failing = stalls;
        o.player.at = v3(7.4, 0.0, -44.0);
        o.summon(v3(7.4, 0.0, -14.0), 0.0);
        o.villain.brain.start_chase(Reason::Sight);
        only_claws(&mut o);
        stay(&mut o, 1.0);
        let from = o.villain.at;
        for _ in 0..(7.0 / STEP) as usize {
            // Sempre à vista e longe.
            o.villain.brain.start_chase(Reason::Sight);
            o.villain.brain.state_time = 1.0;
            o.villain.brain.target = o.player.at;
            o.tick(STEP, Controls::default());
            if flat_distance(o.villain.at, o.player.at) < 3.0 {
                break;
            }
        }
        (flat_distance(o.villain.at, from), o.elapsed)
    };
    let ((whole, a), (stalled, b)) = (run(false), run(true));
    let (fast, slow) = (whole / (a - 1.0), stalled / (b - 1.0));
    eprintln!("perseguindo: {fast:.2} m/s; falhando: {slow:.2} m/s");
    assert!(slow < fast * 0.93 && slow > fast * 0.84, "{fast} {slow}")
}

/// Mudo: do começo da noite ao fim dela, a única voz é a de quem joga.
#[test]
fn strike_he_never_speaks_nor_sends_messages() {
    let o = struck(5);
    assert!(o.cues.iter().all(|c| !matches!(c, Cue::Line { who, .. } if *who != Speaker::Player)));
    assert!(lines_of(Pool(1, "Vendo o jogador")).is_empty() && !HE_LOCKS_DOORS)
}

/// The sounds of the player's own voice, in the order they were asked for.
fn voice(o: &Office) -> Vec<usize> {
    let is_voice = |id: &usize| *id == S_HURT_GASP || HURT_BREATHS.contains(id);
    o.cues.iter().filter_map(|c| if let Cue::Sound { id, .. } = c { Some(*id) } else { None }).filter(is_voice).collect()
}

#[test]
fn strike_the_cry_comes_at_once_and_the_heavy_breaths_take_turns_after_it() {
    let mut o = struck(5);
    assert_eq!(voice(&o), [S_HURT_GASP]);
    // Nothing over the cry.
    stay(&mut o, 1.0);
    assert_eq!(voice(&o), [S_HURT_GASP]);
    // Without him around, or the second blow would end the night.
    o.villain.active = false;
    stay(&mut o, 7.5);
    let [a, b, c] = HURT_BREATHS;
    assert_eq!(voice(&o), [S_HURT_GASP, a, b, c, a]);
}

/// Parado no escuro, em campo aberto, só a mais de três metros. Com a luz acesa, andando ou já perseguido, como sempre.
#[test]
fn senses_still_in_the_dark_the_open_floor_does_not_hide_the_player() {
    let gap_seen = |light: bool, gap: f32| {
        let mut o = quiet_office(5);
        o.player.at = v3(7.4, 0.0, -20.0);
        o.player.battery.is_on = light;
        stay(&mut o, 0.6);
        o.summon(v3(7.4, 0.0, -20.0 + gap), 0.0);
        o.villain.tuning.patrol_speed = 0.0;
        o.villain.tuning.investigate_speed = 0.0;
        stay(&mut o, 2.0);
        o.villain.brain.awareness > 0.0 || o.villain.brain.mood != Mood::Patrol
    };
    assert!(!gap_seen(false, 3.4) && gap_seen(false, 2.6) && gap_seen(false, 0.8));
    assert!(gap_seen(true, 1.3) && gap_seen(true, 5.0));
    let mut o = quiet_office(5);
    stay(&mut o, 0.6);
    assert!(o.exposure().still);
    o.tick(STEP, Controls { ahead: 1.0, ..Default::default() });
    stay(&mut o, 0.2);
    assert!(!o.exposure().still);
    // Com o celular na mão, a tela entrega.
    o.take_phone_out();
    stay(&mut o, 1.0);
    assert!(!o.exposure().still)
}

/// Colado ou a dois metros, quem caiu acaba olhando para o rosto dele: ele nunca sai do quadro.
#[test]
fn strike_the_fallen_keep_his_face_in_the_frame() {
    for gap in [0.6, 1.0, 1.5, 2.2] {
        let mut o = quiet_office(3);
        o.player.at = v3(7.5, 0.0, -20.0);
        o.summon(v3(7.5, 0.0, -20.0 - gap), PI);
        o.downed = Some(1.0);
        for _ in 0..90 {
            o.tick_downed(STEP);
        }
        let toward = o.villain.at.sub(o.player.at).normalize_or_zero();
        let face = o.villain.at.sub(toward.scale(0.4)).add(v3(0.0, 1.45, 0.0));
        let to_face = face.sub(o.eye()).normalize_or_zero();
        assert!(o.player.gaze().dot(to_face) > 0.9, "a {gap} m: {}", o.player.gaze().dot(to_face))
    }
}

/// Uma falha avulsa, na primeira vez em que ele está à vista, e nenhuma pelas costas.
#[test]
fn strike_a_falter_is_seen_once_and_never_behind_the_back() {
    let mut o = quiet_office(5);
    put(&mut o, v3(7.4, 0.0, -44.0));
    o.summon(v3(7.4, 0.0, -38.0), 0.0);
    (o.villain.is_occluded, o.villain.strike.falters) = (false, 1);
    let empty = |o: &mut Office, yaw: f32| {
        let mut gone = 0.0;
        for _ in 0..(3.0 / STEP) as usize {
            o.player.yaw = yaw;
            o.tick_stall(STEP);
            gone += if o.villain.strike.is_stalled() { STEP } else { 0.0 }
        }
        gone
    };
    let ahead = yaw_of(v3(0.0, 0.0, 6.0));
    assert_eq!(empty(&mut o, ahead + PI), 0.0, "de costas não se perde a cena");
    let gone = empty(&mut o, ahead);
    assert!((0.7..1.1).contains(&gone), "{gone}");
    assert_eq!(empty(&mut o, ahead), 0.0, "uma só")
}
