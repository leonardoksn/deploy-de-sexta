use crate::prelude::*;

#[test]
fn marcos_are_kept_in_the_order_of_the_list() {
    assert!(MARCOS.iter().enumerate().all(|(i, marco)| *marco as usize == i));
}

#[test]
fn marcos_a_step_is_new_for_exactly_one_tick_and_counts_once() {
    let mut o = new_office(3);
    o.without_villain();
    o.begin();
    let step = |o: &mut Office| o.tick(0.1, Controls::default());
    step(&mut o);
    assert!(!o.marcos.has(Marco::Crowbar) && o.since(Marco::Crowbar).is_none());
    o.mark(Marco::Crowbar);
    assert!(o.marcos.has(Marco::Crowbar) && !o.marcos.is_new(Marco::Crowbar));
    step(&mut o);
    assert!(o.marcos.is_new(Marco::Crowbar));
    o.mark(Marco::Crowbar);
    step(&mut o);
    assert!(!o.marcos.is_new(Marco::Crowbar));
    assert!((o.since(Marco::Crowbar).unwrap() - 0.2).abs() < 0.001);
}

#[test]
fn marcos_the_crowbar_the_order_and_the_power_are_marked_by_who_plays() {
    let mut o = new_office(3);
    o.without_villain();
    let bar = o.loose.iter().position(|l| l.thing == Thing::Crowbar).unwrap();
    o.pick_up(bar);
    o.read_clue(Clue::WorkOrder);
    o.finish_job(Job::Power);
    assert!([Marco::Crowbar, Marco::ServiceOrder, Marco::Power].into_iter().all(|marco| o.marcos.has(marco)));
    assert_eq!(MARCOS.into_iter().filter(|marco| o.marcos.has(*marco)).count(), 3);
}

/// Quem volta de um salvamento ou do ponto de controle não vê as cenas de novo.
#[test]
fn marcos_come_back_with_the_night_and_are_not_new() {
    let mut o = new_office(3);
    o.without_villain();
    o.elapsed = 40.0;
    o.finish_job(Job::Power);
    let saved = Office::restore(empty_plan(), &o.snapshot(), false);
    let point = o.sabotage.checkpoint.clone().unwrap();
    let resumed = Office::resume(empty_plan(), 3, point, false);
    for mut back in [saved, resumed] {
        back.tick(0.1, Controls::default());
        assert!(back.marcos.has(Marco::Power) && !back.marcos.is_new(Marco::Power));
        assert!((back.since(Marco::Power).unwrap() - 0.1).abs() < 0.01);
    }
}
