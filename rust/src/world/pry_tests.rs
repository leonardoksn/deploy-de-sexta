//! Nenhum lugar que o pé de cabra força fica sem marca. Quem se força é descoberto pelo que as regras fazem, e não pela
//! lista das marcas: um lugar forçável novo, sem ela, quebra aqui.

use crate::prelude::*;

/// Quão longe do lugar a marca dele pode estar.
const BESIDE: f32 = 1.3;

fn office() -> Office {
    let mut o = Office::new(empty_plan(), 3);
    o.begin();
    o.without_villain();
    o
}

fn market() -> Office {
    let mut o = Office::new(&Plan::market(Font { glyphs: Vec::new() }), 3);
    o.begin();
    o
}

fn is_marked(o: &Office, at: Vec3) -> bool {
    o.lock_parts().iter().any(|(part, place, _)| {
        matches!(part, LockPart::PryMark(_) | LockPart::Market(MarketPart::Chain))
            && flat_distance(place.translation, at) < BESIDE
    })
}

/// A porta que só com o pé de cabra se abre, de um dos dois lados dela.
fn takes_the_bar(o: &mut Office, i: usize) -> bool {
    let spot = o.doors[i].spot;
    let normal = turn_y(v3(0.0, 0.0, 0.8), radians(spot.yaw));
    [normal, normal.scale(-1.0)].into_iter().any(|side| {
        o.player.at = spot.at.add(side);
        o.pack = Pack::default();
        let bare = o.can_unlock(i);
        o.hold_only(Thing::Crowbar);
        !bare && o.can_unlock(i)
    })
}

fn forceable_doors(o: &mut Office) -> Vec<usize> {
    (0..o.doors.len()).filter(|i| takes_the_bar(o, *i)).collect()
}

fn check_doors(o: &mut Office, at_least: usize) {
    let doors = forceable_doors(o);
    assert!(doors.len() >= at_least, "{doors:?}");
    for i in doors {
        let at = o.doors[i].spot.at;
        assert!(o.doors[i].locked && is_marked(o, at), "a porta {i} não tem marca");
        assert!(o.pry_spots().contains(&PrySpot::Door(i)), "a porta {i} falta na lista");
        o.unlock_door(i);
        assert!(!is_marked(o, at), "a porta {i} continua marcada depois de forçada");
    }
}

#[test]
fn pry_every_forced_place_of_the_office_is_marked() {
    let mut o = office();
    check_doors(&mut o, 1);
    let mut forced = 0;
    for (i, stash) in STASHES.iter().enumerate() {
        o.pack = Pack::default();
        o.open_stash(i);
        if o.stashes[i] {
            continue;
        }
        forced += 1;
        let at = stash.stand.at;
        assert!(is_marked(&o, at), "o armário ou a gaveta {i} não tem marca");
        assert!(o.pry_spots().contains(&PrySpot::Stash(i)), "{i} falta na lista");
        o.hold_only(Thing::Crowbar);
        o.open_stash(i);
        assert!(o.stashes[i] && !is_marked(&o, at), "{i} continua marcado depois de forçado");
    }
    assert_eq!(forced, o.pry_spots().iter().filter(|s| matches!(s, PrySpot::Stash(_))).count());
}

#[test]
fn pry_every_forced_place_of_the_market_is_marked() {
    let mut o = market();
    check_doors(&mut o, 1);
    o.hold_only(Thing::Crowbar);
    let lockers: Vec<usize> = Station::all()
        .filter_map(|s| match s {
            Station::Locker(i) if o.station_act(s) == Some(Act::Pry) => Some(i),
            _ => None,
        })
        .collect();
    assert_eq!(lockers.len(), STAFF_LOCKERS.len());
    for i in lockers {
        let at = STAFF_LOCKERS[i].at;
        assert!(is_marked(&o, at), "o armário {i} do mercado não tem marca");
        assert!(o.pry_spots().contains(&PrySpot::Locker(i)));
    }
    // Os armários ficam lado a lado: só com todos forçados nenhum vizinho responde por outro.
    for i in 0..STAFF_LOCKERS.len() {
        o.use_station(Station::Locker(i));
    }
    for (i, stand) in STAFF_LOCKERS.iter().enumerate() {
        assert!(!is_marked(&o, stand.at), "o armário {i} continua marcado");
    }
}

/// As marcas têm o que desenhar.
#[test]
fn pry_each_mark_has_a_shape() {
    for mark in PRY_MARKS {
        let mut mesh = Mesh::default();
        mesh.pry_mark(mark);
        assert!(!mesh.vertices.is_empty(), "{mark:?}");
    }
}
