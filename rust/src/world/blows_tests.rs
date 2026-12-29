//! A investida, a varredura e o estilhaço; e o que quem joga tem contra eles: a esquiva, o arremesso e o fôlego.

use crate::prelude::*;

/// Os dois no corredor, em perseguição, com esta distância; ele de frente, e só com este golpe de longe.
fn met(gap: f32, kind: BlowKind) -> Office {
    let mut o = quiet_office(5);
    o.player.at = v3(7.4, 0.0, -20.0);
    let him = v3(7.4, 0.0, -20.0 + gap);
    o.summon(him, yaw_of(o.player.at.sub(him)));
    o.villain.brain.start_chase(Reason::Sight);
    o.villain.brain.state_time = 5.0;
    only_claws(&mut o);
    match kind {
        BlowKind::Charge => o.villain.strike.charge_rest = 0.0,
        BlowKind::Shard => o.villain.strike.shard_rest = 0.0,
        _ => {}
    }
    o.villain.sight.left = 0.0;
    o
}

fn warned(o: &mut Office, kind: BlowKind) {
    assert!(wait_for(o, 3.0, |o| o.villain.strike.is_warning()), "não avisou");
    assert_eq!(o.villain.strike.kind, kind)
}

fn heard(o: &Office, wanted: usize) -> usize {
    o.cues.iter().filter(|c| matches!(c, Cue::Sound { id, .. } if *id == wanted)).count()
}

fn go(o: &mut Office, seconds: f32, c: Controls) {
    for _ in 0..(seconds / STEP).round() as usize {
        o.tick(STEP, c)
    }
}

/// Um toque na esquiva, para um dos lados.
fn dodge_aside(o: &mut Office) {
    let side = Controls { right: 1.0, dodge_pressed: true, ..Default::default() };
    o.tick(STEP, side)
}

const QUARTERS: fn(&Office) -> u8 = |o| o.life.tuning.full - o.life.quarters;

// --- A investida
#[test]
fn charge_warns_then_runs_straight_and_costs_half_the_life() {
    let mut o = met(5.5, BlowKind::Charge);
    warned(&mut o, BlowKind::Charge);
    let (at, was, t) = (o.villain.at, o.elapsed, o.villain.strike.tuning);
    stay(&mut o, t.charge.warning_seconds - 0.05);
    assert!(flat_distance(at, o.villain.at) < 0.01 && o.villain.pose.stance == Stance::Brace);
    assert!(wait_for(&mut o, 1.5, |o| !o.life.is_full()));
    assert!(QUARTERS(&o) == 2 && o.elapsed - was > t.charge.warning_seconds);
    assert!(heard(&o, S_CHARGE_UP) == 1 && heard(&o, S_CHARGE) == 1)
}

#[test]
fn charge_only_from_four_to_seven_metres_with_the_floor_clear() {
    for (gap, may) in [(3.6, false), (4.3, true), (6.7, true), (7.6, false)] {
        let mut o = met(gap, BlowKind::Charge);
        o.check_sight(1.0);
        o.sense();
        assert_eq!(o.next_blow() == Some(BlowKind::Charge), may, "{gap}");
    }
    // Uma porta fechada no meio.
    let mut o = quiet_office(5);
    let (door, way) = (4, |o: &Office, z: f32| placed_yaw(o.doors[4].spot.at, o.doors[4].spot.yaw).transform_point3(v3(0.0, 0.0, z)));
    o.set_door(door, true);
    let (a, b) = (way(&o, -2.5), way(&o, 2.5));
    o.player.at = v3(a.x, 0.0, a.z);
    o.summon(v3(b.x, 0.0, b.z), yaw_of(a.sub(b)));
    o.villain.brain.start_chase(Reason::Sight);
    o.villain.brain.state_time = 5.0;
    o.check_sight(1.0);
    o.sense();
    (o.villain.strike.shard_rest, o.villain.strike.charge_rest) = (f32::MAX, 0.0);
    assert_eq!(o.next_blow(), Some(BlowKind::Charge), "aberta");
    o.set_door(door, false);
    assert_eq!(o.next_blow(), None, "fechada")
}

