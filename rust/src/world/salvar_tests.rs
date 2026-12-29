//! O depósito e a despensa são salas como as outras; as impressoras salvam, menos com ele atrás de quem joga.

use crate::prelude::*;

/// Bem dentro de cada sala, longe das paredes.
const INSIDE: [Vec3; 2] = [Vec3 { x: 11.5, y: 0.0, z: -28.3 }, Vec3 { x: 12.5, y: 0.0, z: -73.0 }];
/// Diante da porta de cada uma, no corredor.
const OUTSIDE: [Vec3; 2] = [Vec3 { x: 7.8, y: 0.0, z: -29.0 }, Vec3 { x: 7.8, y: 0.0, z: -72.0 }];
const DOORS_OF_THEM: [usize; 2] = [D_STORAGE, D_PANTRY];

#[test]
fn saving_rooms_are_on_his_way_once_unlocked() {
    let mut o = new_office(3);
    for (i, inside) in INSIDE.into_iter().enumerate() {
        assert_eq!(zone_of(inside), Some(SAVE_ZONES[i]));
        let holds = |o: &Office| o.villain.brain.planner.off_limits.iter().any(|room| room.holds(inside));
        assert!(flat_distance(o.his_grid.path(MANAGER_ENTRY, inside)[0], inside) < 0.6 && !holds(&o), "sala {i}");
        o.doors[DOORS_OF_THEM[i]].locked = true;
        o.refresh_his_way();
        assert!(o.his_grid.path(MANAGER_ENTRY, inside).first().is_none_or(|end| flat_distance(*end, inside) > 0.6) && holds(&o));
    }
}

#[test]
fn saving_rooms_do_not_stop_him() {
    for (i, inside) in INSIDE.into_iter().enumerate() {
        let mut o = new_office(4);
        o.player.at = inside;
        o.set_door(DOORS_OF_THEM[i], false);
        o.summon(OUTSIDE[i], 0.0);
        o.villain.brain.start_chase(Reason::Sight);
        only_claws(&mut o);
        assert!(wait_for(&mut o, 30.0, |o| !o.life.is_full()), "sala {i}: ele não chegou a quem estava dentro");
        assert_eq!(zone_of(o.villain.at), Some(SAVE_ZONES[i]));
    }
}

#[test]
fn saving_rooms_let_noises_out() {
    for (inside, outside) in INSIDE.into_iter().zip(OUTSIDE) {
        let mut o = new_office(4);
        o.summon(outside, 0.0);
        o.make_noise(inside, 40.0);
        assert!(o.villain.noise.is_some());
    }
}

/// Perseguindo, procurando ou abrindo esconderijos, a impressora recusa; em ronda, ou só indo ver um barulho, não.
#[test]
fn saving_is_refused_while_he_chases_or_searches() {
    let mut o = new_office(4);
    o.without_villain();
    assert!(o.can_save());
    o.player.at = SAVE_SPOTS[0].point(v3(0.0, 0.0, 1.2));
    o.summon(v3(7.5, 0.0, -60.0), 0.0);
    for (mood, may) in
        [(Mood::Patrol, true), (Mood::Investigate, true), (Mood::Chase, false), (Mood::Search, false), (Mood::Inspect, false)]
    {
        o.villain.brain.mood = mood;
        o.cues.clear();
        o.use_save_spot();
        assert_eq!(o.can_save(), may, "{mood:?}");
        assert_eq!(o.cues.iter().any(|cue| matches!(cue, Cue::Save)), may, "{mood:?}");
        assert_eq!(o.cues.iter().any(|cue| matches!(cue, Cue::Notice(..))), !may, "{mood:?}: sem dizer por quê");
    }
}

#[test]
fn saving_the_printer_of_each_room_answers_to_e() {
    for (i, stand) in SAVE_SPOTS.into_iter().enumerate() {
        let mut o = new_office(1);
        o.without_villain();
        o.player.at = o.grid.nearest_point(stand.point(v3(0.0, 0.0, 1.2)));
        o.tick(STEP, Bot::look_at(&o, stand.point(v3(0.0, 0.8, 0.3))));
        assert_eq!(o.target(), Some(Target::SaveSpot(i)));
        // In third person too.
        o.assisted = true;
        assert_eq!(o.near_target(), Some(Target::SaveSpot(i)));
    }
}

/// A model is found by its name: with the name of another piece, the other piece was drawn here.
#[test]
fn saving_what_is_drawn_in_each_room_is_the_printer_with_its_lamp() {
    let plan = empty_plan();
    for stand in SAVE_SPOTS {
        let pieces = plan.pieces.iter().filter(|p| flat_distance(p.at.translation, stand.at) < 0.1);
        let top = pieces
            .flat_map(|p| plan.models[p.model].mesh(FINE).vertices.iter().map(|v| p.at.transform_point3(v.at).y).collect::<Vec<_>>())
            .fold(0.0_f32, f32::max);
        assert!(top > 1.7, "{top}");
    }
}

// --- A bolsa de ombro

#[test]
fn bag_in_the_pantry_gives_two_more_slots() {
    let mut o = new_office(1);
    o.without_villain();
    assert_eq!(zone_of(BAG_AT), Some(Z_PANTRY));
    let mug = Carried { thing: Thing::Mug };
    while o.stow(mug).is_some() {}
    assert!(o.pack.count() == BARE_SLOTS && o.is_pack_full() && o.row_items(Tier::Pack).len() == BARE_SLOTS);
    // Com a mochila cheia, ela se pega do mesmo jeito.
    o.player.at = o.grid.nearest_point(BAG_AT.add(v3(-0.9, 0.0, -0.6)));
    o.tick(STEP, Bot::look_at(&o, BAG_AT));
    assert_eq!(o.target(), Some(Target::Find(Find::Bag)));
    o.take_find(Find::Bag);
    assert!(o.find_at(Find::Bag).is_none() && !o.is_pack_full() && o.row_items(Tier::Pack).len() == PACK_SLOTS);
    while o.stow(mug).is_some() {}
    assert!(o.pack.count() == PACK_SLOTS && o.is_pack_full());
    o.choose_slot(PACK_SLOTS - 1);
    assert_eq!(o.pack.hand, Some(PACK_SLOTS - 1));
}

/// A tecla de uma vaga que ainda não existe não escolhe nenhuma além das que há.
#[test]
fn bag_without_it_the_last_keys_stop_at_the_fourth() {
    let mut o = new_office(1);
    o.without_villain();
    o.stow(Carried { thing: Thing::Mug });
    o.tick(STEP, Controls { slot_pressed: Some(PACK_SLOTS - 1), ..Default::default() });
    assert!(o.pack.hand.is_none_or(|slot| slot < BARE_SLOTS));
}
