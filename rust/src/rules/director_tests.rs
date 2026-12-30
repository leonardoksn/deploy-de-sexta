//! The tension director.

use crate::prelude::*;

pub fn run_director(d: &mut TensionDirector, seconds: f32, nearness: f32, hunting: bool) {
    for _ in 0..((seconds / STEP).ceil() as usize) {
        d.tick(STEP, nearness, hunting)
    }
}

#[test]
fn director_silence_draws_him_closer_and_a_sign_stops_it() {
    let mut d = TensionDirector::default();
    assert!(d.phase == Phase::Build && d.pull() == Pull::Free);
    let seconds = d.tuning.quiet_seconds + 0.1;
    run_director(&mut d, seconds, 0.0, false);
    assert!(d.pull() == Pull::Closer);
    d.notice_sign();
    assert!(d.pull() == Pull::Free);
    let seconds = d.tuning.quiet_seconds + 0.1;
    run_director(&mut d, seconds, 0.0, false);
    d.tick(STEP, d.tuning.sign_nearness, false);
    assert!(d.quiet_time == 0.0);
}

#[test]
fn director_a_hunt_peaks_is_never_interrupted_and_ends_in_relief() {
    let mut d = TensionDirector::default();
    let seconds = 1.1 / d.tuning.hunt_stress_per_second;
    run_director(&mut d, seconds, 0.5, true);
    assert!(d.phase == Phase::Peak);
    run_director(&mut d, 30.0, 0.8, true);
    assert!(d.phase == Phase::Peak && d.pull() == Pull::Free);
    d.tick(STEP, 0.4, false);
    assert!(d.phase == Phase::Relief && d.pull() == Pull::Away);
    let seconds = d.tuning.relief_seconds + 0.1;
    run_director(&mut d, seconds, 0.0, false);
    assert!(d.phase == Phase::Build);
}

#[test]
fn director_staying_beside_the_player_also_ends_in_relief_and_relief_may_be_cut_by_a_hunt() {
    let mut d = TensionDirector::default();
    let seconds = d.tuning.stress_seconds + 0.5;
    run_director(&mut d, seconds, 1.0, false);
    assert!(d.phase == Phase::Relief);
    d = TensionDirector::default();
    d.begin_relief();
    let seconds = 1.1 / d.tuning.hunt_stress_per_second;
    run_director(&mut d, seconds, 0.5, true);
    assert!(d.phase == Phase::Peak);
}

/// Whatever happens, after a hunt there is a full rest, and silence always ends in an approach.
#[test]
fn director_guarantees_under_random_play() {
    let mut rng = Rng::seeded(77);
    let mut d = TensionDirector::default();
    let mut shortest: f32 = 1000000.0;
    let mut hunting = false;
    let mut since_peak: f32 = -1.0;
    for _ in 0..2000 {
        hunting = !hunting && rng.unit_f32() < 0.15;
        let mut nearness = if hunting { rng.range_f32(0.5, 1.0) } else { rng.unit_f32() * 0.5 };
        if rng.unit_f32() < 0.4 && !hunting {
            nearness = 0.0;
        }
        for _ in 0..rng.range(30, 401) {
            let before = d.phase;
            d.tick(STEP, nearness, hunting);
            if before == Phase::Peak && d.phase == Phase::Relief {
                since_peak = 0.0;
            } else if since_peak >= 0.0 {
                since_peak += STEP;
                if d.pull() != Pull::Away {
                    // A new hunt may cut it short, never the director by itself.
                    if !hunting {
                        shortest = shortest.min(since_peak);
                    }
                    since_peak = -1.0;
                }
            }
            if d.phase == Phase::Build && d.quiet_time > d.tuning.quiet_seconds + STEP {
                assert!(d.pull() == Pull::Closer);
            }
        }
    }
    assert!(shortest >= d.tuning.relief_seconds - 0.05 && shortest < 1000000.0);
}

#[test]
fn regions_far_coarser_than_a_position() {
    let d = TensionDirector::default();
    let a = d.region_of(v3(0.5, 0.0, -14.0));
    assert!(a == d.region_of(v3(9.0, 0.0, -22.0)));
    assert!(a != d.region_of(v3(-3.0, 0.0, -40.0)));
    for i in 0..40 {
        let at = v3(-11.0 + (i as f32) * 0.6, 0.0, -47.0 + (i as f32) * 1.1);
        assert!(d.region_of(at).distance(at) >= 0.01);
    }
}