#[test]
fn charge_that_misses_ends_in_the_wall_and_leaves_him_dazed() {
    let mut o = met(5.0, BlowKind::Charge);
    warned(&mut o, BlowKind::Charge);
    let t = o.villain.strike.tuning.charge;
    stay(&mut o, t.warning_seconds - 0.2);
    // Fora do caminho, depois de ele travar a direção.
    o.player.at = o.player.at.add(v3(1.3, 0.0, 0.0));
    assert!(wait_for(&mut o, 3.0, |o| o.villain.strike.blow == Some(Blow::Dazed)));
    assert!(o.life.is_full() && o.villain.strike.charge_rest > 5.0);
    let at = o.villain.at;
    stay(&mut o, t.dazed_seconds - 0.05);
    assert!(flat_distance(at, o.villain.at) < 0.01 && o.villain.pose.stance == Stance::Dazed);
    stay(&mut o, 0.15);
    assert_ne!(o.villain.strike.blow, Some(Blow::Dazed))
}

#[test]
fn charge_a_door_shut_in_his_face_stops_him() {
    let mut o = met(5.0, BlowKind::Charge);
    let mut o2 = quiet_office(5);
    let i = 4;
    let way = |o: &Office, z: f32| placed_yaw(o.doors[i].spot.at, o.doors[i].spot.yaw).transform_point3(v3(0.0, 0.0, z));
    let (a, b) = (way(&o2, -2.0), way(&o2, 3.0));
    std::mem::swap(&mut o, &mut o2);
    o.set_door(i, true);
    o.player.at = v3(a.x, 0.0, a.z);
    o.summon(v3(b.x, 0.0, b.z), yaw_of(a.sub(b)));
    o.villain.brain.start_chase(Reason::Sight);
    o.warn(BlowKind::Charge);
    stay(&mut o, 0.5);
    o.set_door(i, false);
    assert!(wait_for(&mut o, 2.0, |o| o.villain.strike.blow == Some(Blow::Dazed)));
    assert!(o.life.is_full() && heard(&o, S_CHARGE_WALL) == 1 && o.doors[i].side_of(o.villain.at) != o.doors[i].side_of(o.player.at))
}

// --- A varredura
#[test]
fn sweep_is_for_whoever_is_beside_or_behind_and_costs_a_quarter() {
    for degrees in [90.0_f32, 180.0, -100.0] {
        let mut o = met(1.2, BlowKind::Sweep);
        o.villain.yaw += degrees.to_radians();
        assert_eq!(o.next_blow(), Some(BlowKind::Sweep), "{degrees}");
        o.warn(BlowKind::Sweep);
        let t = o.villain.strike.tuning.sweep;
        stay(&mut o, t.warning_seconds - 0.05);
        assert!(o.life.is_full() && heard(&o, S_SWEEP_UP) == 1);
        stay(&mut o, 0.1);
        assert_eq!(QUARTERS(&o), 1, "{degrees}");
        // Um quarto não deixa ninguém ferido.
        assert!(!o.life.is_hurt() && !o.cues.iter().any(|c| matches!(c, Cue::Notice(text) if text.contains("Ferido"))))
    }
    // De frente é a garra.
    assert_eq!(met(1.2, BlowKind::Sweep).next_blow(), Some(BlowKind::Claw))
}

#[test]
fn sweep_does_not_reach_past_a_metre_and_a_half() {
    let mut o = met(1.3, BlowKind::Sweep);
    o.villain.yaw += PI;
    o.warn(BlowKind::Sweep);
    stay(&mut o, 0.2);
    o.player.at = o.villain.at.sub(v3(0.0, 0.0, 1.7));
    stay(&mut o, 0.3);
    assert!(o.life.is_full() && o.villain.strike.blow == Some(Blow::Missed));
    assert_eq!(met(1.7, BlowKind::Sweep).next_blow(), Some(BlowKind::Claw))
}

// --- O estilhaço
#[test]
fn shard_flies_in_a_straight_line_at_whoever_stands_and_costs_a_quarter() {
    let mut o = met(10.0, BlowKind::Shard);
    warned(&mut o, BlowKind::Shard);
    let (was, t) = (o.elapsed, o.villain.strike.tuning.shard);
    stay(&mut o, t.warning_seconds * 0.5);
    assert!(o.villain.strike.slit_glow() == 1.0 && o.villain.pose.stance == Stance::Aim && o.shard.is_none());
    assert!(wait_for(&mut o, 1.0, |o| o.shard.is_some()));
    assert!((o.elapsed - was - t.warning_seconds).abs() < 0.05);
    assert!(wait_for(&mut o, 1.5, |o| !o.life.is_full()) && QUARTERS(&o) == 1 && o.shard.is_none())
}

