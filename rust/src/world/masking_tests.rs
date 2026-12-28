//! What the racks of the server room, the walls and the lockers do to what the player hears.
//! Same checks as the masking of `tests/verify_mission.gd`.

use crate::prelude::*;

/// The player here, the villain 3.2 m to the west and standing, as after a second and a half.
pub fn heard_from(player: Vec3, spot: Option<usize>) -> Office {
    let mut o = quiet_office(6);
    put(&mut o, player);
    if let Some(i) = spot {
        o.enter_hiding(i)
    }
    o.summon(o.player.at.add(v3(-3.2, 0.0, 0.0)), 90.0);
    o.villain.is_occluded = !line_clear(&o.solids, o.villain.eye(), o.eye(), BLOCKS_BODY);
    for _ in 0..90 {
        o.tick_tension(STEP)
    }
    o
}

#[test]
fn masking_the_racks_drown_his_steps_and_the_heartbeat_of_who_stands_in_the_server_room() {
    let inside = heard_from(v3(-6.0, 0.0, -45.5), None);
    let outside = heard_from(v3(0.0, 0.0, -37.5), None);
    assert!(inside.villain_volume_db() <= outside.villain_volume_db() - 8.0);
    assert!(inside.tension < outside.tension);
}

/// As in the Godot version, where whoever hides no longer counts as inside the room.
#[test]
fn masking_in_the_locker_of_the_server_room_one_hears_him_as_in_any_other_locker() {
    let mut hidden = heard_from(v3(-6.0, 0.0, -45.5), Some(10));
    assert!(SERVERS.holds(hidden.player.at) && !hidden.is_in_server_room());
    let walls = if hidden.villain.is_occluded { hidden.villain.tuning.occluded_volume_db } else { 0.0 };
    assert!(hidden.villain_volume_db() == walls);
    hidden.leave_hiding(true);
    assert!(hidden.is_in_server_room() && hidden.villain_volume_db() < walls - 8.0);
}

/// The wall counts once, in the volume of the voice, and not again in each step.
#[test]
fn masking_his_steps_leave_him_at_the_same_volume_with_or_without_a_wall() {
    for walled in [false, true] {
        let mut o = quiet_office(6);
        o.summon(MANAGER_ENTRY, 0.0);
        o.cues.clear();
        o.villain.is_occluded = walled;
        o.villain_steps(2.0);
        let mut steps: usize = 0;
        for cue in &o.cues {
            if let Cue::Sound { id, db, .. } = cue
                && *id >= S_STEP_MANAGER
                && *id < S_STEP_MANAGER + 3
                && *db == 0.0
            {
                steps += 1;
            }
        }
        assert!(steps == 1);
    }
}

#[test]
fn lamps_each_crackle_has_its_own_pitch_and_three_can_be_heard_at_once_without_cutting_any() {
    let here = v3(1.0, 0.0, 0.0);
    let there = v3(2.0, 0.0, 0.0);
    assert!(free_crackle([None, None, None], here) == Some(S_CRACKLE));
    assert!(free_crackle([Some(there), None, None], here) == Some(CRACKLES[1]));
    assert!(free_crackle([None, Some(here), None], here).is_none());
    assert!(free_crackle([Some(there), Some(there), Some(there)], here).is_none());
    for id in CRACKLES {
        assert!(SOUNDS[id].file == "lamp_flicker");
    }
    let mut o = quiet_office(6);
    stay(&mut o, 20.0);
    let mut lowest: f32 = 9.0;
    let mut highest: f32 = 0.0;
    for cue in &o.cues {
        if let Cue::Sound { id, pitch, .. } = cue
            && *id == S_CRACKLE
        {
            lowest = lowest.min(*pitch);
            highest = highest.max(*pitch);
        }
    }
    assert!(lowest >= 0.85 && highest <= 1.2 && highest - lowest > 0.1);
}
