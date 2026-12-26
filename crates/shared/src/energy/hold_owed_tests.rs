use super::*;

const SPEED: u32 = 210;

#[test]
fn what_is_left_comes_back_by_the_ticks_no_longer_to_come() {
    let mut held = HoldOwed::default();
    assert_eq!(held.hold(0, SPEED, 100), 100 * SPEED);
    // 20 ticks on, 80 to go: 60 of them let go, then the rest.
    assert_eq!(held.let_go(20, SPEED, (80, 60)), 60 * SPEED);
    assert_eq!(held.let_go(20, SPEED, (20, 20)), 20 * SPEED);
    assert_eq!(held.let_go(20, SPEED, (20, 20)), 0, "nothing more is owed");
    assert_eq!(held.let_go(20, SPEED, (0, 0)), 0);
}

#[test]
fn what_was_taken_comes_back_whatever_the_speed_is_now() {
    for now in [SPEED / 2, SPEED * 2] {
        let mut held = HoldOwed::default();
        held.hold(0, SPEED, 100);
        held.settle(20, SPEED);
        assert_eq!(held.let_go(20, now, (80, 80)), 80 * SPEED, "at {now}");
    }
}

#[test]
fn waiting_saves_nothing_up_towards_the_next() {
    let mut held = HoldOwed::default();
    held.hold(0, SPEED, 10);
    held.hold(500, SPEED, 10);
    assert_eq!(held.let_go(500, SPEED, (10, 10)), 10 * SPEED);
}