/// Quem segue andando reto é pego; quem muda de rumo ao ver a fenda acender, não.
#[test]
fn shard_leads_a_walker_who_keeps_going_and_misses_who_turns_back() {
    let run = |turns: bool| {
        let mut o = met(9.0, BlowKind::Shard);
        // Atravessando a frente dele.
        o.player.at = v3(6.2, 0.0, -20.0);
        o.player.yaw = 0.0;
        go(&mut o, 0.45, Controls { right: 0.1, ..Default::default() });
        if !o.villain.strike.is_warning() {
            assert!(wait_for(&mut o, 1.0, |o| o.villain.strike.is_warning()))
        }
        go(&mut o, 0.9, Controls { right: 0.5, ..Default::default() });
        let then = if turns { -1.0 } else { 0.5 };
        go(&mut o, 1.0, Controls { right: then, ..Default::default() });
        QUARTERS(&o)
    };
    assert_eq!((run(false), run(true)), (1, 0))
}

#[test]
fn shard_is_never_for_whoever_runs() {
    let mut o = met(9.0, BlowKind::Shard);
    o.player.yaw = 0.0;
    for _ in 0..60 {
        o.tick(STEP, Controls { ahead: 1.0, run: true, ..Default::default() });
        assert!(!o.villain.strike.is_warning())
    }
}

#[test]
fn shard_furniture_corners_and_doors_are_in_the_way() {
    let mut o = met(8.0, BlowKind::Shard);
    warned(&mut o, BlowKind::Shard);
    stay(&mut o, 0.5);
    // Uma divisória no meio do caminho.
    let middle = o.player.at.lerp(o.villain.at, 0.4).add(v3(0.0, 0.8, 0.0));
    o.solids.push(Solid::centered(middle, v3(2.0, 1.6, 0.1), ON_COVER));
    assert!(wait_for(&mut o, 1.0, |o| o.shard.is_some()));
    stay(&mut o, 1.0);
    // Cravada nela.
    let shard = o.shard.unwrap();
    assert!(o.life.is_full() && !shard.is_flying() && (shard.at.z - middle.z).abs() < 0.2);
    o.villain.strike = Strike::default();
    o.villain.strike.slow_for = 5.0;
    o.villain.sees_player = true;
    assert!(!o.may_throw_shard(), "com a divisória no meio ele nem tenta")
}

#[test]
fn shard_that_kills_from_afar_still_ends_with_him_over_the_fallen() {
    let mut o = met(9.0, BlowKind::Shard);
    o.life.hurt(3);
    assert!(wait_for(&mut o, 6.0, |o| o.downed.is_some()));
    assert!(flat_distance(o.villain.at, o.player.at) > 5.0);
    assert!(wait_for(&mut o, 12.0, |o| !o.running));
    assert!(flat_distance(o.villain.at, o.player.at) < 2.0 && caught_by(&o).is_some())
}

/// Dois golpes de longe nunca vêm colados.
#[test]
fn blows_from_afar_are_never_back_to_back() {
    let mut o = met(6.0, BlowKind::Shard);
    o.villain.strike.charge_rest = 0.0;
    o.villain.strike.slow_for = 1.0;
    warned(&mut o, BlowKind::Shard);
    assert!(o.villain.strike.charge_rest >= o.villain.strike.tuning.between_seconds - STEP)
}

// --- A esquiva
#[test]
fn dodge_makes_every_blow_in_progress_miss() {
    for (gap, kind) in [(1.5, BlowKind::Claw), (1.2, BlowKind::Sweep), (5.0, BlowKind::Charge), (6.0, BlowKind::Shard)] {
        let mut o = met(gap, kind);
        if kind == BlowKind::Sweep {
            o.villain.yaw += PI
        }
        o.warn(kind);
        let warning = o.villain.strike.tuning.warning_of(kind);
        stay(&mut o, warning - 0.12);
        let at = o.player.at;
        dodge_aside(&mut o);
        stay(&mut o, if kind == BlowKind::Shard { 1.3 } else { 0.5 });
        assert!(o.life.is_full(), "{kind:?}");
        assert!(flat_distance(at, o.player.at) > 1.0, "{kind:?}");
        assert!((0.6..1.0).contains(&o.player.breath.left))
    }
}

#[test]
fn dodge_saves_from_the_charge_and_from_the_strip_already_on_their_way() {
    let mut o = met(6.5, BlowKind::Charge);
    o.warn(BlowKind::Charge);
    assert!(wait_for(&mut o, 1.0, |o| o.villain.strike.blow == Some(Blow::Rush)));
    dodge_aside(&mut o);
    stay(&mut o, 1.0);
    assert!(o.life.is_full());
    let mut o = met(10.0, BlowKind::Shard);
    o.warn(BlowKind::Shard);
    assert!(wait_for(&mut o, 1.2, |o| o.shard.is_some()));
    dodge_aside(&mut o);
    stay(&mut o, 1.0);
    assert!(o.life.is_full())
}

