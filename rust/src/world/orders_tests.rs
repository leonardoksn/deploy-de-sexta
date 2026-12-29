//! Whatever the order, nobody gets stuck.

use crate::prelude::*;

/// Every order of the first `count` numbers.
pub fn orders_of(count: usize) -> Vec<Vec<usize>> {
    let mut all: Vec<Vec<usize>> = vec![Vec::new()];
    for next in 0..count {
        let mut longer: Vec<Vec<usize>> = Vec::new();
        for order in all {
            for place in 0..=order.len() {
                let mut grown: Vec<usize> = Vec::new();
                for i in 0..order.len() {
                    if i == place {
                        grown.push(next)
                    }
                    grown.push(order[i])
                }
                if place == order.len() {
                    grown.push(next)
                }
                longer.push(grown)
            }
        }
        all = longer;
    }
    all
}

pub fn floor_alone(plan: &Plan) -> Office {
    let mut o = Office::new(plan, 9);
    o.sees_in_the_dark = true;
    o.without_villain();
    o.begin();
    o
}

/// Pelo que cada painel faz, e não por quem consegue chegar a ele: a ordem das portas está em `locks_tests`.
#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn orders_whatever_comes_first_the_night_ends_at_the_stairs() {
    let plan = empty_plan();
    for order in orders_of(JOBS_ON_THE_FLOOR.len()) {
        let mut o = floor_alone(plan);
        for i in &order {
            assert!(o.goal() != Goal::Exit);
            o.finish_job(JOBS_ON_THE_FLOOR[*i])
        }
        leave_now(&mut o);
        assert!(has_won(&o));
    }
}
