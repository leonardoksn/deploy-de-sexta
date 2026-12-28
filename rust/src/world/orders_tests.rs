//! Whatever the order, nobody gets stuck. Same checks as `tests/verify_orders.gd` and
//! `verify_colleague_orders.gd`.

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

#[test]
#[ignore = "lento: ./test.sh --tudo"]
fn orders_the_four_sabotages_in_any_order_open_the_case_and_lead_out() {
    let plan = empty_plan();
    for order in orders_of(4) {
        let mut o = floor_alone(plan);
        for i in &order {
            assert!(o.mission.case_open == o.sabotage.opens_case());
            o.finish_job(JOBS[*i])
        }
        leave_now(&mut o);
        assert!(has_won(&o));
    }
}