#[test]
fn dodge_costs_a_third_of_the_breath_and_nothing_when_it_does_not_happen() {
    let mut o = quiet_office(5);
    o.player.at = v3(7.4, 0.0, -20.0);
    dodge_aside(&mut o);
    assert!((o.player.breath.left - 0.667).abs() < 0.01 && o.player.dodge.is_on());
    // De novo antes da hora.
    dodge_aside(&mut o);
    assert!(o.player.breath.left > 0.6);
    let cases: [(&str, Controls); 2] = [
        ("sem direção", Controls { dodge_pressed: true, ..Default::default() }),
        ("agachado", Controls { dodge_pressed: true, crouch: true, right: 1.0, ..Default::default() }),
    ];
    for (name, c) in cases {
        let mut o = quiet_office(5);
        o.player.at = v3(7.4, 0.0, -20.0);
        go(&mut o, 0.5, Controls { crouch: c.crouch, ..Default::default() });
        o.tick(STEP, c);
        assert!(o.player.breath.left == 1.0 && !o.player.dodge.is_on(), "{name}")
    }
    // Contra a parede não há passo.
    let mut o = quiet_office(5);
    o.player.yaw = 0.0;
    o.player.at = v3(7.4, 0.0, -20.0);
    go(&mut o, 2.0, Controls { right: 1.0, ..Default::default() });
    dodge_aside(&mut o);
    assert!(o.player.breath.left == 1.0 && !o.player.dodge.is_on())
}

#[test]
fn dodge_needs_breath() {
    let mut o = met(1.5, BlowKind::Claw);
    o.player.breath.left = 0.2;
    o.warn(BlowKind::Claw);
    stay(&mut o, 0.45);
    dodge_aside(&mut o);
    assert!(!o.player.dodge.is_on());
    stay(&mut o, 0.3);
    assert!(!o.life.is_full())
}

// --- O arremesso no meio do aviso
#[test]
fn throw_at_him_during_the_warning_cancels_the_blow_and_spends_the_item() {
    for (gap, kind) in [(1.6, BlowKind::Claw), (5.0, BlowKind::Charge), (8.0, BlowKind::Shard)] {
        for thing in [Thing::Mug, Thing::Stapler] {
            let mut o = met(gap, kind);
            o.hold_only(thing);
            o.loose.clear();
            o.player.yaw = yaw_of(o.villain.at.sub(o.player.at));
            o.warn(kind);
            stay(&mut o, 0.1);
            o.tick(STEP, Controls { throw_pressed: true, ..Default::default() });
            assert!(wait_for(&mut o, 0.7, |o| o.villain.strike.blow == Some(Blow::Flinched)), "{kind:?} {thing:?}");
            assert!(heard(&o, S_FLINCH) == 1 && o.held().is_none() && o.loose.is_empty() && o.flight.is_none());
            stay(&mut o, 1.0);
            assert!(o.life.is_full() && o.shard.is_none(), "{kind:?}")
        }
    }
}

/// Fora do aviso continua como era: ele sabe de onde veio, e o grampeador fica no chão.
#[test]
fn throw_at_him_without_a_warning_stops_nothing() {
    let mut o = met(3.0, BlowKind::Claw);
    o.hold_only(Thing::Stapler);
    o.loose.clear();
    o.player.yaw = yaw_of(o.villain.at.sub(o.player.at));
    o.villain.strike.rest_left = 5.0;
    o.tick(STEP, Controls { throw_pressed: true, ..Default::default() });
    assert!(wait_for(&mut o, 2.0, |o| !o.loose.is_empty()));
    assert!(o.villain.strike.blow.is_none() && heard(&o, S_FLINCH) == 0)
}

// --- O fôlego
#[test]
fn breath_runs_out_after_six_seconds_and_running_becomes_walking() {
    let mut o = quiet_office(5);
    o.player.at = v3(7.4, 0.0, -12.0);
    let mut run = 0.0;
    let mut side = 1.0;
    // De um lado para o outro do corredor, sem encostar em nada.
    while o.player.running || run == 0.0 {
        if (o.player.at.z + 20.0).abs() > 9.0 && (o.player.at.z + 20.0) * side < 0.0 {
            side = -side;
            o.player.yaw += PI
        }
        o.tick(STEP, Controls { ahead: 1.0, run: true, ..Default::default() });
        run += STEP;
        assert!(run < 8.0)
    }
    assert!((5.5..6.6).contains(&run), "{run}");
    assert!(PANTS.iter().map(|id| heard(&o, *id)).sum::<usize>() >= 2);
    stay(&mut o, 0.5);
    o.tick(STEP, Controls { ahead: 1.0, run: true, ..Default::default() });
    assert!(!o.player.running);
    stay(&mut o, 5.2);
    let before = PANTS.iter().map(|id| heard(&o, *id)).sum::<usize>();
    stay(&mut o, 3.0);
    assert!(o.player.breath.left == 1.0 && PANTS.iter().map(|id| heard(&o, *id)).sum::<usize>() == before)
}

