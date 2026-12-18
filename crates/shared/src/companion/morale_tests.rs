use super::morale_rules::{TAKING_FLOOR, after_trade, may_take};
use super::{HIRED_MORALE, Morale};

#[test]
fn drifting_goes_towards_a_new_hirelings_and_never_past() {
    let mut low = Morale::new(45);
    low.drift(10);
    assert_eq!(low.value(), 55);
    low.drift(10);
    assert_eq!(low.value(), HIRED_MORALE);
    let mut high = Morale::new(65);
    high.drift(10);
    assert_eq!(high.value(), HIRED_MORALE);
}

#[test]
fn a_taking_may_not_leave_morale_under_the_floor_after_gifts() {
    let morale = Morale::new(TAKING_FLOOR + 1);
    assert!(may_take(morale, 0, 0, 40));
    let fallen = after_trade(morale, 0, 40 * 100, 40);
    assert!(fallen.value() < TAKING_FLOOR);
    assert!(!may_take(morale, 0, 40 * 100, 40));
    // A gift of as much first keeps it above.
    assert!(
        after_trade(morale, 40 * 100, 40 * 100, 40).value()
            >= after_trade(morale, 0, 40 * 100, 40).value()
    );
}
