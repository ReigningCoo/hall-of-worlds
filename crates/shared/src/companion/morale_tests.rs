use super::morale_rules::TAKING_FLOOR;
use super::{Companion, HIRED_MORALE, Morale, Pay};
use crate::id::Id;
use crate::protocol::CharacterId;

/// A hireling paid 40 a day at this morale.
fn hireling(morale: u8) -> Companion {
    let owner = CharacterId(Id::for_test(1));
    let mut tom = Companion::hireling(Id::for_test(2), owner, "Tom".into(), Pay::new(40, 0));
    tom.morale = Morale::new(morale);
    tom
}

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

/// Its morale after a trade.
fn traded(mut tom: Companion, given: u64, taken: u64) -> u8 {
    tom.traded(given, taken);
    tom.morale.value()
}

#[test]
fn a_taking_may_not_leave_morale_under_the_floor_after_gifts() {
    let tom = hireling(TAKING_FLOOR + 1);
    assert!(tom.may_take(0, 0));
    assert!(traded(tom.clone(), 0, 40 * 100) < TAKING_FLOOR);
    assert!(!tom.may_take(0, 40 * 100));
    // A gift of as much first keeps it above.
    assert!(traded(tom.clone(), 40 * 100, 40 * 100) >= traded(tom, 0, 40 * 100));
}

#[test]
fn many_small_gifts_do_what_one_large_one_does() {
    // 4 copper a point at 40 a day.
    let mut small = hireling(50);
    small.traded(1, 0);
    assert_eq!(small.morale.value(), 50, "not a point of its own");
    for _ in 1..40 {
        small.traded(1, 0);
    }
    assert_eq!(small.morale.value(), 60);
    let mut large = hireling(50);
    large.traded(40, 0);
    assert_eq!(small, large);
}