/// Como quem joga chega à frente dele antes de parar.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Comes {
    Still,
    Crouched,
    /// Vem na direção dele, andando ou correndo, e para assim que o aviso começa.
    Walking,
    Running,
}

/// Todo aviso contra quem fica parado acerta: o que faz errar é sair da frente, nunca a distância de onde ele começou.
/// Em pontos do andar inteiro, junto de móveis e quinas também, e com ele virado para qualquer lado.
fn misses_on_the_still(how: Comes, kinds: &[BlowKind], seed: u64) -> (usize, Vec<String>) {
    let (mut blows, mut misses) = (0, Vec::new());
    let mut rng = Rng::seeded(seed);
    let mut o = quiet_office(5);
    let cells: Vec<Vec3> = (0..o.grid.open.len()).filter(|c| o.grid.open[*c]).map(|c| o.grid.center(c)).collect();
    let mut tries = 0;
    while blows < 400 && tries < 6000 {
        tries += 1;
        let at = cells[(rng.unit_f32() * cells.len() as f32) as usize % cells.len()];
        let long = 1.0 + rng.unit_f32() * 7.0;
        let him = o.grid.nearest_point(at.add(turn_y(Vec3::Z, rng.unit_f32() * TAU).scale(long)));
        let eye = v3(0.0, 1.45, 0.0);
        if flat_distance(at, him) < 0.8 || !line_clear(&o.solids, at.add(eye), him.add(eye), BLOCKS_BODY) {
            continue;
        }
        o = quiet_office(5);
        o.player.at = at;
        o.summon(him, rng.unit_f32() * TAU);
        o.villain.brain.start_chase(Reason::Sight);
        o.villain.brain.state_time = 5.0;
        only_claws(&mut o);
        if kinds.contains(&BlowKind::Charge) {
            o.villain.strike.charge_rest = 0.0
        }
        if kinds.contains(&BlowKind::Shard) {
            o.villain.strike.shard_rest = 0.0
        }
        let mut start = None;
        for i in 0..(14.0 / STEP) as usize {
            if start.is_none() && i as f32 * STEP > 6.0 {
                break;
            }
            let coming = matches!(how, Comes::Walking | Comes::Running) && start.is_none();
            if coming {
                o.player.yaw = yaw_of(o.villain.at.sub(o.player.at))
            }
            o.tick(STEP, Controls { ahead: f32::from(u8::from(coming)), run: how == Comes::Running && coming, crouch: how == Comes::Crouched, ..Default::default() });
            let strike = &o.villain.strike;
            if strike.is_warning() && start.is_none() {
                start = Some((strike.kind, o.villain.at, o.player.at))
            }
            if start.is_some() && (!o.life.is_full() || matches!(strike.blow, Some(Blow::Missed | Blow::Dazed)) || strike.blow.is_none()) && o.shard.is_none() {
                break;
            }
        }
        let Some((kind, his, mine)) = start.filter(|s| kinds.contains(&s.0)) else { continue };
        blows += 1;
        if o.life.is_full() {
            misses.push(format!("{how:?} {kind:?} de {:.2} m; acabou a {:.2}; jogador {:?} ele {:?} {:?}", flat_distance(his, mine), flat_distance(o.villain.at, o.player.at), o.player.at, o.villain.at, o.villain.strike.blow))
        }
    }
    (blows, misses)
}

#[test]
fn blows_never_miss_whoever_stands_still() {
    use BlowKind::*;
    std::thread::scope(|all| {
        for how in [Comes::Still, Comes::Crouched, Comes::Walking, Comes::Running] {
            for kinds in [&[Claw, Sweep][..], &[Charge], &[Shard]] {
                all.spawn(move || {
                    let (blows, misses) = misses_on_the_still(how, kinds, 77);
                    assert!(misses.is_empty(), "{how:?} {kinds:?}: {} de {blows}", misses.len())
                });
            }
        }
    });
}
