use crate::prelude::*;

fn at_the_bank() -> Office {
    let mut o = quiet_office(3);
    let stand = o.grid.nearest_point(DISC_BANK.point(v3(0.0, 0.0, 1.0)));
    put(&mut o, stand);
    o.open_discs();
    o
}

fn press(o: &mut Office, press: Press) {
    o.tick(STEP, controls_of(press))
}

#[test]
fn discs_there_is_one_for_each_month_and_each_has_its_name() {
    let names: std::collections::BTreeSet<String> = (0..DISCS as u8).map(disc_label).collect();
    assert_eq!(names.len(), DISCS);
    assert_eq!(disc_date(0), (0, DISC_YEARS[0]));
    assert_eq!(disc_date(DISCS as u8 - 1), (11, DISC_YEARS[DISC_YEARS.len() - 1]));
}

#[test]
fn discs_the_bank_is_used_from_the_room_and_opens() {
    let mut o = quiet_office(3);
    let stand = o.grid.nearest_point(DISC_BANK.point(v3(0.0, 0.0, 1.0)));
    assert_eq!(zone_of(stand), Some(Z_BACKUPS));
    put(&mut o, stand);
    let look = Bot::look_at(&o, DISC_BANK.point(v3(0.0, 0.9, 0.3)));
    o.tick(STEP, look);
    assert_eq!(o.target(), Some(Target::Discs));
    o.tick(STEP, Controls { use_pressed: true, ..Default::default() });
    stay(&mut o, 1.0);
    assert_eq!(o.panel, Some(Panel::Discs));
}

#[test]
fn discs_one_at_a_time_and_the_other_goes_back() {
    let mut o = at_the_bank();
    for _ in 0..2 {
        press(&mut o, Press::Down)
    }
    press(&mut o, Press::Left);
    press(&mut o, Press::Use);
    assert_eq!(o.discs.carried, Some(35));
    press(&mut o, Press::Right);
    press(&mut o, Press::Use);
    assert_eq!(o.discs.carried, Some(24), "o de antes devia ter voltado");
    press(&mut o, Press::Use);
    assert_eq!(o.discs.carried, None);
    assert_eq!(o.panel, Some(Panel::Discs));
}

#[test]
fn discs_the_mouse_reaches_every_drawer_and_every_disc() {
    let mut o = at_the_bank();
    let middle = |a: Area| (a.x + a.width * 0.5, a.z + a.depth * 0.5);
    for row in 0..DISC_YEARS.len() {
        o.touch_panel(Touch { at: middle(year_area(row)), moved: true, click: true, ..Default::default() });
        for column in 0..DISCS_IN_A_ROW {
            o.touch_panel(Touch { at: middle(disc_area(column)), moved: true, click: true, ..Default::default() });
            assert_eq!(o.discs.carried, Some((row * DISCS_IN_A_ROW + column) as u8));
        }
    }
    o.touch_panel(Touch { at: middle(LEAVE), moved: true, click: true, ..Default::default() });
    assert!(o.panel.is_none() && o.discs.carried == Some(DISCS as u8 - 1));
}

#[test]
fn discs_what_is_carried_is_shown_and_saved() {
    let mut o = at_the_bank();
    o.discs.carried = Some(17);
    assert!(o.pocket_items().contains(&Kept::Disc(17)));
    assert_eq!(Kept::Disc(17).name(&o.puzzles.solutions), format!("Disco de {}", disc_label(17)));
    let back = Office::restore(empty_plan(), &o.snapshot(), false);
    assert_eq!(back.discs.carried, Some(17));
}
